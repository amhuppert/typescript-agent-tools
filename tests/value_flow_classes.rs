//! ClassDefinitionEvaluation / base [[Construct]] and ClassElementEvaluation.
//! Expected identities and transfers follow the frozen V3o runtime contract.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::{Value, json};
use typescript_parser::value_flow::{Direction, Outcome};

fn complete(
    project: &typescript_parser::project::Project,
    fixture: &support::Fixture,
    name: &str,
    expected: Value,
) {
    let result = selected(project, named(name), Direction::Sources);
    assert_eq!(origins(fixture, &result), expected, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

#[test]
fn base_construction_has_class_prototype_and_per_site_instance_identity() {
    let text = concat!(
        "const payload = {tag: 'p'};\n",
        "class C { constructor(value: any) { this.item = value; } }\n",
        "const alias = C;\n",
        "const first = new alias(payload);\n",
        "const second = new C();\n",
        "const got = first.item;\n",
        "const proto = C.prototype;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "alias",
        json!([[
            "class",
            "app.ts:2 class C { constructor(value: any) { this.item = value; } }"
        ]]),
    );
    complete(
        &project,
        &fixture,
        "first",
        json!([["instance", "app.ts:4 new alias(payload)"]]),
    );
    complete(
        &project,
        &fixture,
        "second",
        json!([["instance", "app.ts:5 new C()"]]),
    );
    complete(
        &project,
        &fixture,
        "got",
        json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
    );
    let proto = selected(&project, named("proto"), Direction::Sources);
    assert_eq!(proto.results[0].site.kind, "prototype");
    assert_eq!(proto.results[0].site.owner.as_ref().unwrap().kind, "class");
    let sinks = selected(&project, named("C"), Direction::Sinks);
    assert_eq!(
        sinks
            .results
            .iter()
            .filter(|r| r.site.kind == "constructed")
            .count(),
        2
    );
    assert!(!sinks.results.iter().any(|r| r.site.kind == "invoked"));
}

#[test]
fn implicit_base_and_named_expression_bind_the_exact_class() {
    let text = concat!(
        "class Empty {}\n",
        "const C = class Inner { constructor() { return Inner; } };\n",
        "const empty = new Empty;\n",
        "const result = new C();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "empty",
        json!([["instance", "app.ts:3 new Empty"]]),
    );
    complete(
        &project,
        &fixture,
        "result",
        json!([
            [
                "class",
                "app.ts:2 class Inner { constructor() { return Inner; } }"
            ],
            ["instance", "app.ts:4 new C()"]
        ]),
    );
}

#[test]
fn mixed_ordinary_call_and_tag_reject_class_entry_and_invoked_sinks() {
    let text = concat!(
        "const payload = {};\n",
        "class C { constructor(value: any) { return value; } }\n",
        "function identity(value: any) { return value; }\n",
        "const target = true ? C : identity;\n",
        "const result = target(payload);\n",
        "const tagged = C`tag`;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "result",
        json!([["object_literal", "app.ts:1 {}"]]),
    );
    complete(&project, &fixture, "tagged", json!([]));
    let parameter = selected(
        &project,
        at(&fixture, "app.ts", text, "constructor(value", "value"),
        Direction::Sources,
    );
    assert_eq!(origins(&fixture, &parameter), json!([]));
    assert_eq!(parameter.outcome, Outcome::Complete);
    let sinks = selected(&project, named("C"), Direction::Sinks);
    assert!(
        !sinks.results.iter().any(|r| r.site.kind == "invoked"),
        "{sinks:?}"
    );
}

#[test]
fn constructor_entry_shares_erasure_rest_defaults_spreads_and_arrow_this() {
    let text = concat!(
        "interface Shape {}\n",
        "const a = {tag: 'a'};\n",
        "const b = {tag: 'b'};\n",
        "const fallback = {tag: 'fallback'};\n",
        "class C<T> implements Shape { constructor(value: T); constructor(value = fallback, ...tail: any[]) { this.item = value; this.extra = tail[0]; const arrow = () => this; this.self = arrow(); } }\n",
        "const result = new C(a, ...[b]);\n",
        "const got = result.item;\n",
        "const extra = result.extra;\n",
        "const same = result.self;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "got",
        json!([
            ["object_literal", "app.ts:2 {tag: 'a'}"],
            ["object_literal", "app.ts:4 {tag: 'fallback'}"]
        ]),
    );
    complete(
        &project,
        &fixture,
        "extra",
        json!([["object_literal", "app.ts:3 {tag: 'b'}"]]),
    );
    complete(
        &project,
        &fixture,
        "same",
        json!([["instance", "app.ts:6 new C(a, ...[b])"]]),
    );
    let result = selected(&project, named("extra"), Direction::Sources);
    for step in [
        "spread",
        "argument",
        "elements_load",
        "field_store",
        "field_load",
    ] {
        assert!(
            result.results[0].path.iter().any(|s| s.step == step),
            "{step}: {result:?}"
        );
    }
}

#[test]
fn class_and_constructor_roots_collect_new_results_without_inventing_execution() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = concat!(
        "const replacement = {};\n",
        "class C { constructor() { return replacement; } }\n",
        "class Unused {}\n",
        "const one = new C();\n",
        "const two = new C;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for query in [
        named("C"),
        at(&fixture, "app.ts", text, "constructor", "constructor"),
    ] {
        let ValueFlowAnswer::Selected(result) = project
            .value_flow(request(query.clone(), Direction::Sources, true))
            .unwrap()
        else {
            panic!("class return root")
        };
        assert_eq!(
            origins(&fixture, &result),
            json!([
                ["object_literal", "app.ts:1 {}"],
                ["instance", "app.ts:4 new C()"],
                ["instance", "app.ts:5 new C"]
            ])
        );
        assert_eq!(result.outcome, Outcome::Complete);
        let ValueFlowAnswer::Selected(sinks) = project
            .value_flow(request(query.clone(), Direction::Sinks, true))
            .unwrap()
        else {
            panic!()
        };
        for name in ["one", "two"] {
            assert!(
                sinks
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some(name)),
                "{name}: {sinks:?}"
            );
        }
        let object = selected(&project, query, Direction::Sources);
        assert_eq!(
            origins(&fixture, &object),
            json!([[
                "class",
                "app.ts:2 class C { constructor() { return replacement; } }"
            ]])
        );
    }
    let ValueFlowAnswer::Selected(unused) = project
        .value_flow(request(named("Unused"), Direction::Sources, true))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(origins(&fixture, &unused), json!([]));
    assert_eq!(unused.outcome, Outcome::Complete);
}

