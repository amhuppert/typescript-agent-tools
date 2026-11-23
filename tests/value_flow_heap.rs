//! Plain-object data fields (plan V3b). Expected answers are derived from
//! ECMA-262 property, assignment and call semantics and design Part V's
//! `(allocating origin, exact key)` field identity before any product run.
//! tools/value-flow-oracle.mjs executes fixtures/value-flow/heap-fields and
//! checks its observed slots as lower bounds (docs/value-flow-v3b-evidence.md);
//! the inline programs here are static-only.
mod support;
use serde_json::{Value, json};
use support::Fixture;
use typescript_parser::project::{Project, ProjectRequest, ProjectResponse};
use typescript_parser::references::Location;
use typescript_parser::types::TypeQuery;
use typescript_parser::value_flow::{
    Direction, Outcome, ValueFlowAnswer, ValueFlowRequest, ValueFlowResult,
};

fn named(name: &str) -> TypeQuery {
    TypeQuery::Name {
        name: name.into(),
        file: None,
    }
}
fn selected(project: &Project, query: TypeQuery, direction: Direction) -> ValueFlowResult {
    let request = ValueFlowRequest {
        query,
        direction,
        returns: false,
    };
    let answer = project.value_flow(request.clone()).unwrap();
    assert_eq!(
        project.execute(ProjectRequest::ValueFlow(request)).unwrap(),
        ProjectResponse::ValueFlow(Box::new(answer.clone()))
    );
    match answer {
        ValueFlowAnswer::Selected(result) => *result,
        other => panic!("expected runtime relationships, got {other:?}"),
    }
}
fn snippet(fixture: &Fixture, location: &Location) -> String {
    let text = std::fs::read_to_string(fixture.path(&location.file)).unwrap();
    let offset = |position| {
        (0..=text.len())
            .find(|&byte| text.is_char_boundary(byte) && support::position(&text, byte) == position)
            .unwrap()
    };
    text[offset(location.start)..offset(location.end)].into()
}
/// A located JSON member as `FILE TEXT`.
fn spelled(fixture: &Fixture, location: &Value) -> String {
    let location: Location = serde_json::from_value(location.clone()).unwrap();
    format!("{} {}", location.file, snippet(fixture, &location))
}
fn origins(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    json!(
        result
            .results
            .iter()
            .map(|r| json!([
                r.site.location.file,
                r.site.kind,
                snippet(fixture, &r.site.location)
            ]))
            .collect::<Vec<_>>()
    )
}
/// Each result of the public document as kind, name or key, owner, location
/// and witness steps (with their keys), every location spelled by its text.
fn relationships(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    let document = serde_json::to_value(result).unwrap();
    json!(
        document["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let mut row = vec![r["kind"].clone()];
                if let Some(name) = r.get("name") {
                    row.push(name.clone());
                }
                if let Some(key) = r.get("key") {
                    row.push(json!({"key": key}));
                }
                if let Some(owner) = r.get("owner") {
                    row.push(
                        json!({"owner": [owner["kind"], spelled(fixture, &owner["location"])]}),
                    );
                }
                row.push(json!(spelled(fixture, &r["location"])));
                row.push(json!(
                    r["path"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|s| {
                            let mut step = vec![s["step"].clone()];
                            if let Some(key) = s.get("key") {
                                step.push(key.clone());
                            }
                            step.push(json!(spelled(fixture, &s["location"])));
                            json!(step)
                        })
                        .collect::<Vec<_>>()
                ));
                json!(row)
            })
            .collect::<Vec<_>>()
    )
}

