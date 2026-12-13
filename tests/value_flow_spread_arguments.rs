//! Array and rest-array spread arguments of ordinary calls (plan V3h).
//! Expected answers come from ECMA-262 ArgumentListEvaluation (a spread
//! iterates its operand, and each value it yields is one argument),
//! FunctionDeclarationInstantiation, EvaluateCall and design Part V, before
//! any product run. A built-in array (an `array_literal` or `rest` origin)
//! yields its one index-insensitive elements slot through a `spread` step at
//! the spread; the array itself is never an argument through it. Positions
//! are exact before the first spread, where `argument` keeps its one-based
//! index. A spread's values and every later argument may reach each fixed
//! parameter at or after the count of ordinary arguments before them, plus
//! the rest elements, without an index: lengths are not tracked, so an
//! empty array does not make a later position exact. Iterating any other
//! value may run code: a located effect at the spread whose reason is the
//! value's own (`external_code`) or `unsupported_semantic_form`, whatever
//! the callee consumes. Each program is an isolated fixture with no deferred
//! effect that could mask a missing one, unless it tests one.
//! tools/value-flow-oracle.mjs executes fixtures/value-flow/spread-arguments
//! and checks its observed payloads as lower bounds
//! (docs/value-flow-v3h-evidence.md); the inline programs are static-only.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{delivered, named, origins, request, selected, spelled, unknowns, witnesses};
use serde_json::{Value, json};
use support::Fixture;
use support::service::Service;
use typescript_parser::project::Project;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowResult};

