//! ClassDefinitionEvaluation, [[Construct]], and MakeSuperPropertyReference.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn implicit_derived_construction_forwards_arguments_and_inherits_methods() {
    let text = "const p = {tag: 'p'};\nclass Base { constructor(public item: any) {} read() { return this.item; } static read() { return this.item; } }\nclass Derived extends Base { static item = p; }\nconst instance = new Derived(p);\nconst got = instance.read();\nconst stat = Derived.read();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sinks = selected(&project, named("Base"), Direction::Sinks);
    assert!(
        sinks.results.iter().any(|r| r.site.kind == "constructed"),
        "{sinks:?}"
    );
    for name in ["got", "stat", "Base.item"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([["object_literal", "app.ts:1 {tag: 'p'}"]]),
            "{name}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    }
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
fn explicit_super_uses_lexical_lookup_and_actual_instance_or_static_receiver() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "class Base { constructor(public item: any) {} read() { return this.item; } get value() { return this.item; } set value(v: any) { this.stored = v; } static read() { return this.item; } static get value() { return this.item; } static set value(v: any) { this.stored = v; } }\n",
        "class Derived extends Base { constructor(v: any) { super(v); } read() { return (() => super.read())(); } get() { return super.value; } put(v: any) { super.value = v; super.own = v; } static item = p; static viaField = super.read(); static { super.value = this.item; this.viaBlock = (() => super.value)(); } static get() { return (() => super.read())(); } }\n",
        "const instance = new Derived(p);\n",
        "instance.put(p);\n",
        "const method = instance.read();\n",
        "const getter = instance.get();\n",
        "const setter = instance.stored;\n",
        "const own = instance.own;\n",
        "const stat = Derived.get();\n",
        "const field = Derived.viaField;\n",
        "const block = Derived.viaBlock;\n",
        "const staticSetter = Derived.stored;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in [
        "method",
        "getter",
        "setter",
        "own",
        "stat",
        "field",
        "block",
        "staticSetter",
    ] {
        payload(&project, &fixture, name);
    }
    let class_sinks = selected(&project, named("Base"), Direction::Sinks);
    assert!(
        class_sinks
            .results
            .iter()
            .any(|r| r.site.kind == "constructed"
                && spelled(&fixture, &r.site.location).ends_with("super(v)")),
        "{class_sinks:?}"
    );
    let sinks = selected(&project, named("p"), Direction::Sinks);
    for (key, kind) in [
        ("stored", "instance"),
        ("own", "instance"),
        ("stored", "class"),
    ] {
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.key.as_deref() == Some(key)
                    && r.site.owner.as_ref().is_some_and(|o| o.kind == kind)
                    && r.path.iter().any(|s| s.step == "field_store")),
            "{key} {kind}: {sinks:?}"
        );
    }
}

#[test]
fn replacement_receivers_initialize_derived_fields_but_not_unrelated_final_returns() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "const replaced = {};\n",
        "const final = {};\n",
        "class Base { base = p; constructor() { return replaced; } }\n",
        "class Derived extends Base { derived = p; constructor(public parameter = p) { super(); return final; } }\n",
        "class Unused extends Base { unused = p; constructor() { super(); } }\n",
        "const instance = new Derived();\n",
        "const got = replaced.derived;\n",
        "const param = replaced.parameter;\n",
        "const absentBase = replaced.base;\n",
        "const absentDerived = final.derived;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in [
        "got",
        "param",
        "Base.base",
        "Derived.derived",
        "Derived.parameter",
    ] {
        payload(&project, &fixture, name);
    }
    for name in ["absentBase", "absentDerived", "Unused.unused"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert!(result.results.is_empty(), "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    }
    let sinks = selected(&project, named("Derived.derived"), Direction::Sinks);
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
            .is_some_and(|o| spelled(&fixture, &o.location) == "app.ts:3 {}")),
        "{sinks:?}"
    );
    let base = selected(&project, named("Base.base"), Direction::Sinks);
    assert!(
        !base.results.iter().any(|r| r
            .site
            .owner
            .as_ref()
            .is_some_and(|o| o.kind == "object_literal")),
        "{base:?}"
    );
}

#[test]
fn multiple_late_bases_multilevel_forwarding_and_inner_names_follow_values() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "class A { constructor(public item = p, ...rest: any[]) { this.rest = rest[0]; } read() { return this.item; } }\n",
        "function B(item: any) { this.item = item; }\n",
        "B.prototype.read = function() { return this.item; };\n",
        "let parent: any = A;\n",
        "const Middle = class Inner extends parent { self() { return Inner; } };\n",
        "class Leaf extends Middle {}\n",
        "const leaf = new Leaf(...[p], p);\n",
        "parent = B;\n",
        "const got = leaf.read();\n",
        "const rest = leaf.rest;\n",
        "const inner = leaf.self();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["got", "rest", "A.item"] {
        payload(&project, &fixture, name);
    }
    let result = selected(&project, named("inner"), Direction::Sources);
    assert_eq!(result.results.len(), 1, "{result:?}");
    assert_eq!(result.results[0].site.kind, "class");
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("rest")
                && r.path.iter().any(|s| s.step == "argument")),
        "{sinks:?}"
    );
}

