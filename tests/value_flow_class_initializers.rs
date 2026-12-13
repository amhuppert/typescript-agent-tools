//! TypeScript 7.0.2 class-field emit and ECMA-262 InitializeInstanceElements.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn instance_and_static_initialization_transfer_payloads_to_exact_owners() {
    let text = concat!(
        "const payload = {tag: 'p'};\n",
        "class C { item = payload; static item = payload; static { this.later = payload; } }\n",
        "const one = new C();\n",
        "const two = new C();\n",
        "const first = one.item;\n",
        "const second = two.item;\n",
        "const staticValue = C.item;\n",
        "const block = C.later;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["first", "second", "staticValue", "block"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
            "{name}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
        for step in ["field_store", "field_load"] {
            assert!(
                result.results[0].path.iter().any(|s| s.step == step),
                "{result:?}"
            );
        }
    }
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let fields: Vec<_> = sinks
        .results
        .iter()
        .filter(|r| r.site.kind == "field" && r.site.key.as_deref() == Some("item"))
        .map(|r| {
            (
                r.site.owner.as_ref().unwrap().kind.clone(),
                spelled(&fixture, &r.site.location),
            )
        })
        .collect();
    assert_eq!(fields, vec![
        ("class".into(), "app.ts:2 class C { item = payload; static item = payload; static { this.later = payload; } }".into()),
        ("instance".into(), "app.ts:3 new C()".into()),
        ("instance".into(), "app.ts:4 new C()".into()),
    ]);
}

fn mode(text: &str, target: &str, define: Option<bool>) -> support::Fixture {
    let mut options = json!({"noLib":true, "target":target});
    if let Some(define) = define {
        options["useDefineForClassFields"] = json!(define);
    }
    support::module_fixture(&[
        (
            "tsconfig.json",
            &json!({"compilerOptions": options}).to_string(),
        ),
        ("app.ts", text),
    ])
}

fn payload(project: &typescript_parser::project::Project, fixture: &support::Fixture, name: &str) {
    let result = selected(project, named(name), Direction::Sources);
    assert_eq!(
        origins(fixture, &result),
        json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
        "{name}: {result:?}"
    );
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

#[test]
fn parameter_properties_use_lexical_defaults_and_shared_constructor_this() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "class C { self = this; arrow = () => this; constructor(public item = p, private hidden = p, protected guarded = p, readonly frozen = p) { this.fromBody = this.item; } }\n",
        "const instance = new C();\n",
        "const got = instance.item;\n",
        "const hiddenRead = instance.hidden;\n",
        "const guardedRead = instance.guarded;\n",
        "const frozenRead = instance.frozen;\n",
        "const body = instance.fromBody;\n",
        "const selfRead = instance.self;\n",
        "const arrowRead = instance.arrow();\n",
    );
    for (target, define) in [
        ("ES2021", Some(true)),
        ("ES2021", Some(false)),
        ("ES2021", None),
        ("ES2022", Some(true)),
        ("ES2022", Some(false)),
        ("ES2022", None),
    ] {
        let fixture = mode(text, target, define);
        let project = fixture.load();
        for name in ["got", "hiddenRead", "guardedRead", "frozenRead", "body"] {
            payload(&project, &fixture, name);
        }
        for name in ["selfRead", "arrowRead"] {
            let result = selected(&project, named(name), Direction::Sources);
            assert_eq!(
                origins(&fixture, &result),
                json!([["instance", "app.ts:3 new C()"]])
            );
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        }
    }
}