fn sources(project: &Project, name: &str) -> ValueFlowResult {
    selected(project, named(name), Direction::Sources)
}
fn sinks(project: &Project, name: &str) -> ValueFlowResult {
    selected(project, named(name), Direction::Sinks)
}
fn complete(project: &Project, fixture: &Fixture, name: &str, expected: Value) {
    let result = sources(project, name);
    assert_eq!(origins(fixture, &result), expected, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}
fn literal(line: usize, tag: &str) -> Value {
    json!([
        "object_literal",
        format!("app.ts:{line} {{tag: \"{tag}\"}}")
    ])
}
fn literals(payloads: &[(usize, &str)]) -> Value {
    json!(
        payloads
            .iter()
            .map(|&(line, tag)| literal(line, tag))
            .collect::<Vec<_>>()
    )
}
fn initialize(line: usize, tag: &str) -> Value {
    json!([
        "initialize",
        format!("app.ts:{line} {tag} = {{tag: \"{tag}\"}}")
    ])
}

const ITERATION: &str = "iteration of a value other than an array literal or rest array is not modeled; its iterator may run code, so the values it yields are unknown";

const POSITIONS: &str = concat!(
    "const head = {tag: \"head\"};\n",
    "const first = {tag: \"first\"};\n",
    "const middle = {tag: \"middle\"};\n",
    "const second = {tag: \"second\"};\n",
    "const after = {tag: \"after\"};\n",
    "const last = {tag: \"last\"};\n",
    "const xs = [first];\n",
    "const ys = [second];\n",
    "function four(p0: object, p1: object, p2: object, p3: object) { const r0 = p0; const r1 = p1; const r2 = p2; const r3 = p3; }\n",
    "four(head, ...xs, middle, ...ys, after, last);\n",
);

#[test]
fn exact_prefixes_and_lower_bounds_distribute_spread_contents_and_later_arguments() {
    // head is at runtime position 0. xs yields from position 1, the count of
    // ordinary arguments before it; middle follows a spread, so it too may
    // be anywhere from 1. ys and after start at 2, last at 3. Neither array
    // is ever an argument.
    let fixture = support::module_project(&[("app.ts", POSITIONS)]);
    let project = fixture.load();
    complete(&project, &fixture, "r0", literals(&[(1, "head")]));
    complete(
        &project,
        &fixture,
        "r1",
        literals(&[(2, "first"), (3, "middle")]),
    );
    complete(
        &project,
        &fixture,
        "r2",
        literals(&[(2, "first"), (3, "middle"), (4, "second"), (5, "after")]),
    );
    complete(
        &project,
        &fixture,
        "r3",
        literals(&[
            (2, "first"),
            (3, "middle"),
            (4, "second"),
            (5, "after"),
            (6, "last"),
        ]),
    );

    // The exact prefix keeps its one-based index; every spread-dependent
    // transfer, fixed parameters included, omits it.
    let call = "app.ts:10 four(head, ...xs, middle, ...ys, after, last)";
    let r1 = sources(&project, "r1");
    assert_eq!(
        witnesses(&fixture, &r1),
        json!([
            [
                "object_literal",
                "app.ts:2 {tag: \"first\"}",
                [
                    initialize(2, "first"),
                    ["elements_store", "app.ts:7 first"],
                    ["spread", "app.ts:10 ...xs"],
                    ["argument", call],
                    ["initialize", "app.ts:9 r1 = p1"]
                ]
            ],
            [
                "object_literal",
                "app.ts:3 {tag: \"middle\"}",
                [
                    initialize(3, "middle"),
                    ["argument", call],
                    ["initialize", "app.ts:9 r1 = p1"]
                ]
            ]
        ]),
        "{r1:?}"
    );
    let parameter = |name: &str, index: Option<usize>, through: &[Value]| {
        let mut argument = vec![json!("argument")];
        argument.extend(index.map(|i| json!(i)));
        argument.push(json!(call));
        let mut path = through.to_vec();
        path.push(json!(argument));
        let number = &name[1..];
        let mut read = path.clone();
        read.push(json!([
            "initialize",
            format!("app.ts:9 r{number} = p{number}")
        ]));
        (
            json!(["variable", name, format!("app.ts:9 {name}"), path]),
            json!([
                "variable",
                format!("r{number}"),
                format!("app.ts:9 r{number}"),
                read
            ]),
        )
    };
    let destinations = |parameters: &[&str], index: Option<usize>, through: &[Value]| {
        let (bound, read): (Vec<_>, Vec<_>) = parameters
            .iter()
            .map(|name| parameter(name, index, through))
            .unzip();
        bound.into_iter().chain(read).collect::<Vec<_>>()
    };
    for (root, expected) in [
        ("head", destinations(&["p0"], Some(1), &[])),
        ("middle", destinations(&["p1", "p2", "p3"], None, &[])),
        ("last", destinations(&["p3"], None, &[])),
        ("after", destinations(&["p2", "p3"], None, &[])),
        (
            "first",
            std::iter::once(json!([
                "elements",
                {"owner": ["array_literal", "app.ts:7 [first]"]},
                "app.ts:7 [first]",
                [["elements_store", "app.ts:7 first"]]
            ]))
            .chain(destinations(
                &["p1", "p2", "p3"],
                None,
                &[
                    json!(["elements_store", "app.ts:7 first"]),
                    json!(["spread", "app.ts:10 ...xs"]),
                ],
            ))
            .collect(),
        ),
    ] {
        let result = sinks(&project, root);
        assert_eq!(
            witnesses(&fixture, &result),
            json!(expected),
            "{root}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{root}: {result:?}");
    }
}

#[test]
fn fixed_and_rest_targets_empty_spreads_and_no_rest_calls_follow_the_one_rule() {
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "const b = {tag: \"b\"};\n",
        "const c = {tag: \"c\"};\n",
        "const d = {tag: \"d\"};\n",
        "const e = {tag: \"e\"};\n",
        "const xs = [b];\n",
        "const ys = [c];\n",
        "const none: object[] = [];\n",
        "function split(first: object, ...more: object[]) { const one = first; const many = more[0]; const all = more; }\n",
        "function pair(left: object, right: object) { const l = left; const r = right; }\n",
        "split(...xs);\n",
        "split(a, ...ys);\n",
        "pair(d, e, ...xs);\n",
        "pair(...none, e);\n",
        "pair(a, d);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // `split(...xs)` may pass b at position 0 or later: `first` and the rest
    // elements. After `a`, ys yields only into the rest elements. The rest
    // binding holds its own array, never xs or ys.
    complete(&project, &fixture, "one", literals(&[(1, "a"), (2, "b")]));
    complete(&project, &fixture, "many", literals(&[(2, "b"), (3, "c")]));
    complete(
        &project,
        &fixture,
        "all",
        json!([["rest", "app.ts:9 ...more: object[]"]]),
    );
    // Without a rest parameter, xs after two arguments reaches nothing. The
    // empty array adds no value, and e after it may still be at 0 or 1.
    // `pair(a, d)` is the no-spread control.
    complete(
        &project,
        &fixture,
        "l",
        literals(&[(1, "a"), (4, "d"), (5, "e")]),
    );
    complete(&project, &fixture, "r", literals(&[(4, "d"), (5, "e")]));

    let through = json!([
        ["elements_store", "app.ts:6 b"],
        ["spread", "app.ts:11 ...xs"],
        ["argument", "app.ts:11 split(...xs)"]
    ]);
    let extend = |path: &Value, more: &[Value]| {
        let mut path = path.as_array().unwrap().clone();
        path.extend_from_slice(more);
        json!(path)
    };
    let b = sinks(&project, "b");
    assert_eq!(
        witnesses(&fixture, &b),
        json!([
            [
                "elements",
                {"owner": ["array_literal", "app.ts:6 [b]"]},
                "app.ts:6 [b]",
                [["elements_store", "app.ts:6 b"]]
            ],
            ["variable", "first", "app.ts:9 first", through],
            [
                "elements",
                {"owner": ["rest", "app.ts:9 ...more: object[]"]},
                "app.ts:9 ...more: object[]",
                through
            ],
            [
                "variable",
                "one",
                "app.ts:9 one",
                extend(&through, &[json!(["initialize", "app.ts:9 one = first"])])
            ],
            [
                "variable",
                "many",
                "app.ts:9 many",
                extend(
                    &through,
                    &[
                        json!(["elements_load", "app.ts:9 more[0]"]),
                        json!(["initialize", "app.ts:9 many = more[0]"])
                    ]
                )
            ]
        ]),
        "{b:?}"
    );
    assert_eq!(b.outcome, Outcome::Complete, "{b:?}");
    // e is exactly argument 2 before a spread, and position-uncertain after
    // an empty one.
    let e = sinks(&project, "e");
    assert_eq!(
        witnesses(&fixture, &e),
        json!([
            [
                "variable",
                "left",
                "app.ts:10 left",
                [["argument", "app.ts:14 pair(...none, e)"]]
            ],
            [
                "variable",
                "right",
                "app.ts:10 right",
                [["argument", 2, "app.ts:13 pair(d, e, ...xs)"]]
            ],
            [
                "variable",
                "l",
                "app.ts:10 l",
                [
                    ["argument", "app.ts:14 pair(...none, e)"],
                    ["initialize", "app.ts:10 l = left"]
                ]
            ],
            [
                "variable",
                "r",
                "app.ts:10 r",
                [
                    ["argument", 2, "app.ts:13 pair(d, e, ...xs)"],
                    ["initialize", "app.ts:10 r = right"]
                ]
            ]
        ]),
        "{e:?}"
    );
    assert_eq!(e.outcome, Outcome::Complete, "{e:?}");
}

#[test]
fn aliased_returned_forwarded_and_late_operands_and_contents_share_one_transfer() {
    // xs reaches the spread through an alias and gains `late` after the
    // call; make returns its array; apply forwards its rest array to a
    // callback; relay's parameter receives its array only when relay is
    // called. Every payload reaches `got`; no container does.
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "const b = {tag: \"b\"};\n",
        "const c = {tag: \"c\"};\n",
        "const d = {tag: \"d\"};\n",
        "const late = {tag: \"late\"};\n",
        "function take(x: object) { const got = x; }\n",
        "const xs = [a];\n",
        "const alias = xs;\n",
        "take(...alias);\n",
        "function make() { return [b]; }\n",
        "take(...make());\n",
        "function apply(fn: (x: object) => void, ...args: object[]) { fn(...args); }\n",
        "apply(take, c);\n",
        "function relay(list: object[]) { take(...list); }\n",
        "relay([d]);\n",
        "alias[1] = late;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let got = sources(&project, "got");
    let read = json!(["initialize", "app.ts:6 got = x"]);
    assert_eq!(
        witnesses(&fixture, &got),
        json!([
            [
                "object_literal",
                "app.ts:1 {tag: \"a\"}",
                [
                    initialize(1, "a"),
                    ["elements_store", "app.ts:7 a"],
                    ["spread", "app.ts:9 ...alias"],
                    ["argument", "app.ts:9 take(...alias)"],
                    read
                ]
            ],
            [
                "object_literal",
                "app.ts:2 {tag: \"b\"}",
                [
                    initialize(2, "b"),
                    ["elements_store", "app.ts:10 b"],
                    ["spread", "app.ts:11 ...make()"],
                    ["argument", "app.ts:11 take(...make())"],
                    read
                ]
            ],
            [
                "object_literal",
                "app.ts:3 {tag: \"c\"}",
                [
                    initialize(3, "c"),
                    ["argument", 2, "app.ts:13 apply(take, c)"],
                    ["spread", "app.ts:12 ...args"],
                    ["argument", "app.ts:12 fn(...args)"],
                    read
                ]
            ],
            [
                "object_literal",
                "app.ts:4 {tag: \"d\"}",
                [
                    initialize(4, "d"),
                    ["elements_store", "app.ts:15 d"],
                    ["spread", "app.ts:14 ...list"],
                    ["argument", "app.ts:14 take(...list)"],
                    read
                ]
            ],
            [
                "object_literal",
                "app.ts:5 {tag: \"late\"}",
                [
                    initialize(5, "late"),
                    ["elements_store", "app.ts:16 alias[1] = late"],
                    ["spread", "app.ts:9 ...alias"],
                    ["argument", "app.ts:9 take(...alias)"],
                    read
                ]
            ]
        ]),
        "{got:?}"
    );
    assert_eq!(got.outcome, Outcome::Complete, "{got:?}");
}

#[test]
fn every_possible_callee_receives_spread_contents_and_recursive_spreads_terminate() {
    // chosen may hold left or right; a callback loaded from an array is
    // called optionally with an array literal spread as its argument; again
    // spreads its own rest array into itself.
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "const b = {tag: \"b\"};\n",
        "function left(x: object) { const fromLeft = x; }\n",
        "function right(y: object) { const fromRight = y; }\n",
        "let chosen = left;\n",
        "chosen = right;\n",
        "const xs = [a];\n",
        "chosen(...xs);\n",
        "const handlers = [left];\n",
        "handlers[0]?.(...[b]);\n",
        "function again(...items: object[]) { const got = items[0]; again(...items); }\n",
        "again(a);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "fromLeft",
        literals(&[(1, "a"), (2, "b")]),
    );
    complete(&project, &fixture, "fromRight", literals(&[(1, "a")]));
    complete(&project, &fixture, "got", literals(&[(1, "a")]));
}

