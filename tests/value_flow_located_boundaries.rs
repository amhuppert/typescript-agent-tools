//! Capability F Part V, V4a: located boundaries. V4a1 changes how escape is
//! represented (chained hubs, unknown markers keyed by hub and reason, the
//! search marker guard) and keeps every answer. These cases pin the answers
//! of the generated scaling shapes L10 and L11 at one size and the guard's
//! `identity` case; their linear solver work is asserted in
//! `src/project/semantic/value_flow/solve.rs`.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use typescript_parser::value_flow::{Direction, Outcome};

/// `count` distinct external functions, each called once with `argument`.
fn externals(count: usize) -> (String, String) {
    let mut declarations = String::from("export {};\n");
    let mut calls = String::new();
    for index in 0..count {
        declarations.push_str(&format!(
            "declare function x{index}(value: unknown): void;\n"
        ));
        calls.push_str(&format!("x{index}(ARGUMENT);\n"));
    }
    (declarations, calls)
}

/// Each external call `x{i}(argument)` as a located `external_code` unknown.
fn calls_reported(
    fixture: &support::Fixture,
    result: &typescript_parser::value_flow::ValueFlowResult,
    text: &str,
    argument: &str,
    count: usize,
) {
    let reported = unknowns(fixture, result);
    for index in 0..count {
        let call = format!("x{index}({argument})");
        let line = text
            .lines()
            .position(|line| line == format!("{call};"))
            .unwrap()
            + 1;
        let expected = (
            "external_code".to_string(),
            format!("main.ts:{line} {call}"),
        );
        assert!(reported.contains(&expected), "{expected:?} in {reported:?}");
    }
}