#[test]
fn exact_instance_and_static_members_keep_storage_and_actual_receiver_separate() {
    let text = concat!(
        "const a = {tag: 'a'};\n",
        "const b = {tag: 'b'};\n",
        "class C { method() { const captured = () => this.item; return captured(); } static method() { return this.item; } get pair() { return this.saved; } set pair(value: any) { this.saved = value; } static get pair() { return this.saved; } static set pair(value: any) { this.saved = value; } }\n",
        "const instance = new C();\n",
        "instance.item = a;\n",
        "C.item = b;\n",
        "const instanceCall = instance.method();\n",
        "const staticCall = C.method();\n",
        "instance.pair = a;\n",
        "C.pair = b;\n",
        "const instanceRead = instance.pair;\n",
        "const staticRead = C.pair;\n",
        "const forbidden = new instance.method();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["instanceCall", "instanceRead"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:1 {tag: 'a'}"]]),
        );
    }
    for name in ["staticCall", "staticRead"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:2 {tag: 'b'}"]]),
        );
    }
    complete(&project, &fixture, "forbidden", json!([]));
    let source = selected(&project, named("instanceRead"), Direction::Sources);
    for step in [
        "setter",
        "argument",
        "field_store",
        "field_load",
        "return",
        "getter",
    ] {
        assert!(
            source.results[0].path.iter().any(|s| s.step == step),
            "{step}: {source:?}"
        );
    }
    let sink = selected(&project, named("instance"), Direction::Sinks);
    assert!(
        sink.results
            .iter()
            .any(|r| r.site.kind == "this" && r.path.iter().any(|s| s.step == "receiver")),
        "{sink:?}"
    );
}