#[test]
fn unmodeled_iteration_is_a_located_effect_whatever_the_callee_consumes() {
    // (program, root, its expected origins, the unknowns it must report).
    // V4b-2 (row 8, interim): the iteration of a value other than an array
    // is a deferral at the spread, local to its operand and yields, so
    // `quiet`, which reads an unrelated payload, is `complete`, and a
    // parameter reports only the spread's unknown.
    let quiet = "const other = {tag: \"other\"};\nconst quiet = other;\n";
    for (program, root, expected, reported) in [
        // A string is iterable at runtime, but its iteration is deferred.
        (
            format!("{quiet}function zero() {{}}\nconst text = \"ab\";\nzero(...text);\n"),
            "quiet",
            literals(&[(1, "other")]),
            vec![],
        ),
        // An external caller's argument keeps its reason, though the call
        // binds nothing. The export's entry reaches its captures only
        // through the body (R9), so it is not on `quiet`'s flow.
        (
            format!("{quiet}function zero() {{}}\nexport function entry(list: any) {{ zero(...list); }}\n"),
            "quiet",
            literals(&[(1, "other")]),
            vec![],
        ),
        // A plain object is no array: it is never the argument, and its
        // iteration is the only source of the parameter's values.
        (
            "function one(x: any) { const got = x; }\nconst box: any = {tag: \"box\"};\none(...box);\n"
                .to_string(),
            "got",
            json!([]),
            vec![("unsupported_semantic_form", "app.ts:3 ...box")],
        ),
        // An operand that may be an array or a string keeps the array's
        // elements beside the string's effect.
        (
            "const a = {tag: \"a\"};\nfunction one(x: any) { const got = x; }\nlet maybe: any = [a];\nmaybe = \"text\";\none(...maybe);\n"
                .to_string(),
            "got",
            literals(&[(1, "a")]),
            vec![("unsupported_semantic_form", "app.ts:5 ...maybe")],
        ),
    ] {
        let fixture = support::module_project(&[("app.ts", &program)]);
        let result = sources(&fixture.load(), root);
        assert_eq!(origins(&fixture, &result), expected, "{program}: {result:?}");
        let reported: Vec<_> = reported
            .iter()
            .map(|&(reason, site)| (reason.to_string(), site.to_string()))
            .collect();
        assert_eq!(unknowns(&fixture, &result), reported, "{program}: {result:?}");
        if reported.is_empty() {
            assert_eq!(result.outcome, Outcome::Complete, "{program}: {result:?}");
            continue;
        }
        assert_eq!(result.outcome, Outcome::Partial, "{program}: {result:?}");
        // Captured callable escape may add the export entry, but the spread
        // still owns its distinct located iteration uncertainty.
        let spread = result.coverage.unknowns.iter().find(|u| u.message == ITERATION).unwrap();
        assert_eq!(spelled(&fixture, &spread.location), reported.last().unwrap().1);
        assert_eq!(spread.message, ITERATION, "{program}: {result:?}");
    }
}