#[test]
fn field_roots_join_existing_owners_and_later_stores_without_constructing() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "const q = {tag: 'q'};\n",
        "const replacement = {item: q};\n",
        "class C { item = p; static stat = p; ['computed'] = p; constructor(public parameter = p, ordinary = q) { return replacement; } }\n",
        "class Unused { item = p; }\n",
        "const one = new C();\n",
        "const two = new C();\n",
        "one.item = q;\n",
        "const got = one.item;\n",
        "const parameterRead = one.parameter;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for query in [
        named("C.item"),
        at(&fixture, "app.ts", text, "item = p", "item"),
    ] {
        let result = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([
                ["object_literal", "app.ts:1 {tag: 'p'}"],
                ["object_literal", "app.ts:2 {tag: 'q'}"]
            ]),
            "{result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        let sinks = selected(&project, query, Direction::Sinks);
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("got")),
            "{sinks:?}"
        );
        assert!(
            !sinks.results.iter().any(|r| r
                .site
                .owner
                .as_ref()
                .is_some_and(|o| o.kind == "object_literal")),
            "replacement is not an owning instance: {sinks:?}"
        );
    }
    for query in [
        named("C.stat"),
        at(&fixture, "app.ts", text, "public parameter", "parameter"),
        at(&fixture, "app.ts", text, "['computed']", "["),
        at(&fixture, "app.ts", text, "['computed']", "]"),
    ] {
        let result = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
            "{result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        assert!(
            project
                .value_flow(request(query, Direction::Sources, true))
                .is_err()
        );
    }
    let unused = selected(&project, named("Unused.item"), Direction::Sources);
    assert!(unused.results.is_empty(), "{unused:?}");
    assert_eq!(unused.outcome, Outcome::Complete, "{unused:?}");
    let ordinary = selected(
        &project,
        at(&fixture, "app.ts", text, "ordinary = q", "ordinary"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &ordinary),
        json!([["object_literal", "app.ts:2 {tag: 'q'}"]])
    );
    let key = selected(
        &project,
        at(&fixture, "app.ts", text, "['computed']", "'computed'"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &key),
        json!([["literal", "app.ts:4 'computed'"]])
    );
}

#[test]
fn field_modes_distinguish_define_set_and_uninitialized_static_actions() {
    // A data definition shadows the prototype setter; assignment invokes it.
    // Empty native static fields shadow computed name, while downlevel emit
    // omits the declaration. No implicit undefined origin is manufactured.
    for target in ["ES2021", "ES2022"] {
        for define in [None, Some(false), Some(true)] {
            let text = concat!(
                "const p = {tag: 'p'};\n",
                "class C { item = p; set item(value: any) { this.seen = value; } static name; empty!; optional?; }\n",
                "const instance = new C();\n",
                "const got = instance.item;\n",
                "const seen = instance.seen;\n",
                "const className = C.name;\n",
                "const emptyRead = instance.empty;\n",
                "const optionalRead = instance.optional;\n",
            );
            let fixture = mode(text, target, define);
            let project = fixture.load();
            let definitions = define.unwrap_or(target == "ES2022");
            for (name, has_payload) in [("got", definitions), ("seen", !definitions)] {
                let result = selected(&project, named(name), Direction::Sources);
                assert_eq!(
                    origins(&fixture, &result),
                    if has_payload {
                        json!([["object_literal", "app.ts:1 {tag: 'p'}"]])
                    } else {
                        json!([])
                    },
                    "{target} {define:?} {name}: {result:?}"
                );
                assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
            }
            let class_name = selected(&project, named("className"), Direction::Sources);
            assert_eq!(
                class_name.results.len(),
                usize::from(!(target == "ES2022" && definitions)),
                "{target} {define:?}: {class_name:?}"
            );
            assert!(class_name.results.iter().all(|r| r.site.kind == "computed"));
            for name in ["emptyRead", "optionalRead"] {
                let result = selected(&project, named(name), Direction::Sources);
                assert!(result.results.is_empty(), "{result:?}");
                assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
            }
        }
    }
}