#[test]
fn static_name_and_length_definitions_override_language_computed_reads() {
    let text = concat!(
        "const payload = {};\n",
        "class C { static name() { return payload; } static get length() { return payload; } }\n",
        "class Plain {}\n",
        "const methodValue = C.name();\n",
        "const getterValue = C.length;\n",
        "const plainName = Plain.name;\n",
        "const plainLength = Plain.length;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["methodValue", "getterValue"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:1 {}"]]),
        );
    }
    complete(
        &project,
        &fixture,
        "plainName",
        json!([["computed", "app.ts:6 Plain.name"]]),
    );
    complete(
        &project,
        &fixture,
        "plainLength",
        json!([["computed", "app.ts:7 Plain.length"]]),
    );
}

#[test]
fn class_prototype_store_is_deferred_without_replacement_transfer() {
    // V4b: the non-writable store is a deferral at the store, into which
    // the stored value escapes; the read keeps the class prototype only.
    let text = "class C {}\nconst replacement = {};\nC.prototype = replacement;\nconst got = C.prototype;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        json!([["prototype", "app.ts:1 class C {}"]])
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    let result = selected(&project, named("replacement"), Direction::Sinks);
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unsupported_semantic_form"
                && spelled(&fixture, &u.location) == "app.ts:3 C.prototype = replacement")
    );
}

#[test]
fn callable_declaration_roots_and_computed_anchors_project_without_invocation() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = concat!(
        "const payload = {};\n",
        "class C { method(value: any) { return value; } static ['quoted']() { return payload; } get pair() { return this.saved; } set pair(value: any) { this.saved = value; } get unused() { return this; } set only(value: any) {} }\n",
        "const instance = new C();\n",
        "instance.pair = payload;\n",
        "const read = instance.pair;\n",
        "const called = instance.method(payload);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (query, key, owner) in [
        (named("C.method"), "method", "prototype"),
        (
            at(&fixture, "app.ts", text, "['quoted']", "["),
            "quoted",
            "class",
        ),
        (
            at(&fixture, "app.ts", text, "['quoted']", "]"),
            "quoted",
            "class",
        ),
    ] {
        let source = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(source.root.key.as_deref(), Some(key));
        assert_eq!(source.root.owner.as_ref().unwrap().kind, owner);
        assert_eq!(source.results.len(), 1);
        assert_eq!(source.results[0].site.kind, "function");
        let ValueFlowAnswer::Selected(result) = project
            .value_flow(request(query, Direction::Sources, true))
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {}"]])
        );
        assert_eq!(result.outcome, Outcome::Complete);
    }
    for (context, is_setter) in [("get pair", false), ("set pair", true)] {
        let query = at(&fixture, "app.ts", text, context, "pair");
        let source = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(source.root.key.as_deref(), Some("pair"));
        assert_eq!(source.root.owner.as_ref().unwrap().kind, "prototype");
        assert_eq!(
            origins(&fixture, &source),
            json!([["object_literal", "app.ts:1 {}"]])
        );
        let answer = project.value_flow(request(query, Direction::Sources, true));
        assert_eq!(answer.is_err(), is_setter);
    }
    for name in ["C.unused", "C.only"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(origins(&fixture, &result), json!([]));
        assert_eq!(result.outcome, Outcome::Complete);
    }
    let interior = selected(
        &project,
        at(&fixture, "app.ts", text, "['quoted']", "'quoted'"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &interior),
        json!([["literal", "app.ts:2 'quoted'"]])
    );
}

#[test]
fn literal_keys_accessibility_and_overload_erasure_share_member_owners() {
    let text = concat!(
        "const payload = {};\n",
        "abstract class C { abstract missing(value: any): any; method(value: number): any; method(value: any) { return value; } private 'quoted'() { return payload; } protected 0x10() { return payload; } static [-0]() { return payload; } }\n",
        "const instance = new C();\n",
        "const methodRead = instance.method(payload);\n",
        "const quotedRead = instance.quoted();\n",
        "const numericRead = instance[16]();\n",
        "const computedRead = C[0]();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["methodRead", "quotedRead", "numericRead", "computedRead"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:1 {}"]]),
        );
    }
    let method = selected(&project, named("C.method"), Direction::Sources);
    assert_eq!(method.root.key.as_deref(), Some("method"));
    assert_eq!(method.results.len(), 1);
    assert_eq!(method.outcome, Outcome::Complete);
}

