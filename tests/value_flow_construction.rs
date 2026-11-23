//! Ordinary construction: expectations from EvaluateNew / [[Construct]],
//! with the frozen contract's conservative inclusion of the allocated instance.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::{Value, json};
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer};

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
fn construction_enters_arguments_and_instance_receiver_with_per_site_identity() {
    let text = concat!(
        "const payload = {tag: 'p'};\n",
        "function C(this: any, value: any) { this.item = value; }\n",
        "const alias = C;\n",
        "const first = new alias(payload);\n",
        "const second = new C;\n",
        "const got = first.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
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
        json!([["instance", "app.ts:5 new C"]]),
    );
    complete(
        &project,
        &fixture,
        "got",
        json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
    );
    let sinks = selected(&project, named("alias"), Direction::Sinks);
    assert!(
        sinks.results.iter().any(|r| r.site.kind == "constructed"
            && spelled(&fixture, &r.site.location) == "app.ts:4 new alias(payload)"),
        "{sinks:?}"
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let field = sinks
        .results
        .iter()
        .find(|r| {
            r.site.key.as_deref() == Some("item")
                && r.site.owner.as_ref().is_some_and(|o| o.kind == "instance")
        })
        .expect("receiver-owned store");
    assert_eq!(
        field.site.owner.as_ref().unwrap().location,
        field.site.location
    );
    assert!(
        field
            .path
            .iter()
            .any(|s| s.step == "argument" && s.index == Some(1))
    );
    assert!(field.path.iter().any(|s| s.step == "field_store"));
    let first = selected(&project, named("first"), Direction::Sources);
    assert_eq!(first.results[0].site.owner, None);
}

#[test]
fn only_objects_return_from_construction_in_both_search_directions() {
    for (expression, kind) in [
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
            "const payload = {expression};\nfunction C() {{ return payload; }}\nconst result = new C();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let mut expected = Vec::new();
        if let Some(kind) = kind {
            expected.push(json!([kind, format!("app.ts:1 {expression}")]));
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
            "{expression}: {sinks:?}"
        );
        let ValueFlowAnswer::Selected(returns) = project
            .value_flow(request(named("C"), Direction::Sources, true))
            .unwrap()
        else {
            panic!("return root")
        };
        assert_eq!(
            origins(&fixture, &returns),
            json!([[
                kind.unwrap_or(
                    if expression.starts_with("void") || expression.starts_with("typeof") {
                        "computed"
                    } else {
                        "literal"
                    }
                ),
                format!("app.ts:1 {expression}")
            ]])
        );
    }
}

#[test]
fn prototype_stores_cannot_make_arrows_or_methods_constructible() {
    for expression in [
        "(value: any) => value",
        "({method(value: any) { return value; }}).method",
    ] {
        let text = format!(
            "const payload = {{}};\nconst bad = {expression};\nbad.prototype = {{}};\nfunction C() {{}}\nconst target = true ? bad : C;\nconst result = new target(payload);\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete(
            &project,
            &fixture,
            "result",
            json!([["instance", "app.ts:6 new target(payload)"]]),
        );
        let parameter = selected(
            &project,
            at(&fixture, "app.ts", &text, "value: any", "value"),
            Direction::Sources,
        );
        assert_eq!(origins(&fixture, &parameter), json!([]));
        let sinks = selected(&project, named("bad"), Direction::Sinks);
        assert!(
            !sinks.results.iter().any(|r| r.site.kind == "constructed"),
            "{sinks:?}"
        );
    }
}

#[test]
fn expression_constructors_multiple_targets_and_shared_argument_entry() {
    let text = concat!(
        "const a = {tag: 'a'};\n",
        "const b = {tag: 'b'};\n",
        "const fallback = {tag: 'fallback'};\n",
        "const C = function C(this: any, head = fallback, ...tail: any[]) { this.head = head; this.tail = tail[0]; };\n",
        "function D(value: any) { this.other = value; }\n",
        "const holder = {ctor: C};\n",
        "const choice = true ? holder.ctor : D;\n",
        "const instance = new (choice as any)(a, ...[b]);\n",
        "const headRead = instance.head;\n",
        "const tailRead = instance.tail;\n",
        "const otherRead = instance.other;\n",
        "const untouched = holder.head;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "instance",
        json!([["instance", "app.ts:8 new (choice as any)(a, ...[b])"]]),
    );
    complete(
        &project,
        &fixture,
        "headRead",
        json!([
            ["object_literal", "app.ts:1 {tag: 'a'}"],
            ["object_literal", "app.ts:3 {tag: 'fallback'}"]
        ]),
    );
    complete(
        &project,
        &fixture,
        "tailRead",
        json!([["object_literal", "app.ts:2 {tag: 'b'}"]]),
    );
    complete(
        &project,
        &fixture,
        "otherRead",
        json!([["object_literal", "app.ts:1 {tag: 'a'}"]]),
    );
    complete(&project, &fixture, "untouched", json!([]));
    let sinks = selected(&project, named("b"), Direction::Sinks);
    let tail = sinks
        .results
        .iter()
        .find(|r| r.site.name.as_deref() == Some("tailRead"))
        .unwrap();
    for kind in [
        "spread",
        "argument",
        "elements_load",
        "field_store",
        "field_load",
    ] {
        assert!(tail.path.iter().any(|s| s.step == kind), "{tail:?}");
    }
}

#[test]
fn prototype_candidates_and_late_arrivals_preserve_identity_and_receiver_owned_writes() {
    let text = concat!(
        "const original = {tag: 'original'};\n",
        "const replacement = {tag: 'replacement'};\n",
        "const own = {tag: 'own'};\n",
        "function C() {}\n",
        "C.prototype.item = original;\n",
        "const instance = new C();\n",
        "const read = instance.item;\n",
        "instance.item = own;\n",
        "const protoRead = C.prototype.item;\n",
        "function late() { return {item: replacement}; }\n",
        "C.prototype = late();\n",
        "const noOwnPrototype = instance.prototype;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "read",
        json!([
            ["object_literal", "app.ts:1 {tag: 'original'}"],
            ["object_literal", "app.ts:2 {tag: 'replacement'}"],
            ["object_literal", "app.ts:3 {tag: 'own'}"]
        ]),
    );
    complete(
        &project,
        &fixture,
        "protoRead",
        json!([
            ["object_literal", "app.ts:1 {tag: 'original'}"],
            ["object_literal", "app.ts:2 {tag: 'replacement'}"]
        ]),
    );
    complete(
        &project,
        &fixture,
        "instance",
        json!([["instance", "app.ts:6 new C()"]]),
    );
    complete(&project, &fixture, "noOwnPrototype", json!([]));
    let sinks = selected(&project, named("own"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .filter(|r| r.site.kind == "field")
            .all(|r| r.site.owner.as_ref().unwrap().kind == "instance"),
        "{sinks:?}"
    );
}

#[test]
fn inherited_methods_and_all_accessor_branches_use_original_receivers() {
    let text = concat!(
        "const first = {tag: 'first'};\n",
        "const second = {tag: 'second'};\n",
        "function C(value: any) { this.item = value; }\n",
        "const proto = {\n",
        "  method() { const methodThis = this; return this.item; },\n",
        "  get pair() { const getterThis = this; return this.item; },\n",
        "  set pair(value: any) { const setterThis = this; this.stored = value; return first; },\n",
        "  get onlyGet() { return this.item; },\n",
        "  set onlySet(value: any) { this.onlyStored = value; }\n",
        "};\n",
        "C.prototype = proto;\n",
        "const instance = new C(first);\n",
        "const methodRead = instance.method();\n",
        "const pairRead = instance.pair;\n",
        "const assigned = (instance.pair = second);\n",
        "instance.onlyGet = second;\n",
        "instance.onlySet = second;\n",
        "const storedRead = instance.stored;\n",
        "const onlyStoredRead = instance.onlyStored;\n",
        "const protoItem = proto.item;\n",
        "const protoStored = proto.stored;\n",
        "const absent = proto.onlySet;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // Inclusion keeps both the automatic prototype (a data-write branch) and
    // the replacement accessor branch. It promises no shadow pruning.
    complete(
        &project,
        &fixture,
        "methodRead",
        json!([["object_literal", "app.ts:1 {tag: 'first'}"]]),
    );
    complete(
        &project,
        &fixture,
        "pairRead",
        json!([
            ["object_literal", "app.ts:1 {tag: 'first'}"],
            ["object_literal", "app.ts:2 {tag: 'second'}"]
        ]),
    );
    for name in ["assigned", "storedRead", "onlyStoredRead"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:2 {tag: 'second'}"]]),
        );
    }
    for name in ["protoItem", "protoStored", "absent"] {
        complete(&project, &fixture, name, json!([]));
    }
    for name in ["methodThis", "getterThis", "setterThis"] {
        let result = selected(
            &project,
            at(&fixture, "app.ts", text, &format!("const {name} ="), name),
            Direction::Sources,
        );
        assert_eq!(
            origins(&fixture, &result),
            json!([["instance", "app.ts:12 new C(first)"]])
        );
        assert!(result.results[0].path.iter().any(|s| s.step == "receiver"));
    }
    let pair = selected(&project, named("pairRead"), Direction::Sources);
    assert!(pair.results[0].path.iter().any(|s| s.step == "getter"));
    let stored = selected(&project, named("storedRead"), Direction::Sources);
    assert!(stored.results[0].path.iter().any(|s| s.step == "setter"));
}

#[test]
fn inherited_accessor_receiver_witnesses_keep_each_original_identity() {
    let text = concat!(
        "function A() {}\nfunction B() {}\n",
        "A.prototype = {get x() { const seen = this; return this.left; }};\n",
        "const a = new A();\nconst b = new B();\n",
        "const mixed = true ? a : b;\nconst read = mixed.x;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let seen = selected(
        &project,
        at(&fixture, "app.ts", text, "const seen =", "seen"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &seen),
        json!([["instance", "app.ts:4 new A()"]])
    );
    let a = selected(&project, named("a"), Direction::Sinks);
    assert!(
        a.results
            .iter()
            .any(|r| r.site.kind == "this" && r.path.iter().any(|s| s.step == "receiver")),
        "{a:?}"
    );
    let b = selected(&project, named("b"), Direction::Sinks);
    assert!(!b.results.iter().any(|r| r.site.kind == "this"), "{b:?}");
}

#[test]
fn chained_instances_and_multiple_late_accessors_terminate_and_keep_all_candidates() {
    let text = concat!(
        "const first = {tag: 'first'};\nconst second = {tag: 'second'};\n",
        "function A() {}\nfunction B() {}\n",
        "const a = new A();\nconst b = new B();\n",
        "A.prototype = b;\nB.prototype = a;\n",
        "a.payload = first;\nconst chained = b.payload;\n",
        "A.prototype = {get value() { return first; }};\n",
        "function late() { return {get value() { return second; }}; }\n",
        "B.prototype = late();\nconst read = a.value;\n",
        "export const exported = a;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "chained",
        json!([["object_literal", "app.ts:1 {tag: 'first'}"]]),
    );
    complete(
        &project,
        &fixture,
        "read",
        json!([
            ["object_literal", "app.ts:1 {tag: 'first'}"],
            ["object_literal", "app.ts:2 {tag: 'second'}"]
        ]),
    );
    complete(
        &project,
        &fixture,
        "exported",
        json!([["instance", "app.ts:5 new A()"]]),
    );
}

#[test]
fn prototype_kind_boundaries_use_common_lookup_and_keep_uncertainty() {
    for replacement in ["17", "null", "'primitive'", "true", "void 0"] {
        let text = format!(
            "function C() {{}}\nC.prototype = {replacement};\nconst instance = new C();\nconst absent = instance.missing;\nconst builtin = instance.toString;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete(&project, &fixture, "absent", json!([]));
        let builtin = selected(&project, named("builtin"), Direction::Sources);
        assert_eq!(builtin.outcome, Outcome::Partial);
        assert_eq!(
            unknowns(&fixture, &builtin),
            [("external_code".into(), "app.ts:5 instance.toString".into())]
        );
    }
    for (replacement, key, expected_kind) in [
        ("[payload]", "0", "object_literal"),
        ("function proto() {}", "name", "computed"),
    ] {
        let text = format!(
            "const payload = {{}};\nfunction C() {{}}\nC.prototype = {replacement};\nconst instance = new C();\nconst read = instance['{key}'];\ninstance['0'] = payload;\nconst own = instance['0'];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        assert_eq!(result.results.len(), 1);
        assert_eq!(result.results[0].site.kind, expected_kind);
    }
    for (declaration, replacement, reason) in [
        ("", "/x/", ""),
        ("declare const unknown: any;\n", "unknown", "external_code"),
    ] {
        let text = format!(
            "{declaration}function C() {{}}\nC.prototype = {replacement};\nconst instance = new C();\nconst read = instance.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        if reason.is_empty() {
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
            assert!(result.results.is_empty(), "{result:?}");
            continue;
        }
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(
            result.coverage.unknowns.iter().any(|u| u.reason == reason),
            "{result:?}"
        );
    }
}

#[test]
fn construction_selection_wrappers_and_property_callees_share_expression_anchors() {
    for expression in [
        "new C()",
        "new C",
        "new (C as any)()",
        "new (C satisfies any)()",
        "new (C!)()",
        "new (<any>C)()",
        "new holder.ctor()",
    ] {
        let text = format!(
            "function C() {{ const receiver = this; }}\nconst holder = {{ctor: C}};\nconst instance = {expression};\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let expected = json!([["instance", format!("app.ts:3 {expression}")]]);
        complete(&project, &fixture, "instance", expected.clone());
        let result = selected(
            &project,
            at(&fixture, "app.ts", &text, expression, "new"),
            Direction::Sources,
        );
        assert_eq!(origins(&fixture, &result), expected);
        assert_eq!(
            spelled(&fixture, &result.root.location),
            format!("app.ts:3 {expression}")
        );
        if expression.ends_with(')') {
            let offset = text.find(expression).unwrap() + expression.len() - 1;
            let close = selected(
                &project,
                typescript_parser::types::TypeQuery::At {
                    file: fixture.path("app.ts"),
                    position: support::position(&text, offset),
                },
                Direction::Sources,
            );
            assert_eq!(close.root, result.root);
            assert_eq!(close.results, result.results);
        }
        let receiver = selected(
            &project,
            at(&fixture, "app.ts", &text, "const receiver =", "receiver"),
            Direction::Sources,
        );
        assert_eq!(origins(&fixture, &receiver), expected);
    }
}

#[test]
fn exported_construction_follows_prototype_storage_and_counts_as_constructor_use() {
    let text = concat!(
        "const payload = {};\n",
        "export function C(value: any) { this.item = value; }\n",
        "C.prototype.callback = function callback(value: any) { const seen = value; };\n",
        "export const instance = new C(payload);\n",
        "const read = instance.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // The uncalled prototype callback is entered with external inputs at
    // its declaration; that entry reaches no unrelated read (V4a2, R8).
    let read = selected(&project, named("read"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &read),
        json!([["object_literal", "app.ts:1 {}"]])
    );
    assert_eq!(read.outcome, Outcome::Complete, "{read:?}");
    let seen = selected(
        &project,
        at(&fixture, "app.ts", text, "const seen =", "seen"),
        Direction::Sources,
    );
    assert_eq!(seen.outcome, Outcome::Partial, "{seen:?}");
    assert!(
        seen.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.message.contains("exported and not called")),
        "{seen:?}"
    );
}

#[test]
fn exporting_only_an_instance_reaches_callbacks_through_its_prototype_link() {
    let text = concat!(
        "function C() {}\n",
        "C.prototype.callback = function callback(value: any) { const seen = value; };\n",
        "export const instance = new C();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let seen = selected(
        &project,
        at(&fixture, "app.ts", text, "const seen =", "seen"),
        Direction::Sources,
    );
    assert_eq!(seen.outcome, Outcome::Partial, "{seen:?}");
    assert!(
        seen.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.message.contains("exported and not called")),
        "{seen:?}"
    );
}

#[test]
fn unknown_constructors_returns_and_escapes_stay_explicit_and_nonconstructors_stay_empty() {
    for declaration in [
        "declare function C(value: any): any;",
        "class C extends null {}",
    ] {
        let text =
            format!("{declaration}\nconst payload = {{}};\nconst instance = new C(payload);\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("instance"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(
            result.results.is_empty(),
            "staged constructors invent no instance: {result:?}"
        );
        let sinks = selected(&project, named("payload"), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Partial);
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.path.iter().any(|s| s.step == "escape"))
        );
    }
    // Async functions and generators are modeled functions that are not
    // constructors (V4b-2, rows 3 and 16): `new` throws, as for the other
    // nonconstructors.
    for expression in [
        "async function () {}",
        "function* () {}",
        "() => {}",
        "({method() {}}).method",
        "123",
        "{}",
        "/x/",
    ] {
        let text = format!("const C = {expression};\nconst result = new C();\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete(&project, &fixture, "result", json!([]));
        assert!(
            !selected(&project, named("C"), Direction::Sinks)
                .results
                .iter()
                .any(|r| r.site.kind == "constructed")
        );
    }
    let text =
        "declare const outside: any;\nfunction C() { return outside; }\nconst result = new C();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        json!([["instance", "app.ts:3 new C()"]])
    );
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && !u.path.is_empty())
    );
    let text = "declare function outside(value: any): any;\nconst C = () => {};\nconst result = new C(outside({}));\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(result.results.is_empty());
    assert_eq!(
        result.outcome,
        Outcome::Complete,
        "a known nonconstructor has no result; the external argument's effects remain scoped"
    );
}

