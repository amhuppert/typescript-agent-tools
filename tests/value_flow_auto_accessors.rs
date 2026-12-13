//! TypeScript transformAutoAccessor backing transfers, through public roots.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn instance_backing_initializes_and_accepts_later_writes() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass Box { accessor item = p; }\nconst box = new Box();\nbox.item = q;\nconst got = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["got", "Box.item"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([
                ["object_literal", "app.ts:1 {tag: 'p'}"],
                ["object_literal", "app.ts:2 {tag: 'q'}"]
            ]),
            "{name}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    }
    for (name, store_line) in [("p", 3), ("q", 5)] {
        let sinks = selected(&project, named(name), Direction::Sinks);
        let stored = sinks
            .results
            .iter()
            .find(|r| r.site.key.as_deref() == Some("item"))
            .expect("backing destination");
        let owner = stored.site.owner.as_ref().expect("actual owner");
        assert_eq!(owner.kind, "instance");
        assert_eq!(spelled(&fixture, &owner.location), "app.ts:4 new Box()");
        assert!(
            stored.path.iter().any(|s| s.step == "field_store"
                && s.key.as_deref() == Some("item")
                && s.location.start.line == store_line),
            "{stored:?}"
        );
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("got")
                    && r.path.iter().any(|s| s.step == "field_load"
                        && s.key.as_deref() == Some("item")
                        && s.location.start.line == 6)),
            "{sinks:?}"
        );
    }
}

fn mode(text: &str, target: &str, define: bool) -> support::Fixture {
    let config = json!({"compilerOptions":{"noLib":true,"target":target,"useDefineForClassFields":define},"files":["app.ts"]}).to_string();
    support::module_project(&[("app.ts", text), ("tsconfig.json", &config)])
}
fn expect(
    project: &typescript_parser::project::Project,
    _fixture: &support::Fixture,
    name: &str,
    lines: &[usize],
) {
    let result = selected(project, named(name), Direction::Sources);
    assert_eq!(
        result
            .results
            .iter()
            .map(|r| r.site.location.start.line)
            .collect::<Vec<_>>(),
        lines,
        "{name}: {result:?}"
    );
    assert!(
        result
            .results
            .iter()
            .all(|r| r.site.kind == "object_literal"),
        "{name}: {result:?}"
    );
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

#[test]
fn same_spelled_base_storage_super_and_static_redirectors_remain_distinct() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "const q = {tag: 'q'};\n",
        "class Base { accessor item = p; static accessor item = p; }\n",
        "class Derived extends Base { accessor item = q; static accessor item = q; read() { return super.item; } put(v: any) { super.item = v; } static read() { return super.item; } }\n",
        "const box = new Derived();\n",
        "const own = box.item;\n",
        "const base = box.read();\n",
        "const stat = Derived.read();\n",
        "const ownStat = Derived.item;\n",
    );
    for target in ["ES2021", "ES2022"] {
        for define in [false, true] {
            let fixture = mode(text, target, define);
            let project = fixture.load();
            // OrdinaryGet retains both descriptors; explicit super begins
            // at Base and backing stores are still per declaration.
            for (name, lines) in [
                ("own", &[1, 2][..]),
                ("base", &[1][..]),
                ("stat", &[1][..]),
                ("ownStat", &[1, 2][..]),
            ] {
                expect(&project, &fixture, name, lines);
            }
        }
    }
}

#[test]
fn native_static_inherited_receiver_without_backing_is_located_unknown() {
    for define in [false, true] {
        let text = "const p = {tag: 'p'};\nclass Base { static accessor item = p; }\nclass Derived extends Base {}\nconst got = Derived.item;\n";
        let fixture = mode(text, "ESNext", define);
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form" && u.location.start.line == 4),
            "{result:?}"
        );
    }
}

#[test]
fn uninitialized_backing_is_defined_in_every_mode_and_erasure_is_preserved() {
    let text = "const p = {tag: 'p'};\nclass Base { set item(v: any) { this.seen = v; } }\nclass Box extends Base { accessor item; static accessor quiet; declare erased: any; }\nconst box = new Box();\nconst empty = box.item;\nconst quietRead = Box.quiet;\nconst erasedRead = box.erased;\nconst seen = box.seen;\n";
    for target in ["ES2021", "ES2022", "ESNext"] {
        for define in [false, true] {
            let fixture = mode(text, target, define);
            let project = fixture.load();
            for name in [
                "empty",
                "quietRead",
                "erasedRead",
                "seen",
                "Box.item",
                "Box.quiet",
            ] {
                expect(&project, &fixture, name, &[]);
            }
        }
    }
}

