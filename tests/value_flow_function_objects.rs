//! V3m: authored runtime relationships, independent of product output.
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
fn callable_identity_owns_exact_fields_and_is_a_receiver() {
    let text = concat!(
        "const a = {tag: 'a'};\n",
        "const b = {tag: 'b'};\n",
        "function f(value: any) { return value; }\n",
        "const g = function other() {};\n",
        "function read() { const receiver = this; return this.item; }\n",
        "const alias = f;\n",
        "alias.item = a;\n",
        "g.item = b;\n",
        "f.read = read;\n",
        "f[0] = a;\n",
        "f[1] = b;\n",
        "const got = alias.read();\n",
        "const separate = g.item;\n",
        "const zero = f[0];\n",
        "const one = alias[1];\n",
        "const called = alias(a);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["got", "zero", "called"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:1 {tag: 'a'}"]]),
        );
    }
    for name in ["separate", "one"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["object_literal", "app.ts:2 {tag: 'b'}"]]),
        );
    }
    complete(
        &project,
        &fixture,
        "receiver",
        json!([[
            "function",
            "app.ts:3 function f(value: any) { return value; }"
        ]]),
    );
    let sinks = selected(&project, named("a"), Direction::Sinks);
    let field = sinks
        .results
        .iter()
        .find(|r| r.site.key.as_deref() == Some("item"))
        .unwrap();
    let owner = field.site.owner.as_ref().unwrap();
    assert_eq!(owner.kind, "function");
    assert_eq!(
        spelled(&fixture, &owner.location),
        "app.ts:3 function f(value: any) { return value; }"
    );
    let receiver = selected(&project, named("f"), Direction::Sinks);
    assert!(
        receiver
            .results
            .iter()
            .any(|r| r.site.kind == "this" && r.path.iter().any(|s| s.step == "receiver"))
    );
    assert!(receiver.results.iter().any(|r| r.site.kind == "invoked"));
}

#[test]
fn prototypes_have_distinct_owner_metadata_constructor_cycles_and_isolated_fields() {
    let text = concat!(
        "function f() {}\n",
        "const g = function g() {};\n",
        "const payload = {tag: 'p'};\n",
        "const original = f.prototype;\n",
        "f.prototype.item = payload;\n",
        "const field = original.item;\n",
        "const absent = f.item;\n",
        "const other = g.prototype;\n",
        "const otherAbsent = g.prototype.item;\n",
        "const back = original.constructor;\n",
        "const replacement = {};\n",
        "f.prototype = replacement;\n",
        "const replaced = f.prototype;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "field",
        json!([["object_literal", "app.ts:3 {tag: 'p'}"]]),
    );
    for name in ["absent", "otherAbsent"] {
        complete(&project, &fixture, name, json!([]));
    }
    for (name, expected) in [
        ("original", "app.ts:1 function f() {}"),
        ("other", "app.ts:2 function g() {}"),
        ("replaced", "app.ts:1 function f() {}"),
    ] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        let prototype = result
            .results
            .iter()
            .find(|r| r.site.kind == "prototype")
            .expect("language-created prototype");
        assert_eq!(spelled(&fixture, &prototype.site.location), expected);
        let owner = prototype.site.owner.as_ref().unwrap();
        assert_eq!(owner.kind, "function");
        assert_eq!(owner.location, prototype.site.location);
        assert_eq!(prototype.site.key, None);
        assert_eq!(
            origins(&fixture, &result),
            if name == "other" {
                json!([["prototype", expected]])
            } else {
                json!([["prototype", expected], ["object_literal", "app.ts:11 {}"]])
            }
        );
    }
    let back = selected(&project, named("back"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &back),
        json!([["function", "app.ts:1 function f() {}"]])
    );
    assert_eq!(
        unknowns(&fixture, &back),
        [(
            "external_code".into(),
            "app.ts:10 original.constructor".into()
        )]
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("item")
                && r.site.owner.as_ref().is_some_and(|o| o.kind == "prototype"))
    );
}

