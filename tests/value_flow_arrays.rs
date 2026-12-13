//! Array literals and their elements (plan V3e). Expected answers are derived
//! from ECMA-262 ArrayAccumulation, [[Get]]/[[Set]], assignment and calls, and
//! design Part V's one index-insensitive elements slot per allocation, before
//! any product run. Every numeric name (`numbers.rs` isNumericLiteralName)
//! addresses that slot on an array: a may abstraction that merges indices,
//! so a read reports every value stored under any of them. Other keys are
//! the array's named fields. tools/value-flow-oracle.mjs executes
//! fixtures/value-flow/array-elements and checks its observed payloads as
//! lower bounds (docs/value-flow-v3e-evidence.md); the inline programs here
//! are static-only.
mod support;
use serde_json::{Value, json};
use support::Fixture;
use support::service::Service;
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
fn request(name: &str, direction: Direction) -> ValueFlowRequest {
    ValueFlowRequest {
        query: named(name),
        direction,
        returns: false,
    }
}
fn selected(project: &Project, name: &str, direction: Direction) -> ValueFlowResult {
    let request = request(name, direction);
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
/// Each result of the public document as kind, name, key, owner, location
/// and witness steps, every location spelled by its text. A member the
/// document lacks is absent from the row.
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
                    assert_eq!(owner["location"], r["location"], "{r}");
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
fn object(tag: &str) -> Value {
    json!(["app.ts", "object_literal", format!("{{tag: \"{tag}\"}}")])
}
fn complete(project: &Project, fixture: &Fixture, name: &str, expected: Value) {
    let result = selected(project, name, Direction::Sources);
    assert_eq!(origins(fixture, &result), expected, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}

#[test]
fn aliases_and_numeric_stores_share_one_elements_slot_per_allocation() {
    // ECMA-262 ArrayAccumulation defines `[a]`'s element "0"; `alias` is the
    // same array, so `alias[1] = c` ([[Set]]) writes it too. Index
    // insensitivity: `first[0]` reports both values. `[b]` is another
    // allocation with its own elements. Containment is not equality: the
    // array's own identity is its literal, never its contents.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nconst c = {tag: \"c\"};\nconst first = [a];\nconst second = [b];\nconst alias = first;\nalias[1] = c;\nconst fromFirst = first[0];\nconst fromSecond = second[0];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sources = selected(&project, "fromFirst", Direction::Sources);
    assert_eq!(
        relationships(&fixture, &sources),
        json!([
            [
                "object_literal",
                "app.ts {tag: \"a\"}",
                [
                    ["initialize", "app.ts a = {tag: \"a\"}"],
                    ["elements_store", "app.ts a"],
                    ["elements_load", "app.ts first[0]"],
                    ["initialize", "app.ts fromFirst = first[0]"]
                ]
            ],
            [
                "object_literal",
                "app.ts {tag: \"c\"}",
                [
                    ["initialize", "app.ts c = {tag: \"c\"}"],
                    ["elements_store", "app.ts alias[1] = c"],
                    ["elements_load", "app.ts first[0]"],
                    ["initialize", "app.ts fromFirst = first[0]"]
                ]
            ]
        ]),
        "{sources:?}"
    );
    assert_eq!(sources.outcome, Outcome::Complete, "{sources:?}");
    complete(&project, &fixture, "fromSecond", json!([object("b")]));
    for name in ["first", "alias"] {
        complete(
            &project,
            &fixture,
            name,
            json!([["app.ts", "array_literal", "[a]"]]),
        );
    }
    let elements = |owner: &str, store: &str| {
        json!([
            "elements",
            {"owner": ["array_literal", format!("app.ts {owner}")]},
            format!("app.ts {owner}"),
            [["elements_store", format!("app.ts {store}")]]
        ])
    };
    let read = |name: &str, store: &str, load: &str| {
        json!([
            "variable",
            name,
            format!("app.ts {name}"),
            [
                ["elements_store", format!("app.ts {store}")],
                ["elements_load", format!("app.ts {load}")],
                ["initialize", format!("app.ts {name} = {load}")]
            ]
        ])
    };
    for (root, expected) in [
        (
            "a",
            json!([elements("[a]", "a"), read("fromFirst", "a", "first[0]")]),
        ),
        (
            "b",
            json!([elements("[b]", "b"), read("fromSecond", "b", "second[0]")]),
        ),
        (
            "c",
            json!([
                elements("[a]", "alias[1] = c"),
                read("fromFirst", "alias[1] = c", "first[0]")
            ]),
        ),
    ] {
        let sinks = selected(&project, root, Direction::Sinks);
        assert_eq!(
            relationships(&fixture, &sinks),
            expected,
            "{root}: {sinks:?}"
        );
        assert_eq!(sinks.outcome, Outcome::Complete, "{root}: {sinks:?}");
    }
}

#[test]
fn holes_add_no_origin_and_an_empty_array_still_owns_its_elements() {
    // A hole is an elision: ArrayAccumulation skips the index, so a read of
    // it is implicitly undefined and adds no origin. An empty literal is
    // still an allocation that later stores fill.
    let text = "const v = {tag: \"v\"};\nconst holes = [, v, , ];\nconst empty: object[] = [];\nconst fromHoles = holes[0];\nconst fromEmpty = empty[0];\nconst late: object[] = [];\nlate[3] = v;\nconst fromLate = late[0];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "fromHoles", json!([object("v")]));
    complete(&project, &fixture, "fromEmpty", json!([]));
    complete(&project, &fixture, "fromLate", json!([object("v")]));
    complete(
        &project,
        &fixture,
        "empty",
        json!([["app.ts", "array_literal", "[]"]]),
    );
    let sinks = selected(&project, "v", Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks),
        json!([
            [
                "elements",
                {"owner": ["array_literal", "app.ts [, v, , ]"]},
                "app.ts [, v, , ]",
                [["elements_store", "app.ts v"]]
            ],
            [
                "variable",
                "fromHoles",
                "app.ts fromHoles",
                [
                    ["elements_store", "app.ts v"],
                    ["elements_load", "app.ts holes[0]"],
                    ["initialize", "app.ts fromHoles = holes[0]"]
                ]
            ],
            [
                "elements",
                {"owner": ["array_literal", "app.ts []"]},
                "app.ts []",
                [["elements_store", "app.ts late[3] = v"]]
            ],
            [
                "variable",
                "fromLate",
                "app.ts fromLate",
                [
                    ["elements_store", "app.ts late[3] = v"],
                    ["elements_load", "app.ts late[0]"],
                    ["initialize", "app.ts fromLate = late[0]"]
                ]
            ]
        ]),
        "{sinks:?}"
    );
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
}

#[test]
fn nested_containers_mixed_receivers_and_recursion_share_the_fixpoint() {
    // `outer[0]` may be either element: the inner array or the object. A
    // numeric key on the object is its field "0" (object policy unchanged);
    // on the array it is the elements. A named key on the array is its own
    // field, here never written. `ring` holds itself.
    let text = "const p = {tag: \"p\"};\nconst q = {tag: \"q\"};\nconst inner = [p];\nconst outer = [inner, {item: q, 0: q}];\nconst row = outer[0];\nconst nested = outer[0][0];\nconst viaObject = outer[1].item;\nconst ring: any[] = [q];\nring[1] = ring;\nconst looped = ring[0][0][0];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "row",
        json!([
            ["app.ts", "array_literal", "[p]"],
            ["app.ts", "object_literal", "{item: q, 0: q}"]
        ]),
    );
    complete(
        &project,
        &fixture,
        "nested",
        json!([object("p"), object("q")]),
    );
    complete(&project, &fixture, "viaObject", json!([object("q")]));
    complete(
        &project,
        &fixture,
        "looped",
        json!([object("q"), ["app.ts", "array_literal", "[q]"]]),
    );
}