#[test]
fn special_keys_are_classified_for_definition_or_assignment() {
    for (target, define) in [
        ("ES2021", true),
        ("ES2022", true),
        ("ES2021", false),
        ("ES2022", false),
    ] {
        let text = concat!(
            "const p = {tag: 'p'};\n",
            "class C { __proto__ = p; static name = p; static length = p; }\n",
            "const instance = new C();\n",
            "const got = instance.__proto__;\n",
            "const nameRead = C.name;\n",
            "const lengthRead = C.length;\n",
        );
        let fixture = mode(text, target, Some(define));
        let project = fixture.load();
        for name in ["nameRead", "lengthRead"] {
            let result = selected(&project, named(name), Direction::Sources);
            assert_eq!(
                result.outcome,
                if define {
                    Outcome::Complete
                } else {
                    Outcome::Partial
                },
                "{result:?}"
            );
            assert_eq!(
                result.results[0].site.kind,
                if define { "object_literal" } else { "computed" },
                "{result:?}"
            );
        }
        // The standard `__proto__` getter yields the instance's prototype
        // links, C's prototype (V4a2, row 35). A definition makes an own
        // field; an assignment reaches the setter, which stores `p` in the
        // links (V4b, row 14). Either way the read yields both. Assigned,
        // `C.name = p` is a deferred special write into which `p` escapes,
        // so lookups through `p` reach external code (R8a).
        let result = selected(&project, named("got"), Direction::Sources);
        assert_eq!(
            result.outcome,
            if define {
                Outcome::Complete
            } else {
                Outcome::Partial
            },
            "{result:?}"
        );
        let prototype = json!([
            "prototype",
            "app.ts:2 class C { __proto__ = p; static name = p; static length = p; }"
        ]);
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'p'}"], prototype])
        );
    }
    // Native parameter emit defines an empty __proto__ before assigning it.
    for (target, define) in [("ES2021", true), ("ES2022", true), ("ES2022", false)] {
        let text = "const p = {tag: 'p'};\nclass C { constructor(public __proto__ = p) {} }\nconst instance = new C();\nconst got = instance.__proto__;\n";
        let fixture = mode(text, target, Some(define));
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        let prototype = json!([
            "prototype",
            "app.ts:2 class C { constructor(public __proto__ = p) {} }"
        ]);
        // Native emit's defined empty field is only possibly present (P37),
        // so its assignment also reaches the standard setter; downlevel
        // define emit makes one value-bearing definition. The setter stores
        // `p` in the prototype links (V4b, row 14), so every mode yields it.
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'p'}"], prototype]),
            "{target} {define}: {result:?}"
        );
        assert!(
            !result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("__proto__ setter")),
            "{result:?}"
        );
    }
}

#[test]
fn lexical_arrows_static_locals_and_nested_ordinary_receivers_stay_distinct() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "const C = class Inner { item = p; arrow = () => this.item; fn = function () { return this.item; }; static item = p; static arrow = () => this.item; static { const local = this; const arrow = () => local.item; this.block = arrow(); this.inner = Inner; } };\n",
        "const one = new C();\n",
        "const two = new C();\n",
        "const fromArrow = one.arrow();\n",
        "const fromStatic = C.arrow();\n",
        "const fromBlock = C.block;\n",
        "const other = {item: p, fn: one.fn};\n",
        "const fromOrdinary = other.fn();\n",
        "const inner = C.inner;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["fromArrow", "fromStatic", "fromBlock", "fromOrdinary"] {
        payload(&project, &fixture, name);
    }
    let inner = selected(&project, named("inner"), Direction::Sources);
    assert_eq!(inner.results.len(), 1);
    assert_eq!(inner.results[0].site.kind, "class");
}

#[test]
fn exact_field_keys_and_late_receiver_and_value_arrivals_use_existing_owners() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "function identity(value: any) { return value; }\n",
        "class C { private 'quoted' = identity(p); protected 0x10 = p; readonly [-0] = p; ['Upper'] = p; lower = p; }\n",
        "const Holder = (() => C)();\n",
        "const instance = new Holder();\n",
        "const quotedRead = instance.quoted;\n",
        "const numeric = instance[16];\n",
        "const zero = instance[0];\n",
        "const upper = instance.Upper;\n",
        "const absent = instance.upper;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["quotedRead", "numeric", "zero", "upper"] {
        payload(&project, &fixture, name);
    }
    let absent = selected(&project, named("absent"), Direction::Sources);
    assert!(absent.results.is_empty());
    assert_eq!(absent.outcome, Outcome::Complete);
    let sinks = selected(&project, named("p"), Direction::Sinks);
    for key in ["quoted", "16", "0", "Upper", "lower"] {
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.key.as_deref() == Some(key)
                    && r.site.owner.as_ref().is_some_and(|o| o.kind == "instance")),
            "{sinks:?}"
        );
    }
}

#[test]
fn erased_fields_do_not_evaluate_names_or_initializers_and_ambient_roots_stay_external() {
    for target in ["ES2021", "ES2022"] {
        for define in [false, true] {
            let text = "const p = {tag: 'p'};\nabstract class C { declare [outside()] = outside(); abstract [outside()]: any; kept!; item = p; }\nconst instance = new C();\nconst got = instance.item;\n";
            let fixture = mode(text, target, Some(define));
            let project = fixture.load();
            payload(&project, &fixture, "got");
        }
    }
    let text = "declare class External { item: any; }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("External.item"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code")
    );
}