#[test]
fn default_and_anonymous_classes_use_module_and_lexical_bindings() {
    for class in [
        "export default class { constructor(v: any) { this.item = v; } }",
        "export default class Named { constructor(v: any) { this.item = v; } }",
    ] {
        let text = "import C from './ctor';\nconst payload = {};\nconst instance = new C(payload);\nconst got = instance.item;\nconst Anonymous = class {};\nconst empty = new Anonymous();\n";
        let fixture = support::module_project(&[("ctor.ts", class), ("app.ts", text)]);
        let project = fixture.load();
        complete(
            &project,
            &fixture,
            "got",
            json!([["object_literal", "app.ts:2 {}"]]),
        );
        complete(
            &project,
            &fixture,
            "empty",
            json!([["instance", "app.ts:6 new Anonymous()"]]),
        );
        let alias = selected(
            &project,
            at(&fixture, "app.ts", text, "import C", "C"),
            Direction::Sources,
        );
        assert_eq!(alias.results.len(), 1);
        assert_eq!(alias.results[0].site.kind, "class");
    }
}

#[test]
fn class_construction_filters_primitive_returns_and_accepts_objects() {
    for (value, kind) in [
        ("123", None),
        ("null", None),
        ("'text'", None),
        ("true", None),
        ("1n", None),
        ("void 0", None),
        ("typeof 1", None),
        ("{}", Some("object_literal")),
        ("[]", Some("array_literal")),
        ("function returned() {}", Some("function")),
        ("/x/", Some("literal")),
    ] {
        let text = format!(
            "const payload = {value};\nclass C {{ constructor() {{ return payload; }} }}\nconst result = new C();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let mut expected = Vec::new();
        if let Some(kind) = kind {
            expected.push(json!([kind, format!("app.ts:1 {value}")]));
        }
        expected.push(json!(["instance", "app.ts:3 new C()"]));
        complete(&project, &fixture, "result", json!(expected));
        let sinks = selected(&project, named("payload"), Direction::Sinks);
        assert_eq!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("result")),
            kind.is_some(),
            "{value}: {sinks:?}"
        );
    }
}

#[test]
fn uncalled_class_exports_and_instance_only_callback_exports_remain_uncertain() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = "export class C { constructor(value: any) { const seen = value; const receiver = this; } }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["seen", "receiver"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code")
        );
    }
    let ValueFlowAnswer::Selected(result) = project
        .value_flow(request(named("C"), Direction::Sources, true))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(result.results.is_empty());
    for export in [
        "export const instance = new C();",
        "export {C}; const instance = new C();",
    ] {
        let text = format!(
            "class C {{ constructor() {{ this.callback = (value: any) => {{ const seen = value; }}; }} prototypeCallback(value: any) {{ const prototypeSeen = value; }} }}\n{export}\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for name in ["seen", "prototypeSeen"] {
            let result = selected(&project, named(name), Direction::Sources);
            assert_eq!(
                result.outcome,
                Outcome::Partial,
                "{export} {name}: {result:?}"
            );
            assert!(
                result
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code")
            );
        }
    }
}

