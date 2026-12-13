//! InstanceofOperator dispatches by RHS value, independently of its boolean result.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

const LIB: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#;
fn fixture(text: &str) -> support::Fixture {
    support::module_project(&[("tsconfig.json", LIB), ("app.ts", text)])
}

#[test]
fn authored_hook_receives_payload() {
    let f = fixture(
        "function payload() {}\nconst rhs = {[Symbol.hasInstance](value: any) { const got = value; return false; }};\nconst result = payload instanceof rhs;\n",
    );
    let answer = selected(&f.load(), named("got"), Direction::Sources);
    assert!(
        answer
            .results
            .iter()
            .any(|r| r.site.kind == "function" && r.site.location.start.line == 1),
        "missing payload transfer: {answer:?}"
    );
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
}

fn function_lines(answer: &typescript_parser::value_flow::ValueFlowResult) -> Vec<usize> {
    answer
        .results
        .iter()
        .filter(|r| r.site.kind == "function")
        .map(|r| r.site.location.start.line)
        .collect()
}

#[test]
fn authored_own_static_inherited_getter_and_late_candidates_transfer() {
    for definition in [
        "const rhs = {[Symbol.hasInstance]: hook};",
        "class rhs { static [Symbol.hasInstance] = hook; }",
        "class rhs { static [Symbol.hasInstance](value: any) { return hook(value); } }",
        "class Base { static [Symbol.hasInstance] = hook; } class rhs extends Base {}",
        "const rhs = {get [Symbol.hasInstance]() { const getterThis = this; return hook; }};",
        "class Base { static get [Symbol.hasInstance]() { return hook; }} class rhs extends Base {}",
        "const rhs: any = {}; rhs[Symbol.hasInstance] = hook;",
        "let key = Symbol.hasInstance; key = Symbol.iterator; const rhs: any = {[key]: hook};",
        "let key = Symbol.hasInstance; key = Symbol.iterator; const rhs: any = {}; rhs[key] = hook;",
        "class Base { static [Symbol.hasInstance] = hook; } let base: any; class rhs extends base {} base = Base;",
        "let rhs: any; function later() { return {[Symbol.hasInstance]: hook}; } rhs = later();",
    ] {
        let text = format!(
            "function payload() {{}}\nfunction hook(value: any) {{ const got = value; return value; }}\n{definition}\nconst result = payload instanceof rhs;\n"
        );
        let f = fixture(&text);
        let project = f.load();
        let got = selected(&project, named("got"), Direction::Sources);
        assert_eq!(function_lines(&got), [1], "{definition}: {got:?}");
        // `rhs[key] = hook` stores under two symbols only, which cannot
        // spell `__proto__` (V4a2, design row 38): no setter is reached.
        assert!(got.coverage.unknowns.is_empty(), "{definition}: {got:?}");
        // No payload from a return is the operator's value.
        let result = selected(&project, named("result"), Direction::Sources);
        assert_eq!(result.results.len(), 1, "{definition}: {result:?}");
        assert_eq!(result.results[0].site.kind, "computed", "{result:?}");
    }
}

#[test]
fn receiver_argument_and_sink_witnesses_are_stable() {
    let text = "function payload() {}\nconst rhs = {[Symbol.hasInstance](value: any) { const got = value; const receiver = this; return value; }};\nconst result = payload instanceof rhs;\n";
    let f = fixture(text);
    let project = f.load();
    let got = selected(&project, named("got"), Direction::Sources);
    assert_eq!(
        rows::steps(&f, &got.results[0].path),
        serde_json::json!([
            ["initialize", "app.ts:1 function payload() {}"],
            ["argument", 1, "app.ts:3 payload instanceof rhs"],
            ["initialize", "app.ts:2 got = value"]
        ])
    );
    let receiver = selected(&project, named("receiver"), Direction::Sources);
    assert_eq!(receiver.results.len(), 1, "{receiver:?}");
    assert_eq!(receiver.results[0].site.kind, "object_literal");
    assert!(
        receiver.results[0]
            .path
            .iter()
            .any(|s| s.step == "receiver")
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    for name in ["value", "got"] {
        let dest = sinks
            .results
            .iter()
            .find(|r| r.site.name.as_deref() == Some(name))
            .expect("payload sink");
        assert_eq!(dest.path[0].step, "argument");
        assert_eq!(dest.path[0].index, Some(1));
        assert_eq!(
            rows::spelled(&f, &dest.path[0].location),
            "app.ts:3 payload instanceof rhs"
        );
    }
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("result")),
        "{sinks:?}"
    );
    assert!(sinks.coverage.unknowns.is_empty(), "{sinks:?}");
}

#[test]
fn ordinary_functions_classes_and_inherited_builtin_do_not_escape_lhs() {
    for definition in [
        "function rhs() {}",
        "const rhs = function() {};",
        "const rhs = () => {};",
        "class rhs {}",
        "class Base {} class rhs extends Base {}",
        "const rhs = {};",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\n{definition}\npayload instanceof rhs;"
        ));
        let answer = selected(&f.load(), named("payload"), Direction::Sinks);
        assert!(
            answer.coverage.unknowns.is_empty(),
            "{definition}: {answer:?}"
        );
    }
}