#[test]
fn unsupported_members_and_initializer_effects_remain_located_and_export_escape_is_explicit() {
    for member in [
        "@decorator accessor #item = {};",
        "#constructor = {};",
        "item = outside();",
        "static { throw {}; }",
        "static item = {}; static item = {};",
    ] {
        let text = format!(
            "const key = 'item';\nclass C {{ {member} }}\nconst instance = new C();\nconst staticItem = (C as any).item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // V4b (row 28): a collision's unknown is exchanged with its own
        // `(owner, key)` field only, here `C.item`, which `instance` does
        // not read.
        let name = if member.starts_with("static item") {
            "staticItem"
        } else {
            "instance"
        };
        let result = selected(&project, named(name), Direction::Sources);
        // V4b-2: a private name TypeScript rejects (row 31), a read of an
        // unresolved name (row 5) and a `throw` (row 7) are deferrals at
        // their own sites, which the instance's flow does not reach.
        if ["#constructor", "outside()", "throw"]
            .iter()
            .any(|form| member.contains(form))
        {
            assert_eq!(result.outcome, Outcome::Complete, "{member}: {result:?}");
            continue;
        }
        assert_eq!(result.outcome, Outcome::Partial, "{member}: {result:?}");
        // V4b-4 (row 17): a decorated class is admitted; the class binding
        // receives its domain's unknown, so `new C()` may construct a
        // replacement (row 24), external at the construction.
        let line = if member.starts_with("@decorator") {
            3
        } else {
            2
        };
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.location.start.line == line),
            "{result:?}"
        );
    }
    let text = "export class C { item = {}; arrow = () => this.item; }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("C.item"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code")
    );
}

#[test]
fn production_sources_sinks_and_field_returns_match_library() {
    use support::service::Service;
    use typescript_parser::types::TypeQuery;
    let text = "const p = {tag: 'p'};\nclass C { item = p; static stat = p; ['computed'] = p; constructor(public parameter = p) { const used = parameter; } }\nconst instance = new C();\nconst got = instance.item;\nconst staticValue = C.stat;\nconst parameterValue = instance.parameter;\n";
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for name in ["got", "staticValue", "parameterValue", "used"] {
        payload(&project, &service.fixture, name);
    }
    let queries = [
        named("C.item"),
        named("C.stat"),
        named("p"),
        named("got"),
        named("staticValue"),
        named("parameterValue"),
        at(
            &service.fixture,
            "app.ts",
            text,
            "public parameter",
            "parameter",
        ),
        at(&service.fixture, "app.ts", text, "['computed']", "["),
        at(&service.fixture, "app.ts", text, "['computed']", "]"),
        at(
            &service.fixture,
            "app.ts",
            text,
            "used = parameter",
            "parameter",
        ),
    ];
    for query in queries {
        let (selector, value) = match &query {
            TypeQuery::Name { name, .. } => ("--name", name.clone()),
            TypeQuery::At { position, .. } => (
                "--at",
                format!("app.ts:{}:{}", position.line, position.column),
            ),
        };
        for (direction, flag) in [
            (Direction::Sources, "--sources"),
            (Direction::Sinks, "--sinks"),
        ] {
            let library = selected(&project, query.clone(), direction);
            assert_eq!(library.outcome, Outcome::Complete, "{library:?}");
            let json: serde_json::Value = serde_json::from_slice(
                &delivered(
                    &service.both(&["--value-flow", selector, &value, flag, "--json"]),
                    0,
                )
                .stdout,
            )
            .unwrap();
            let expected = serde_json::to_value(&library).unwrap();
            for key in ["root", "results", "coverage", "outcome"] {
                assert_eq!(json[key], expected[key], "{value} {flag} {key}");
            }
        }
    }
    for name in ["C.item", "C.stat"] {
        let output = service.both(&[
            "--value-flow",
            "--name",
            name,
            "--returns",
            "--sources",
            "--json",
        ]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stderr.is_empty());
        let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(json.to_string().contains("requires a function"), "{json}");
    }
}