#[test]
fn a_field_read_through_an_alias_reports_the_stored_payload_and_the_field_sink() {
    // ECMA-262: `{item: value}` defines own data property "item" holding
    // value's object; `alias` is the same object, so `alias.item` ([[Get]])
    // reads that property. Design Part V: the field is (box's literal, "item"),
    // located at that allocation; its store and load are the actual syntax.
    let text = "const value = {tag: \"A\"};\nconst box = {item: value};\nconst alias = box;\nconst read = alias.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sources = selected(&project, named("read"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &sources),
        json!([["app.ts", "object_literal", "{tag: \"A\"}"]]),
        "{sources:?}"
    );
    assert_eq!(sources.outcome, Outcome::Complete, "{sources:?}");
    let sinks = selected(&project, named("value"), Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks),
        json!([
            [
                "field",
                {"key": "item"},
                {"owner": ["object_literal", "app.ts {item: value}"]},
                "app.ts {item: value}",
                [["field_store", "item", "app.ts item: value"]]
            ],
            [
                "variable",
                "read",
                "app.ts read",
                [
                    ["field_store", "item", "app.ts item: value"],
                    ["field_load", "item", "app.ts alias.item"],
                    ["initialize", "app.ts read = alias.item"]
                ]
            ]
        ]),
        "{sinks:?}"
    );
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
}
/// Each unknown as its reason and located text.
fn unknowns(fixture: &Fixture, result: &ValueFlowResult) -> Vec<(String, String)> {
    result
        .coverage
        .unknowns
        .iter()
        .map(|u| (u.reason.clone(), snippet(fixture, &u.location)))
        .collect()
}
fn has_unknown(fixture: &Fixture, result: &ValueFlowResult, reason: &str, text: &str) -> bool {
    unknowns(fixture, result)
        .iter()
        .any(|(r, t)| r == reason && t == text)
}

#[test]
fn the_heap_fields_fixture_answers_its_frozen_projection() {
    let fixture = Fixture::copy_from_repository("fixtures/value-flow/heap-fields");
    let project = fixture.load();
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/value-flow/heap-fields/expected.json"
    ))
    .unwrap();
    for case in expected["sources"].as_array().unwrap() {
        let request = ValueFlowRequest {
            query: named(case["name"].as_str().unwrap()),
            direction: Direction::Sources,
            returns: case["returns"] == true,
        };
        let answer = project.value_flow(request.clone()).unwrap();
        assert_eq!(
            project.execute(ProjectRequest::ValueFlow(request)).unwrap(),
            ProjectResponse::ValueFlow(Box::new(answer.clone()))
        );
        let ValueFlowAnswer::Selected(result) = answer else {
            panic!("{case}: unselected")
        };
        assert_eq!(
            origins(&fixture, &result),
            case["origins"],
            "{case}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{case}: {result:?}");
        assert_eq!(json!(result.coverage.assumptions), expected["assumptions"]);
    }
}

#[test]
fn same_key_objects_keep_separate_fields_and_one_allocation_orders_its_fields_by_key() {
    // Two literals are two allocations: each owns its own "item". One literal
    // with two keys owns two fields at one location, ordered by key.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nconst first = {item: a};\nconst second = {item: b};\nconst fromFirst = first.item;\nconst pair = {right: a, left: a};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sinks = selected(&project, named("a"), Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks),
        json!([
            [
                "field",
                {"key": "item"},
                {"owner": ["object_literal", "app.ts {item: a}"]},
                "app.ts {item: a}",
                [["field_store", "item", "app.ts item: a"]]
            ],
            [
                "variable",
                "fromFirst",
                "app.ts fromFirst",
                [
                    ["field_store", "item", "app.ts item: a"],
                    ["field_load", "item", "app.ts first.item"],
                    ["initialize", "app.ts fromFirst = first.item"]
                ]
            ],
            [
                "field",
                {"key": "left"},
                {"owner": ["object_literal", "app.ts {right: a, left: a}"]},
                "app.ts {right: a, left: a}",
                [["field_store", "left", "app.ts left: a"]]
            ],
            [
                "field",
                {"key": "right"},
                {"owner": ["object_literal", "app.ts {right: a, left: a}"]},
                "app.ts {right: a, left: a}",
                [["field_store", "right", "app.ts right: a"]]
            ]
        ]),
        "{sinks:?}"
    );
    assert_eq!(sinks.outcome, Outcome::Complete);
    let sinks = selected(&project, named("b"), Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks),
        json!([[
            "field",
            {"key": "item"},
            {"owner": ["object_literal", "app.ts {item: b}"]},
            "app.ts {item: b}",
            [["field_store", "item", "app.ts item: b"]]
        ]]),
        "{sinks:?}"
    );
    let sources = selected(&project, named("fromFirst"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &sources),
        json!([["app.ts", "object_literal", "{tag: \"a\"}"]])
    );
}