#[test]
fn final_construction_roots_sources_sinks_and_witnesses_agree_across_production_entries() {
    use support::service::Service;
    let source = include_str!("../fixtures/value-flow/construction/main.ts");
    let service = Service::modules(&[("main.ts", source)]);
    let project = service.fixture.load();
    for (name, direction) in [
        ("instance", Direction::Sources),
        ("instance", Direction::Sinks),
        ("viaGetter", Direction::Sources),
        ("viaSetter", Direction::Sources),
        ("first", Direction::Sinks),
        ("second", Direction::Sinks),
        ("C", Direction::Sinks),
        ("replaced", Direction::Sources),
    ] {
        let flag = if direction == Direction::Sources {
            "--sources"
        } else {
            "--sinks"
        };
        let args = ["--value-flow", "--name", name, flag];
        let result = selected(&project, named(name), direction);
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        let library = serde_json::to_value(&result).unwrap();
        let json: Value = serde_json::from_slice(
            &delivered(&service.both(&[&args[..], &["--json"]].concat()), 0).stdout,
        )
        .unwrap();
        for key in ["root", "results", "coverage", "outcome"] {
            assert_eq!(json[key], library[key], "{name}: {key}");
        }
        let text = String::from_utf8(delivered(&service.both(&args), 0).stdout).unwrap();
        if name == "C" {
            assert!(
                text.contains("destination main.ts:12:18 constructed"),
                "{text}"
            );
        }
        if name == "first" {
            assert!(
                text.contains("field \"item\" of instance main.ts:12:18"),
                "{text}"
            );
        }
        if name == "viaSetter" {
            assert!(text.contains("via setter"), "{text}");
        }
    }
    for column in [18, 29] {
        let query = typescript_parser::types::TypeQuery::At {
            file: service.fixture.path("main.ts"),
            position: typescript_parser::source::SourcePosition { line: 12, column },
        };
        let result = selected(&project, query, Direction::Sources);
        let json: Value = serde_json::from_slice(
            &delivered(
                &service.both(&[
                    "--value-flow",
                    "--at",
                    &format!("main.ts:12:{column}"),
                    "--sources",
                    "--json",
                ]),
                0,
            )
            .stdout,
        )
        .unwrap();
        assert_eq!(json["root"], serde_json::to_value(&result.root).unwrap());
        assert_eq!(
            json["results"],
            serde_json::to_value(&result.results).unwrap()
        );
    }
    let partial = "declare const external: any;\nfunction C() {}\nC.prototype = external;\nconst instance = new C();\ninstance.x = {};\nconst read = instance.x;\n";
    let service = Service::modules(&[("main.ts", partial)]);
    let project = service.fixture.load();
    for (name, direction, flag) in [
        ("read", Direction::Sources, "--sources"),
        ("instance", Direction::Sinks, "--sinks"),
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
fn an_unknown_alternative_does_not_cross_an_exact_accessor_receiver_edge() {
    let text = concat!(
        "function C() {}\n",
        "C.prototype = {get x() { const seen = this; return this; }};\n",
        "const instance = new C();\n",
        "export function read(external: any) { const mixed = true ? instance : external; const got = mixed.x; }\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let seen = selected(
        &project,
        at(&fixture, "app.ts", text, "const seen =", "seen"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &seen),
        json!([["instance", "app.ts:3 new C()"]])
    );
    // The exact receiver edge retains only the instance identity. External
    // shared-prototype entry separately exposes its getter's actual receiver.
    assert_eq!(seen.outcome, Outcome::Partial, "{seen:?}");
    assert!(
        seen.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.line == 4)
    );
    let got = selected(
        &project,
        at(&fixture, "app.ts", text, "const got =", "got"),
        Direction::Sources,
    );
    assert_eq!(got.outcome, Outcome::Partial);
}