#[test]
fn parameter_uses_remain_lexical_after_field_stores_and_arrow_fields_refuse_returns() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass C { callback = () => p; constructor(public item = p, ordinary = p) { this.item = q; const lexical = item; const parameter = ordinary; } }\nconst instance = new C();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["lexical", "parameter"] {
        payload(&project, &fixture, name);
    }
    let field = selected(&project, named("C.item"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &field),
        json!([
            ["object_literal", "app.ts:1 {tag: 'p'}"],
            ["object_literal", "app.ts:2 {tag: 'q'}"]
        ])
    );
    assert!(
        project
            .value_flow(request(named("C.callback"), Direction::Sources, true))
            .is_err()
    );
}

#[test]
fn every_uninitialized_instance_spelling_follows_the_emitted_action() {
    for spelling in ["item", "item?", "item!"] {
        for target in ["ES2021", "ES2022"] {
            for define in [None, Some(false), Some(true)] {
                let text = format!(
                    "const p = {{tag: 'p'}};\nclass C {{ {spelling}; set item(value: any) {{ this.seen = value; }} }}\nconst instance = new C();\ninstance.item = p;\nconst got = instance.item;\nconst seen = instance.seen;\n"
                );
                let fixture = mode(&text, target, define);
                let project = fixture.load();
                let defines = define.unwrap_or(target == "ES2022");
                // A field definition is only possibly present (P37), so the
                // store also reaches the inherited setter when it defines.
                for (name, has_payload) in [("got", defines), ("seen", true)] {
                    let result = selected(&project, named(name), Direction::Sources);
                    assert_eq!(
                        origins(&fixture, &result),
                        if has_payload {
                            json!([["object_literal", "app.ts:1 {tag: 'p'}"]])
                        } else {
                            json!([])
                        },
                        "{spelling} {target} {define:?}: {result:?}"
                    );
                    assert_eq!(result.outcome, Outcome::Complete);
                }
            }
        }
    }
}

#[test]
fn invalid_parameter_properties_and_unrepresentable_field_names_stay_uncertain() {
    // V4b-2: a rejected parameter property (row 31, with a pattern also row
    // 4) and an unrepresentable field name (row 27) are deferrals that the
    // construction's argument or the field's value reaches; the instance
    // itself stays `complete`.
    for member in [
        "constructor(public ...items: any[]) {}",
        "constructor(public {item}: any) {}",
        "['\\uD800'] = value;",
    ] {
        let text = format!(
            "const value = {{}};\nclass C {{ {member} }}\nconst instance = new C(value);\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("instance"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{member}: {result:?}");
        let result = selected(&project, named("value"), Direction::Sinks);
        assert_eq!(result.outcome, Outcome::Partial, "{member}: {result:?}");
        let reason = if member.contains("D800") {
            "unrepresentable_identity"
        } else {
            "unsupported_semantic_form"
        };
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == reason && u.location.start.line == 2),
            "{result:?}"
        );
    }
}

#[test]
fn assignment_to_proto_uses_the_actual_inherited_descriptor_before_the_builtin() {
    let text = "const p = {tag: 'p'};\nclass C { __proto__() {} constructor() { this.__proto__ = p; } }\nconst instance = new C();\nconst got = instance.__proto__;\n";
    let fixture = mode(text, "ES2022", Some(false));
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert!(
        result
            .results
            .iter()
            .any(|r| r.site.kind == "object_literal"),
        "{result:?}"
    );
    assert!(
        !result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.message.contains("__proto__ setter")),
        "a prototype data method shadows the built-in setter: {result:?}"
    );
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("__proto__")
                && r.site.owner.as_ref().is_some_and(|o| o.kind == "instance")),
        "{sinks:?}"
    );
}

#[test]
fn an_empty_instance_field_projection_is_complete_without_a_reached_unknown() {
    // V4b-2 (row 5): the unresolved `outside` is an external read local to
    // the initializer, so it no longer starts the effect envelope. A class
    // that is never constructed initializes no field: its empty projection
    // is `complete` in both directions.
    let text = "class Unused { item = outside(); }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for direction in [Direction::Sources, Direction::Sinks] {
        let result = selected(&project, named("Unused.item"), direction);
        assert!(
            result.results.is_empty(),
            "selection invents no construction: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    }
}