#[test]
fn initialization_this_arrows_and_late_receivers_use_actual_backing_owners() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "const q = {tag: 'q'};\n",
        "class Box { accessor item = p; accessor callback = () => this.item; accessor copy = this.item; static accessor item = q; static accessor callback = () => this.item; }\n",
        "function make() { return new Box(); }\n",
        "const box = make();\n",
        "const read = box.callback();\n",
        "const copied = box.copy;\n",
        "const stat = Box.callback();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["read", "copied"] {
        expect(&project, &fixture, name, &[1]);
    }
    expect(&project, &fixture, "stat", &[2]);
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("item")
                && r.site.owner.as_ref().is_some_and(|o| o.kind == "instance")
                && r.path.iter().any(|s| s.step == "field_store")),
        "{sinks:?}"
    );
    assert!(
        project
            .value_flow(request(
                at(&fixture, "app.ts", text, "accessor callback", "callback"),
                Direction::Sources,
                true
            ))
            .is_err()
    );
}

#[test]
fn replacement_objects_get_derived_backing_but_not_the_base_brand() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "class Base { accessor item = p; constructor() { return {}; } }\n",
        "class Derived extends Base { accessor item = p; static read(v: any) { return v; } }\n",
        "const box = new Derived();\n",
        "const projected = Derived.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    expect(&project, &fixture, "Derived.item", &[1]);
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("item")
                && r.site
                    .owner
                    .as_ref()
                    .is_some_and(|o| o.kind == "object_literal")),
        "{sinks:?}"
    );
}

#[test]
fn exact_public_keys_selection_and_service_parity_without_invented_execution() {
    use support::service::Service;
    use typescript_parser::types::TypeQuery;
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "class Box { private accessor item = p; static accessor stat = p; accessor ['__proto__'] = p; accessor ['constructor'] = p; accessor ['Case'] = p; accessor ['case'] = p; accessor ['\\u0061'] = p; accessor [1] = p; accessor callback = () => p; }\n",
        "class Unused { accessor item = p; }\n",
        "const box = new Box();\n",
        "Box.stat = p;\n",
        "const got = box.item;\n",
        "const statRead = Box.stat;\n",
        "const proto = box.__proto__;\n",
        "const constructor = box.constructor;\n",
        "const upper = box.Case;\n",
        "const lower = box.case;\n",
        "const escaped = box.a;\n",
        "const numeric = box[1];\n",
    );
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for name in ["got", "statRead", "upper", "lower", "escaped", "numeric"] {
        expect(&project, &service.fixture, name, &[1]);
    }
    for name in ["proto", "constructor"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert!(
            result
                .results
                .iter()
                .any(|r| r.site.location.start.line == 1),
            "{result:?}"
        );
        // `constructor` still reads the Object.prototype terminus; the
        // standard `__proto__` getter yields `box`'s prototype links, Box's
        // prototype, beside the own redirector (V4a2, row 35).
        if name == "proto" {
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
            assert!(
                result
                    .results
                    .iter()
                    .any(|r| r.site.kind == "prototype" && r.site.location.start.line == 2),
                "{result:?}"
            );
        } else {
            assert_eq!(
                result.outcome,
                Outcome::Partial,
                "existing Object.prototype terminus: {result:?}"
            );
        }
    }
    expect(&project, &service.fixture, "Unused.item", &[]);
    let queries = [
        named("Box.item"),
        named("Box.stat"),
        named("p"),
        named("got"),
        at(&service.fixture, "app.ts", text, "['__proto__']", "["),
        at(&service.fixture, "app.ts", text, "['__proto__']", "]"),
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
            let actual: serde_json::Value = serde_json::from_slice(
                &delivered(
                    &service.both(&["--value-flow", selector, &value, flag, "--json"]),
                    0,
                )
                .stdout,
            )
            .unwrap();
            let expected = serde_json::to_value(library).unwrap();
            for key in ["root", "results", "coverage", "outcome"] {
                assert_eq!(actual[key], expected[key], "{value} {flag} {key}");
            }
        }
    }
    let interior = selected(
        &project,
        at(
            &service.fixture,
            "app.ts",
            text,
            "['__proto__']",
            "'__proto__'",
        ),
        Direction::Sources,
    );
    assert_ne!(interior.root.kind, "field");
    for name in ["Box.item", "Box.callback"] {
        let output = service.both(&[
            "--value-flow",
            "--name",
            name,
            "--returns",
            "--sources",
            "--json",
        ]);
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("requires a function")
        );
    }
}