#[test]
fn external_base_construction_preserves_escape_and_external_entries() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "declare const External: any;\n",
        "class Derived extends External { field = p; method(input: any) { const entered = input; return this.field; } get() { return super.missing; } }\n",
        "const instance = new Derived(p);\n",
        "const missing = instance.missing;\n",
        "const staticMissing = Derived.missing;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["entered", "missing", "staticMissing"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{name}: {result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{name}: {result:?}"
        );
    }
    let sinks = selected(&project, named("p"), Direction::Sinks);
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
fn base_class_super_reaches_builtin_terminus_and_arrow_super_constructs() {
    let text = "const p = {tag: 'p'};\nclass Base { constructor(public item: any) {} read() { return super.toString; } static read() { return super.toString; } }\nclass Derived extends Base { constructor(v: any) { const initialize = () => super(v); initialize(); } }\nconst instance = new Derived(p);\nconst got = instance.item;\nconst builtin = instance.read();\nconst staticBuiltin = Base.read();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    payload(&project, &fixture, "got");
    for name in ["builtin", "staticBuiltin"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{name}: {result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{name}: {result:?}"
        );
    }
}

#[test]
fn nonderived_super_read_reaches_the_external_builtin() {
    let fixture = support::module_project(&[(
        "app.ts",
        "class C { read() { return super.toString; } } const c = new C(); const got = c.read();",
    )]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{result:?}"
    );
}

#[test]
fn unknown_super_store_receivers_and_invalid_heritage_stay_explicit() {
    let fixture = support::module_project(&[(
        "app.ts",
        "class Base {} export class Derived extends Base { put(v: any) { super.item = v; } } const untouched = {}; ",
    )]);
    let project = fixture.load();
    let result = selected(&project, named("untouched"), Direction::Sources);
    // Scoped external receiver writes cannot replace this independent const.
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    let put = selected(
        &project,
        at(
            &fixture,
            "app.ts",
            "class Base {} export class Derived extends Base { put(v: any) { super.item = v; } } const untouched = {}; ",
            "put(v:",
            "v",
        ),
        Direction::Sources,
    );
    assert_eq!(put.outcome, Outcome::Partial, "{put:?}");
}

#[test]
fn null_heritage_is_an_explicit_semantic_boundary() {
    let fixture = support::module_project(&[(
        "app.ts",
        "class Derived extends null {} const instance = new Derived(); const got = instance.missing;",
    )]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    // V4b (rows 24 and 31): the `null` heritage is a deferral that the
    // class's links receive. The implicit `super(…)` constructs it as an
    // external construction, located at the class declaration, so the
    // instance and its read are external values there.
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.column == 1),
        "{result:?}"
    );
}

#[test]
fn cyclic_candidate_heritage_terminates_and_does_not_invent_construction() {
    let text = "let parent: any; class Derived extends parent { item = {}; } parent = Derived; const instance = new Derived(); const got = instance.item;";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert!(result.results.is_empty(), "{result:?}");
}

#[test]
fn sources_sinks_and_class_roots_match_direct_and_service() {
    use support::service::Service;
    let text = "const p = {tag: 'p'};\nclass Base { item = p; read() { return this.item; } get value() { return this.item; } }\nclass Derived extends Base { read() { return super.read(); } }\nconst instance = new Derived();\nconst got = instance.read();\nconst accessor = instance.value;\n";
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for name in ["got", "accessor", "Base.item", "Base.value"] {
        payload(&project, &service.fixture, name);
    }
    for name in [
        "p",
        "got",
        "Base.item",
        "Base.value",
        "Derived.read",
        "Derived",
    ] {
        for (direction, flag) in [
            (Direction::Sources, "--sources"),
            (Direction::Sinks, "--sinks"),
        ] {
            let library = selected(&project, named(name), direction);
            let delivered = delivered(
                &service.both(&["--value-flow", "--name", name, flag, "--json"]),
                0,
            );
            let actual: serde_json::Value = serde_json::from_slice(&delivered.stdout).unwrap();
            let expected = serde_json::to_value(library).unwrap();
            for key in ["root", "results", "coverage", "outcome"] {
                assert_eq!(actual[key], expected[key], "{name} {flag} {key}");
            }
        }
    }
    for name in ["Base", "Derived"] {
        let library = project
            .value_flow(request(named(name), Direction::Sources, true))
            .unwrap();
        let typescript_parser::value_flow::ValueFlowAnswer::Selected(library) = library else {
            panic!("class root")
        };
        if name == "Base" {
            assert!(
                library.results.is_empty(),
                "super must not become a new-expression root: {library:?}"
            );
        } else {
            assert_eq!(
                origins(&service.fixture, &library),
                json!([["instance", "app.ts:4 new Derived()"]])
            );
        }
        let output = delivered(
            &service.both(&[
                "--value-flow",
                "--name",
                name,
                "--returns",
                "--sources",
                "--json",
            ]),
            0,
        );
        let actual: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            actual["results"],
            serde_json::to_value(&library).unwrap()["results"]
        );
    }
}