#[test]
fn stores_through_parameters_and_assignments_witness_the_actual_store_and_read() {
    // The store's receiver is known only once the call is dispatched; the
    // store step is the assignment, the load step the read.
    let text = "const payload = {tag: \"p\"};\nconst target = {};\nfunction put(receiver: any, value: unknown) {\n  receiver.item = value;\n}\nput(target, payload);\nconst read = (target as any).item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let rows = relationships(&fixture, &sinks);
    let field = json!([
        "field",
        {"key": "item"},
        {"owner": ["object_literal", "app.ts {}"]},
        "app.ts {}",
        [
            ["argument", "app.ts put(target, payload)"],
            ["field_store", "item", "app.ts receiver.item = value"]
        ]
    ]);
    assert!(rows.as_array().unwrap().contains(&field), "{rows}");
    let read = json!([
        "variable",
        "read",
        "app.ts read",
        [
            ["argument", "app.ts put(target, payload)"],
            ["field_store", "item", "app.ts receiver.item = value"],
            ["field_load", "item", "app.ts (target as any).item"],
            ["initialize", "app.ts read = (target as any).item"]
        ]
    ]);
    assert!(rows.as_array().unwrap().contains(&read), "{rows}");
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
    let sources = selected(&project, named("read"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &sources),
        json!([["app.ts", "object_literal", "{tag: \"p\"}"]])
    );
    assert_eq!(sources.outcome, Outcome::Complete);
}

#[test]
fn logical_field_assignments_keep_the_old_value_and_simple_ones_yield_the_new_one() {
    // ECMA-262: `a.p ??= v` evaluates to the old value or v and may store v;
    // `a.p = v` evaluates to v.
    let text = "const old = {tag: \"old\"};\nconst next = {tag: \"next\"};\nconst plain = {tag: \"plain\"};\nconst box: any = {item: old};\nconst logical = (box.item ??= next);\nconst simple = (box.item = plain);\nconst after = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, expected) in [
        (
            "logical",
            json!([
                ["app.ts", "object_literal", "{tag: \"old\"}"],
                ["app.ts", "object_literal", "{tag: \"next\"}"],
                ["app.ts", "object_literal", "{tag: \"plain\"}"]
            ]),
        ),
        (
            "simple",
            json!([["app.ts", "object_literal", "{tag: \"plain\"}"]]),
        ),
        (
            "after",
            json!([
                ["app.ts", "object_literal", "{tag: \"old\"}"],
                ["app.ts", "object_literal", "{tag: \"next\"}"],
                ["app.ts", "object_literal", "{tag: \"plain\"}"]
            ]),
        ),
    ] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(origins(&fixture, &result), expected, "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
    }
}

#[test]
fn shorthand_and_exact_name_variants_address_the_runtime_key() {
    // Runtime keys (ECMA-262 PropertyDefinitionEvaluation / ToPropertyKey):
    // "\u0061" and \u0061 are "a"; 1.50 is "1.5"; 0x10 is "16"; [+2] is "2";
    // [-0] is "0" (Number::toString(-0)); 1n is "1"; [`t`] is "t"; "A" and
    // "a" differ. A key no literal defines and Object.prototype lacks is
    // implicitly undefined.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const o = {v, \"\\u0061\": v, 1.50: v, 0x10: v, [+2]: v, [-0]: v, 1n: v, [`t`]: v, A: v};\n",
        "const short = o.v;\n",
        "const dotEscaped = o.\\u0061;\n",
        "const decimal = o[1.5];\n",
        "const decimalText = o[\"1.5\"];\n",
        "const hex = o[16];\n",
        "const plus = o[2];\n",
        "const zero = o[0];\n",
        "const zeroText = o[\"0\"];\n",
        "const bigint = o[\"1\"];\n",
        "const template = o.t;\n",
        "const upper = o.A;\n",
        "const minusZeroText = o[\"-0\"];\n",
        "const unscaled = o[\"1.50\"];\n",
        "const bigintText = o[\"1n\"];\n",
        "const absent = (o as any).b;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let v = json!([["app.ts", "object_literal", "{tag: \"v\"}"]]);
    for name in [
        "short",
        "dotEscaped",
        "decimal",
        "decimalText",
        "hex",
        "plus",
        "zero",
        "zeroText",
        "bigint",
        "template",
        "upper",
    ] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(origins(&fixture, &result), v, "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
    }
    for name in ["minusZeroText", "unscaled", "bigintText", "absent"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(origins(&fixture, &result), json!([]), "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
    }
}

