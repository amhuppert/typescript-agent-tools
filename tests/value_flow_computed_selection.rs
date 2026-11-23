//! Computed member declaration anchors (plan V3d). Either bracket of a
//! computed property name selects its member declaration: an object-literal
//! data member whose key the facts owner spells exactly addresses the field
//! V3b already solves; positions inside the brackets keep their expression
//! question. Expected answers are derived before any product run from
//! ECMA-262 PropertyDefinitionEvaluation (a computed member defines an own
//! data property under ToPropertyKey of its name's value), [[Set]] through
//! every alias of that object and [[Get]] at each read, checked with Node
//! 24 (`Object.keys({[-0]: 1, [+2]: 1, [1e21]: 1})` is `["0", "2",
//! "1e+21"]`). The programs are static-only; tools/value-flow-oracle.mjs
//! does not execute them.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{answer, at, delivered, named, relationships, request, root, selected, unknowns};
use serde_json::{Value, json};
use support::QueryFailure;
use support::service::Service;
use typescript_parser::analysis::QueryErrorKind;
use typescript_parser::project::Project;
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{
    SelectionFailure, TypeAnswer, TypeQuery, TypeQuestion, TypeRequest,
};
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer};

/// Whether value-flow finds no runtime target at `query`.
fn not_found(project: &Project, query: TypeQuery) -> bool {
    matches!(
        answer(project, query, Direction::Sources),
        ValueFlowAnswer::Unselected(ref selection)
            if matches!(selection.outcome, SelectionFailure::NotFound { .. })
    )
}

#[test]
fn either_bracket_selects_the_field_with_alias_stores_and_reads() {
    // `{["item"]: a}` defines box's own "item" holding a's object; `alias`
    // is that object, so `alias.item = b` writes the same property and
    // `box.item` reads it. `other` uses `a` without the field.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nconst box = {[\"item\"]: a};\nconst alias = box;\nalias.item = b;\nconst read = box.item;\nconst other = a;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let field = json!([
        "field",
        "item",
        "object_literal",
        "app.ts:3 {[\"item\"]: a}"
    ]);
    for query in [
        at(&fixture, "app.ts", text, "{[\"item\"]", "["),
        at(&fixture, "app.ts", text, "\"item\"]: a", "]"),
    ] {
        let sources = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(root(&fixture, &sources), field, "{sources:?}");
        assert_eq!(
            relationships(&fixture, &sources),
            json!([
                [
                    "object_literal",
                    "app.ts:1 {tag: \"a\"}",
                    [
                        ["initialize", "app.ts:1 a = {tag: \"a\"}"],
                        ["field_store", "item", "app.ts:3 [\"item\"]: a"]
                    ]
                ],
                [
                    "object_literal",
                    "app.ts:2 {tag: \"b\"}",
                    [
                        ["initialize", "app.ts:2 b = {tag: \"b\"}"],
                        ["field_store", "item", "app.ts:5 alias.item = b"]
                    ]
                ]
            ]),
            "{sources:?}"
        );
        assert_eq!(sources.outcome, Outcome::Complete, "{sources:?}");
        let sinks = selected(&project, query, Direction::Sinks);
        assert_eq!(root(&fixture, &sinks), field, "{sinks:?}");
        assert_eq!(
            relationships(&fixture, &sinks),
            json!([[
                "variable",
                "read",
                "app.ts:6 read",
                [
                    ["field_load", "item", "app.ts:6 box.item"],
                    ["initialize", "app.ts:6 read = box.item"]
                ]
            ]]),
            "{sinks:?}"
        );
        assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
    }
}