#[test]
fn a_function_loaded_from_elements_is_called_through_ordinary_dispatch() {
    let text = "function callback(input: unknown) { const received = input; return received; }\nconst handlers = [callback];\nconst arg = {tag: \"arg\"};\nconst result = handlers[0](arg);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "received", json!([object("arg")]));
    complete(&project, &fixture, "result", json!([object("arg")]));
    let sinks = selected(&project, "callback", Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks),
        json!([
            [
                "elements",
                {"owner": ["array_literal", "app.ts [callback]"]},
                "app.ts [callback]",
                [["elements_store", "app.ts callback"]]
            ],
            [
                "invoked",
                "app.ts handlers[0](arg)",
                [
                    ["elements_store", "app.ts callback"],
                    ["elements_load", "app.ts handlers[0]"]
                ]
            ]
        ]),
        "{sinks:?}"
    );
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
}

#[test]
fn numeric_names_address_the_elements_and_other_keys_stay_named_fields() {
    // The shared name owners spell each key exactly; isNumericLiteralName
    // classifies it. "0", 0, 1, 1.5 and "-1" round-trip through Number, so
    // all address the one elements slot (1.5 and -1 are not array indices:
    // the may abstraction merges them too). "01", "1.0", "-0" and "" do not
    // round-trip, and "elements" is an authored name: named fields, which
    // never meet the elements slot.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const w = {tag: \"w\"};\n",
        "const arr: any = [v];\n",
        "arr[\"01\"] = w;\n",
        "arr[\"1.0\"] = w;\n",
        "arr[\"-0\"] = w;\n",
        "arr[\"\"] = w;\n",
        "arr.elements = w;\n",
        "const zero = arr[0];\n",
        "const zeroText = arr[\"0\"];\n",
        "const one = arr[1];\n",
        "const decimal = arr[1.5];\n",
        "const negative = arr[\"-1\"];\n",
        "const leading = arr[\"01\"];\n",
        "const pointZero = arr[\"1.0\"];\n",
        "const minusZero = arr[\"-0\"];\n",
        "const emptyKey = arr[\"\"];\n",
        "const namedElements = arr.elements;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["zero", "zeroText", "one", "decimal", "negative"] {
        complete(&project, &fixture, name, json!([object("v")]));
    }
    for name in [
        "leading",
        "pointZero",
        "minusZero",
        "emptyKey",
        "namedElements",
    ] {
        complete(&project, &fixture, name, json!([object("w")]));
    }
    let sinks = selected(&project, "w", Direction::Sinks);
    let document = serde_json::to_value(&sinks).unwrap();
    let rows: Vec<_> = document["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            json!([
                r["kind"],
                r.get("key").or(r.get("name")).cloned().unwrap_or_default(),
                r.get("owner")
                    .map(|o| o["kind"].clone())
                    .unwrap_or_default()
            ])
        })
        .collect();
    assert_eq!(
        json!(rows),
        json!([
            ["field", "", "array_literal"],
            ["field", "-0", "array_literal"],
            ["field", "01", "array_literal"],
            ["field", "1.0", "array_literal"],
            ["field", "elements", "array_literal"],
            ["variable", "leading", null],
            ["variable", "pointZero", null],
            ["variable", "minusZero", null],
            ["variable", "emptyKey", null],
            ["variable", "namedElements", null]
        ]),
        "{sinks:?}"
    );
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
}