#[test]
fn case_distinct_keys_are_distinct_fields() {
    let text = "const upper = {tag: \"upper\"};\nconst lower = {tag: \"lower\"};\nconst o = {Key: upper, key: lower};\nconst readUpper = o.Key;\nconst readLower = o[\"key\"];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, tag) in [("readUpper", "upper"), ("readLower", "lower")] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            origins(&fixture, &result),
            json!([["app.ts", "object_literal", format!("{{tag: \"{tag}\"}}")]]),
            "{name}"
        );
        assert_eq!(result.outcome, Outcome::Complete);
    }
}

/// Object.prototype's own keys: ECMA-262 2026 (17th edition) §20.1.3.1-7,
/// and the normative-optional legacy §20.1.3.8-9 (Annex B.2.2 through the
/// 16th edition). Written from the specification, not from the product.
const OBJECT_PROTOTYPE: [&str; 12] = [
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__proto__",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];

#[test]
fn every_object_prototype_key_reads_external_code_even_with_an_own_shadow() {
    for key in OBJECT_PROTOTYPE {
        for (form, read) in [
            ("dot", format!("o.{key}")),
            ("element", format!("o[\"{key}\"]")),
        ] {
            // An own shadow may not have been written yet when the read runs
            // (flow-insensitive), so the built-in member is still read.
            let text = format!(
                "const own = {{tag: \"own\"}};\nconst o: any = {{}};\no[\"{key}\"] = own;\nconst read = {read};\n"
            );
            let fixture = support::module_project(&[("app.ts", &text)]);
            let result = selected(&fixture.load(), named("read"), Direction::Sources);
            let expected = if key == "__proto__" {
                // A __proto__ store calls the Annex B setter: no own field,
                // but the receiver's prototype links, which the getter reads
                // beside the built-in prototype it had before (V4b, row 14).
                json!([["app.ts", "object_literal", "{tag: \"own\"}"]])
            } else {
                json!([["app.ts", "object_literal", "{tag: \"own\"}"]])
            };
            assert_eq!(
                origins(&fixture, &result),
                expected,
                "{key} {form}: {result:?}"
            );
            assert_eq!(result.outcome, Outcome::Partial, "{key} {form}");
            assert!(
                has_unknown(&fixture, &result, "external_code", &read),
                "{key} {form}: {result:?}"
            );
        }
    }
}

#[test]
fn absent_ordinary_keys_are_quiet_but_built_in_reads_stay_located() {
    let text = "const plain = {};\nconst absent = (plain as any).missing;\nconst builtIn = plain.toString;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let absent = selected(&project, named("absent"), Direction::Sources);
    assert_eq!(origins(&fixture, &absent), json!([]));
    assert_eq!(absent.outcome, Outcome::Complete, "{absent:?}");
    let built_in = selected(&project, named("builtIn"), Direction::Sources);
    assert_eq!(built_in.outcome, Outcome::Partial);
    assert_eq!(
        unknowns(&fixture, &built_in),
        vec![("external_code".to_string(), "plain.toString".to_string())],
        "{built_in:?}"
    );
}

#[test]
fn proto_writes_and_proto_literals_store_prototype_links() {
    // V4b (rows 14 and 15, P15): `o.__proto__ = p` runs the standard setter,
    // which stores `o`'s prototype links and runs no project-visible code;
    // `{__proto__: p}` and `{"__proto__": p}` give the literal that
    // prototype. Lookups follow the links, and nothing escapes.
    let text = "const p = {tag: \"p\", item: 1};\nconst o: any = {};\no.__proto__ = p;\nconst later = {tag: \"later\"};\nconst fromP = (p as any).item;\nconst viaO = o.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sinks = selected(&project, named("p"), Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
    for name in ["fromP", "viaO"] {
        let read = selected(&project, named(name), Direction::Sources);
        assert_eq!(read.outcome, Outcome::Complete, "{name}: {read:?}");
        assert_eq!(
            origins(&fixture, &read),
            json!([["app.ts", "literal", "1"]])
        );
    }
    for literal in ["{__proto__: p}", "{\"__proto__\": p}"] {
        let text = format!(
            "const __proto__ = {{tag: \"q\"}};\nconst p = {{tag: \"p\"}};\nconst o = {literal};\nconst read = (o as any).tag;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("read"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{literal}: {result:?}");
        assert_eq!(
            origins(&fixture, &result),
            json!([["app.ts", "literal", "\"p\""]]),
            "{literal}"
        );
    }
}

#[test]
fn primitive_reads_preserve_their_unsupported_write_effects() {
    // Function fields are modeled; primitive stores remain deferred.
    // An absent exact primitive read adds no separate read boundary.
    for (setup, receiver) in [
        ("function f() {}", "f"),
        ("const s = \"text\";", "s"),
        ("const n = 1;", "n"),
    ] {
        let text = format!(
            "{setup}\nconst v = {{tag: \"v\"}};\n({receiver} as any).x = v;\nconst read = ({receiver} as any).x;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let read = selected(&project, named("read"), Direction::Sources);
        if receiver == "f" {
            assert_eq!(read.outcome, Outcome::Complete, "{read:?}");
            assert_eq!(read.results.len(), 1);
            assert_eq!(
                snippet(&fixture, &read.results[0].site.location),
                "{tag: \"v\"}"
            );
            continue;
        }
        // V4b (row 13): the primitive store escapes its value at the store
        // and relates to no read.
        assert_eq!(read.outcome, Outcome::Complete, "{receiver}: {read:?}");
        assert!(read.results.is_empty(), "{receiver}: {read:?}");
        let sinks = selected(&project, named("v"), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Partial, "{receiver}: {sinks:?}");
        assert!(
            has_unknown(
                &fixture,
                &sinks,
                "unsupported_semantic_form",
                &format!("({receiver} as any).x = v")
            ),
            "{receiver}: {sinks:?}"
        );
    }
}

#[test]
fn deferred_keys_and_unrepresentable_names_stay_explicit_at_their_sites() {
    for (program, reason, site) in [
        (
            "const o = {\"\\uD800\": v};\nconst read = (o as any).item;\n",
            "unrepresentable_identity",
            "\"\\uD800\"",
        ),
        (
            "const o = {item: v};\nconst read = (o as any)[\"\\uD800\"];\n",
            "unrepresentable_identity",
            "\"\\uD800\"",
        ),
    ] {
        let text = format!("const v = {{tag: \"v\"}};\n{program}");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        // V4b-2 (row 27): the unknown exchanges with the operation's own
        // value only: a definition's stored value, or a load's result.
        let definition = program.contains("{\"\\uD800\": v}");
        for direction in [Direction::Sources, Direction::Sinks] {
            let root = if direction == Direction::Sources {
                "read"
            } else {
                "v"
            };
            let result = selected(&project, named(root), direction);
            if definition != (direction == Direction::Sinks) {
                assert_eq!(
                    result.outcome,
                    Outcome::Complete,
                    "{program} {direction:?}: {result:?}"
                );
                continue;
            }
            assert_eq!(
                result.outcome,
                Outcome::Partial,
                "{program} {direction:?}: {result:?}"
            );
            assert!(
                has_unknown(&fixture, &result, reason, site),
                "{program} {direction:?}: {result:?}"
            );
        }
    }
}

#[test]
fn exported_callbacks_in_fields_are_external_entries_unless_called_in_the_project() {
    // Closed project: an export the project calls is answered from its
    // calls; an exported callback reachable only through fields may be
    // called by external code (design Part V, uncalled exports).
    for program in [
        "export const handlers = {entry: callback};\n",
        "export const api = {nested: {deeper: {entry: callback}}};\n",
        "const handlers = {entry: callback};\nexport function registry() { return handlers; }\nconst unused = registry;\n",
    ] {
        let text = format!(
            "function callback(input: unknown) {{ const received = input; return received; }}\n{program}"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("received"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Partial, "{program}: {result:?}");
        assert!(result.results.is_empty(), "{program}: {result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"
                    && u.message
                        .starts_with("exported and not called inside the project")
                    && snippet(&fixture, &u.location).starts_with("function callback")),
            "{program}: {result:?}"
        );
    }
    let text = "function callback(input: unknown) { const received = input; return received; }\nexport const handlers = {entry: callback};\nconst arg = {tag: \"arg\"};\nhandlers.entry(arg);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("received"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "object_literal", "{tag: \"arg\"}"]])
    );
}