#[test]
fn unsupported_auto_accessor_forms_keep_located_unknowns() {
    // An unresolved key is an external read with its own unknown (V4b-2,
    // row 5), and an unrepresentable name's unknown exchanges with the
    // initial value only (row 27): the instance's flow reaches neither.
    let text =
        "const p = {tag: 'p'};\nclass Box { accessor [unknownKey] = p; }\nconst box = new Box();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("box"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    let text =
        "const p = {tag: 'p'};\nclass Box { accessor ['\\uD800'] = p; }\nconst box = new Box();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("box"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    let result = selected(&project, named("p"), Direction::Sinks);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unrepresentable_identity" && u.location.start.line == 2),
        "{result:?}"
    );
    for member in [
        "@decorator accessor #item = p;",
        "@decorator accessor item = p;",
    ] {
        let text =
            format!("const p = {{tag: 'p'}};\nclass Box {{ {member} }}\nconst box = new Box();\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // V4b-4 (row 17): the class is admitted and its decorator is one
        // domain, which the class binding receives, so `new Box()` may
        // construct a replacement (row 24); the initial value escapes there.
        let result = selected(&project, named("box"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{member}: {result:?}");
        assert_eq!(
            unknowns(&fixture, &result),
            [(
                "external_code".to_string(),
                "app.ts:3 new Box()".to_string()
            )],
            "{member}"
        );
        let result = selected(&project, named("p"), Direction::Sinks);
        assert!(
            unknowns(&fixture, &result).contains(&(
                "unsupported_semantic_form".to_string(),
                "app.ts:2 @decorator".to_string()
            )),
            "{member}: {result:?}"
        );
        if member.contains("D800") {
            assert!(
                result
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "unrepresentable_identity")
            );
        }
    }
}

#[test]
fn replacement_without_base_storage_cannot_use_super_redirectors() {
    for operation in ["return super.item;", "super.item = p;"] {
        let text = format!(
            "const p = {{tag: 'p'}};\nclass Base {{ accessor item = p; constructor() {{ return {{}}; }} }}\nclass Derived extends Base {{ constructor() {{ super(); {operation} }} }}\nconst box = new Derived();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // V4b (row 30): the missing backing is a deferral at the operation.
        // A stored value escapes into it; a read's value takes it, and the
        // constructor returns it, as it may be an object.
        let (name, direction) = if operation.starts_with("super.item =") {
            ("p", Direction::Sinks)
        } else {
            ("box", Direction::Sources)
        };
        let result = selected(&project, named(name), direction);
        let reached = result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.location.start.line == 3 && u.message.contains("backing storage"));
        assert!(reached, "{operation}: {result:?}");
    }
}

#[test]
fn esnext_hoisting_decides_named_and_anonymous_static_redirector_receivers() {
    for named_class in [false, true] {
        for hoist in [false, true] {
            for define in [false, true] {
                let text = format!(
                    "const p = {{tag: 'p'}};\nconst Base = class {} {{ {} static accessor item = p; }};\nclass Derived extends Base {{}}\nconst got = Derived.item;\n",
                    if named_class { "Named" } else { "" },
                    if hoist { "ordinary = p;" } else { "" }
                );
                let fixture = mode(&text, "ESNext", define);
                let project = fixture.load();
                let result = selected(&project, named("got"), Direction::Sources);
                if named_class && hoist && !define {
                    assert_eq!(
                        result.outcome,
                        Outcome::Complete,
                        "{text} {define}: {result:?}"
                    );
                    assert_eq!(
                        origins(&fixture, &result),
                        json!([["object_literal", "app.ts:1 {tag: 'p'}"]])
                    );
                } else {
                    assert_eq!(
                        result.outcome,
                        Outcome::Partial,
                        "{text} {define}: {result:?}"
                    );
                    assert!(
                        result
                            .coverage
                            .unknowns
                            .iter()
                            .any(|u| u.location.start.line == 4)
                    );
                }
            }
        }
    }
}

#[test]
fn backing_initialization_bypasses_inherited_setter_and_public_field_shadow_is_distinct() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass Setter { set item(v: any) { this.seen = v; } }\nclass Base extends Setter { accessor item = p; read() { return this.item; } }\nclass Derived extends Base { item = q; readBase() { return super.item; } }\nconst box = new Derived();\nconst own = box.item;\nconst base = box.readBase();\nconst seen = box.seen;\n";
    for define in [false, true] {
        let fixture = mode(text, "ES2022", define);
        let project = fixture.load();
        expect(&project, &fixture, "seen", &[]);
        expect(
            &project,
            &fixture,
            "base",
            if define { &[1] } else { &[1, 2] },
        );
        // Reads retain inherited getter candidates beside own fields;
        // backing storage and initialization/store semantics stay distinct.
        expect(&project, &fixture, "own", &[1, 2]);
        expect(
            &project,
            &fixture,
            "Base.item",
            if define { &[1] } else { &[1, 2] },
        );
    }
}