#[test]
fn external_mixed_opaque_and_escaped_rhs_preserve_escape() {
    for definition in [
        "declare const rhs: any;",
        "declare const outside: any; class Local {} const rhs = outside || Local;",
        "declare const outside: any; class rhs extends outside {}",
        "declare function outside(v: any): void; class rhs {} outside(rhs);",
        "class rhs { static get [Symbol.hasInstance]() { return outside; }} declare const outside: any;",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\n{definition}\npayload instanceof rhs;"
        ));
        let answer = selected(&f.load(), named("payload"), Direction::Sinks);
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code" && u.location.start.line == 3),
            "{definition}: {answer:?}"
        );
    }
}

#[test]
fn explicit_builtin_reads_and_calls_stay_external() {
    let f = fixture(
        "function payload() {}\nclass Ordinary {}\nconst read = Ordinary[Symbol.hasInstance];\nOrdinary[Symbol.hasInstance](payload);\n",
    );
    let project = f.load();
    let read = selected(&project, named("read"), Direction::Sources);
    assert!(
        read.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.line == 3),
        "{read:?}"
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.line == 4),
        "{sinks:?}"
    );
}

#[test]
fn primitive_rhs_and_noncallable_hooks_keep_the_existing_uncertainty_boundary() {
    for rhs in ["1", "Symbol.iterator", "{[Symbol.hasInstance]: 1}"] {
        let f = fixture(&format!(
            "function payload() {{}}\nconst rhs = {rhs};\npayload instanceof rhs;"
        ));
        let answer = selected(&f.load(), named("payload"), Direction::Sinks);
        assert!(!answer.coverage.unknowns.is_empty(), "{rhs}: {answer:?}");
    }
}

#[test]
fn unknown_key_getters_late_hooks_and_multiple_bases_keep_authored_alternatives() {
    for definition in [
        "let key = Symbol.hasInstance; key = Symbol.iterator; const rhs = {get [key]() { return hook; }};",
        "function id(value: any) { return value; } const rhs: any = {}; rhs[Symbol.hasInstance] = id(hook);",
        "class A { static [Symbol.hasInstance] = hook; } class B { static get [Symbol.hasInstance]() { return hook; }} let base: any = A; base = B; class rhs extends base {}",
        "class Base { static [Symbol.hasInstance] = hook; } class rhs extends Base { static [Symbol.hasInstance] = hook; }",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nfunction hook(value: any) {{ const got = value; const receiver = this; return value; }}\n{definition}\npayload instanceof rhs;"
        ));
        let project = f.load();
        let got = selected(&project, named("got"), Direction::Sources);
        assert_eq!(function_lines(&got), [1], "{definition}: {got:?}");
        let receiver = selected(&project, named("receiver"), Direction::Sources);
        assert!(!receiver.results.is_empty(), "{definition}: {receiver:?}");
        assert!(got.coverage.unknowns.is_empty(), "{definition}: {got:?}");
    }
}

#[test]
fn hooks_keep_effects_even_when_the_return_is_discarded() {
    let f = fixture(
        "function payload() {}\ndeclare function outside(value: any): any;\nclass rhs { static [Symbol.hasInstance](value: any) { return outside(value); }}\nconst result = payload instanceof rhs;",
    );
    let project = f.load();
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.line == 3),
        "{sinks:?}"
    );
    let result = selected(&project, named("result"), Direction::Sources);
    assert_eq!(result.results.len(), 1, "{result:?}");
    assert_eq!(result.results[0].site.kind, "computed");
}

#[test]
fn library_direct_and_service_deliver_the_same_sources_and_sinks() {
    for (definition, code) in [
        (
            "class rhs { static [Symbol.hasInstance](value: any) { const got = value; return value; }}",
            0,
        ),
        (
            "declare const outside: any; class Local { static [Symbol.hasInstance](value: any) { const got = value; return value; }} const rhs = outside || Local;",
            1,
        ),
    ] {
        let text = format!(
            "function payload() {{}}\n{definition}\nconst result = payload instanceof rhs;"
        );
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
            if name == "got" {
                assert!(
                    document["results"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|r| r["kind"] == "function" && r["location"]["start"]["line"] == 1),
                    "{document}"
                );
            }
            let library = serde_json::to_value(
                service
                    .fixture
                    .load()
                    .value_flow(rows::request(named(name), direction, false))
                    .unwrap(),
            )
            .unwrap();
            for member in ["outcome", "root", "results", "coverage"] {
                assert_eq!(document[member], library[member], "{name}: {member}");
            }
            let text = rows::delivered(&service.both(&args), code);
            let text = String::from_utf8(text.stdout).unwrap();
            assert!(
                text.contains(if code == 0 { "complete" } else { "partial" }),
                "{text}"
            );
        }
    }
}