#[test]
fn an_array_length_read_is_computed_and_an_object_length_is_its_field() {
    // An array's own "length" is language-defined: a read computes a
    // number, never a stored value. A plain object's "length" is a field.
    let text = "const v = {tag: \"v\"};\nconst arr: any = [v];\nconst obj = {length: v};\nconst n = arr.length;\nconst nText = arr[\"length\"];\nconst objLength = obj.length;\nconst either: any = true ? arr : obj;\nconst mixedLength = either.length;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "n",
        json!([["app.ts", "computed", "arr.length"]]),
    );
    complete(
        &project,
        &fixture,
        "nText",
        json!([["app.ts", "computed", "arr[\"length\"]"]]),
    );
    complete(&project, &fixture, "objLength", json!([object("v")]));
    complete(
        &project,
        &fixture,
        "mixedLength",
        json!([object("v"), ["app.ts", "computed", "either.length"]]),
    );
}

/// Array.prototype's own string keys: ECMA-262 2026 (17th edition)
/// §23.1.3.1–39. Written from the specification, not from the product.
const ARRAY_PROTOTYPE: [&str; 39] = [
    "at",
    "concat",
    "constructor",
    "copyWithin",
    "entries",
    "every",
    "fill",
    "filter",
    "find",
    "findIndex",
    "findLast",
    "findLastIndex",
    "flat",
    "flatMap",
    "forEach",
    "includes",
    "indexOf",
    "join",
    "keys",
    "lastIndexOf",
    "map",
    "pop",
    "push",
    "reduce",
    "reduceRight",
    "reverse",
    "shift",
    "slice",
    "some",
    "sort",
    "splice",
    "toLocaleString",
    "toReversed",
    "toSorted",
    "toSpliced",
    "toString",
    "unshift",
    "values",
    "with",
];
/// Object.prototype's own keys other than the `__proto__` accessor, whose
/// write is the external setter: ECMA-262 2026 §20.1.3.
const OBJECT_PROTOTYPE: [&str; 11] = [
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];