#[test]
fn erased_members_do_not_force_native_auto_accessor_transformation() {
    for erased in ["declare ordinary = p;", "abstract ordinary = p;"] {
        let text = format!(
            "const p = {{tag: 'p'}};\nabstract class Base {{ {erased} static accessor item = p; }}\nclass Derived extends Base {{}}\nconst got = Derived.item;\n"
        );
        let fixture = mode(&text, "ESNext", false);
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        assert_eq!(
            result.outcome,
            Outcome::Partial,
            "erased fields cannot force a static redirector: {result:?}"
        );
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.location.start.line == 4 && u.message.contains("backing storage"))
        );
    }
}

#[test]
fn exact_case_numeric_keys_and_static_builtin_names_keep_separate_storage() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass Box { accessor Case = p; accessor case = q; accessor [1] = p; accessor ['01'] = q; static accessor name = p; static accessor length = q; }\nconst box = new Box();\nconst upper = box.Case;\nconst lower = box.case;\nconst numeric = box['1'];\nconst leading = box['01'];\nconst nameRead = Box.name;\nconst lengthRead = Box.length;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["upper", "numeric", "nameRead"] {
        expect(&project, &fixture, name, &[1]);
    }
    for name in ["lower", "leading", "lengthRead"] {
        expect(&project, &fixture, name, &[2]);
    }
}

#[test]
fn default_constructor_arguments_write_uninitialized_backing_in_all_emit_modes() {
    for spelling in ["item", "item?", "item!"] {
        let text = format!(
            "const p = {{tag: 'p'}};\nclass Box {{ accessor {spelling}: any; constructor(value = p) {{ this.item = value; }} }}\nconst box = new Box();\nconst got = box.item;\n"
        );
        for target in ["ES2021", "ES2022", "ESNext"] {
            for define in [false, true] {
                let fixture = mode(&text, target, define);
                let project = fixture.load();
                expect(&project, &fixture, "got", &[1]);
                expect(&project, &fixture, "Box.item", &[1]);
            }
        }
    }
}

#[test]
fn conflicting_auto_accessor_declarations_keep_whole_located_binding_failures() {
    use typescript_parser::analysis::InputErrorKind;
    for static_member in [false, true] {
        for authored in [
            "set ['item'](v: any) { this.seen = v; }",
            "['item']() { return q; }",
        ] {
            let modifier = if static_member { "static " } else { "" };
            let receiver = if static_member { "C" } else { "box" };
            let text = format!(
                "const p = {{tag: 'p'}};\nconst q = {{tag: 'q'}};\nclass C {{ {modifier}accessor item = p; {modifier}{authored} }}\nconst box = new C();\n{receiver}.item = q;\nconst got = {receiver}.item;\nconst seen = {receiver}.seen;\n"
            );
            let fixture = mode(&text, "ES2022", true);
            let error =
                match typescript_parser::project::Project::load(&fixture.path("tsconfig.json")) {
                    Err(error) => support::input_error(error),
                    Ok(_) => panic!("conflicting declarations must fail loading: {text}"),
                };
            assert_eq!(error.kind, InputErrorKind::Binding);
            assert_eq!(error.message, "duplicate member declaration of `item`");
            assert_eq!(error.path, Some(fixture.path("app.ts")));
            assert_eq!(
                error.position,
                Some(support::position(&text, text.find("['item']").unwrap()))
            );
        }
    }
}