#[test]
fn each_admitted_key_class_selects_the_field_its_runtime_key_names() {
    // ToPropertyKey of each name's value: a string, a template without
    // substitutions, hex 0x10 is "16", 1.50 is "1.5", -1 is "-1", +2 is "2",
    // -0 is "0" and 1e21 is "1e+21". Each alias store spells its key
    // differently and stores its own payload, so only the matching field
    // receives it.
    let text = concat!(
        "const p = {tag: \"p\"};\n",
        "const q0 = {tag: \"q0\"};\n",
        "const q1 = {tag: \"q1\"};\n",
        "const q2 = {tag: \"q2\"};\n",
        "const q3 = {tag: \"q3\"};\n",
        "const q4 = {tag: \"q4\"};\n",
        "const q5 = {tag: \"q5\"};\n",
        "const q6 = {tag: \"q6\"};\n",
        "const q7 = {tag: \"q7\"};\n",
        "const o = {[\"s\"]: p, [`t`]: p, [0x10]: p, [1.50]: p, [-1]: p, [+2]: p, [-0]: p, [1e21]: p};\n",
        "const alias = o;\n",
        "alias.s = q0;\n",
        "alias[\"t\"] = q1;\n",
        "alias[16] = q2;\n",
        "alias[1.5] = q3;\n",
        "alias[\"-1\"] = q4;\n",
        "alias[2] = q5;\n",
        "alias[0] = q6;\n",
        "alias[\"1e+21\"] = q7;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let owner = "app.ts:10 {[\"s\"]: p, [`t`]: p, [0x10]: p, [1.50]: p, [-1]: p, [+2]: p, [-0]: p, [1e21]: p}";
    for (index, (member, key, store)) in [
        ("[\"s\"]", "s", "alias.s = q0"),
        ("[`t`]", "t", "alias[\"t\"] = q1"),
        ("[0x10]", "16", "alias[16] = q2"),
        ("[1.50]", "1.5", "alias[1.5] = q3"),
        ("[-1]", "-1", "alias[\"-1\"] = q4"),
        ("[+2]", "2", "alias[2] = q5"),
        ("[-0]", "0", "alias[0] = q6"),
        ("[1e21]", "1e+21", "alias[\"1e+21\"] = q7"),
    ]
    .into_iter()
    .enumerate()
    {
        let (line, tag) = (index + 2, format!("q{index}"));
        let expected = json!([
            [
                "object_literal",
                "app.ts:1 {tag: \"p\"}",
                [
                    ["initialize", "app.ts:1 p = {tag: \"p\"}"],
                    ["field_store", key, format!("app.ts:10 {member}: p")]
                ]
            ],
            [
                "object_literal",
                format!("app.ts:{line} {{tag: \"{tag}\"}}"),
                [
                    [
                        "initialize",
                        format!("app.ts:{line} {tag} = {{tag: \"{tag}\"}}")
                    ],
                    ["field_store", key, format!("app.ts:{} {store}", index + 12)]
                ]
            ]
        ]);
        let context = format!("{member}: p");
        for bracket in ["[", "]"] {
            let query = at(&fixture, "app.ts", text, &context, bracket);
            let sources = selected(&project, query, Direction::Sources);
            assert_eq!(
                root(&fixture, &sources),
                json!(["field", key, "object_literal", owner]),
                "{member} {bracket}"
            );
            assert_eq!(
                relationships(&fixture, &sources),
                expected,
                "{member} {bracket}: {sources:?}"
            );
            assert_eq!(sources.outcome, Outcome::Complete, "{member} {bracket}");
        }
    }
}

#[test]
fn same_keys_share_a_field_and_distinct_allocations_keep_their_own() {
    // `{k: p, ["k"]: q}` defines one own "k", written twice; the direct
    // name, either bracket and the direct name's catalog entry all address
    // it. `{["item"]: p}` and `{["item"]: q}` are distinct allocations.
    let text = "export {};\nconst p = {tag: \"p\"};\nconst q = {tag: \"q\"};\nconst dup = {k: p, [\"k\"]: q};\nconst box = {[\"item\"]: p};\nconst twin = {[\"item\"]: q};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let dup = selected(&project, named("dup.k"), Direction::Sources);
    assert_eq!(
        root(&fixture, &dup),
        json!([
            "field",
            "k",
            "object_literal",
            "app.ts:4 {k: p, [\"k\"]: q}"
        ])
    );
    assert_eq!(
        relationships(&fixture, &dup),
        json!([
            [
                "object_literal",
                "app.ts:2 {tag: \"p\"}",
                [
                    ["initialize", "app.ts:2 p = {tag: \"p\"}"],
                    ["field_store", "k", "app.ts:4 k: p"]
                ]
            ],
            [
                "object_literal",
                "app.ts:3 {tag: \"q\"}",
                [
                    ["initialize", "app.ts:3 q = {tag: \"q\"}"],
                    ["field_store", "k", "app.ts:4 [\"k\"]: q"]
                ]
            ]
        ]),
        "{dup:?}"
    );
    assert_eq!(dup.outcome, Outcome::Complete);
    for (context, token) in [("{k: p", "k"), ("[\"k\"]: q", "["), ("\"k\"]: q", "]")] {
        let by_position = selected(
            &project,
            at(&fixture, "app.ts", text, context, token),
            Direction::Sources,
        );
        assert_eq!(by_position.root, dup.root, "{context}");
        assert_eq!(by_position.results, dup.results, "{context}");
        assert_eq!(by_position.coverage, dup.coverage, "{context}");
    }
    for (owner, context, origin) in [
        (
            "app.ts:5 {[\"item\"]: p}",
            "\"item\"]: p",
            "app.ts:2 {tag: \"p\"}",
        ),
        (
            "app.ts:6 {[\"item\"]: q}",
            "\"item\"]: q",
            "app.ts:3 {tag: \"q\"}",
        ),
    ] {
        let sources = selected(
            &project,
            at(&fixture, "app.ts", text, context, "]"),
            Direction::Sources,
        );
        assert_eq!(
            root(&fixture, &sources),
            json!(["field", "item", "object_literal", owner])
        );
        assert_eq!(
            relationships(&fixture, &sources)
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r[1].clone())
                .collect::<Vec<_>>(),
            [json!(origin)],
            "{owner}: {sources:?}"
        );
        assert_eq!(sources.outcome, Outcome::Complete, "{owner}");
    }
}

#[test]
fn a_computed_built_in_key_adds_no_terminus_to_its_own_field() {
    // The member defines an own "toString"; only an actual read looks up
    // Object.prototype (V3b), so the field's own answers are complete.
    let text =
        "const own = {tag: \"own\"};\nconst o = {[\"toString\"]: own};\nconst read = o.toString;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (context, bracket) in [("{[", "["), ("\"toString\"]", "]")] {
        let member = at(&fixture, "app.ts", text, context, bracket);
        let sources = selected(&project, member.clone(), Direction::Sources);
        assert_eq!(
            root(&fixture, &sources),
            json!([
                "field",
                "toString",
                "object_literal",
                "app.ts:2 {[\"toString\"]: own}"
            ])
        );
        assert_eq!(
            relationships(&fixture, &sources),
            json!([[
                "object_literal",
                "app.ts:1 {tag: \"own\"}",
                [
                    ["initialize", "app.ts:1 own = {tag: \"own\"}"],
                    ["field_store", "toString", "app.ts:2 [\"toString\"]: own"]
                ]
            ]])
        );
        assert_eq!(sources.outcome, Outcome::Complete, "{bracket}: {sources:?}");
        let sinks = selected(&project, member, Direction::Sinks);
        assert_eq!(
            relationships(&fixture, &sinks),
            json!([[
                "variable",
                "read",
                "app.ts:3 read",
                [
                    ["field_load", "toString", "app.ts:3 o.toString"],
                    ["initialize", "app.ts:3 read = o.toString"]
                ]
            ]])
        );
        assert_eq!(sinks.outcome, Outcome::Complete, "{bracket}: {sinks:?}");
    }
}

#[test]
fn only_the_brackets_themselves_select_the_member() {
    // Interior trivia and the neighboring `{` and `:` select nothing, as
    // before, and trivia does not move the brackets.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const spaced = {[ \"item\" ]: v};\n",
        "const noted = {[/* key */\"item\"]: v};\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (context, token) in [
        ("[ \"item\"", " "),
        ("\"item\" ]", " "),
        ("/* key */", "key"),
        ("{[ \"item\"", "{"),
        ("]: v};\nconst noted", ":"),
    ] {
        assert!(
            not_found(&project, at(&fixture, "app.ts", text, context, token)),
            "{context:?} {token:?}"
        );
    }
    for (owner, context, token) in [
        ("app.ts:2 {[ \"item\" ]: v}", "{[ \"item\"", "["),
        ("app.ts:2 {[ \"item\" ]: v}", "\"item\" ]", "]"),
        ("app.ts:3 {[/* key */\"item\"]: v}", "{[/*", "["),
        ("app.ts:3 {[/* key */\"item\"]: v}", "\"item\"]: v", "]"),
    ] {
        let sources = selected(
            &project,
            at(&fixture, "app.ts", text, context, token),
            Direction::Sources,
        );
        assert_eq!(
            root(&fixture, &sources),
            json!(["field", "item", "object_literal", owner]),
            "{context:?}"
        );
        assert_eq!(sources.outcome, Outcome::Complete, "{context:?}");
    }
    // A nested element access's `]` and an inner call's `)` keep selecting
    // their own expressions; outer brackets project the member under V3t's
    // dynamic-key rules without evaluating these expressions as constants.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const o = {k: \"item\"};\n",
        "const nested = {[o[\"k\"]]: v};\n",
        "function f() { return \"item\"; }\n",
        "const called = {[f()]: v};\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (expression, context, token) in [
        ("app.ts:3 o[\"k\"]", "o[\"k\"]]", "]"),
        ("app.ts:5 f()", "f()]", ")"),
    ] {
        let sources = selected(
            &project,
            at(&fixture, "app.ts", text, context, token),
            Direction::Sources,
        );
        assert_eq!(
            root(&fixture, &sources),
            json!(["expression", expression]),
            "{context:?}"
        );
    }
    for (name, context, token) in [
        ("app.ts:3 [o[\"k\"]]", "{[o", "["),
        ("app.ts:3 [o[\"k\"]]", "\"k\"]]:", "]:"),
        ("app.ts:5 [f()]", "{[f", "["),
        ("app.ts:5 [f()]", "()]", "]"),
    ] {
        let sources = selected(
            &project,
            at(&fixture, "app.ts", text, context, token),
            Direction::Sources,
        );
        assert_eq!(sources.root.kind, "field", "{name}");
        assert_eq!(sources.root.role.as_deref(), Some("unknown_key"));
        assert_eq!(sources.root.key, None);
        assert_eq!(
            sources.outcome,
            Outcome::Complete,
            "{context:?}: {sources:?}"
        );
        assert_eq!(sources.results.len(), 1);
        assert_eq!(sources.results[0].site.location.start.line, 1);
    }
}

#[test]
fn unsupported_computed_members_stay_located_deferred_selections() {
    // V3t admits the computed definitions below. Decorated members and
    // destructuring remain deferred; each bracket retains its located
    // unknown. An async method is a modeled function (V4b-2, row 3): its
    // name selects its field, which holds it.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const k = \"item\";\n",
        "const dynamic = {[k]: v};\n",
        "const template = {[`i${k}`]: v};\n",
        "const wrapped = {[(\"item\")]: v};\n",
        "const big = {[1n]: v};\n",
        "const lone = {[\"\\uD800\"]: v};\n",
        "const proto = {[\"__proto__\"]: v};\n",
        "const o = {async [\"m\"]() { return v; }, get [\"g\"]() { return v; }, set [\"s\"](value: unknown) {}};\n",
        "@decorate class C { [\"item\"] = v; [\"m\"]() { return v; } }\n",
        "let x: unknown;\n",
        "const src = {item: v};\n",
        "({[\"item\"]: x} = src);\n",
        "const {[\"item\"]: y} = src;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for bracket in ["[", "]"] {
        let query = at(&fixture, "app.ts", text, "async [\"m\"]", bracket);
        let result = selected(&project, query, Direction::Sources);
        assert_eq!(root(&fixture, &result)[0], "field");
        assert_eq!(result.results.len(), 1, "{result:?}");
        assert_eq!(result.results[0].site.kind, "function");
    }
    // V4b-4 (row 17): the decorated class is admitted, so its literal
    // computed names select their fields: the instance field (no instance
    // exists) and the prototype's method, each reached by the domain at the
    // class's first decorator.
    for (context, name, method) in [
        ("{ [\"item\"] = v", "[\"item\"]", false),
        ("; [\"m\"]", "[\"m\"]", true),
    ] {
        let start = context.find('[').unwrap();
        let context = format!("{}{name}", &context[..start]);
        for bracket in [0, name.len() - 1] {
            let query = at(&fixture, "app.ts", text, &context, &name[bracket..]);
            for direction in [Direction::Sources, Direction::Sinks] {
                let result = selected(&project, query.clone(), direction);
                assert_eq!(result.outcome, Outcome::Partial, "{context}: {result:?}");
                assert_eq!(root(&fixture, &result)[0], "field", "{context}");
                let functions = usize::from(method && direction == Direction::Sources);
                assert_eq!(result.results.len(), functions, "{context}: {result:?}");
                assert_eq!(
                    unknowns(&fixture, &result),
                    [(
                        "unsupported_semantic_form".to_string(),
                        "app.ts:10 @decorate".to_string()
                    )],
                    "{context} {bracket}: {result:?}"
                );
            }
        }
    }
    for (context, name, line) in [("({[", "[\"item\"]", 13), ("const {[", "[\"item\"]", 14)] {
        let start = context.find('[').unwrap();
        let context = format!("{}{name}", &context[..start]);
        for bracket in [0, name.len() - 1] {
            let query = at(&fixture, "app.ts", text, &context, &name[bracket..]);
            for direction in [Direction::Sources, Direction::Sinks] {
                let result = selected(&project, query.clone(), direction);
                assert_eq!(result.outcome, Outcome::Partial, "{context}: {result:?}");
                assert_eq!(root(&fixture, &result)[0], "expression", "{context}");
                assert!(result.results.is_empty(), "{context}: {result:?}");
                assert_eq!(
                    unknowns(&fixture, &result),
                    [(
                        "unsupported_semantic_form".to_string(),
                        format!("app.ts:{line} {name}")
                    )],
                    "{context} {bracket}: {result:?}"
                );
            }
        }
    }
}

