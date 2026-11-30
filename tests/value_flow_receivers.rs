//! V3j: ECMA-262 EvaluateCall/OrdinaryCallBindThis and lexical environments.
//! Expectations are authored runtime relationships; free/global/boxed this
//! retain the frozen handoff's located unknowns. Inline programs are static
//! only; fixtures/value-flow/receivers supplies the independent runtime proof.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{at, delivered, named, origins, request, root, selected, spelled, unknowns};
use serde_json::{Value, json};
use support::service::Service;
use support::{Fixture, QueryFailure};
use typescript_parser::analysis::QueryErrorKind;
use typescript_parser::project::Project;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer, ValueFlowResult};

fn sources(project: &Project, name: &str) -> ValueFlowResult {
    selected(project, named(name), Direction::Sources)
}
fn complete(project: &Project, fixture: &Fixture, name: &str, expected: Value) {
    let result = sources(project, name);
    assert_eq!(origins(fixture, &result), expected, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

#[test]
fn function_fields_use_actual_receivers_and_keep_parameter_positions_separate() {
    let text = concat!(
        "function take(this: any, first: any, ...tail: any[]) { const seen = this; return this; }\n",
        "const a = {run: take};\n",
        "const alias = a;\n",
        "const b = {run: alias.run};\n",
        "const p = {tag: \"p\"};\n",
        "const q = {tag: \"q\"};\n",
        "const one = alias.run(p, q);\n",
        "const two = b.run(...[p, q]);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let receivers = json!([
        ["object_literal", "app.ts:2 {run: take}"],
        ["object_literal", "app.ts:4 {run: alias.run}"]
    ]);
    complete(&project, &fixture, "seen", receivers.clone());
    complete(&project, &fixture, "one", json!([receivers[0]]));
    complete(&project, &fixture, "two", json!([receivers[1]]));
    let first = selected(
        &project,
        at(&fixture, "app.ts", text, "first: any", "first"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &first),
        json!([
            ["object_literal", "app.ts:5 {tag: \"p\"}"],
            ["object_literal", "app.ts:6 {tag: \"q\"}"]
        ])
    );
    assert_eq!(first.outcome, Outcome::Complete);
    let this = selected(
        &project,
        at(&fixture, "app.ts", text, "seen = this", "this"),
        Direction::Sources,
    );
    assert_eq!(origins(&fixture, &this), receivers);
    for (receiver, call) in [
        ("a", "app.ts:7 alias.run(p, q)"),
        ("b", "app.ts:8 b.run(...[p, q])"),
    ] {
        let sinks = selected(&project, named(receiver), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
        let destination = sinks
            .results
            .iter()
            .find(|r| r.site.kind == "this")
            .expect("receiver reaches this destination");
        assert_eq!(
            spelled(&fixture, &destination.site.location),
            "app.ts:1 function take(this: any, first: any, ...tail: any[]) { const seen = this; return this; }"
        );
        assert!(
            destination.path.iter().any(|s| s.step == "receiver"
                && s.index.is_none()
                && spelled(&fixture, &s.location) == call),
            "{sinks:?}"
        );
        assert!(
            !sinks
                .results
                .iter()
                .any(|r| r.site.role.as_deref() == Some("parameter")),
            "receiver is not an argument: {sinks:?}"
        );
    }
}

#[test]
fn returned_nested_arrows_capture_this_but_ordinary_functions_own_theirs() {
    let text = concat!(
        "function make() { return () => () => this; }\n",
        "const a = {make};\n",
        "const outer = a.make();\n",
        "const holder = {outer};\n",
        "const inner = holder.outer();\n",
        "const captured = inner();\n",
        "function nest() { return function ordinary() { return this; }; }\n",
        "const b = {nest};\n",
        "const ordinary = b.nest();\n",
        "const c = {ordinary};\n",
        "const own = c.ordinary();\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "captured",
        json!([["object_literal", "app.ts:2 {make}"]]),
    );
    complete(
        &project,
        &fixture,
        "own",
        json!([["object_literal", "app.ts:10 {ordinary}"]]),
    );
    let sinks = selected(&project, named("holder"), Direction::Sinks);
    assert!(
        !sinks.results.iter().any(|r| r.site.kind == "this"),
        "arrows acquire no dynamic this: {sinks:?}"
    );
}

#[test]
fn reference_wrappers_preserve_receivers_and_value_calls_do_not() {
    for callee in [
        "box.run",
        "box[\"run\"]",
        "(box.run)",
        "(box.run as any)",
        "(<any>box.run)",
        "box.run!",
        "(box.run satisfies any)",
        "box.run<any>",
        "box?.run",
        "box.run?.",
    ] {
        let text = format!(
            "function take<T>() {{ return this; }}\nconst box = {{run: take}};\nconst result = {callee}();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        complete(
            &project,
            &fixture,
            "result",
            json!([["object_literal", "app.ts:2 {run: take}"]]),
        );
    }
    for callee in [
        "take",
        "alias",
        "(0, box.run)",
        "(alias = box.run)",
        "(true ? box.run : box.run)",
        "(box.run || alias)",
        "(box.run && alias)",
        "(box.run ?? alias)",
    ] {
        let text = format!(
            "function take() {{ return this; }}\nconst box = {{run: take}};\nlet alias = box.run;\nconst result = {callee}();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = sources(&project, "result");
        assert!(result.results.is_empty(), "{callee}: {result:?}");
        assert_eq!(result.outcome, Outcome::Partial, "{callee}");
        assert_eq!(
            unknowns(&fixture, &result),
            [(
                "unsupported_semantic_form".into(),
                format!("app.ts:4 {callee}()")
            )]
        );
        let box_sinks = selected(&project, named("box"), Direction::Sinks);
        assert!(
            !box_sinks.results.iter().any(|r| r.site.kind == "this"),
            "{callee}: {box_sinks:?}"
        );
    }
}

#[test]
fn member_tags_and_every_modeled_array_keep_receiver_identity() {
    let text = concat!(
        "function take(strings: any, value: any) { const seen = this; return value; }\n",
        "const box = {tag: take};\n",
        "const payload = {tag: \"payload\"};\n",
        "const result = box.tag`x${payload}`;\n",
        "function self() { return this; }\n",
        "const array = [self];\n",
        "const fromArray = array[0]();\n",
        "function rest(...items: any[]) { items.run = self; return items.run(); }\n",
        "const fromRest = rest(payload);\n",
        "function strings(parts: any) { parts.run = self; parts.raw.run = self; const fromStrings = parts.run(); const fromRaw = parts.raw.run(); }\n",
        "strings`raw`;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "seen",
        json!([["object_literal", "app.ts:2 {tag: take}"]]),
    );
    complete(
        &project,
        &fixture,
        "result",
        json!([["object_literal", "app.ts:3 {tag: \"payload\"}"]]),
    );
    let result = sources(&project, "result");
    assert!(
        result.results[0]
            .path
            .iter()
            .any(|s| s.step == "argument" && s.index == Some(2))
    );
    for (name, kind, site) in [
        ("fromArray", "array_literal", "app.ts:6 [self]"),
        ("fromRest", "rest", "app.ts:8 ...items: any[]"),
        ("fromStrings", "template_strings", "app.ts:11 `raw`"),
        ("fromRaw", "template_raw", "app.ts:11 `raw`"),
    ] {
        complete(&project, &fixture, name, json!([[kind, site]]));
    }
}

#[test]
fn staged_this_is_located_and_unused_free_this_is_not_an_effect() {
    // A script: top-level `this` and an arrow capturing it. Its top-level
    // bindings are shared with other scripts (R4), so another script may
    // replace `plain`, and `holder` is visible to them: both calls may enter
    // external code.
    let text = "function plain() { return {tag: \"ok\"}; }\nconst result = plain();\nconst global = this;\nconst arrow = () => this;\nconst holder = {arrow};\nconst captured = holder.arrow();\n";
    let fixture = support::project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = sources(&project, "result");
    assert_eq!(
        origins(&fixture, &result),
        json!([["object_literal", "app.ts:1 {tag: \"ok\"}"]])
    );
    assert_eq!(
        unknowns(&fixture, &result),
        [("external_code".into(), "app.ts:2 plain()".into())]
    );
    for (name, sites) in [
        (
            "global",
            vec![("unsupported_semantic_form", "app.ts:3 this")],
        ),
        (
            "captured",
            vec![
                ("unsupported_semantic_form", "app.ts:4 this"),
                ("external_code", "app.ts:6 holder.arrow()"),
            ],
        ),
    ] {
        let result = sources(&project, name);
        assert!(result.results.is_empty(), "{result:?}");
        assert_eq!(
            unknowns(&fixture, &result),
            sites
                .iter()
                .map(|&(reason, site)| (reason.to_string(), site.to_string()))
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn uncalled_exports_and_escapes_supply_external_this_without_rebinding_arrows() {
    let text = "export function entry() { const external = this; return () => this; }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = sources(&project, "external");
    assert!(result.results.is_empty());
    assert_eq!(
        unknowns(&fixture, &result),
        [("external_code".into(), format!("app.ts:1 {}", text.trim()))]
    );
    let text = "declare function outside(value: any): void;\nfunction callback() { const external = this; }\noutside(callback);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = sources(&fixture.load(), "external");
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(result.results.is_empty());
    assert!(unknowns(&fixture, &result).iter().any(|(reason, site)| reason == "external_code" && site == "app.ts:3 outside(callback)"));
}

#[test]
fn mixed_receivers_do_not_turn_primitives_into_objects_in_either_direction() {
    let text = "function take() { return this; }\nconst box = {run: take};\nconst primitive = 1;\nconst mixed = true ? box : primitive;\nconst result = mixed.run();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = sources(&project, "result");
    assert_eq!(
        origins(&fixture, &result),
        json!([["object_literal", "app.ts:2 {run: take}"]])
    );
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        unknowns(&fixture, &result)
            .iter()
            .any(|(reason, site)| reason == "unsupported_semantic_form"
                && site == "app.ts:5 mixed.run()")
    );
    for (name, reaches) in [("box", true), ("primitive", false)] {
        let sinks = selected(&project, named(name), Direction::Sinks);
        assert_eq!(
            sinks.results.iter().any(|r| r.site.kind == "this"),
            reaches,
            "{name}: {sinks:?}"
        );
    }
}

#[test]
fn ordinary_methods_have_distinct_function_and_field_identities_and_return_roots() {
    let text = concat!(
        "const a = {run() { return this; }};\n",
        "const alias = a;\n",
        "const b = {run() { return this; }};\n",
        "const c = {run: alias.run};\n",
        "const one = a.run();\n",
        "const two = b.run();\n",
        "const three = c.run();\n",
        "function replacement() { return {tag: \"replacement\"}; }\n",
        "alias.run = replacement;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let a = selected(&project, named("a.run"), Direction::Sources);
    assert_eq!(
        root(&fixture, &a),
        json!([
            "field",
            "run",
            "object_literal",
            "app.ts:1 {run() { return this; }}"
        ])
    );
    assert_eq!(
        origins(&fixture, &a),
        json!([
            ["function", "app.ts:1 run() { return this; }"],
            [
                "function",
                "app.ts:8 function replacement() { return {tag: \"replacement\"}; }"
            ]
        ])
    );
    assert_eq!(a.outcome, Outcome::Complete);
    let token = selected(
        &project,
        at(&fixture, "app.ts", text, "a = {run", "run"),
        Direction::Sources,
    );
    assert_eq!(token.root, a.root);
    assert_eq!(token.results, a.results);
    let b = selected(&project, named("b.run"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &b),
        json!([["function", "app.ts:3 run() { return this; }"]])
    );
    assert_ne!(a.root, b.root);
    let ValueFlowAnswer::Selected(returns) = project
        .value_flow(request(named("a.run"), Direction::Sources, true))
        .unwrap()
    else {
        panic!("method return selection")
    };
    assert_eq!(
        root(&fixture, &returns),
        json!(["return", "app.ts:1 run() { return this; }"])
    );
    assert_eq!(
        origins(&fixture, &returns),
        json!([
            ["object_literal", "app.ts:1 {run() { return this; }}"],
            ["object_literal", "app.ts:4 {run: alias.run}"]
        ])
    );
    assert_eq!(returns.outcome, Outcome::Complete);
    complete(
        &project,
        &fixture,
        "two",
        json!([["object_literal", "app.ts:3 {run() { return this; }}"]]),
    );
    let sinks = selected(&project, named("a.run"), Direction::Sinks);
    assert!(
        sinks.results.iter().any(|r| r.site.kind == "invoked"
            && spelled(&fixture, &r.site.location) == "app.ts:5 a.run()")
    );
    assert!(
        !sinks.results.iter().any(|r| r.site.kind == "invoked"
            && spelled(&fixture, &r.site.location) == "app.ts:6 b.run()")
    );
}

#[test]
fn computed_method_brackets_select_fields_and_returns_but_interiors_remain_expressions() {
    for (name, key) in [
        ("[\"read\"]", "read"),
        ("[`read`]", "read"),
        ("[0x10]", "16"),
        ("\"quoted\"", "quoted"),
        ("0x10", "16"),
        ("\\u0072ead", "read"),
    ] {
        let text = format!(
            "const payload = {{tag: \"payload\"}};\nconst box = {{{name}() {{ return payload; }}}};\nconst result = box[\"{key}\"]();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let anchors = if name.starts_with('[') {
            vec!["[", "]"]
        } else {
            vec![name]
        };
        for anchor in anchors {
            let query = at(&fixture, "app.ts", &text, &format!("{name}()"), anchor);
            let field = selected(&project, query.clone(), Direction::Sources);
            assert_eq!(field.root.kind, "field", "{name}: {field:?}");
            assert_eq!(field.root.key.as_deref(), Some(key));
            assert_eq!(
                origins(&fixture, &field),
                json!([[
                    "function",
                    format!("app.ts:2 {name}() {{ return payload; }}")
                ]])
            );
            assert_eq!(field.outcome, Outcome::Complete);
            let ValueFlowAnswer::Selected(returns) = project
                .value_flow(request(query, Direction::Sources, true))
                .unwrap()
            else {
                panic!("{name}")
            };
            assert_eq!(
                root(&fixture, &returns),
                json!(["return", format!("app.ts:2 {name}() {{ return payload; }}")])
            );
            assert_eq!(
                origins(&fixture, &returns),
                json!([["object_literal", "app.ts:1 {tag: \"payload\"}"]])
            );
            assert_eq!(returns.outcome, Outcome::Complete);
        }
        complete(
            &project,
            &fixture,
            "result",
            json!([["object_literal", "app.ts:1 {tag: \"payload\"}"]]),
        );
        if let Some(interior) = name.strip_prefix('[') {
            let inside = selected(
                &project,
                at(&fixture, "app.ts", &text, name, interior),
                Direction::Sources,
            );
            assert_eq!(inside.root.kind, "literal", "{inside:?}");
            assert_eq!(inside.results[0].site.kind, "literal");
        }
    }
}

#[test]
fn method_arrows_defaults_rest_spread_and_recursion_share_function_ownership() {
    let text = concat!(
        "const p = {tag: \"p\"};\n",
        "const q = {tag: \"q\"};\n",
        "const box = {capture(cb = () => () => this) { return cb; }, take(this: any, first: any, ...tail: any[]) { const head = first; const extra = tail[0]; return this; }, recur(stop: boolean) { return stop ? this : this.recur(true); }};\n",
        "const outer = box.capture();\n",
        "const holder = {outer};\n",
        "const arrowResult = holder.outer()();\n",
        "const taken = box.take(p, ...[q]);\n",
        "const recursive = box.recur(false);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let owner = format!(
        "app.ts:3 {}",
        text.lines()
            .nth(2)
            .unwrap()
            .strip_prefix("const box = ")
            .unwrap()
            .strip_suffix(';')
            .unwrap()
    );
    for name in ["arrowResult", "taken", "recursive"] {
        complete(&project, &fixture, name, json!([["object_literal", owner]]));
    }
    complete(
        &project,
        &fixture,
        "head",
        json!([["object_literal", "app.ts:1 {tag: \"p\"}"]]),
    );
    complete(
        &project,
        &fixture,
        "extra",
        json!([["object_literal", "app.ts:2 {tag: \"q\"}"]]),
    );
    let extra = sources(&project, "extra");
    assert!(
        extra.results[0]
            .path
            .iter()
            .any(|s| s.step == "argument" && s.index.is_none())
    );
}

#[test]
fn computed_method_names_use_outer_this_and_deferred_containers_stop_capture() {
    let text = "function make() { const inner = {[this.key]() { return () => this; }}; return inner; }\nconst outer = {key: \"run\", make};\nconst made = outer.make();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let key = selected(
        &project,
        at(&fixture, "app.ts", text, "[this.key]", "this"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &key),
        json!([["object_literal", "app.ts:2 {key: \"run\", make}"]])
    );
    assert_eq!(
        key.outcome,
        Outcome::Complete,
        "V3t admits computed methods"
    );
    assert!(key.coverage.unknowns.is_empty(), "{key:?}");
    let body = selected(
        &project,
        at(&fixture, "app.ts", text, "() => this", "this"),
        Direction::Sources,
    );
    assert!(
        body.results.is_empty(),
        "uncalled inner method cannot inherit outer receiver: {body:?}"
    );

    for declaration in [
        "class Inner { field = () => this; }",
        "class Inner { method() { return () => this; } }",
        "class Inner extends null { method() { return () => this; } }",
        "class Inner { static { const arrow = () => this; } }",
        "const inner = {get value() { return () => this; }};",
        "const inner = {set value(v: any) { const arrow = () => this; }};",
        "async function inner() { return () => this; }",
        "function* inner() { return () => this; }",
    ] {
        let text = format!(
            "function make() {{ {declaration} }}\nconst outer = {{make}};\nouter.make();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(
            &project,
            at(&fixture, "app.ts", &text, "() => this", "this"),
            Direction::Sources,
        );
        if declaration.starts_with("class Inner { static") {
            assert_eq!(result.results.len(), 1, "{result:?}");
            assert_eq!(result.results[0].site.kind, "class");
            assert_eq!(result.outcome, Outcome::Complete);
            continue;
        }
        assert!(result.results.is_empty(), "{declaration}: {result:?}");
        if declaration.contains("extends null") {
            // The method now owns its receiver. V4b (row 31): null heritage
            // is a deferral on the class's prototype links, which only
            // lookups through the class reach; the uncalled method's
            // receiver is empty.
            assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
            continue;
        }
        if declaration.starts_with("const inner =")
            || declaration.starts_with("class Inner { method")
            || declaration.starts_with("class Inner { field")
            || declaration.starts_with("async function")
            || declaration.starts_with("function*")
        {
            // Admitted but uncalled methods/accessors capture their own empty
            // receiver slot; they still cannot inherit make's receiver. V4b-2
            // (rows 3 and 16): async functions and generators are modeled
            // functions with their own receiver.
            assert_eq!(result.outcome, Outcome::Complete);
            assert!(result.coverage.unknowns.is_empty());
        } else {
            assert_eq!(result.outcome, Outcome::Partial);
            assert!(
                unknowns(&fixture, &result)
                    .contains(&("unsupported_semantic_form".into(), "app.ts:1 this".into()))
            );
        }
    }
}

#[test]
fn external_method_entry_and_escaped_arrows_keep_receiver_ownership() {
    let text = "export const api = {run() { const seen = this; return () => this; }};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = sources(&project, "seen");
    assert!(result.results.is_empty());
    assert_eq!(
        unknowns(&fixture, &result),
        [(
            "external_code".into(),
            "app.ts:1 run() { const seen = this; return () => this; }".into()
        )]
    );

    let text = "declare function outside(value: any): void;\nconst box = {capture() { return () => this; }};\nconst arrow = box.capture();\noutside(arrow);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(
        &project,
        at(&fixture, "app.ts", text, "() => this", "this"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &result),
        json!([[
            "object_literal",
            "app.ts:2 {capture() { return () => this; }}"
        ]])
    );
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        unknowns(&fixture, &result)
            .iter()
            .any(|(reason, site)| reason == "external_code" && site == "app.ts:4 outside(arrow)")
    );
}

#[test]
fn staged_method_families_keys_and_super_keep_unknowns_and_setters_stay_refused() {
    for member in [
        "async run() { return this; }",
        "*run() { return this; }",
        "[key]() { return this; }",
        "[\"\\uD800\"]() { return this; }",
        "[\"__proto__\"]() { return this; }",
    ] {
        let text = format!("const key = \"run\";\nconst box = {{{member}}};\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let anchor = if member.starts_with('[') { "[" } else { "run" };
        let result = selected(
            &project,
            at(&fixture, "app.ts", &text, member, anchor),
            Direction::Sources,
        );
        // V4b-2 (rows 3 and 16): async and generator methods are modeled
        // functions; their name selects the field holding the function.
        if !member.starts_with('[') {
            assert_eq!(result.outcome, Outcome::Complete, "{member}: {result:?}");
            assert_eq!(result.results.len(), 1, "{member}: {result:?}");
            assert_eq!(result.results[0].site.kind, "function");
            continue;
        }
        // V3t admits computed method definitions, including __proto__. An
        // unrepresentable key keeps public storage; V4b-2 (row 27): its
        // unknown takes the method's value only, so the field stays
        // `complete` (the heap and located-deferral tests cover its sinks).
        assert_eq!(result.results.len(), 1, "{member}: {result:?}");
        assert_eq!(result.results[0].site.kind, "function");
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        assert!(result.coverage.unknowns.is_empty(), "{result:?}");
    }
    let text = "const box = {run() { return super.toString(); }};\nconst result = box.run();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = sources(&fixture.load(), "result");
    assert!(result.results.is_empty());
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        unknowns(&fixture, &result)
            .iter()
            .any(|(reason, _)| reason == "external_code")
    );
    assert!(!unknowns(&fixture, &result).iter().any(|(reason, site)| reason == "unsupported_semantic_form" && site == "app.ts:1 super"));
    for name in ["run", "[\"run\"]"] {
        let text = format!("const box = {{set {name}(value: any) {{}}}};\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let query = at(&fixture, "app.ts", &text, name, name);
        let error = fixture
            .load()
            .value_flow(request(query, Direction::Sources, true))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
        assert_eq!(
            error.message,
            "a setter has no return value; --returns requires a function, method, getter or class declaration"
        );
    }
}

#[test]
fn library_direct_and_service_agree_on_method_roots_receiver_witnesses_and_partial_exits() {
    for (text, code) in [
        (
            "const box = {run() { return this; }};\nconst result = box.run();\nconst computed = {[\"read\"]() { return this; }};\ncomputed.read();\n",
            0,
        ),
        (
            "const box = {run() { return this; }};\nconst alias = box.run;\nconst result = alias();\nconst computed = {[\"read\"]() { return this; }};\nconst detached = computed.read;\ndetached();\n",
            1,
        ),
    ] {
        let service = Service::modules(&[("app.ts", text)]);
        let project = service.fixture.load();
        let computed_line = if code == 0 { 3 } else { 4 };
        for (selector, query) in [
            (vec!["--name".into(), "box.run".into()], named("box.run")),
            (
                vec!["--at".into(), "app.ts:1:14".into()],
                at(&service.fixture, "app.ts", text, "run()", "run"),
            ),
            (
                vec!["--at".into(), format!("app.ts:{computed_line}:19")],
                at(&service.fixture, "app.ts", text, "[\"read\"]", "["),
            ),
            (
                vec!["--at".into(), format!("app.ts:{computed_line}:26")],
                at(&service.fixture, "app.ts", text, "[\"read\"]", "]"),
            ),
        ] {
            for returns in [false, true] {
                for (direction, flag) in [
                    (Direction::Sources, "--sources"),
                    (Direction::Sinks, "--sinks"),
                ] {
                    let library = serde_json::to_value(
                        project
                            .value_flow(request(query.clone(), direction, returns))
                            .unwrap(),
                    )
                    .unwrap();
                    let expected_code = if library["outcome"] == "complete" {
                        0
                    } else {
                        code
                    };
                    let mut args = vec!["--value-flow", &selector[0], &selector[1], flag];
                    if returns {
                        args.push("--returns");
                    }
                    let text =
                        String::from_utf8(delivered(&service.both(&args), expected_code).stdout)
                            .unwrap();
                    assert!(
                        text.contains(if returns { "of return" } else { "of field" }),
                        "{text}"
                    );
                    args.push("--json");
                    let document: Value = serde_json::from_slice(
                        &delivered(&service.both(&args), expected_code).stdout,
                    )
                    .unwrap();
                    for member in ["outcome", "root", "results", "coverage"] {
                        assert_eq!(document[member], library[member], "{args:?}: {member}");
                    }
                }
            }
        }
        let text = String::from_utf8(
            delivered(
                &service.both(&["--value-flow", "--name", "result", "--sources"]),
                code,
            )
            .stdout,
        )
        .unwrap();
        assert!(text.contains("via receiver at app.ts:"), "{text}");
        if code == 0 {
            let text = String::from_utf8(
                delivered(
                    &service.both(&["--value-flow", "--name", "box", "--sinks"]),
                    0,
                )
                .stdout,
            )
            .unwrap();
            assert!(
                text.contains("this") && text.contains("via receiver at app.ts:2:16"),
                "{text}"
            );
        }
    }
}