#[test]
fn objects_escaping_to_external_code_keep_later_field_reads_and_callbacks_partial() {
    // An uncalled export returns `box`: external code may then write any of
    // its fields, or call a function held in one, including through objects
    // nested in it, after the escape or through a recursive link.
    let text = concat!(
        "const payload = {tag: \"payload\"};\n",
        "function callback(input: unknown) { const received = input; return received; }\n",
        "const nested: any = {};\n",
        "const box: any = {item: payload, nested: nested};\n",
        "box.self = box;\n",
        "export function expose() { return box; }\n",
        "nested.cb = callback;\n",
        "const later = {tag: \"later\"};\n",
        "box.late = later;\n",
        "const read = box.item;\n",
        "const lateRead = box.self.late;\n",
        "const nestedRead = box.nested.cb;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["read", "lateRead", "nestedRead", "received"] {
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
    let read = selected(&project, named("read"), Direction::Sources);
    assert_eq!(
        origins(&fixture, &read),
        json!([["app.ts", "object_literal", "{tag: \"payload\"}"]])
    );
    let sinks = selected(&project, named("later"), Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Partial, "{sinks:?}");
}

#[test]
fn an_escape_through_a_store_into_an_external_value_is_located_at_the_store() {
    let text = "export function entry(input: any) { const got = input.item; input.item = payload; return got; }\nconst payload = {tag: \"payload\"};\nconst read = (payload as any).field;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let got = selected(&project, named("got"), Direction::Sources);
    assert_eq!(got.outcome, Outcome::Partial, "{got:?}");
    assert!(got.results.is_empty(), "{got:?}");
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Partial, "{sinks:?}");
    assert!(
        has_unknown(&fixture, &sinks, "external_code", "input.item = payload"),
        "{sinks:?}"
    );
    let read = selected(&project, named("read"), Direction::Sources);
    assert_eq!(read.outcome, Outcome::Partial, "{read:?}");
}