#[test]
fn normalized_auto_accessor_descriptor_collisions_are_located_unsupported() {
    for static_member in [false, true] {
        for (auto_key, authored_key) in [("+1", "1"), ("-0", "0")] {
            let modifier = if static_member { "static " } else { "" };
            let receiver = if static_member { "C" } else { "box" };
            for authored in [
                format!("set [{authored_key}](value: any) {{ seen = value; }}"),
                format!("[{authored_key}]() {{ return q; }}"),
            ] {
                for reverse in [false, true] {
                    let auto = format!("{modifier}accessor [{auto_key}] = p;");
                    let authored = format!("{modifier}{authored}");
                    let members = if reverse {
                        format!("{authored} {auto}")
                    } else {
                        format!("{auto} {authored}")
                    };
                    let text = format!(
                        "const p = {{tag: 'p'}};\nconst q = {{tag: 'q'}};\nlet seen: any;\nclass C {{ {members} }}\nconst box = new C();\n{receiver}[{authored_key}] = q;\nconst got = {receiver}[{authored_key}];\n"
                    );
                    let fixture = mode(&text, "ES2022", true);
                    let project = fixture.load();
                    // V4b (row 28): the collision's unknown is exchanged with
                    // the `(owner, key)` field, which `got` reads. Every
                    // candidate stays installed, so the authored setter's
                    // parameter `seen` receives the stored value.
                    let result = selected(&project, named("got"), Direction::Sources);
                    assert_eq!(result.outcome, Outcome::Partial, "{text}: {result:?}");
                    assert!(
                        result
                            .coverage
                            .unknowns
                            .iter()
                            .any(|u| u.reason == "unsupported_semantic_form"
                                && u.location.start.line == 4),
                        "{result:?}"
                    );
                    let seen = selected(&project, named("seen"), Direction::Sources);
                    assert_eq!(
                        seen.results.iter().any(|r| r.site.location.start.line == 2),
                        authored.contains("set ["),
                        "{text}: {seen:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn backing_arriving_after_an_access_replays_the_transfer_without_scheduling_unknowns() {
    let text = "const p = {tag: 'p'};\nconst identity = (x: any) => x;\nclass Base { constructor() { return D.prototype; } }\nclass D extends identity(Base) { accessor item = p; }\nnew D();\nconst got = D.prototype.item;\n";
    let fixture = mode(text, "ES2022", true);
    let project = fixture.load();
    expect(&project, &fixture, "got", &[1]);
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("got")
                && r.path.iter().any(|s| s.step == "field_load")),
        "{sinks:?}"
    );
}

#[test]
fn a_replacement_receiver_data_definition_after_a_read_is_not_seen_by_it() {
    // V4p-1, dropped: a data definition that replaces an accessor, made on a
    // base constructor's replacement while solving, after the read visited
    // the class (adopted assumption 2). The read keeps the accessor's
    // backing and does not run again for the collision's unknown.
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass Box { static accessor item = p; }\nclass Base { constructor() { return Box; } }\nclass Derived extends Base { item = q; }\nnew Derived();\nconst got = Box.item;\n";
    let fixture = mode(text, "ES2022", true);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    expect(&project, &fixture, "got", &[1]);
}

#[test]
fn late_backing_replays_stores_and_declaration_roots_but_not_absent_brands() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nconst identity = (x: any) => x;\nclass Base { constructor() { return D.prototype; } }\nclass D extends identity(Base) { accessor item = p; }\nnew D();\nD.prototype.item = q;\nconst got = D.prototype.item;\n";
    let fixture = mode(text, "ES2022", true);
    let project = fixture.load();
    for name in ["got", "D.item"] {
        expect(&project, &fixture, name, &[1, 2]);
    }
    let sinks = selected(&project, named("q"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("item")
                && r.site.owner.as_ref().is_some_and(|o| o.kind == "prototype"
                    && spelled(&fixture, &o.location)
                        == "app.ts:5 class D extends identity(Base) { accessor item = p; }")
                && r.path.iter().any(|s| s.step == "field_store")),
        "{sinks:?}"
    );
    let absent = "class D { accessor item; }\nconst got = D.prototype.item;\n";
    let fixture = mode(absent, "ES2022", true);
    let result = selected(&fixture.load(), named("got"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.location.start.line == 2 && u.message.contains("backing storage"))
    );
}

#[test]
fn replacement_receiver_set_semantics_keep_the_existing_auto_accessor() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass Box { static accessor item = p; }\nclass Base { constructor() { return Box; } }\nclass Derived extends Base { item = q; }\nnew Derived();\nconst got = Box.item;\n";
    let fixture = mode(text, "ES2022", false);
    let project = fixture.load();
    expect(&project, &fixture, "got", &[1, 2]);
    expect(&project, &fixture, "Box.item", &[1, 2]);
}

#[test]
fn normalized_keys_on_distinct_descriptor_owners_keep_field_mode_semantics() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass C { accessor [+1] = p; [1] = q; }\nconst box = new C();\nconst got = box[1];\n";
    for define in [false, true] {
        let fixture = mode(text, "ES2022", define);
        let project = fixture.load();
        // Own data and inherited accessor candidates both participate in reads.
        // The declaration root below still proves separate backing storage.
        expect(&project, &fixture, "got", &[1, 2]);
        let root = selected(
            &project,
            at(&fixture, "app.ts", text, "accessor [+1]", "["),
            Direction::Sources,
        );
        assert_eq!(root.outcome, Outcome::Complete, "{root:?}");
        assert_eq!(
            root.results
                .iter()
                .map(|r| r.site.location.start.line)
                .collect::<Vec<_>>(),
            if define { vec![1] } else { vec![1, 2] }
        );
    }
}