#[test]
fn type_members_and_data_member_returns_stay_refused() {
    let text = "interface I { [\"item\"]: number }\ntype T = { [\"item\"]: number };\ndeclare const d: { [\"item\"]: number };\nconst o = {[\"run\"]: () => 1};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (context, token) in [
        ("I { [", "["),
        ("\"item\"]: number }\ntype", "]"),
        ("T = { [", "["),
        ("d: { [", "["),
    ] {
        for direction in [Direction::Sources, Direction::Sinks] {
            let error = project
                .value_flow(request(
                    at(&fixture, "app.ts", text, context, token),
                    direction,
                    false,
                ))
                .query_error();
            assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget, "{context}");
            assert_eq!(
                error.message,
                "types have no runtime value; select a runtime declaration or use"
            );
        }
    }
    // A data member holding a function is not a callable declaration.
    for (context, token) in [("{[\"run\"]", "["), ("\"run\"]", "]")] {
        let error = project
            .value_flow(request(
                at(&fixture, "app.ts", text, context, token),
                Direction::Sources,
                true,
            ))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget, "{context}");
        assert_eq!(
            error.message,
            "--returns requires a function, method, accessor or class declaration"
        );
    }
}

#[test]
fn computed_names_stay_absent_from_the_catalog_and_from_q4_brackets() {
    // The catalog lists no computed name, even a literal one. Q4 asks no new
    // question at a bracket, and its literal keeps its expression type.
    let text = "const a = {tag: \"a\"};\nconst box = {[\"item\"]: a};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["box.item", "item"] {
        assert!(not_found(&project, named(name)), "{name}");
    }
    for (context, token) in [("{[", "["), ("\"item\"]", "]")] {
        let answer = project
            .type_of(TypeRequest::new(at(
                &fixture, "app.ts", text, context, token,
            )))
            .unwrap();
        assert!(
            matches!(
                answer,
                TypeAnswer::Unselected(ref selection)
                    if matches!(selection.outcome, SelectionFailure::NotFound { .. })
            ),
            "{token}: {answer:?}"
        );
    }
    let TypeAnswer::Selected(literal) = project
        .type_of(TypeRequest::new(at(
            &fixture,
            "app.ts",
            text,
            "[\"item\"]",
            "\"item\"",
        )))
        .unwrap()
    else {
        panic!("the computed name's literal lost its expression type");
    };
    assert_eq!(literal.target.kind, TypeQuestion::Expression);
    assert_eq!(literal.description.summary, "\"item\"");
}