#[test]
fn staged_class_forms_and_invalid_definitions_keep_located_uncertainty() {
    for class in [
        "class C { @decorate accessor #value: any; }",
        "class C { async #method() {} }",
        "class C { [unknownKey]() {} }",
        "@decorate class C {}",
        "class C { @decorate method() {} }",
        "class C { async method() {} }",
        "class C { *method() {} }",
        "class C { same() {} same() {} }",
    ] {
        // V4b (row 28): a collision's unknown is in the colliding field.
        let text = if class.contains("same() {} same()") {
            format!("{class}\nconst result = new C().same;\n")
        } else {
            format!("{class}\nconst result = new C();\n")
        };
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        // V4b-2: async and generator methods are modeled functions whose
        // calls' values are deferrals (rows 3 and 16), and an unresolved key
        // is an external read local to the key (row 5): the construction
        // itself stays `complete`.
        if ["async ", "*method", "unknownKey"]
            .iter()
            .any(|form| class.contains(form))
        {
            assert_eq!(result.outcome, Outcome::Complete, "{class}: {result:?}");
            continue;
        }
        assert_eq!(result.outcome, Outcome::Partial, "{class}: {result:?}");
        // V4b-4 (row 17): a decorated class is admitted and constructed; its
        // binding receives the domain's unknown, so the construction may be
        // of a replacement, external at `new C()` (row 24).
        if class.contains("@decorate") {
            assert_eq!(
                origins(&fixture, &result),
                json!([["instance", "app.ts:2 new C()"]]),
                "{class}"
            );
            assert_eq!(
                unknowns(&fixture, &result),
                [("external_code".to_string(), "app.ts:2 new C()".to_string())],
                "{class}"
            );
            continue;
        }
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                // V4b (row 10): an uninitialized key has no unknown of its
                // own; the external key read remains.
                .any(|u| (u.reason == "unsupported_semantic_form"
                    || class.contains("unknownKey") && u.reason == "external_code")
                    && u.location.start.line == 1),
            "{class}: {result:?}"
        );
    }
}

#[test]
fn authored_own_static_name_descriptors_support_shared_set_and_get() {
    let text = concat!(
        "const payload = {};\n",
        "class C { static get name() { return this.saved; } static set name(value: any) { this.saved = value; } }\n",
        "C.name = payload;\n",
        "const got = C.name;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    complete(
        &fixture.load(),
        &fixture,
        "got",
        json!([["object_literal", "app.ts:1 {}"]]),
    );
}

#[test]
fn library_direct_and_service_deliver_class_sources_sinks_and_roots_identically() {
    use support::service::Service;
    use typescript_parser::value_flow::ValueFlowAnswer;
    let source = include_str!("../fixtures/value-flow/classes/main.ts");
    let service = Service::modules(&[("main.ts", source)]);
    let project = service.fixture.load();
    for (name, returns) in [
        ("Box", false),
        ("Box", true),
        ("instance", false),
        ("viaMethod", false),
        ("viaGetter", false),
        ("viaSetter", false),
        ("viaStaticMethod", false),
        ("viaStaticGetter", false),
        ("viaStaticSetter", false),
        ("replaced", false),
        ("first", false),
        ("second", false),
    ] {
        for (direction, flag) in [
            (Direction::Sources, "--sources"),
            (Direction::Sinks, "--sinks"),
        ] {
            let ValueFlowAnswer::Selected(result) = project
                .value_flow(request(named(name), direction, returns))
                .unwrap()
            else {
                panic!("{name}")
            };
            assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
            let mut args = vec!["--value-flow", "--name", name, flag];
            if returns {
                args.push("--returns");
            }
            let json: Value = serde_json::from_slice(
                &delivered(&service.both(&[&args[..], &["--json"]].concat()), 0).stdout,
            )
            .unwrap();
            let library = serde_json::to_value(&result).unwrap();
            for key in ["root", "results", "coverage", "outcome"] {
                assert_eq!(json[key], library[key], "{name} {flag} {returns}: {key}");
            }
            let text = String::from_utf8(delivered(&service.both(&args), 0).stdout).unwrap();
            if name == "Box" && !returns && direction == Direction::Sinks {
                assert!(text.contains("constructed"), "{text}");
            }
            if name == "viaSetter" && direction == Direction::Sources {
                assert!(text.contains("via setter"), "{text}");
            }
        }
    }
    // Member spelling is deliberately ambiguous across static and instance
    // sides; exact declaration anchors must retain their actual owner.
    for (context, token, returns) in [
        ("constructor(value", "constructor", false),
        ("constructor(value", "constructor", true),
        ("  read()", "read", false),
        ("static read", "read", true),
        ("get pair", "pair", false),
        ("static get pair", "pair", true),
    ] {
        let query = at(&service.fixture, "main.ts", source, context, token);
        let typescript_parser::types::TypeQuery::At { position, .. } = query.clone() else {
            unreachable!()
        };
        let ValueFlowAnswer::Selected(result) = project
            .value_flow(request(query, Direction::Sources, returns))
            .unwrap()
        else {
            panic!()
        };
        let position = format!("main.ts:{}:{}", position.line, position.column);
        let mut args = vec!["--value-flow", "--at", &position, "--sources", "--json"];
        if returns {
            args.push("--returns");
        }
        let json: Value =
            serde_json::from_slice(&delivered(&service.both(&args), 0).stdout).unwrap();
        assert_eq!(json["root"], serde_json::to_value(&result.root).unwrap());
        assert_eq!(
            json["results"],
            serde_json::to_value(&result.results).unwrap()
        );
    }
    // V4b-2 (row 5): the unresolved `outside` is an external read local to
    // its site, so the answers reach it only where they flow through it.
    let partial = "class C { accessor #field = outside(); constructor(value: any) { this.item = value; } }\nconst payload = {};\nconst instance = new C(payload);\nconst read = instance.item ?? outside;\noutside(payload);\n";
    let service = Service::modules(&[("main.ts", partial)]);
    let project = service.fixture.load();
    for (name, direction, flag) in [
        ("read", Direction::Sources, "--sources"),
        ("payload", Direction::Sinks, "--sinks"),
    ] {
        let result = selected(&project, named(name), direction);
        assert_eq!(result.outcome, Outcome::Partial);
        let args = ["--value-flow", "--name", name, flag];
        let json: Value = serde_json::from_slice(
            &delivered(&service.both(&[&args[..], &["--json"]].concat()), 1).stdout,
        )
        .unwrap();
        let library = serde_json::to_value(&result).unwrap();
        for key in ["root", "results", "coverage", "outcome"] {
            assert_eq!(json[key], library[key]);
        }
        delivered(&service.both(&args), 1);
    }
}