#[test]
fn array_literal_spreads_and_for_of_iterate_arrays_as_spread_arguments_do() {
    // Calls and ordinary construction share spread iteration. V4e-2 (rows 6
    // and 8): an array-literal spread and `for … of` read their operand
    // through the same iteration rule, so an array yields its elements
    // there too. Until V4e-2 each was a deferral at its site into which its
    // operand escaped (`app.ts:6 ...ys`, `app.ts:9 for (const item of zs)
    // {}`). Each form keeps its own array.
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "const xs = [a];\n",
        "function one(x: object) { const got = x; }\n",
        "one(...xs);\n",
        "const ys = [a];\nconst copy = [...ys];\n",
        "new one(...xs);\n",
        "const zs = [a];\nfor (const item of zs) { const looped = item; }\n",
        "const fromCopy = copy[0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for root in ["got", "looped", "fromCopy"] {
        let result = sources(&project, root);
        assert_eq!(
            origins(&fixture, &result),
            literals(&[(1, "a")]),
            "{root}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{root}: {result:?}");
    }
    for array in ["ys", "zs"] {
        let result = selected(&project, named(array), Direction::Sinks);
        assert_eq!(result.outcome, Outcome::Complete, "{array}: {result:?}");
        assert!(
            unknowns(&fixture, &result).is_empty(),
            "{array}: {result:?}"
        );
    }
}