#[test]
fn computed_roots_reach_both_cli_paths_with_field_identity_and_unchanged_exits() {
    // Line 3 `const box = {["item"]: a};`: `{` at column 13, `[` at 14, `]`
    // at 21. Line 7 `const run = {["go"]: () => 1};`: `[` at 14. Line 8
    // `interface I { ["item"]: number }`: `[` at 15.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nconst box = {[\"item\"]: a};\nconst alias = box;\nalias.item = b;\nconst read = box.item;\nconst run = {[\"go\"]: () => 1};\ninterface I { [\"item\"]: number }\n";
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for column in [14, 21] {
        let at = format!("app.ts:3:{column}");
        for (direction, flag) in [
            (Direction::Sources, "--sources"),
            (Direction::Sinks, "--sinks"),
        ] {
            let document: Value = serde_json::from_slice(
                &delivered(
                    &service.both(&["--value-flow", "--at", &at, flag, "--json"]),
                    0,
                )
                .stdout,
            )
            .unwrap();
            let library = serde_json::to_value(
                project
                    .value_flow(request(
                        TypeQuery::At {
                            file: service.fixture.path("app.ts"),
                            position: SourcePosition { line: 3, column },
                        },
                        direction,
                        false,
                    ))
                    .unwrap(),
            )
            .unwrap();
            for member in ["outcome", "root", "results", "coverage"] {
                assert_eq!(document[member], library[member], "{at} {flag} {member}");
            }
            assert_eq!(document["outcome"], "complete");
            assert_eq!(document["root"]["kind"], "field");
            assert_eq!(document["root"]["key"], "item");
            assert_eq!(document["root"]["owner"]["kind"], "object_literal");
        }
    }
    let text = String::from_utf8(
        delivered(
            &service.both(&["--value-flow", "--at", "app.ts:3:21", "--sources"]),
            0,
        )
        .stdout,
    )
    .unwrap();
    assert_eq!(
        text.lines().next(),
        Some(
            "value-flow sources of field \"item\" of object_literal app.ts:3:13 (app.ts:3:13): complete — 2 results, 0 unknowns; universe: 1 searched files, closed project, unmodified built-ins, source semantics"
        ),
        "{text}"
    );
    for via in [
        "  via field_store \"item\" at app.ts:3:14",
        "  via field_store \"item\" at app.ts:5:1",
    ] {
        assert!(text.lines().any(|l| l == via), "{via}: {text}");
    }
    // Refused: --returns on a data member, and a type member's bracket.
    for (at, returns) in [("app.ts:7:14", true), ("app.ts:8:15", false)] {
        for json in [false, true] {
            let mut args = vec!["--value-flow", "--at", at, "--sources"];
            if returns {
                args.push("--returns");
            }
            if json {
                args.push("--json");
            }
            let output = service.both(&args);
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            if json {
                let document: Value = serde_json::from_slice(&output.stdout).unwrap();
                assert_eq!(document["outcome"], "error");
                assert_eq!(document["error"]["kind"], "UnsupportedTarget");
            } else {
                assert!(
                    output.stdout.is_empty() && !output.stderr.is_empty(),
                    "{output:?}"
                );
            }
        }
    }
    // Unselected: no catalog entry, and the neighboring `{`.
    for args in [
        ["--value-flow", "--name", "box.item", "--sources"],
        ["--value-flow", "--at", "app.ts:3:13", "--sources"],
    ] {
        let output = service.both(&[&args[..], &["--json"]].concat());
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(document["outcome"], "not_found", "{args:?}");
        let output = service.both(&args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty() && !output.stderr.is_empty());
    }

    // An object key's conversion hooks are external calls at line 4's
    // brackets; they reach neither field's stored data (V4a2, R8). Both
    // declarations project their data, complete.
    let partial = Service::modules(&[(
        "app.ts",
        "const a = {tag: \"a\"};\nconst box = {[\"item\"]: a};\nconst k = {};\nconst dynamic = {[k]: a};\n",
    )]);
    for (at, header, root) in [
        (
            "app.ts:2:21",
            "value-flow sources of field \"item\" of object_literal app.ts:2:13 (app.ts:2:13): complete — 1 results, 0 unknowns",
            "field",
        ),
        (
            "app.ts:4:18",
            "value-flow sources of field unknown_key of object_literal app.ts:4:17 (app.ts:4:17): complete — 1 results, 0 unknowns",
            "field",
        ),
    ] {
        for json in [false, true] {
            let mut args = vec!["--value-flow", "--at", at, "--sources"];
            if json {
                args.push("--json");
            }
            let stdout = String::from_utf8(delivered(&partial.both(&args), 0).stdout).unwrap();
            if json {
                let document: Value = serde_json::from_str(&stdout).unwrap();
                assert_eq!(document["outcome"], "complete");
                assert_eq!(document["root"]["kind"], root);
                assert_eq!(document["coverage"]["unknowns"], json!([]), "{at}");
            } else {
                assert!(stdout.starts_with(header), "{stdout}");
            }
        }
    }
}