#[test]
fn the_deepest_field_of_a_chain_escaping_at_many_calls_reports_every_call() {
    // Shape L10 at one size: a chain of four objects whose root is passed to
    // three external calls. Every object of the chain is held, through its
    // holders, by the root, so the deepest field's sources reach each call.
    let (declarations, calls) = externals(3);
    let text = format!(
        "{declarations}const o3 = {{ leaf: 0 }};\nconst o2 = {{ next: o3 }};\nconst o1 = {{ next: o2 }};\nconst o0 = {{ next: o1 }};\n{}",
        calls.replace("ARGUMENT", "o0")
    );
    let fixture = support::project(&[("main.ts", &text)]);
    let project = fixture.load();
    let result = selected(&project, named("leaf"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        serde_json::json!([["literal", "main.ts:5 0"]])
    );
    calls_reported(&fixture, &result, &text, "o0", 3);
}

#[test]
fn each_method_of_a_container_escaping_at_many_calls_reports_every_call() {
    // Shape L11 at one size: one container with two object-valued fields,
    // each holding a method, passed to three external calls. Each method is
    // entered through its own hubs, so its parameter reaches every call.
    let (declarations, calls) = externals(3);
    let text = format!(
        "{declarations}const container = {{\n  f0: {{ m(p0: unknown) {{ return p0; }} }},\n  f1: {{ m(p1: unknown) {{ return p1; }} }},\n}};\n{}",
        calls.replace("ARGUMENT", "container")
    );
    let fixture = support::project(&[("main.ts", &text)]);
    let project = fixture.load();
    for parameter in ["p0", "p1"] {
        let query = at(
            &fixture,
            "main.ts",
            &text,
            &format!("m({parameter}"),
            parameter,
        );
        let result = selected(&project, query, Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(result.results.is_empty(), "{result:?}");
        calls_reported(&fixture, &result, &text, "container", 3);
    }
}

#[test]
fn a_marked_root_keeps_its_answer_under_the_guard_in_both_directions() {
    // Both calls contribute to the solved parameter. Pairing lets a return
    // that parameter's object without the external unknown of b. The guard
    // still finds the marker's source in the unpaired graph.
    let text = "export {};\ndeclare function external(): object;\nfunction identity(v: object): object { return v; }\nconst a = identity({});\nconst b = identity(external());\n";
    let fixture = support::project(&[("main.ts", text)]);
    let project = fixture.load();
    let call = (
        "external_code".to_string(),
        "main.ts:5 external()".to_string(),
    );

    let result = selected(&project, named("a"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        serde_json::json!([["object_literal", "main.ts:4 {}"]])
    );
    assert!(result.coverage.unknowns.is_empty());

    let result = selected(&project, named("b"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial);
    assert_eq!(unknowns(&fixture, &result), std::slice::from_ref(&call));
    assert_eq!(
        steps(&fixture, &result.coverage.unknowns[0].path),
        serde_json::json!([
            ["escape", "main.ts:5 external()"],
            ["argument", 1, "main.ts:5 identity(external())"],
            ["return", "main.ts:3 return v;"],
            ["initialize", "main.ts:5 b = identity(external())"]
        ])
    );

    let parameter = at(&fixture, "main.ts", text, "identity(v", "v");
    let result = selected(&project, parameter.clone(), Direction::Sources);
    assert_eq!(unknowns(&fixture, &result), std::slice::from_ref(&call));
    let result = selected(&project, parameter, Direction::Sinks);
    // V4a2: the call's value is an entry only (R5), so no slot holding it
    // is an exit; the parameter's flow reaches no external code.
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        serde_json::json!([
            [
                "return",
                "main.ts:3 function identity(v: object): object { return v; }"
            ],
            ["variable", "main.ts:4 a"],
            ["variable", "main.ts:5 b"]
        ])
    );
    assert!(unknowns(&fixture, &result).is_empty());
}

/// Every query's unknowns, as sorted (reason, `FILE:LINE TEXT`) pairs, must
/// equal `expected` in both directions. The expectations are V4a1's
/// pre-change answers (`.cc/temp/v4a1/baseline-tsparse`), which V4a1 kept;
/// where V4a2 removes a relation, the test names it.
fn same_unknowns(text: &str, queries: &[(&str, Direction)], expected: &[(&str, &str)]) {
    let fixture = support::project(&[("main.ts", text)]);
    let project = fixture.load();
    let mut expected: Vec<_> = expected
        .iter()
        .map(|(reason, location)| (reason.to_string(), location.to_string()))
        .collect();
    expected.sort();
    for &(name, direction) in queries {
        let result = selected(&project, named(name), direction);
        let mut reported = unknowns(&fixture, &result);
        reported.sort();
        assert_eq!(reported, expected, "{name} {direction:?}");
    }
}

#[test]
fn a_held_object_returned_by_a_callback_stored_into_an_uncalled_exports_parameter_escapes_at_the_store()
 {
    // V4b-4 (row 18): the non-literal `import()` that made the effect
    // envelope here is an unknown at its call, which `independent` does not
    // reach; nor does the callback stored through the uncalled export's
    // parameter, which escapes at the store only (row 13). Narrower: the
    // envelope's unknowns are gone.
    same_unknowns(
        "let spec: any; const deferred = import(spec);\nexport function install(target: any) {\n  target.cb = () => ({ value: 1 });\n}\nconst independent = 0;\n",
        &[
            ("independent", Direction::Sources),
            ("independent", Direction::Sinks),
        ],
        &[],
    );
}

#[test]
fn an_object_returned_by_a_function_escaping_into_a_non_effect_unknown_escapes_by_the_ordinary_rule()
 {
    // Top-level `this` is an unsupported unknown, not an effect. V4b (R15,
    // row 13): the function escapes at the store into it, and its returned
    // object escapes by the ordinary rule, starting no effect envelope.
    same_unknowns(
        "export {};\nthis.handler = function () { return { a: 1 }; };\nconst other = { p: 2 };\nconst r = other.p;\n",
        &[
            ("r", Direction::Sources),
            ("r", Direction::Sinks),
            ("other", Direction::Sinks),
        ],
        &[],
    );
    // V4b-4 (row 18): beside a non-literal `import()`, now an unknown at its
    // call, the arrow stored into the built-in member read's value escapes
    // at the store only (row 13), and the unrelated read reaches neither.
    // Narrower: the envelope's unknowns are gone.
    same_unknowns(
        "export {};\nlet spec: any; import(spec);\nconst o = { a: 1 };\no.toString.cb = () => ({ x: 1 });\nconst other = { p: 2 };\nconst r = other.p;\n",
        &[("r", Direction::Sources), ("other", Direction::Sinks)],
        &[],
    );
}

#[test]
fn a_value_retained_through_a_non_boundary_unknown_is_no_exit_of_its_aliases() {
    // `held` escapes into the built-in member read's unknown, which is not a
    // boundary: aliases of its fields are not exits at that read. V4a1's
    // answer reported the store, which R8 joined to the read `held.g`;
    // V4a2 removes R8, and `x` flows nowhere.
    same_unknowns(
        "export {};\nconst o = { a: 1 };\nconst m = o.toString;\nconst held: any = { f: { z: 1 } };\nm.keep = held;\nconst x = held.g;\n",
        &[("x", Direction::Sinks)],
        &[],
    );
}

#[test]
fn a_method_escaping_through_its_holder_registers_the_unknown_as_a_boundary() {
    // `fn` reaches the built-in member read's unknown through `held`; its
    // entry there makes that unknown a boundary, which unrelated public
    // property reads consumed through R8 in V4a1's answer. V4a2 removes R8:
    // the unrelated read is complete in both directions.
    same_unknowns(
        "export {};\nconst o = { a: 1 };\nconst m = o.toString;\nconst held: any = { fn() { return 1; } };\nm.keep = held;\nconst other = { p: 2 };\nconst r = other.p;\n",
        &[
            ("r", Direction::Sources),
            ("r", Direction::Sinks),
            ("other", Direction::Sinks),
        ],
        &[],
    );
}

#[test]
fn a_store_through_an_escaped_callbacks_parameter_escapes_at_the_store_only() {
    // V4b-4 (row 18): with the non-literal `import()` an unknown at its call,
    // the arrow escaping into the built-in read's unknown and its store
    // `p.slot = {}` (which sends the object out at the store, row 13) are
    // unrelated to `independent`. Narrower: the envelope's unknowns are gone.
    same_unknowns(
        "export {};\nlet spec: any; const deferred = import(spec);\nconst base = {};\nconst m = base.toString;\n(m as any).keep = (p: any) => { p.slot = {}; };\nconst independent = 0;\n",
        &[
            ("independent", Direction::Sources),
            ("independent", Direction::Sinks),
        ],
        &[],
    );
}

#[test]
fn a_store_through_a_receiver_that_joins_later_escapes_at_the_store_only() {
    // `returned` is stored through `receiver`, which first holds the arrow's
    // parameter; the uncalled export's entry later makes `later` escape, and
    // `receiver` takes its parameter too. V4b (row 13): the stored value
    // escapes at the store whatever the receiver holds. V4b-4 (row 18): the
    // non-literal `import()` is an unknown at its call, so no envelope joins
    // `independent` to these stores. Narrower: the envelope's unknowns are
    // gone.
    same_unknowns(
        "export {};\nlet spec: any; const deferred = import(spec);\nconst base = {};\nconst m = base.toString;\nlet receiver: any;\n(m as any).keep = (p: any) => { receiver = p; };\nconst returned = () => ({});\nreceiver.slot = returned;\nfunction later(q: any) { receiver = q; }\nexport function install(target: any) { target.cb = later; }\nconst independent = 0;\n",
        &[
            ("independent", Direction::Sources),
            ("independent", Direction::Sinks),
        ],
        &[],
    );
}

/// Outcome, origins and sorted unknowns of `--sources` or `--sinks` of the
/// binding `name` in a one-file project `text`.
fn flow(
    text: &str,
    query: &dyn Fn(&support::Fixture) -> typescript_parser::types::TypeQuery,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let fixture = support::project(&[("main.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, query(&fixture), direction);
    let mut reported = unknowns(&fixture, &result);
    reported.sort();
    (result.outcome, origins(&fixture, &result), reported)
}
fn of(name: &'static str) -> impl Fn(&support::Fixture) -> typescript_parser::types::TypeQuery {
    move |_| named(name)
}
fn external(location: &str) -> (String, String) {
    ("external_code".to_string(), location.to_string())
}

#[test]
fn a_script_global_binding_has_one_unknown_at_its_declaration() {
    // R4: another script in the realm may read or replace a script's
    // global bindings (P16). That is one unknown at each binding's
    // declaration, never an exchange with every external call. A mutable
    // binding's unknown is both an entry and an exit; an immutable one's
    // only an exit.
    let text = "declare function ext(v: unknown): void;\nvar shared = { a: 1 };\nconst fixed = { b: 2 };\next(0);\nconst r = shared;\n";
    let (outcome, found, reported) = flow(text, &of("r"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { a: 1 }"]])
    );
    assert_eq!(reported, [external("main.ts:2 shared")]);
    let (_, _, reported) = flow(text, &of("shared"), Direction::Sinks);
    assert_eq!(
        reported,
        [external("main.ts:2 shared"), external("main.ts:5 r")]
    );
    // The immutable binding is only an exit: its sources are its literal.
    let (outcome, _, reported) = flow(text, &of("fixed"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (_, _, reported) = flow(text, &of("fixed"), Direction::Sinks);
    assert_eq!(reported, [external("main.ts:3 fixed")]);
    // In a module the same bindings are not shared.
    let module = format!("export {{}};\n{text}");
    for (name, direction) in [("r", Direction::Sources), ("shared", Direction::Sinks)] {
        let (outcome, _, reported) = flow(&module, &of(name), direction);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
    }
}

#[test]
fn each_use_of_a_binding_without_an_examined_definition_has_its_own_unknown() {
    // R16 (family row 32): a read receives its own unknown and what project
    // writes store in the binding; a write escapes at its own site. One
    // use's unknown never reaches another use.
    let text = "export {};\ndeclare let external: object;\nconst first = external;\nconst second = external;\nconst value = { a: 1 };\nexternal = value;\n";
    let (outcome, found, reported) = flow(text, &of("first"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:5 { a: 1 }"]])
    );
    assert_eq!(reported, [external("main.ts:3 external")]);
    let (_, _, reported) = flow(text, &of("second"), Direction::Sources);
    assert_eq!(reported, [external("main.ts:4 external")]);
    // The written value reaches both reads and escapes at the write only.
    let (outcome, found, reported) = flow(text, &of("value"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([
            ["variable", "main.ts:2 external"],
            ["variable", "main.ts:3 first"],
            ["variable", "main.ts:4 second"]
        ])
    );
    assert_eq!(reported, [external("main.ts:6 external = value")]);
}

#[test]
fn a_retained_value_is_reported_at_its_own_escape_site_only() {
    // R5: external code may hold a value from the call it was passed to on;
    // a later external call is covered by that site. A retained callback is
    // entered there, so its body's write to `saved` is found.
    let text = "export {};\ndeclare function retain(v: unknown): void;\ndeclare function invoke(): void;\nlet saved: object = {};\nretain((input: object) => { saved = input; });\nconst box = { v: 1 };\nretain(box);\ninvoke();\nconst seen = saved;\n";
    let (outcome, found, reported) = flow(text, &of("seen"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:4 {}"]])
    );
    assert_eq!(
        reported,
        [external(
            "main.ts:5 retain((input: object) => { saved = input; })"
        )]
    );
    let (_, _, reported) = flow(text, &of("box"), Direction::Sinks);
    assert_eq!(reported, [external("main.ts:7 retain(box)")]);
    // A call's value is an entry only: slots holding it are no exits.
    let text =
        "export {};\ndeclare function make(): object;\nconst made = make();\nconst alias = made;\n";
    let (outcome, found, reported) = flow(text, &of("made"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["variable", "main.ts:4 alias"]]));
    // The read of `make` has its own unknown, which reaches the callee only.
    let (_, _, reported) = flow(text, &of("alias"), Direction::Sources);
    assert_eq!(reported, [external("main.ts:3 make()")]);
}

#[test]
fn iteration_membership_and_reads_of_unescaped_objects_are_not_external_entries() {
    // R6, R7, R8: with built-ins unmodified, an external call cannot reach
    // an array's iterator, an `in` test or a property read of objects that
    // never reached external code.
    let text = "export {};\ndeclare function ext(v: unknown): void;\nconst item = { a: 1 };\nconst items = [item];\nconst o = { a: 2 };\next(0);\nfunction take(...xs: object[]) { return xs[0]; }\nconst got = take(...items);\nconst has = \"a\" in o;\nconst r = o.a;\n";
    let (outcome, found, reported) = flow(text, &of("got"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:3 { a: 1 }"]])
    );
    let (outcome, found, reported) = flow(text, &of("has"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["computed", "main.ts:9 \"a\" in o"]])
    );
    let (outcome, found, reported) = flow(text, &of("r"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["literal", "main.ts:5 2"]]));
    for name in ["items", "o", "has"] {
        let (outcome, _, reported) = flow(text, &of(name), Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
    }
}

#[test]
fn an_escaped_function_reaches_its_captures_through_its_body_only() {
    // R9: an escaped function's captured bindings take external values only
    // through the body's writes.
    let text = "export {};\ndeclare function ext(v: unknown): void;\nlet read = { a: 1 };\nlet written = { b: 2 };\next(() => read);\next((v: object) => { written = v; });\nconst r = read;\nconst w = written;\n";
    let (outcome, _, reported) = flow(text, &of("r"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, _, reported) = flow(text, &of("w"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [external("main.ts:6 ext((v: object) => { written = v; })")]
    );
    // The read capture's value leaves through the arrow's return.
    let (_, _, reported) = flow(text, &of("read"), Direction::Sinks);
    assert_eq!(reported, [external("main.ts:5 ext(() => read)")]);
}

/// The configured library, for `Symbol` and its well-known symbols.
const LIB: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#;
/// `flow` over a module that sees the configured library.
fn flow_lib(
    text: &str,
    name: &'static str,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named(name), direction);
    let mut reported = unknowns(&fixture, &result);
    reported.sort();
    (result.outcome, origins(&fixture, &result), reported)
}
fn unsupported(location: &str) -> (String, String) {
    (
        "unsupported_semantic_form".to_string(),
        location.to_string(),
    )
}

#[test]
fn a_lookup_through_an_escaped_prototype_sends_the_receiver_out_at_the_operation() {
    // R8a (P5): external code may install a getter on a prototype that
    // reached it; the getter then receives an instance that was never
    // passed. The read sends the receiver to one unknown at the read, and
    // its value takes that unknown. A class whose prototype never escaped
    // keeps its reads complete.
    let text = "export {};\ndeclare function inspect(v: unknown): void;\nclass Shape { area() { return 1; } }\ninspect(Shape.prototype);\nconst second = new Shape();\nconst r = second.area;\nclass Other { m() { return 2; } }\nconst third = new Other();\nconst r2 = third.m;\n";
    let (outcome, _, reported) = flow(text, &of("second"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:6 second.area")]);
    let (_, found, reported) = flow(text, &of("r"), Direction::Sources);
    assert_eq!(
        found,
        serde_json::json!([["function", "main.ts:3 area() { return 1; }"]])
    );
    assert_eq!(
        reported,
        [
            external("main.ts:4 inspect(Shape.prototype)"),
            external("main.ts:6 second.area")
        ]
    );
    for (name, direction) in [("third", Direction::Sinks), ("r2", Direction::Sources)] {
        let (outcome, _, reported) = flow(text, &of(name), direction);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
    }
}

#[test]
fn a_key_escapes_where_its_lookup_may_reach_external_code() {
    // Row 36 (P17): a get or an `in` whose lookup visits an escaped origin
    // may reach a Proxy trap that external code installed as its prototype;
    // the trap receives the key. A lookup of a never-escaped
    // object hands its key to nobody.
    let text = "export {};\ndeclare function inspect(v: unknown): void;\nclass Shape { area() { return 1; } }\ninspect(Shape.prototype);\nconst inst = new Shape();\nconst sym = Symbol.toStringTag;\nconst word = \"probe\";\nconst viaGet = (inst as any)[sym];\nconst viaIn = word in inst;\nconst local = { a: 1 };\nconst quiet = (local as any)[sym];\nconst quieter = word in local;\n";
    let (outcome, _, reported) = flow_lib(text, "sym", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:8 (inst as any)[sym]")]);
    let (_, _, reported) = flow_lib(text, "word", Direction::Sinks);
    assert_eq!(reported, [external("main.ts:9 word in inst")]);
    let without = text.replace("inspect(Shape.prototype);", "");
    for name in ["sym", "word"] {
        let (outcome, _, reported) = flow_lib(&without, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
    }
}

#[test]
fn an_escaped_objects_keys_escape_with_it() {
    // Row 37 (P29): `Object.getOwnPropertySymbols` hands external code the
    // symbols an escaped object holds as keys, whether defined by a
    // computed member or stored later; once `later` escaped, the store's
    // lookup visits it and hands the key to a possible trap as well.
    let text = "export {};\ndeclare function inspect(v: unknown): void;\nconst sym = Symbol.toStringTag;\nconst held = { [sym]: 0 };\nconst later: any = {};\nlater[sym] = 1;\ninspect(held);\ninspect(later);\n";
    let (outcome, _, reported) = flow_lib(text, "sym", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:6 later[sym] = 1"),
            external("main.ts:7 inspect(held)"),
            external("main.ts:8 inspect(later)")
        ]
    );
    let quiet = "export {};\nconst sym = Symbol.toStringTag;\nconst held = { [sym]: 0 };\n";
    let (outcome, _, reported) = flow_lib(quiet, "sym", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}

#[test]
fn an_own_iterator_makes_an_argument_spread_a_deferral() {
    // Rows 6 and 8 (P18): an own `Symbol.iterator` on a spread array is
    // project code that replaces the standard protocol, so the spread is a
    // deferral: the array escapes there and the yields take its unknown.
    // (The array reaching an unsupported unknown escapes by the ordinary
    // rule, R15, since V4b-1.)
    let text = "export {};\nfunction take(...xs: unknown[]) { return xs[0]; }\nconst payload = { p: 1 };\nconst list: any[] = [];\nlist[Symbol.iterator] = () => ({ next: () => ({ value: payload, done: false }) });\nconst got = take(...list);\n";
    let (outcome, found, reported) = flow_lib(text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert!(
        reported.contains(&unsupported("main.ts:6 ...list")),
        "{reported:?}"
    );
    let (_, _, reported) = flow_lib(text, "list", Direction::Sinks);
    assert!(
        reported.contains(&unsupported("main.ts:6 ...list")),
        "{reported:?}"
    );
    // Without the own iterator, the standard protocol yields the elements.
    let plain = "export {};\nfunction take(...xs: unknown[]) { return xs[0]; }\nconst payload = { p: 1 };\nconst plain = [payload];\nconst kept = take(...plain);\n";
    let (outcome, found, reported) = flow_lib(plain, "kept", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:3 { p: 1 }"]])
    );
    let (outcome, _, reported) = flow_lib(plain, "plain", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}

#[test]
fn an_escaped_array_spread_is_a_deferral_and_an_index_filled_one_is_not() {
    // Rows 8 (P30, P39): external code may give an escaped array an own
    // iterator or another prototype, so its spread is a deferral. An index
    // filled by a counter has only numeric possible keys (row 38): it is no
    // prototype store and installs no iterator, so it spreads its elements.
    let text = "export {};\ndeclare function inspect(v: unknown): void;\nfunction take(...xs: unknown[]) { return xs[0]; }\nconst row = { r: 1 };\nconst shared: unknown[] = [row];\ninspect(shared);\nconst got = take(...shared);\nconst rows: unknown[] = [];\nlet i = 0;\nrows[i] = row;\ni++;\nfunction fill(...xs: unknown[]) { return xs[0]; }\nconst filled = fill(...rows);\n";
    let (outcome, found, reported) = flow_lib(text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:4 { r: 1 }"]])
    );
    assert_eq!(
        reported,
        [
            external("main.ts:6 inspect(shared)"),
            external("main.ts:7 ...shared")
        ]
    );
    let (_, _, reported) = flow_lib(text, "shared", Direction::Sinks);
    assert_eq!(
        reported,
        [
            external("main.ts:6 inspect(shared)"),
            external("main.ts:7 ...shared")
        ]
    );
    let (outcome, found, reported) = flow_lib(text, "filled", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:4 { r: 1 }"]])
    );
    let (outcome, _, reported) = flow_lib(text, "rows", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}

#[test]
fn an_object_key_that_may_name_the_iterator_makes_the_spread_a_deferral() {
    // P34: the key's `Symbol.toPrimitive` hook, defined after the store,
    // returns `Symbol.iterator`, so the store may install an iterator and
    // the spread is a deferral. (Its built-in `toString` may return any
    // string, `__proto__` included, so the store may also reach the
    // `__proto__` setter, which stays an effect until V4b.)
    let text = "export {};\nfunction take(...xs: unknown[]) { return xs[0]; }\nconst iterKey: any = {};\nconst list: any[] = [];\nlist[iterKey] = () => ({ next: () => ({ done: true }) });\niterKey[Symbol.toPrimitive] = () => Symbol.iterator;\nconst got = take(...list);\n";
    let (outcome, _, reported) = flow_lib(text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported.contains(&unsupported("main.ts:7 ...list")),
        "{reported:?}"
    );
    let (_, _, reported) = flow_lib(text, "list", Direction::Sinks);
    assert!(
        reported.contains(&unsupported("main.ts:7 ...list")),
        "{reported:?}"
    );
}

#[test]
fn the_standard_proto_getter_reads_prototype_links() {
    // Rows 14 and 35 (P25): `first.__proto__` is the object `F.prototype`
    // holds, so a store through it reaches another instance's read;
    // `Der.__proto__` is `Base`. Neither read is external code.
    let text = "export {};\nclass F {}\nconst first = new F();\nconst other = new F();\nconst v = { tag: 1 };\n(first as any).__proto__.k = v;\nconst seen = (other as any).k;\nconst proto = (first as any).__proto__;\nclass Base {}\nclass Der extends Base {}\nconst parent = (Der as any).__proto__;\n";
    let (outcome, found, reported) = flow(text, &of("seen"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:5 { tag: 1 }"]])
    );
    let (outcome, found, reported) = flow(text, &of("proto"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["prototype", "main.ts:2 class F {}"]])
    );
    let (outcome, found, reported) = flow(text, &of("parent"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["class", "main.ts:9 class Base {}"]])
    );
    let (outcome, _, reported) = flow(text, &of("v"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    // A plain object's prototype is the built-in Object.prototype: an
    // external value at the read.
    let plain = "export {};\nconst o = { a: 1 };\nconst p = (o as any).__proto__;\n";
    let (outcome, found, reported) = flow(plain, &of("p"), Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [external("main.ts:3 (o as any).__proto__")]);
}

#[test]
fn a_dynamic_key_that_may_be_proto_takes_the_getter_branch() {
    // P32 and P38 (row 38): a dynamic read whose possible keys include
    // `__proto__`, whether from a string literal or a tagged template's
    // piece, also yields the receiver's prototype links; one whose keys
    // cannot be `__proto__` does not.
    let text = "export {};\nclass F {}\nconst inst = new F();\nfunction get(o: any, k: string) { return o[k]; }\nconst viaGet = get(inst, \"__proto__\");\nconst other = get(inst, \"x\");\nfunction first(parts: any) { return parts[0]; }\nconst key = first`__proto__`;\nconst viaTag = (inst as any)[key];\nfunction pick(o: any, k: string) { return o[k]; }\nconst a = pick(inst, \"x\");\nconst b = pick(inst, \"y\");\n";
    let prototype = serde_json::json!(["prototype", "main.ts:2 class F {}"]);
    for name in ["viaGet", "viaTag"] {
        let (_, found, _) = flow(text, &of(name), Direction::Sources);
        assert!(
            found.as_array().unwrap().contains(&prototype),
            "{name}: {found}"
        );
    }
    let (_, found, _) = flow(text, &of("a"), Direction::Sources);
    assert!(!found.as_array().unwrap().contains(&prototype), "{found}");
}

#[test]
fn a_definition_that_may_be_deleted_does_not_stop_a_store() {
    // P37 (guaranteed presence): OrdinarySet stops at an own definition only
    // when it is guaranteed present. A deleted own `__proto__` lets the
    // store reach the standard setter, which stores the prototype links
    // (V4b, row 14), so a read finds the inherited field; a deleted method
    // lets it reach the inherited setter.
    let deleted = "export {};\nconst prototype = { inherited: 1 };\nconst object: any = { [\"__proto__\"]: 0 };\ndelete object.__proto__;\nobject.__proto__ = prototype;\nconst read = object.inherited;\n";
    let (outcome, found, reported) = flow(deleted, &of("read"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["literal", "main.ts:2 1"]]));
    let (outcome, _, reported) = flow(deleted, &of("prototype"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let kept = deleted.replace("delete object.__proto__;\n", "");
    let (outcome, found, reported) = flow(&kept, &of("read"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([]));

    let deleted = "export {};\nlet seen: unknown;\nclass Base { set x(v: unknown) { seen = v; } }\nclass Derived extends Base { x() { return 0; } }\ndelete (Derived.prototype as any).x;\nconst d: any = new Derived();\nconst payload = { p: 1 };\nd.x = payload;\nconst observed = seen;\n";
    let (outcome, found, reported) = flow(deleted, &of("observed"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:7 { p: 1 }"]])
    );
    let (_, found, _) = flow(deleted, &of("payload"), Direction::Sinks);
    assert!(
        found
            .as_array()
            .unwrap()
            .contains(&serde_json::json!(["variable", "main.ts:9 observed"])),
        "{found}"
    );
    let kept = deleted.replace("delete (Derived.prototype as any).x;\n", "");
    let (outcome, found, reported) = flow(&kept, &of("observed"), Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([]));
}

#[test]
fn a_symbol_key_escapes_at_in_but_the_receiver_does_not() {
    // P17 (row 36) at `in`: HasProperty through an escaped prototype may
    // reach a Proxy `has` trap, which receives the target and the symbol
    // key, never the original receiver (R7).
    let text = "export {};\ndeclare function inspect(v: unknown): void;\nclass Shape {}\ninspect(Shape.prototype);\nconst inst = new Shape();\nconst sym = Symbol.toStringTag;\nconst has = sym in inst;\n";
    let (outcome, _, reported) = flow_lib(text, "sym", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:7 sym in inst")]);
    let (outcome, _, reported) = flow_lib(text, "inst", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, _, reported) = flow_lib(text, "has", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let quiet = text.replace("inspect(Shape.prototype);", "");
    let (outcome, _, reported) = flow_lib(&quiet, "sym", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}

#[test]
fn an_object_key_whose_hook_returns_proto_reads_the_prototype() {
    // P34 (row 38): the key's `Symbol.toPrimitive`, defined after the read,
    // returns "__proto__", so the dynamic read also takes the standard
    // getter and yields the instance's prototype. A string key that cannot
    // spell `__proto__` does not.
    let text = "export {};\nclass F {}\nconst inst = new F();\nconst hookKey: any = {};\nconst proto = (inst as any)[hookKey];\nhookKey[Symbol.toPrimitive] = () => \"__proto__\";\nlet word = \"a\";\nword = \"b\";\nconst plain = (inst as any)[word];\n";
    let prototype = serde_json::json!(["prototype", "main.ts:2 class F {}"]);
    let (_, found, _) = flow_lib(text, "proto", Direction::Sources);
    assert!(found.as_array().unwrap().contains(&prototype), "{found}");
    let (_, found, _) = flow_lib(text, "plain", Direction::Sources);
    assert!(!found.as_array().unwrap().contains(&prototype), "{found}");
}

#[test]
fn a_conversion_hooks_returned_key_escapes_at_the_external_element_read() {
    // Row 36: the trap gets the converted string. Implicit conversion
    // calls can also report a boundary at `key` with either receiver.
    let text = "export {};\ndeclare const receiver: any;\nconst key: any = { [Symbol.toPrimitive]() { return \"converted-probe\"; } };\nconst read = receiver[key];\n";
    let local = text.replace("declare const receiver: any;", "const receiver: any = {};");
    let literal = "\"converted-probe\"";
    let trap = external("main.ts:4 receiver[key]");
    for (source, reaches_trap) in [(text, true), (local.as_str(), false)] {
        let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", source)]);
        let project = fixture.load();
        let query = at(&fixture, "main.ts", source, literal, literal);
        let result = selected(&project, query, Direction::Sinks);
        assert_eq!(
            unknowns(&fixture, &result).contains(&trap),
            reaches_trap,
            "{result:?}"
        );
        // Forwarding the raw object could expose the same return via
        // its stored hook, so also rule out that path to the trap.
        let raw = selected(&project, named("key"), Direction::Sinks);
        assert!(!unknowns(&fixture, &raw).contains(&trap), "{raw:?}");
    }
}

#[test]
fn a_literal_computed_key_is_one_of_its_owners_keys() {
    // Row 37: `{ ["secret"]: 0 }` evaluates its key operand; external code
    // given `box` may enumerate it (`Object.keys`) and hand it to the
    // callback. Row 36: a literal element key reaches a possible trap of an
    // external receiver.
    let text = "export {};\ndeclare function inspect(o: object, cb: (s: string) => void): void;\ndeclare const external: any;\nlet seen: unknown;\nconst box = { [\"secret\"]: 0 };\ninspect(box, s => { seen = s; });\nconst read = external[\"probe\"];\nconst kept = { [\"quiet\"]: 1 };\n";
    let fixture = support::project(&[("main.ts", text)]);
    let project = fixture.load();
    let literal = |needle: &str| at(&fixture, "main.ts", text, needle, needle);
    let result = selected(&project, literal("\"secret\""), Direction::Sinks);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert!(
        unknowns(&fixture, &result)
            .contains(&external("main.ts:6 inspect(box, s => { seen = s; })")),
        "{result:?}"
    );
    let result = selected(&project, literal("\"probe\""), Direction::Sinks);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert!(
        unknowns(&fixture, &result).contains(&external("main.ts:7 external[\"probe\"]")),
        "{result:?}"
    );
    let result = selected(&project, literal("\"quiet\""), Direction::Sinks);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
}

#[test]
fn a_super_store_records_its_key_on_the_actual_receiver() {
    // Row 37: `super[key] = 0` looks the key up from the home object's
    // prototype, but OrdinarySet creates the property on the actual receiver
    // `box`. External code given `box` may enumerate that key and hand it to
    // the callback, for an exact and for a dynamic key. A never-escaped
    // receiver hands its keys to nobody.
    let exact = "export {};\ndeclare function inspect(o: object, cb: (k: string) => void): void;\nconst key = \"secret\";\nconst box = { put() { super[key] = 0; } };\nbox.put();\nlet seen: unknown;\ninspect(box, k => { seen = k; });\n";
    // A computed numeric key cannot spell `__proto__`, so the store reaches
    // no setter effect (row 38).
    let dynamic = exact.replace("const key = \"secret\";", "let key = 1; key = key * 2;");
    for text in [exact.to_owned(), dynamic] {
        let (outcome, _, reported) = flow(&text, &of("key"), Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{text}");
        assert!(
            reported.contains(&external("main.ts:7 inspect(box, k => { seen = k; })")),
            "{text}: {reported:?}"
        );
        // `box` never escapes when another object is passed instead.
        let quiet = text.replace("inspect(box,", "inspect({},");
        let (outcome, _, reported) = flow(&quiet, &of("key"), Direction::Sinks);
        assert!(
            !reported.iter().any(|(_, at)| at.starts_with("main.ts:7 ")),
            "{quiet}: {reported:?}"
        );
        // The exact key has no conversion of its own.
        if text == exact {
            assert_eq!(outcome, Outcome::Complete, "{quiet}: {reported:?}");
        }
    }
}

#[test]
fn a_super_store_on_an_external_receiver_hands_its_key_to_a_trap() {
    // Row 36: an escaped method may run with a Proxy as `this`. Its
    // `super[key] = 0` looks the key up from the home object's prototype,
    // but OrdinarySet then defines the property on that receiver, whose
    // defineProperty trap receives the key, for an exact and for a dynamic
    // key.
    let exact = "export {};\ndeclare function invoke(f: () => void, cb: (k: string) => void): void;\nconst key = \"secret\";\nconst home = { put() { super[key] = 0; } };\nlet seen: unknown;\ninvoke(home.put, k => { seen = k; });\n";
    let dynamic = exact.replace("const key = \"secret\";", "let key = 1; key = key * 2;");
    for text in [exact.to_owned(), dynamic] {
        let (outcome, _, reported) = flow(&text, &of("key"), Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{text}");
        assert!(
            reported.contains(&external("main.ts:4 super[key] = 0")),
            "{text}: {reported:?}"
        );
    }
    // A method called only on its known home keeps its receiver known. (With
    // the dynamic key, the unknown-key store's value may be read at
    // `home.put`, which makes that call a boundary whose unknown reaches
    // `this`; the exact key has no such store.)
    let quiet = exact.replace("invoke(home.put,", "home.put();\ninvoke(() => {},");
    let (outcome, _, reported) = flow(&quiet, &of("key"), Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{quiet}: {reported:?}");
}

#[test]
fn a_field_read_of_an_escaped_object_reports_every_escape_site() {
    // Shape L2 at one size: one object escaping at three calls, a field read.
    let (declarations, calls) = externals(3);
    let text = format!(
        "{declarations}const o = {{ f0: 0, f1: 1 }};\n{}const r = o.f1;\n",
        calls.replace("ARGUMENT", "o")
    );
    let fixture = support::project(&[("main.ts", &text)]);
    let project = fixture.load();
    let result = selected(&project, named("r"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    calls_reported(&fixture, &result, &text, "o", 3);
}

#[test]
fn a_retained_callback_parameter_reports_only_its_own_escape_site() {
    // Shape L3 at one size: three callbacks, each retained at its own
    // external call, then two later external calls.
    let (declarations, _) = externals(5);
    let text = format!(
        "{declarations}x0((p0: unknown) => p0);\nx1((p1: unknown) => p1);\nx2((p2: unknown) => p2);\nx3(0);\nx4(0);\n"
    );
    let fixture = support::project(&[("main.ts", &text)]);
    let project = fixture.load();
    for index in 0..3 {
        let parameter = format!("p{index}");
        let query = at(
            &fixture,
            "main.ts",
            &text,
            &format!("(p{index}:"),
            &parameter,
        );
        let result = selected(&project, query, Direction::Sources);
        let line = 7 + index;
        assert_eq!(
            unknowns(&fixture, &result),
            [external(&format!(
                "main.ts:{line} x{index}((p{index}: unknown) => p{index})"
            ))],
            "{result:?}"
        );
    }
}