#[test]
fn spread_relationships_reach_the_library_direct_cli_and_service_with_one_document_and_text() {
    let complete = concat!(
        "const head = {tag: \"head\"};\n",
        "const item = {tag: \"item\"};\n",
        "const xs = [item];\n",
        "function pair(first: object, second: object) { const got = second; }\n",
        "pair(head, ...xs);\n",
    );
    // V4b-2 (row 8, interim): iterating a value other than an array is a
    // deferral at the spread, which the parameter receives.
    let partial = concat!(
        "const other = {tag: \"other\"};\n",
        "const quiet = other;\n",
        "function one(x: any) { const fromOther = x; }\n",
        "one(...(quiet as any));\n",
    );
    let column = |text: &str, token: &str| support::position(text, text.find(token).unwrap());
    let first = column(complete, "first:");
    let second = column(complete, "second:");
    let spread = column(complete, "...xs");
    let operand = column(partial, "...(quiet");
    for (text, root, direction, code, lines) in [
        (
            complete,
            "head",
            "--sinks",
            0,
            vec![
                format!("destination app.ts:4:{} variable first", first.column),
                "  via argument 1 at app.ts:5:1".to_string(),
            ],
        ),
        (
            complete,
            "item",
            "--sinks",
            0,
            vec![
                format!("destination app.ts:4:{} variable second", second.column),
                "  via elements_store at app.ts:3:13".to_string(),
                format!("  via spread at app.ts:5:{}", spread.column),
                "  via argument at app.ts:5:1".to_string(),
            ],
        ),
        (
            complete,
            "got",
            "--sources",
            0,
            vec![
                "origin app.ts:2:14 object_literal".to_string(),
                "  via elements_store at app.ts:3:13".to_string(),
                format!("  via spread at app.ts:5:{}", spread.column),
                "  via argument at app.ts:5:1".to_string(),
            ],
        ),
        (
            partial,
            "fromOther",
            "--sources",
            1,
            vec![format!(
                "unknown app.ts:4:{} unsupported_semantic_form: {ITERATION}",
                operand.column
            )],
        ),
    ] {
        let service = Service::modules(&[("app.ts", text)]);
        let args = ["--value-flow", "--name", root, direction];
        let json_output = delivered(&service.both(&[&args[..], &["--json"]].concat()), code);
        let document: Value = serde_json::from_slice(&json_output.stdout).unwrap();
        let library = service
            .fixture
            .load()
            .value_flow(request(
                named(root),
                if direction == "--sinks" {
                    Direction::Sinks
                } else {
                    Direction::Sources
                },
                false,
            ))
            .unwrap();
        let library = serde_json::to_value(library).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member], "{root} {member}");
        }
        let text_output = delivered(&service.both(&args), code);
        let text = String::from_utf8(text_output.stdout).unwrap();
        for line in &lines {
            assert!(text.lines().any(|l| l == line), "missing {line:?}:\n{text}");
        }
        // head, the exact first argument, reaches only `first`; xs starts at
        // position 1, so its item never reaches `first`.
        let results = document["results"].as_array().unwrap();
        let names: Vec<_> = results.iter().filter_map(|r| r["name"].as_str()).collect();
        match root {
            "head" => assert_eq!(names, ["first"], "{document}"),
            "item" => assert_eq!(names, ["second", "got"], "{document}"),
            "got" => assert_eq!(results.len(), 1, "{document}"),
            _ => {}
        }
        // A spread-dependent argument step has no `index` member at all.
        if root == "item" {
            let second = results
                .iter()
                .find(|r| r["name"] == "second")
                .unwrap_or_else(|| panic!("{document}"));
            let argument = &second["path"][2];
            assert_eq!(argument["step"], "argument", "{second}");
            assert!(argument.get("index").is_none(), "{second}");
            assert_eq!(second["path"][1]["step"], "spread", "{second}");
        }
    }
}

#[test]
fn the_spread_arguments_fixture_answers_its_frozen_projection() {
    let fixture = Fixture::copy_from_repository("fixtures/value-flow/spread-arguments");
    let project = fixture.load();
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/value-flow/spread-arguments/expected.json"
    ))
    .unwrap();
    for case in expected["sources"].as_array().unwrap() {
        let result = sources(&project, case["name"].as_str().unwrap());
        let answered: Vec<_> = result
            .results
            .iter()
            .map(|r| {
                let location = &r.site.location;
                let text = std::fs::read_to_string(fixture.path(&location.file)).unwrap();
                let offset = |position| {
                    (0..=text.len())
                        .find(|&byte| {
                            text.is_char_boundary(byte)
                                && support::position(&text, byte) == position
                        })
                        .unwrap()
                };
                json!([
                    location.file,
                    r.site.kind,
                    &text[offset(location.start)..offset(location.end)]
                ])
            })
            .collect();
        assert_eq!(json!(answered), case["origins"], "{case}: {result:?}");
        assert_eq!(result.outcome, Outcome::Complete, "{case}: {result:?}");
        assert_eq!(json!(result.coverage.assumptions), expected["assumptions"]);
    }
}