#[test]
fn deferred_function_families_keep_effects_when_functions_travel_through_fields() {
    // Row 16: a generator method's call is a deferral at the call.
    let program = "const o = {*m() { return 1; }};\nconst read = o.m();\n";
    let fixture = support::module_project(&[("app.ts", program)]);
    let result = selected(&fixture.load(), named("read"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial, "{program}: {result:?}");
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unsupported_semantic_form"),
        "{program}: {result:?}"
    );
    // Row 3 (V4c): an async function called through a field yields its
    // `async_result`, which resolves to what it returns: here the receiver,
    // which has no `then`.
    let program = "async function m() { return this; }\nconst o = {m: m};\nconst read = o.m();\nasync function main() { const resolved = await o.m(); }\nmain();\n";
    let fixture = support::module_project(&[("app.ts", program)]);
    let project = fixture.load();
    let result = selected(&project, named("read"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{program}: {result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([[
            "app.ts",
            "async_result",
            "async function m() { return this; }"
        ]])
    );
    let result = selected(&project, named("resolved"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{program}: {result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "object_literal", "{m: m}"]])
    );
}

#[test]
fn accepted_auto_accessor_fields_keep_their_modeled_transfer() {
    let program = "class O { static accessor m = 1; }\nconst read = O.m;\n";
    let fixture = support::module_project(&[("app.ts", program)]);
    let result = selected(&fixture.load(), named("read"), Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "literal", "1"]])
    );
}