#[test]
fn inherited_getter_and_hook_receive_the_derived_class_not_the_base() {
    let f = fixture(
        "function payload() {}\nclass Base { static get [Symbol.hasInstance]() { const getterThis = this; return function(value: any) { const hookThis = this; const got = value; return value; }; }}\nclass rhs extends Base {}\npayload instanceof rhs;",
    );
    let project = f.load();
    for name in ["getterThis", "hookThis"] {
        let answer = selected(&project, named(name), Direction::Sources);
        assert_eq!(answer.results.len(), 1, "{name}: {answer:?}");
        assert_eq!(answer.results[0].site.kind, "class");
        assert_eq!(answer.results[0].site.location.start.line, 3);
        assert!(answer.coverage.unknowns.is_empty(), "{name}: {answer:?}");
    }
    assert_eq!(
        function_lines(&selected(&project, named("got"), Direction::Sources)),
        [1]
    );
}

#[test]
fn later_own_hook_definition_keeps_the_inherited_hook_for_earlier_static_initialization() {
    let f = fixture(concat!(
        "function payload() {}\n",
        "class Base { static [Symbol.hasInstance](value: any) { const inherited = value; return true; }}\n",
        "class Derived extends Base {\n",
        "  static check = payload instanceof this;\n",
        "  static [Symbol.hasInstance] = (value: any) => { const own = value; return false; };\n",
        "}\n",
    ));
    let project = f.load();
    let inherited = selected(&project, named("inherited"), Direction::Sources);
    assert_eq!(
        function_lines(&inherited),
        [1],
        "missing inherited payload: {inherited:?}"
    );
    assert!(inherited.coverage.unknowns.is_empty(), "{inherited:?}");
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let inherited = sinks
        .results
        .iter()
        .find(|r| r.site.name.as_deref() == Some("inherited"))
        .expect("inherited payload destination");
    assert!(
        inherited
            .path
            .iter()
            .any(|s| s.step == "argument" && s.index == Some(1) && s.location.start.line == 4),
        "{inherited:?}"
    );
    // Lookup is deliberately flow-insensitive: retain the distinct own
    // alternative too, without pretending to evaluate the boolean result.
    assert_eq!(
        function_lines(&selected(&project, named("own"), Direction::Sources)),
        [1]
    );
}

#[test]
fn shared_reads_keep_distinct_inherited_data_and_getters_beside_own_definitions() {
    for inherited in [
        "static [Symbol.hasInstance] = inheritedHook;",
        "static get [Symbol.hasInstance]() { return inheritedHook; }",
    ] {
        for own in [
            "static [Symbol.hasInstance] = ownHook;",
            "static get [Symbol.hasInstance]() { return ownHook; }",
        ] {
            let f = fixture(&format!(
                "function payload() {{}}\nfunction inheritedHook(value: any) {{ const inherited = value; return true; }}\nfunction ownHook(value: any) {{ const own = value; return false; }}\nclass Base {{ {inherited} }}\nclass Derived extends Base {{ {own} }}\npayload instanceof Derived;\n"
            ));
            let project = f.load();
            for name in ["inherited", "own"] {
                let answer = selected(&project, named(name), Direction::Sources);
                assert_eq!(
                    function_lines(&answer),
                    [1],
                    "{inherited} / {own}: {answer:?}"
                );
                assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
            }
        }
    }
    // The same OrdinaryGet rule owns ordinary text-key reads, with no
    // instanceof-specific traversal or dispatch policy.
    let f = fixture(
        "function first() {}\nfunction second() {}\nclass Base { static item = first; }\nclass Derived extends Base { static item = second; }\nconst read = Derived.item;",
    );
    let answer = selected(&f.load(), named("read"), Direction::Sources);
    assert_eq!(function_lines(&answer), [1, 2], "{answer:?}");
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
}

#[test]
fn a_possibly_present_own_hook_field_does_not_stop_an_inherited_setter() {
    // P37 (guaranteed presence): a static field's definition is only
    // possibly present, so a later store also reaches the inherited setter
    // (design section 9: wider, but sound).
    let f = fixture(concat!(
        "function payload() {}\n",
        "function hook(value: any) { const got = value; return true; }\n",
        "class Base { static set [Symbol.hasInstance](value: any) { const stored = value; }}\n",
        "class Derived extends Base { static [Symbol.hasInstance] = hook; }\n",
        "Derived[Symbol.hasInstance] = hook;\n",
        "payload instanceof Derived;\n",
    ));
    let project = f.load();
    let stored = selected(&project, named("stored"), Direction::Sources);
    assert_eq!(function_lines(&stored), [2], "{stored:?}");
    assert!(stored.coverage.unknowns.is_empty(), "{stored:?}");
    let got = selected(&project, named("got"), Direction::Sources);
    assert_eq!(function_lines(&got), [1], "{got:?}");
    assert!(got.coverage.unknowns.is_empty(), "{got:?}");
}