#[test]
fn arrows_and_methods_only_gain_prototype_data_from_explicit_stores() {
    for expression in [
        "() => {}",
        "({method() {}}).method",
        "({get method() { return () => {}; }}).method",
    ] {
        let text = format!("const f = {expression};\nconst missing = f.prototype;\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        complete(&fixture.load(), &fixture, "missing", json!([]));
        let text = format!(
            "{text}const payload = {{}};\nf.prototype = payload;\nconst read = f.prototype;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        complete(
            &fixture.load(),
            &fixture,
            "read",
            json!([["object_literal", "app.ts:3 {}"]]),
        );
    }
}

#[test]
fn late_functions_fields_and_call_receivers_use_the_same_watchers() {
    let text = concat!(
        "const payload = {tag: 'late'};\n",
        "function identity(value: any) { return value; }\n",
        "const late = identity(f);\n",
        "late.item = payload;\n",
        "const read = late.callback();\n",
        "function f() {}\n",
        "f.callback = callback;\n",
        "function callback() { return this.item; }\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "read",
        json!([["object_literal", "app.ts:1 {tag: 'late'}"]]),
    );
    let result = selected(&project, named("read"), Direction::Sources);
    for kind in ["field_store", "field_load", "return"] {
        assert!(
            result.results[0].path.iter().any(|s| s.step == kind),
            "{result:?}"
        );
    }
}

#[test]
fn computed_names_lengths_and_every_string_terminus_have_the_frozen_boundary() {
    // ECMA-262 Function.prototype + Object.prototype own string names.
    // Legacy caller/arguments cannot be written as ordinary shadows.
    for key in [
        "constructor",
        "apply",
        "bind",
        "call",
        "toString",
        "caller",
        "arguments",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toLocaleString",
        "valueOf",
        "__proto__",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
    ] {
        for shadow in [false, true] {
            if shadow && ["caller", "arguments", "__proto__"].contains(&key) {
                continue;
            }
            let store = if shadow {
                format!("f['{key}'] = payload;\n")
            } else {
                String::new()
            };
            let text = format!(
                "function f() {{}}\nconst payload = {{tag: 'shadow'}};\n{store}const read = f['{key}'];\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            let result = selected(&fixture.load(), named("read"), Direction::Sources);
            assert_eq!(
                origins(&fixture, &result),
                if shadow {
                    json!([["object_literal", "app.ts:2 {tag: 'shadow'}"]])
                } else {
                    json!([])
                },
                "{text}: {result:?}"
            );
            assert_eq!(
                unknowns(&fixture, &result),
                [(
                    "external_code".into(),
                    format!("app.ts:{} f['{key}']", if shadow { 4 } else { 3 })
                )],
                "{result:?}"
            );
        }
    }
    for expression in ["function f() {}", "() => {}", "({m() {}}).m"] {
        let text = format!(
            "const f = {expression};\nconst name = f.name;\nconst length = f['length'];\nconst symbolSpelling = f['Symbol.hasInstance'];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete(
            &project,
            &fixture,
            "name",
            json!([["computed", "app.ts:2 f.name"]]),
        );
        complete(
            &project,
            &fixture,
            "length",
            json!([["computed", "app.ts:3 f['length']"]]),
        );
        complete(&project, &fixture, "symbolSpelling", json!([]));
    }
}

#[test]
fn special_stores_remain_located_effects_and_never_certify_the_written_value() {
    for key in ["name", "length", "caller", "arguments"] {
        let text = format!(
            "function f() {{}}\nconst payload = {{}};\nf.{key} = payload;\nconst read = f.{key};\nconst unrelated = {{}}.missing;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // V4b: the special write is a deferral at the store, into which the
        // written value escapes; neither read reaches it, and neither is
        // certified to hold the written value.
        for name in ["read", "unrelated"] {
            let result = selected(&project, named(name), Direction::Sources);
            // `caller` and `arguments` are built-in accessors: their read
            // keeps its own built-in member unknown.
            let builtin = name == "read" && (key == "caller" || key == "arguments");
            assert_eq!(
                result.outcome,
                if builtin {
                    Outcome::Partial
                } else {
                    Outcome::Complete
                },
                "{key}: {result:?}"
            );
            assert!(
                result
                    .coverage
                    .unknowns
                    .iter()
                    .all(|u| u.message.contains("built-in prototype member")),
                "{key}: {result:?}"
            );
            assert!(
                !result
                    .results
                    .iter()
                    .any(|r| r.site.kind == "object_literal"),
                "{result:?}"
            );
        }
        let result = selected(&project, named("payload"), Direction::Sinks);
        assert_eq!(result.outcome, Outcome::Partial, "{key}: {result:?}");
        let effect = result
            .coverage
            .unknowns
            .iter()
            .find(|u| {
                u.reason == "unsupported_semantic_form"
                    && spelled(&fixture, &u.location) == format!("app.ts:3 f.{key} = payload")
            })
            .expect("special write is a located deferral");
        assert!(effect.path.iter().any(|s| s.step == "escape"));
    }
}

#[test]
fn escaping_functions_keep_external_entry_and_owned_field_uncertainty() {
    // No other deferred operation can mask a lost function-object escape.
    let text = concat!(
        "const payload = {};\n",
        "function target(input: any) { const received = input; }\n",
        "target.item = payload;\n",
        "target.nested = {cb: (value: any) => { const nestedInput = value; }};\n",
        "export function expose() { return target; }\n",
        "const read = target.item;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("read"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &result),
        json!([["object_literal", "app.ts:1 {}"]])
    );
    assert_eq!(
        result.outcome,
        Outcome::Partial,
        "escaped properties may be changed: {result:?}"
    );
    for name in ["received", "nestedInput"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{name}: {result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code")
        );
        assert!(result.results.is_empty());
    }
    let sinks = selected(&project, named("target"), Direction::Sinks);
    assert!(
        !sinks.results.iter().any(|r| r.site.kind == "invoked"),
        "external uncertainty invents no invocation: {sinks:?}"
    );
}

#[test]
fn export_traversal_follows_function_fields_and_prototype_cycles_to_nested_callbacks() {
    let text = concat!(
        "export function api() {}\n",
        "api.nested = {cb: (value: any) => { const inField = value; }};\n",
        "api.prototype.callback = function callback(value: any) { const inPrototype = value; };\n",
        "api.loop = api;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["inField", "inPrototype"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(result.results.is_empty());
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code")
        );
    }
}

#[test]
fn deferred_operations_do_not_gain_false_complete_function_object_results() {
    // V4b (row 14): the `__proto__` setter stores `f`'s prototype links, so
    // a read through them is precise: `{}` and its prototype lack `item`.
    let text = "function f() {}\nf.__proto__ = {}; const read = f.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("read"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert!(result.results.is_empty(), "{result:?}");
    for (operation, reason) in [
        // The unexamined `Symbol` gives the key no value; V4b (row 10) reads
        // an uninitialized key as a dynamic key, whose built-in read stays.
        ("const read = f[Symbol.hasInstance];", "external_code"),
        (
            "f['\\uD800'] = {}; const read = f.item;",
            "unrepresentable_identity",
        ),
        ("const read = f.call(null);", "external_code"),
        ("const read = f.apply(null, []);", "external_code"),
        ("const read = f.bind(null);", "external_code"),
    ] {
        let text = format!("function f() {{}}\n{operation}\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{operation}: {result:?}");
        assert!(
            result.coverage.unknowns.iter().any(|u| u.reason == reason),
            "{result:?}"
        );
    }
    // V4b-2: an async function is no constructor and has no `prototype`
    // (row 3); a generator's is the deferred generator machinery (row 16).
    let text = "async function f() {}\nconst read = f.prototype;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("read"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert!(result.results.is_empty(), "{result:?}");
    // V4b-4 (row 17): a decorated class is admitted, so its prototype is an
    // origin, beside the domain's unknown the class binding receives.
    let text = "@decorate class f {}\nconst read = f.prototype;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("read"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["prototype", "app.ts:1 @decorate class f {}"]])
    );
    assert_eq!(
        unknowns(&fixture, &result),
        [(
            "unsupported_semantic_form".to_string(),
            "app.ts:1 @decorate".to_string()
        )]
    );
    for definition in ["function* f() {}", "declare function f(): void;"] {
        let text = format!("{definition}\nconst read = f.prototype;\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{definition}: {result:?}");
        assert!(!result.results.iter().any(|r| r.site.kind == "prototype"));
    }
}

#[test]
fn overloads_keep_one_runtime_function_and_existing_function_return_roots() {
    let text = "function f(x: any): any;\nfunction f(x: any) { return x; }\nconst payload = {};\nconst called = f(payload);\nconst prototype = f.prototype;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let implementation = at(&fixture, "app.ts", text, "function f(x: any) {", "f(");
    let function = selected(&project, implementation.clone(), Direction::Sources);
    assert_eq!(
        origins(&fixture, &function),
        json!([["function", "app.ts:2 function f(x: any) { return x; }"]])
    );
    let returns = project
        .value_flow(request(implementation, Direction::Sources, true))
        .unwrap();
    let typescript_parser::value_flow::ValueFlowAnswer::Selected(returns) = returns else {
        panic!("return selection");
    };
    assert_eq!(returns.root.kind, "return");
    assert_eq!(
        origins(&fixture, &returns),
        json!([["object_literal", "app.ts:3 {}"]])
    );
    complete(
        &project,
        &fixture,
        "prototype",
        json!([["prototype", "app.ts:2 function f(x: any) { return x; }"]]),
    );
}

#[test]
fn final_sources_sinks_metadata_and_paths_agree_in_library_direct_and_service() {
    use support::service::Service;
    let text = include_str!("../fixtures/value-flow/function-objects/main.ts");
    let service = Service::modules(&[("main.ts", text)]);
    let project = service.fixture.load();
    for (name, direction) in [
        ("viaReceiver", Direction::Sources),
        ("viaPrototype", Direction::Sources),
        ("prototype", Direction::Sources),
        ("otherPrototype", Direction::Sources),
        ("first", Direction::Sinks),
        ("f", Direction::Sources),
        ("f", Direction::Sinks),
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
        if name == "prototype" {
            assert!(text.contains("prototype of function main.ts:4:1"), "{text}");
            assert!(text.contains("via field_load \"prototype\""), "{text}");
        }
        if name == "first" {
            assert!(
                text.contains("field \"item\" of function main.ts:4:1"),
                "{text}"
            );
            assert!(
                text.contains("field \"item\" of prototype main.ts:4:1"),
                "{text}"
            );
        }
    }
    let query = at(
        &service.fixture,
        "main.ts",
        text,
        "const prototype = f.prototype;",
        "prototype;",
    );
    let typescript_parser::types::TypeQuery::At { position, .. } = &query else {
        unreachable!()
    };
    let anchor = format!("main.ts:{}:{}", position.line, position.column);
    let json: Value = serde_json::from_slice(
        &delivered(
            &service.both(&["--value-flow", "--at", &anchor, "--sources", "--json"]),
            0,
        )
        .stdout,
    )
    .unwrap();
    let library = serde_json::to_value(selected(&project, query, Direction::Sources)).unwrap();
    assert_eq!(json["results"], library["results"]);

    let text = "function f() {}\nconst back = f.prototype.constructor;\n";
    let service = Service::modules(&[("app.ts", text)]);
    let library = selected(&service.fixture.load(), named("back"), Direction::Sources);
    assert_eq!(
        origins(&service.fixture, &library),
        json!([["function", "app.ts:1 function f() {}"]])
    );
    let output = service.both(&["--value-flow", "--name", "back", "--sources", "--json"]);
    let json: Value = serde_json::from_slice(&delivered(&output, 1).stdout).unwrap();
    let library = serde_json::to_value(library).unwrap();
    for key in ["root", "results", "coverage", "outcome"] {
        assert_eq!(json[key], library[key]);
    }
    let output = service.both(&["--value-flow", "--name", "back", "--sources"]);
    let text = String::from_utf8(delivered(&output, 1).stdout).unwrap();
    assert!(text.contains("unknown app.ts:2:14 external_code"), "{text}");
    assert!(text.contains("via field_load \"constructor\""), "{text}");

    // An escaped callable's owned-field uncertainty reaches both directions.
    let text = "function f() {}\nconst payload = {};\nf.item = payload;\nexport function expose() { return f; }\nconst read = f.item;\n";
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for (name, direction, flag) in [
        ("read", Direction::Sources, "--sources"),
        ("payload", Direction::Sinks, "--sinks"),
    ] {
        let library = selected(&project, named(name), direction);
        assert_eq!(library.outcome, Outcome::Partial, "{library:?}");
        let output = service.both(&["--value-flow", "--name", name, flag, "--json"]);
        let json: Value = serde_json::from_slice(&delivered(&output, 1).stdout).unwrap();
        let library = serde_json::to_value(library).unwrap();
        for key in ["root", "results", "coverage", "outcome"] {
            assert_eq!(json[key], library[key]);
        }
        let output = service.both(&["--value-flow", "--name", name, flag]);
        let text = String::from_utf8(delivered(&output, 1).stdout).unwrap();
        assert!(text.contains("unknown app.ts:4:1 external_code"), "{text}");
        // Sources reaches the entry via initialization; Sinks can reach the
        // returned function's owned storage through the earlier field store.
        assert!(
            text.contains(if direction == Direction::Sources {
                "via escape at app.ts:4:1"
            } else {
                "via field_store \"item\" at app.ts:3:1"
            }),
            "{text}"
        );
    }
}