#[test]
fn invalid_static_prototype_keeps_the_existing_located_load_failure() {
    for (text, at, key) in [
        (
            "class C { static prototype() {} }\n",
            "app.ts:1:18",
            "prototype",
        ),
        (
            "class C { get same() { return {}; } same() {} }\n",
            "app.ts:1:37",
            "same",
        ),
    ] {
        let fixture = support::module_project(&[("app.ts", text)]);
        let error = match typescript_parser::project::Project::load(&fixture.path("tsconfig.json"))
        {
            Err(error) => error,
            Ok(_) => panic!("invalid static prototype was accepted"),
        };
        let message = error.to_string();
        assert!(
            message.contains(at)
                && message.contains(&format!("duplicate member declaration of `{key}`")),
            "{message}"
        );
    }
}

#[test]
fn constructor_reserved_anchors_match_catalog_even_after_modifiers() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    for modifier in ["", "public ", "protected ", "private "] {
        let text = format!("class C {{ {modifier}constructor() {{}} }}\nconst result = new C();\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for token in [
            "constructor",
            if modifier.is_empty() {
                "constructor"
            } else {
                modifier.trim()
            },
        ] {
            let query = at(
                &fixture,
                "app.ts",
                &text,
                &format!("{modifier}constructor"),
                token,
            );
            let answer = project
                .value_flow(request(query, Direction::Sources, true))
                .unwrap();
            let ValueFlowAnswer::Selected(result) = answer else {
                panic!("{modifier}/{token}: {answer:?}")
            };
            assert_eq!(
                origins(&fixture, &result),
                json!([["instance", "app.ts:2 new C()"]])
            );
            assert_eq!(result.outcome, Outcome::Complete);
        }
    }
}

#[test]
fn class_builtin_termini_and_rejected_call_operand_effects_stay_explicit() {
    for expression in [
        "C.call",
        "C.apply",
        "C.bind",
        "C.prototype.constructor",
        "instance.toString",
    ] {
        let text = format!("class C {{}}\nconst instance = new C();\nconst read = {expression};\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{expression}: {result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code" && u.location.start.line == 3)
        );
        if expression == "C.prototype.constructor" {
            assert_eq!(
                origins(&fixture, &result),
                json!([["class", "app.ts:1 class C {}"]])
            );
        }
    }
    // Calling a class throws before it evaluates to anything; the unresolved
    // `external` is an external read local to the argument (V4b-2, row 5).
    let text = "class C {}\nconst result = C(external());\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(result.results.is_empty());
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
}