#[test]
fn explicit_super_spreads_defaults_and_derived_field_emit_modes_share_entries() {
    let text = concat!(
        "const p = {tag: 'p'};\n",
        "class Base { constructor(first = p, ...rest: any[]) { this.head = first; this.tail = rest[0]; } set item(v: any) { this.stored = v; } }\n",
        "class Derived extends Base { item = p; constructor(...items: any[]) { super(...items); } }\n",
        "const instance = new Derived(p, p);\n",
        "const head = instance.head;\n",
        "const tail = instance.tail;\n",
        "const field = instance.item;\n",
        "const setter = instance.stored;\n",
    );
    for target in ["ES2021", "ES2022"] {
        for define in [false, true] {
            let config = json!({"compilerOptions": {"noLib": true, "target": target, "useDefineForClassFields": define}}).to_string();
            let fixture = support::module_fixture(&[("tsconfig.json", &config), ("app.ts", text)]);
            let project = fixture.load();
            for name in ["head", "tail", if define { "field" } else { "setter" }] {
                payload(&project, &fixture, name);
            }
            let quiet = selected(
                &project,
                named(if define { "setter" } else { "field" }),
                Direction::Sources,
            );
            assert!(quiet.results.is_empty(), "{quiet:?}");
        }
    }
}

#[test]
fn invalid_constructor_prototype_values_keep_a_located_boundary() {
    for expression in ["null", "1", "'bad'"] {
        let text = format!(
            "function Base() {{}} Base.prototype = {expression}; class Derived extends Base {{}} const instance = new Derived(); const got = instance.item;"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("got"), Direction::Sources);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{expression}: {result:?}"
        );
    }
}

#[test]
fn super_data_store_does_not_replace_an_actual_receivers_own_accessor() {
    let text = "const p = {tag: 'p'};\nconst q = {tag: 'q'};\nclass Base { static item = p; }\nclass Derived extends Base { static get item() { return q; } static put(value: any) { super.item = value; } }\nDerived.put(p);\nconst got = Derived.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("got"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        // The read conservatively includes Base; the sink assertion below
        // proves the super store still does not create an own data field.
        json!([
            ["object_literal", "app.ts:1 {tag: 'p'}"],
            ["object_literal", "app.ts:2 {tag: 'q'}"]
        ])
    );
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("item")
                && r.site
                    .owner
                    .as_ref()
                    .is_some_and(|o| o.location.start.line == 4)),
        "{sinks:?}"
    );
}

#[test]
fn late_factory_heritage_replays_static_reads_and_setters() {
    let text = "const p = {tag: 'p'};\nclass Base { static item = p; static set value(v: any) { this.stored = v; } }\nconst identity = (value: any) => value;\nclass Derived extends identity(Base) {}\nconst got = Derived.item;\nDerived.value = p;\nconst stored = Derived.stored;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["got", "stored"] {
        payload(&project, &fixture, name);
    }
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("stored")
                && r.site
                    .owner
                    .as_ref()
                    .is_some_and(|o| o.location.start.line == 4)),
        "{sinks:?}"
    );
}

#[test]
fn derived_regexp_replacements_preserve_results_and_class_return_roots() {
    for constructor in ["", "constructor() { super(); }"] {
        for field in ["", "item = replacement;"] {
            let text = format!(
                "const replacement = /x/;\nclass Base {{ constructor() {{ return replacement; }} }}\nclass Derived extends Base {{ {constructor} {field} }}\nconst result = new Derived();\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            let project = fixture.load();
            let replacement = selected(&project, named("replacement"), Direction::Sources);
            let result = selected(&project, named("result"), Direction::Sources);
            assert!(
                origins(&fixture, &result)
                    .as_array()
                    .unwrap()
                    .contains(&origins(&fixture, &replacement)[0]),
                "{constructor} {field}: {result:?}"
            );
            let typescript_parser::value_flow::ValueFlowAnswer::Selected(returns) = project
                .value_flow(request(named("Derived"), Direction::Sources, true))
                .unwrap()
            else {
                panic!("class root")
            };
            assert_eq!(origins(&fixture, &returns), origins(&fixture, &result));
            let sinks = selected(&project, named("replacement"), Direction::Sinks);
            assert!(
                sinks
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some("result")),
                "{sinks:?}"
            );
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        }
    }
}