#[test]
fn built_in_keys_read_external_code_even_with_an_own_shadow_and_other_keys_stay_quiet() {
    // An array's lookup is its own fields, then Array.prototype, then
    // Object.prototype. A flow-insensitive own store may not have run yet
    // when the read runs, so the built-in member is still read.
    let mut keys: Vec<&str> = ARRAY_PROTOTYPE.to_vec();
    keys.extend(
        OBJECT_PROTOTYPE
            .iter()
            .filter(|k| !ARRAY_PROTOTYPE.contains(k)),
    );
    let mut text = String::from("const own = {tag: \"own\"};\nconst arr: any = [];\n");
    for (index, key) in keys.iter().enumerate() {
        text.push_str(&format!(
            "arr[\"{key}\"] = own;\nconst dot{index} = arr.{key};\nconst element{index} = arr[\"{key}\"];\n"
        ));
    }
    // Not keys of either prototype, and a string is not the symbol it names.
    text.push_str("const missing = arr.missing;\nconst symbolText = arr[\"Symbol.iterator\"];\nconst o: any = {};\nconst objectMap = o.map;\nconst protoRead = arr.__proto__;\n");
    let fixture = support::module_project(&[("app.ts", &text)]);
    let project = fixture.load();
    for (index, key) in keys.iter().enumerate() {
        for (binding, read) in [
            (format!("dot{index}"), format!("arr.{key}")),
            (format!("element{index}"), format!("arr[\"{key}\"]")),
        ] {
            let result = selected(&project, &binding, Direction::Sources);
            assert_eq!(
                origins(&fixture, &result),
                json!([object("own")]),
                "{key}: {result:?}"
            );
            assert_eq!(result.outcome, Outcome::Partial, "{key}: {result:?}");
            assert_eq!(
                unknowns(&fixture, &result),
                vec![("external_code".to_string(), read.clone())],
                "{key}: {result:?}"
            );
        }
    }
    for name in ["missing", "symbolText", "objectMap"] {
        complete(&project, &fixture, name, json!([]));
    }
    // The __proto__ accessor is read like any other Object.prototype key.
    let result = selected(&project, "protoRead", Direction::Sources);
    assert_eq!(origins(&fixture, &result), json!([]), "{result:?}");
    assert_eq!(
        unknowns(&fixture, &result),
        vec![("external_code".to_string(), "arr.__proto__".to_string())],
        "{result:?}"
    );
}