#[test]
fn erased_abstract_computed_signatures_do_not_evaluate_external_names() {
    let text = "declare const key: unique symbol;\nabstract class C { abstract [key](): void; }\nconst unrelated = {};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    complete(
        &fixture.load(),
        &fixture,
        "unrelated",
        json!([["object_literal", "app.ts:3 {}"]]),
    );
}

#[test]
fn unresolved_runtime_keys_keep_value_slots_without_a_binding_or_incoming_edge() {
    // GetValue of an unresolved runtime identifier is an external read with
    // its own unknown (V4b-2, row 5), which the key's own selection reports.
    // ToPropertyKey consumes that value later; lack of a lexical target
    // cannot turn its final query into an internal failure. `result` reaches
    // no unknown, apart from the dynamic read's own built-in member read.
    let mut failures = Vec::new();
    for text in [
        "class C { [unknownKey]() {} } const result = new C();",
        "class C { [unknownKey] = {}; } const result = new C();",
        "class C { accessor [unknownKey] = {}; } const result = new C();",
        "const result = {[unknownKey]: {}};",
        "const box = {}; const result = box[unknownKey];",
        "const result = {}; result[unknownKey] = {};",
    ] {
        let fixture = support::module_project(&[("app.ts", text)]);
        let project = fixture.load();
        for (key, query) in [
            (false, named("result")),
            (
                true,
                at(&fixture, "app.ts", text, "unknownKey", "unknownKey"),
            ),
        ] {
            for direction in [Direction::Sources, Direction::Sinks] {
                let response = project.value_flow(request(query.clone(), direction, false));
                match response {
                    Ok(typescript_parser::value_flow::ValueFlowAnswer::Selected(result))
                        if !key && !(text.contains("box[") && direction == Direction::Sources) =>
                    {
                        assert_eq!(result.outcome, Outcome::Complete, "{text}: {result:?}");
                    }
                    Ok(typescript_parser::value_flow::ValueFlowAnswer::Selected(result)) => {
                        assert_eq!(result.outcome, Outcome::Partial, "{text}: {result:?}");
                        assert!(
                            result.coverage.unknowns.iter().any(|unknown| {
                                unknown.reason == "external_code"
                                    && unknown.location.start.line == 1
                            }),
                            "{text}: {result:?}"
                        );
                    }
                    other => failures.push(format!("{text}: {direction:?}: {other:?}")),
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "runtime keys must retain located uncertainty:\n{}",
        failures.join("\n")
    );
}

#[test]
fn deferred_runtime_keys_keep_located_uncertainty_outside_their_function() {
    let mut failures = Vec::new();
    for (function, key) in [
        ("async function f()", "await \"key\""),
        ("function* f()", "yield \"key\""),
    ] {
        for body in [
            format!("const box = {{ [{key}]: result }};"),
            format!("class C {{ [{key}]() {{ return result; }} }}"),
            format!("class C {{ [{key}] = result; }}"),
            format!("class C {{ accessor [{key}] = result; }}"),
            format!("const box = {{}}; const read = box[{key}];"),
            format!("const box = {{}}; box[{key}] = result;"),
        ] {
            let text = format!("const result = {{}}; {function} {{ {body} }}");
            let fixture = support::module_project(&[("app.ts", &text)]);
            let project = fixture.load();
            for direction in [Direction::Sources, Direction::Sinks] {
                // V4b-2 (rows 2 and 16): the `await` or `yield` key is a
                // deferral local to the key, and an unknown key makes the
                // operation dynamic, so `result` reaches no unknown.
                match project.value_flow(request(named("result"), direction, false)) {
                    Ok(typescript_parser::value_flow::ValueFlowAnswer::Selected(result)) => {
                        assert_eq!(result.outcome, Outcome::Complete, "{text}: {result:?}");
                    }
                    other => failures.push(format!("{text}: {direction:?}: {other:?}")),
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "late key consumers must answer:\n{}",
        failures.join("\n")
    );
}