#[test]
fn object_member_declaration_roots_select_their_field() {
    // V3b deferred this root; V3c selects the member's own field, whose
    // sources are its stores (tests/value_flow_selection.rs covers the
    // selection contract).
    let text =
        "const value = {tag: \"value\"};\nconst box = {item: value};\nconst read = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(
        &project,
        TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(text, text.find("item:").unwrap()),
        },
        Direction::Sources,
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(result.root.kind, "field", "{result:?}");
    assert_eq!(result.root.key.as_deref(), Some("item"), "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "object_literal", "{tag: \"value\"}"]])
    );
    // The access expression's value is an ordinary expression root.
    let result = selected(
        &project,
        TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(text, text.find("item;").unwrap()),
        },
        Direction::Sources,
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "object_literal", "{tag: \"value\"}"]])
    );
}

#[test]
fn a_plain_assignment_target_holds_the_written_value_in_both_directions() {
    // ECMA-262 PutValue: `box.item = payload` writes payload's object into
    // box's own "item", which `read` then reads. Selected at its name, or at
    // an element access's `]`, the target is the value assigned to it: its
    // sources are the payload, its sinks the field and the read.
    for (target, select) in [("box.item", "item ="), ("box[\"item\"]", "] =")] {
        let text = format!(
            "export {{}};\nconst payload = {{tag: \"p\"}};\nconst box: {{item?: object}} = {{}};\n{target} = payload;\nconst read = box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let at = TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(&text, text.find(select).unwrap()),
        };
        let sources = selected(&project, at.clone(), Direction::Sources);
        assert_eq!(
            origins(&fixture, &sources),
            json!([["app.ts", "object_literal", "{tag: \"p\"}"]]),
            "{target}: {sources:?}"
        );
        assert_eq!(sources.outcome, Outcome::Complete, "{target}: {sources:?}");
        let sinks = selected(&project, at, Direction::Sinks);
        let store = json!(["field_store", "item", format!("app.ts {target} = payload")]);
        assert_eq!(
            relationships(&fixture, &sinks),
            json!([
                [
                    "field",
                    {"key": "item"},
                    {"owner": ["object_literal", "app.ts {}"]},
                    "app.ts {}",
                    [store]
                ],
                [
                    "variable",
                    "read",
                    "app.ts read",
                    [
                        store,
                        ["field_load", "item", "app.ts box.item"],
                        ["initialize", "app.ts read = box.item"]
                    ]
                ]
            ]),
            "{target}: {sinks:?}"
        );
        assert_eq!(sinks.outcome, Outcome::Complete, "{target}: {sinks:?}");
    }
}

#[test]
fn double_underscore_names_keep_their_exact_keys() {
    // The compiler's symbol spelling escapes a leading `__`; a runtime key is
    // the name itself, in every spelling, and `__x` and `___x` stay distinct.
    let text = "const v = {tag: \"v\"};\nconst w = {tag: \"w\"};\nconst o = {__x: v, \"___y\": w};\nconst dot = o.__x;\nconst element = o[\"__x\"];\nconst three = o.___y;\nconst threeElement = o[\"___y\"];\nconst longer = (o as any).___x;\nconst shorter = (o as any).__y;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, expected) in [
        ("dot", json!([["app.ts", "object_literal", "{tag: \"v\"}"]])),
        (
            "element",
            json!([["app.ts", "object_literal", "{tag: \"v\"}"]]),
        ),
        (
            "three",
            json!([["app.ts", "object_literal", "{tag: \"w\"}"]]),
        ),
        (
            "threeElement",
            json!([["app.ts", "object_literal", "{tag: \"w\"}"]]),
        ),
        ("longer", json!([])),
        ("shorter", json!([])),
    ] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(origins(&fixture, &result), expected, "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
    }
}