#[test]
fn a_summarized_array_method_carries_values_and_another_built_in_call_stays_external() {
    // V4h-1: `push` on an array the project created adds its argument to the
    // elements (before V4h-1 an external call at `arr.push(v)`, partial in
    // both directions). `fill`, which the summary table does not list,
    // stays an external call whose effects are unknown (`unshift` did until
    // V4h-3 summarized it).
    let text = "const v = {tag: \"v\"};\nconst arr: any[] = [];\narr.push(v);\nconst read = arr[0];\nconst w = {tag: \"w\"};\nconst other: any[] = [];\nother.fill(w);\nconst filled = other[0];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, "read", Direction::Sources);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "object_literal", "{tag: \"v\"}"]])
    );
    let result = selected(&project, "v", Direction::Sinks);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    for (root, direction) in [("filled", Direction::Sources), ("w", Direction::Sinks)] {
        let result = selected(&project, root, direction);
        assert_eq!(result.outcome, Outcome::Partial, "{root}: {result:?}");
        assert!(
            has_unknown(&fixture, &result, "external_code", "other.fill(w)"),
            "{root}: {result:?}"
        );
    }
}

#[test]
fn unrepresentable_keys_stay_located_unknowns_and_array_iteration_yields_elements() {
    // An unrepresentable key is its own unknown at the key.
    let program =
        "const v = {tag: \"v\"};\nconst arr: any = [v];\nconst read = arr[\"\\uD800\"];\n";
    let fixture = support::module_project(&[("app.ts", program)]);
    let project = fixture.load();
    let result = selected(&project, "read", Direction::Sources);
    assert_eq!(result.outcome, Outcome::Partial, "{program}: {result:?}");
    assert!(
        has_unknown(&fixture, &result, "unrepresentable_identity", "\"\\uD800\""),
        "{program}: {result:?}"
    );
    // V4e-2 (rows 4, 6 and 8): an array spread, an array destructuring
    // target and `for … of` iterate an array literal into its elements. The
    // spread's literal keeps its neighboring element; a destructuring target
    // allocates no array. Until V4e-2 each was a deferral at the spread, the
    // pattern or the statement.
    for (program, root) in [
        (
            "const v = {tag: \"v\"};\nconst xs = [v];\nconst ys = [...xs, v];\nconst read = ys[0];\n",
            "read",
        ),
        (
            "const v = {tag: \"v\"};\nlet x: any;\nconst source = [v];\n[x] = source;\nconst read = x;\n",
            "read",
        ),
        (
            "const v = {tag: \"v\"};\nfor (const item of [v]) { const got = item; }\n",
            "got",
        ),
    ] {
        let fixture = support::module_project(&[("app.ts", program)]);
        let project = fixture.load();
        let result = selected(&project, root, Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{program}: {result:?}");
        assert_eq!(
            origins(&fixture, &result),
            json!([object("v")]),
            "{program}"
        );
    }
    // V4b (row 14): the `__proto__` setter stores the array's prototype
    // links; nothing escapes, and an inherited element is read through them.
    let program = "const p = {tag: \"p\"};\nconst arr: any = [];\narr.__proto__ = [p];\nconst read = arr[0];\n";
    let fixture = support::module_project(&[("app.ts", program)]);
    let project = fixture.load();
    let sinks = selected(&project, "p", Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
    let read = selected(&project, "read", Direction::Sources);
    assert_eq!(origins(&fixture, &read), json!([object("p")]), "{read:?}");
    // ArraySetLength converts the value, which may call code; the read
    // stays computed, never the stored value. The conversion's external
    // hooks reach the stored value's sinks, not the later read (V4a2, R8).
    let program =
        "const v = {tag: \"v\"};\nconst arr: any = [v];\narr.length = v;\nconst n = arr.length;\n";
    let fixture = support::module_project(&[("app.ts", program)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "n",
        json!([["app.ts", "computed", "arr.length"]]),
    );
    let sinks = selected(&project, "v", Direction::Sinks);
    assert!(
        has_unknown(&fixture, &sinks, "external_code", "arr.length = v"),
        "{sinks:?}"
    );
    // A pattern's own syntax, in an assignment or a `for … of` head, is no
    // elements destination of what it reads. V4b-2 (rows 4 and 8): `x`
    // holds only the form's deferral, which flows nowhere else.
    for pattern in ["[x] = source;", "for ([x] of [source]) {}"] {
        let text = format!("let x: any;\nconst source = [{{tag: \"s\"}}];\n{pattern}\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let sinks = selected(&fixture.load(), "x", Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Complete, "{pattern}: {sinks:?}");
        assert!(
            sinks.results.iter().all(|r| r.site.kind != "elements"),
            "{pattern}: {sinks:?}"
        );
    }
}

#[test]
fn logical_stores_and_every_literal_key_spelling_reach_the_same_elements() {
    // ECMA-262: `a[k] ??= v` (and ||=, &&=) evaluates to the old value or v
    // and may store v. A template without substitutions, 1.0 and 0x0 spell
    // the numeric names "0", "1" and "0", so they address the elements.
    let text = concat!(
        "const old = {tag: \"old\"};\n",
        "const f = {tag: \"f\"};\n",
        "const g = {tag: \"g\"};\n",
        "const h = {tag: \"h\"};\n",
        "const arr: any = [old];\n",
        "const kept = (arr[0] ??= f);\n",
        "const either = (arr[1] ||= g);\n",
        "const both = (arr[2] &&= h);\n",
        "const template = arr[`0`];\n",
        "const normalized = arr[1.0];\n",
        "const hex = arr[0x0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let all = json!([object("old"), object("f"), object("g"), object("h")]);
    for name in ["kept", "either", "both", "template", "normalized", "hex"] {
        complete(&project, &fixture, name, all.clone());
    }
}

#[test]
fn callbacks_held_in_exported_arrays_are_external_entries_unless_called() {
    for program in [
        "export const handlers = [callback];\n",
        "export const api = {list: [[callback]]};\n",
        "export const list = [{entry: callback}];\n",
        "const handlers = [callback];\nexport function registry() { return handlers; }\nconst unused = registry;\n",
    ] {
        let text = format!(
            "function callback(input: unknown) {{ const received = input; return received; }}\n{program}"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), "received", Direction::Sources);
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
    let text = "function callback(input: unknown) { const received = input; return received; }\nexport const handlers = [callback];\nconst arg = {tag: \"arg\"};\nhandlers[0](arg);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "received", json!([object("arg")]));
}

#[test]
fn arrays_escaping_to_external_code_keep_their_elements_and_callbacks_partial() {
    // An uncalled export returns `list`: external code may then write its
    // elements or call a function held in them, nested arrays included.
    let text = concat!(
        "const payload = {tag: \"payload\"};\n",
        "function callback(input: unknown) { const received = input; return received; }\n",
        "const nested: any[] = [];\n",
        "const list: any[] = [payload, nested];\n",
        "export function expose() { return list; }\n",
        "nested[0] = callback;\n",
        "const later = {tag: \"later\"};\n",
        "list[2] = later;\n",
        "const read = list[0];\n",
        "const nestedRead = list[1][0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["read", "nestedRead", "received"] {
        let result = selected(&project, name, Direction::Sources);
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
    let read = selected(&project, "read", Direction::Sources);
    assert!(
        origins(&fixture, &read)
            .as_array()
            .unwrap()
            .contains(&object("payload")),
        "{read:?}"
    );
    // A store into an external value carries the array out at the store.
    let text = "export function entry(input: any) { input[0] = list; }\nconst list = [{tag: \"payload\"}];\nconst read = list[0];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let sinks = selected(&project, "list", Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Partial, "{sinks:?}");
    assert!(
        has_unknown(&fixture, &sinks, "external_code", "input[0] = list"),
        "{sinks:?}"
    );
    let read = selected(&project, "read", Direction::Sources);
    assert_eq!(read.outcome, Outcome::Partial, "{read:?}");
    assert_eq!(origins(&fixture, &read), json!([object("payload")]));
}

#[test]
fn the_array_elements_fixture_answers_its_frozen_projection() {
    let fixture = Fixture::copy_from_repository("fixtures/value-flow/array-elements");
    let project = fixture.load();
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/value-flow/array-elements/expected.json"
    ))
    .unwrap();
    for case in expected["sources"].as_array().unwrap() {
        let result = selected(&project, case["name"].as_str().unwrap(), Direction::Sources);
        let answered: Vec<_> = result
            .results
            .iter()
            .map(|r| {
                json!([
                    r.site.location.file,
                    r.site.kind,
                    snippet(&fixture, &r.site.location)
                ])
            })
            .collect();
        assert_eq!(json!(answered), case["origins"], "{case}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{case}: {result:?}");
        assert_eq!(json!(result.coverage.assumptions), expected["assumptions"]);
    }
}

fn document(output: &std::process::Output, code: i32) -> Value {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn elements_reach_the_library_direct_cli_and_service_with_one_document_and_text() {
    // Line 3 allocates `[a]` (column 15) and stores `a` (column 16); line 4
    // stores `c`, and line 5 reads both through `first[0]` (column 14).
    let complete = "const a = {tag: \"a\"};\nconst c = {tag: \"c\"};\nconst first = [a];\nfirst[1] = c;\nconst read = first[0];\n";
    let partial = "const a = {tag: \"a\"};\nconst first: any = [a];\nconst read = first.map;\n";
    for (text, root, direction, code) in [
        (complete, "a", "--sinks", 0),
        (complete, "read", "--sources", 0),
        (partial, "read", "--sources", 1),
    ] {
        let service = Service::modules(&[("app.ts", text)]);
        let args = ["--value-flow", "--name", root, direction];
        let result = document(&service.both(&[&args[..], &["--json"]].concat()), code);
        let library = service
            .fixture
            .load()
            .value_flow(request(
                root,
                if direction == "--sinks" {
                    Direction::Sinks
                } else {
                    Direction::Sources
                },
            ))
            .unwrap();
        let library = serde_json::to_value(library).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(result[member], library[member], "{root} {member}");
        }
        let text = service.both(&args);
        assert_eq!(text.status.code(), Some(code), "{text:?}");
        assert!(text.stderr.is_empty(), "{text:?}");
        let text = String::from_utf8(text.stdout).unwrap();
        let lines: &[&str] = match (code, direction) {
            (0, "--sinks") => &[
                "destination app.ts:3:15 elements of array_literal app.ts:3:15",
                "  via elements_store at app.ts:3:16",
                "  via elements_load at app.ts:5:14",
            ],
            (0, _) => &[
                "origin app.ts:1:11 object_literal",
                "origin app.ts:2:11 object_literal",
                "  via elements_store at app.ts:4:1",
            ],
            _ => &[
                "unknown app.ts:3:14 external_code: built-in prototype member; external code is not examined",
            ],
        };
        for line in lines {
            assert!(
                text.lines().any(|l| l == *line),
                "missing {line:?}:\n{text}"
            );
        }
        let elements = result["results"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["kind"] == "elements");
        if direction == "--sinks" {
            let elements = elements.unwrap_or_else(|| panic!("no elements: {result}"));
            assert_eq!(
                elements["owner"],
                json!({"kind": "array_literal", "location": elements["location"]})
            );
            assert!(
                ["key", "name", "role"]
                    .iter()
                    .all(|m| elements.get(m).is_none()),
                "{elements}"
            );
            assert!(elements["path"][0].get("key").is_none(), "{elements}");
        }
    }
}
