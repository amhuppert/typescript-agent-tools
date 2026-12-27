//! Direct object-member declaration roots (plan V3c). Selecting a literal's
//! data member addresses its own field: design Part V's `(allocating origin,
//! exact key)` slot. Expected answers are derived before any product run from
//! ECMA-262 PropertyDefinitionEvaluation (a member defines an own data
//! property of its literal's object), [[Set]] through every alias of that
//! object, [[Get]] at each read, and ToPropertyKey of each member name. The
//! programs are static-only; tools/value-flow-oracle.mjs does not execute
//! them.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{answer, at, delivered, named, relationships, request, root, selected, unknowns};
use serde_json::{Value, json};
use support::QueryFailure;
use support::service::Service;
use typescript_parser::analysis::{AnalysisError, QueryErrorKind, SemanticFailureReason};
use typescript_parser::types::{SelectionFailure, TypeQuery, TypeRequest};
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer};

#[test]
fn a_member_declaration_selects_its_field_with_alias_stores_and_reads() {
    // `{item: a}` defines box's own "item" holding a's object; `alias` is
    // that object, so `alias.item = b` writes the same property and
    // `box.item` reads it. Its sources are both stored values; its sinks are
    // its read, not `other`, which uses `a` without the field.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nconst box = {item: a};\nconst alias = box;\nalias.item = b;\nconst read = box.item;\nconst other = a;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let field = json!(["field", "item", "object_literal", "app.ts:3 {item: a}"]);
    for query in [
        at(&fixture, "app.ts", text, "item: a", "item"),
        named("box.item"),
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
                        ["field_store", "item", "app.ts:3 item: a"]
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
fn a_shorthand_selects_its_own_field_and_its_lexical_uses_select_the_binding() {
    // `{x}` defines an own "x" holding x's value. The token is also the
    // IdentifierReference it reads, but selecting the shorthand addresses
    // its literal's field: each literal owns its own, so `alias.x = y`
    // reaches only two's, and `useX` is no sink of either field. A lexical
    // use of `x` still selects the binding, whose sinks include both fields.
    let text = "const x = {tag: \"x\"};\nconst y = {tag: \"y\"};\nconst one = {x};\nconst two = {x};\nconst alias = two;\nalias.x = y;\nconst fromOne = one.x;\nconst fromTwo = two.x;\nconst useX = x;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let x = json!([
        "object_literal",
        "app.ts:1 {tag: \"x\"}",
        [
            ["initialize", "app.ts:1 x = {tag: \"x\"}"],
            ["field_store", "x", "app.ts:3 x"]
        ]
    ]);
    let one = at(&fixture, "app.ts", text, "one = {x}", "x");
    // The declaration catalog lists no shorthand, so only `--at` reaches it.
    assert!(
        matches!(
            answer(&project, named("one.x"), Direction::Sources),
            ValueFlowAnswer::Unselected(ref selection)
                if matches!(selection.outcome, SelectionFailure::NotFound { .. })
        ),
        "one.x"
    );
    // Q4 asks a different question of this token, which stays pending.
    let Err(AnalysisError::Semantic(error)) = project.type_of(TypeRequest::new(one.clone())) else {
        panic!("a shorthand name became a Q4 answer");
    };
    assert_eq!(
        error.reason,
        SemanticFailureReason::UnsupportedSemanticForm.into()
    );
    assert_eq!(
        error.message,
        "native semantic selection for this syntax role is pending"
    );
    let sources = selected(&project, one.clone(), Direction::Sources);
    assert_eq!(
        root(&fixture, &sources),
        json!(["field", "x", "object_literal", "app.ts:3 {x}"])
    );
    assert_eq!(relationships(&fixture, &sources), json!([x]), "{sources:?}");
    assert_eq!(sources.outcome, Outcome::Complete);
    let sinks = selected(&project, one, Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks),
        json!([[
            "variable",
            "fromOne",
            "app.ts:7 fromOne",
            [
                ["field_load", "x", "app.ts:7 one.x"],
                ["initialize", "app.ts:7 fromOne = one.x"]
            ]
        ]]),
        "{sinks:?}"
    );
    assert_eq!(sinks.outcome, Outcome::Complete);

    let two = at(&fixture, "app.ts", text, "two = {x}", "x");
    let sources = selected(&project, two.clone(), Direction::Sources);
    assert_eq!(
        root(&fixture, &sources),
        json!(["field", "x", "object_literal", "app.ts:4 {x}"])
    );
    assert_eq!(
        relationships(&fixture, &sources),
        json!([
            [
                "object_literal",
                "app.ts:1 {tag: \"x\"}",
                [
                    ["initialize", "app.ts:1 x = {tag: \"x\"}"],
                    ["field_store", "x", "app.ts:4 x"]
                ]
            ],
            [
                "object_literal",
                "app.ts:2 {tag: \"y\"}",
                [
                    ["initialize", "app.ts:2 y = {tag: \"y\"}"],
                    ["field_store", "x", "app.ts:6 alias.x = y"]
                ]
            ]
        ]),
        "{sources:?}"
    );
    let sinks = selected(&project, two, Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks)
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r[1].clone())
            .collect::<Vec<_>>(),
        [json!("fromTwo")],
        "{sinks:?}"
    );

    for lexical in [
        at(&fixture, "app.ts", text, "useX = x", "x"),
        at(&fixture, "app.ts", text, "const x", "x"),
    ] {
        let sinks = selected(&project, lexical, Direction::Sinks);
        assert_eq!(
            root(&fixture, &sinks),
            json!(["variable", "x", "app.ts:1 x"])
        );
        assert_eq!(
            relationships(&fixture, &sinks),
            json!([
                [
                    "field",
                    "x",
                    "app.ts:3 {x}",
                    [["field_store", "x", "app.ts:3 x"]]
                ],
                [
                    "field",
                    "x",
                    "app.ts:4 {x}",
                    [["field_store", "x", "app.ts:4 x"]]
                ],
                [
                    "variable",
                    "fromOne",
                    "app.ts:7 fromOne",
                    [
                        ["field_store", "x", "app.ts:3 x"],
                        ["field_load", "x", "app.ts:7 one.x"],
                        ["initialize", "app.ts:7 fromOne = one.x"]
                    ]
                ],
                [
                    "variable",
                    "fromTwo",
                    "app.ts:8 fromTwo",
                    [
                        ["field_store", "x", "app.ts:4 x"],
                        ["field_load", "x", "app.ts:8 two.x"],
                        ["initialize", "app.ts:8 fromTwo = two.x"]
                    ]
                ],
                [
                    "variable",
                    "useX",
                    "app.ts:9 useX",
                    [["initialize", "app.ts:9 useX = x"]]
                ]
            ]),
            "{sinks:?}"
        );
    }
}

#[test]
fn exact_member_names_select_the_field_their_runtime_key_names() {
    // ToPropertyKey of each name: \u0061 is "a", "\u0063" is "c", 1.50 is
    // "1.5" and 0x10 is "16". Each alias store spells its key differently
    // and stores its own payload, so only the matching field receives it.
    let text = concat!(
        "const p = {tag: \"p\"};\n",
        "const qa = {tag: \"qa\"};\n",
        "const qb = {tag: \"qb\"};\n",
        "const qc = {tag: \"qc\"};\n",
        "const qd = {tag: \"qd\"};\n",
        "const qe = {tag: \"qe\"};\n",
        "const o = {\\u0061: p, \"b\": p, \"\\u0063\": p, 1.50: p, 0x10: p};\n",
        "const alias = o;\n",
        "alias.a = qa;\n",
        "alias[\"b\"] = qb;\n",
        "alias.c = qc;\n",
        "alias[1.5] = qd;\n",
        "alias[\"16\"] = qe;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let owner = "app.ts:7 {\\u0061: p, \"b\": p, \"\\u0063\": p, 1.50: p, 0x10: p}";
    for (member, key, name, payload, store) in [
        (
            "\\u0061",
            "a",
            Some("o.a"),
            (2, "qa"),
            "app.ts:9 alias.a = qa",
        ),
        (
            "\"b\"",
            "b",
            Some("o.b"),
            (3, "qb"),
            "app.ts:10 alias[\"b\"] = qb",
        ),
        (
            "\"\\u0063\"",
            "c",
            Some("o.c"),
            (4, "qc"),
            "app.ts:11 alias.c = qc",
        ),
        ("1.50", "1.5", None, (5, "qd"), "app.ts:12 alias[1.5] = qd"),
        (
            "0x10",
            "16",
            Some("o.16"),
            (6, "qe"),
            "app.ts:13 alias[\"16\"] = qe",
        ),
    ] {
        let (line, tag) = payload;
        let expected = json!([
            [
                "object_literal",
                "app.ts:1 {tag: \"p\"}",
                [
                    ["initialize", "app.ts:1 p = {tag: \"p\"}"],
                    ["field_store", key, format!("app.ts:7 {member}: p")]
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
                    ["field_store", key, store]
                ]
            ]
        ]);
        let mut queries = vec![at(
            &fixture,
            "app.ts",
            text,
            &format!("{member}: p"),
            member,
        )];
        queries.extend(name.map(named));
        for query in queries {
            let sources = selected(&project, query, Direction::Sources);
            assert_eq!(
                root(&fixture, &sources),
                json!(["field", key, "object_literal", owner]),
                "{member}"
            );
            assert_eq!(
                relationships(&fixture, &sources),
                expected,
                "{member}: {sources:?}"
            );
            assert_eq!(sources.outcome, Outcome::Complete, "{member}");
        }
    }
    // An escaped shorthand `{x}` reads x and defines "x".
    let text = "const x = {tag: \"x\"};\nconst esc = {\\u0078};\nconst read = esc.x;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let shorthand = at(&fixture, "app.ts", text, "{\\u0078}", "\\u0078");
    let sources = selected(&project, shorthand.clone(), Direction::Sources);
    assert_eq!(
        root(&fixture, &sources),
        json!(["field", "x", "object_literal", "app.ts:2 {\\u0078}"])
    );
    assert_eq!(
        relationships(&fixture, &sources),
        json!([[
            "object_literal",
            "app.ts:1 {tag: \"x\"}",
            [
                ["initialize", "app.ts:1 x = {tag: \"x\"}"],
                ["field_store", "x", "app.ts:2 \\u0078"]
            ]
        ]])
    );
    assert_eq!(sources.outcome, Outcome::Complete, "{sources:?}");
    let sinks = selected(&project, shorthand, Direction::Sinks);
    assert_eq!(
        relationships(&fixture, &sinks)
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r[1].clone())
            .collect::<Vec<_>>(),
        [json!("read")],
        "{sinks:?}"
    );
}

#[test]
fn duplicate_keys_share_a_field_and_distinct_owners_keep_the_catalog_contract() {
    // `{k: p, "k": q}` defines one own "k", written twice; its two members
    // are one binder symbol and one catalog candidate. `{item: p}` and
    // `{item: q}` are distinct allocations, so their fields stay distinct, in
    // one file or two.
    let app = "export {};\nconst p = {tag: \"p\"};\nconst q = {tag: \"q\"};\nconst dup = {k: p, \"k\": q};\nconst box = {item: p};\nconst twin = {item: q};\n";
    let other = "export {};\nconst local = {tag: \"local\"};\nconst box = {item: local};\n";
    let fixture = support::module_project(&[("app.ts", app), ("other.ts", other)]);
    let project = fixture.load();
    let dup = selected(&project, named("dup.k"), Direction::Sources);
    assert_eq!(
        root(&fixture, &dup),
        json!(["field", "k", "object_literal", "app.ts:4 {k: p, \"k\": q}"])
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
                    ["field_store", "k", "app.ts:4 \"k\": q"]
                ]
            ]
        ]),
        "{dup:?}"
    );
    assert_eq!(dup.outcome, Outcome::Complete);
    for (context, token) in [("{k: p", "k"), ("\"k\": q", "\"k\"")] {
        let by_position = selected(
            &project,
            at(&fixture, "app.ts", app, context, token),
            Direction::Sources,
        );
        assert_eq!(by_position.root, dup.root, "{token}");
        assert_eq!(by_position.results, dup.results, "{token}");
        assert_eq!(by_position.coverage, dup.coverage, "{token}");
    }
    // A shorthand and a quoted member also define one "k". Only the quoted
    // member is a catalog entry.
    let text = "const p = {tag: \"p\"};\nconst q = {tag: \"q\"};\nconst k = p;\nconst mixed = {k, \"k\": q};\n";
    let mixed = support::module_project(&[("app.ts", text)]);
    let mixed_project = mixed.load();
    let expected = json!([
        [
            "object_literal",
            "app.ts:1 {tag: \"p\"}",
            [
                ["initialize", "app.ts:1 p = {tag: \"p\"}"],
                ["initialize", "app.ts:3 k = p"],
                ["field_store", "k", "app.ts:4 k"]
            ]
        ],
        [
            "object_literal",
            "app.ts:2 {tag: \"q\"}",
            [
                ["initialize", "app.ts:2 q = {tag: \"q\"}"],
                ["field_store", "k", "app.ts:4 \"k\": q"]
            ]
        ]
    ]);
    for query in [
        at(&mixed, "app.ts", text, "{k,", "k"),
        at(&mixed, "app.ts", text, "\"k\": q", "\"k\""),
        named("mixed.k"),
    ] {
        let sources = selected(&mixed_project, query.clone(), Direction::Sources);
        assert_eq!(
            root(&mixed, &sources),
            json!(["field", "k", "object_literal", "app.ts:4 {k, \"k\": q}"]),
            "{query:?}"
        );
        assert_eq!(relationships(&mixed, &sources), expected, "{query:?}");
        assert_eq!(sources.outcome, Outcome::Complete, "{query:?}");
    }

    let twin = selected(
        &project,
        at(&fixture, "app.ts", app, "{item: q}", "item"),
        Direction::Sources,
    );
    assert_eq!(
        root(&fixture, &twin),
        json!(["field", "item", "object_literal", "app.ts:6 {item: q}"])
    );
    assert_eq!(
        relationships(&fixture, &twin)
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r[1].clone())
            .collect::<Vec<_>>(),
        [json!("app.ts:3 {tag: \"q\"}")],
        "{twin:?}"
    );

    for (name, expected) in [
        (
            "box.item",
            vec![("box.item", "app.ts", 5), ("box.item", "other.ts", 3)],
        ),
        (
            "item",
            vec![
                ("box.item", "app.ts", 5),
                ("twin.item", "app.ts", 6),
                ("box.item", "other.ts", 3),
            ],
        ),
    ] {
        let ValueFlowAnswer::Unselected(selection) =
            answer(&project, named(name), Direction::Sources)
        else {
            panic!("{name}: expected an ambiguous selection");
        };
        let SelectionFailure::Ambiguous { candidates } = selection.outcome else {
            panic!("{name}: expected an ambiguous selection");
        };
        assert_eq!(
            candidates
                .iter()
                .map(|c| (
                    c.selector.as_deref().unwrap(),
                    c.anchor.as_ref().unwrap().file.as_str(),
                    c.anchor.as_ref().unwrap().line
                ))
                .collect::<Vec<_>>(),
            expected,
            "{name}"
        );
    }
    for (file, origin) in [
        ("app.ts", "app.ts:2 {tag: \"p\"}"),
        ("other.ts", "other.ts:2 {tag: \"local\"}"),
    ] {
        let narrowed = selected(
            &project,
            TypeQuery::Name {
                name: "box.item".into(),
                file: Some(fixture.path(file)),
            },
            Direction::Sources,
        );
        assert_eq!(root(&fixture, &narrowed)[0], "field", "{file}");
        assert_eq!(
            relationships(&fixture, &narrowed)
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r[1].clone())
                .collect::<Vec<_>>(),
            [json!(origin)],
            "{file}: {narrowed:?}"
        );
    }
}

#[test]
fn computed_member_names_keep_their_expression_selection() {
    // A computed name's expression is an ordinary expression or lexical
    // use; its brackets select the member (V3d,
    // tests/value_flow_computed_selection.rs).
    let text = "const v = {tag: \"v\"};\nconst c = {[\"lit\"]: v};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(
        &fixture.load(),
        at(&fixture, "app.ts", text, "[\"lit\"]", "\"lit\""),
        Direction::Sources,
    );
    // The selected expression is the literal's own value slot.
    assert_eq!(
        root(&fixture, &result),
        json!(["literal", "app.ts:2 \"lit\""])
    );
    assert_eq!(
        relationships(&fixture, &result),
        json!([["literal", "app.ts:2 \"lit\"", []]])
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");

    let text = "const k = \"item\";\nconst v = {tag: \"v\"};\nconst c = {[k]: v};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(
        &fixture.load(),
        at(&fixture, "app.ts", text, "[k]", "k"),
        Direction::Sources,
    );
    assert_eq!(
        root(&fixture, &result),
        json!(["variable", "k", "app.ts:1 k"])
    );
    assert_eq!(
        relationships(&fixture, &result),
        json!([[
            "literal",
            "app.ts:1 \"item\"",
            [["initialize", "app.ts:1 k = \"item\""]]
        ]])
    );
    // V3t shares the singleton runtime-key rule with accesses.
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert!(result.coverage.unknowns.is_empty());
}

#[test]
fn a_built_in_member_spelling_adds_no_terminus_to_its_own_field() {
    // The member defines an own "toString"; only an actual read looks up
    // Object.prototype (V3b), so the read stays partial.
    let text =
        "const own = {tag: \"own\"};\nconst o = {toString: own};\nconst read = o.toString;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let member = at(&fixture, "app.ts", text, "toString: own", "toString");
    let sources = selected(&project, member.clone(), Direction::Sources);
    assert_eq!(
        root(&fixture, &sources),
        json!([
            "field",
            "toString",
            "object_literal",
            "app.ts:2 {toString: own}"
        ])
    );
    assert_eq!(
        relationships(&fixture, &sources),
        json!([[
            "object_literal",
            "app.ts:1 {tag: \"own\"}",
            [
                ["initialize", "app.ts:1 own = {tag: \"own\"}"],
                ["field_store", "toString", "app.ts:2 toString: own"]
            ]
        ]])
    );
    assert_eq!(sources.outcome, Outcome::Complete, "{sources:?}");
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
    assert_eq!(sinks.outcome, Outcome::Complete, "{sinks:?}");
    let read = selected(&project, named("read"), Direction::Sources);
    assert_eq!(read.outcome, Outcome::Partial);
    assert_eq!(
        unknowns(&fixture, &read),
        [(
            "external_code".to_string(),
            "app.ts:3 o.toString".to_string()
        )]
    );
}

#[test]
fn type_members_and_data_member_returns_stay_refused() {
    let text = "interface I { item: number }\ntype T = { item: number };\ndeclare const d: { item: number };\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for query in [
        at(&fixture, "app.ts", text, "I { item", "item"),
        at(&fixture, "app.ts", text, "T = { item", "item"),
        at(&fixture, "app.ts", text, "d: { item", "item"),
        named("I.item"),
    ] {
        for direction in [Direction::Sources, Direction::Sinks] {
            let error = project
                .value_flow(request(query.clone(), direction, false))
                .query_error();
            assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget, "{query:?}");
            assert_eq!(
                error.message,
                "types have no runtime value; select a runtime declaration or use"
            );
        }
    }
    // A data member holding a function is not a callable declaration.
    let text = "function f() { return 1; }\nconst o = {run: () => 1, f};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for query in [
        at(&fixture, "app.ts", text, "run:", "run"),
        at(&fixture, "app.ts", text, ", f}", "f"),
        named("o.run"),
    ] {
        let error = project
            .value_flow(request(query.clone(), Direction::Sources, true))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget, "{query:?}");
        assert_eq!(
            error.message,
            "--returns requires a function, method, accessor or class declaration"
        );
    }
}

#[test]
fn unsupported_member_forms_stay_located_deferred_selections() {
    // Async methods, decorated private auto-accessor fields, prototype-initializer forms,
    // nonselectable bigint tokens and destructuring patterns remain deferred:
    // each answer is partial with the
    // selection's own located unknown, never an empty complete answer.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const o = {async m() { return 1; }, get g() { return 1; }, set s(value: number) {}};\n",
        "class C { @decorator accessor #item = 1; }\n",
        "const proto = {__proto__: v};\n",
        "const quoted = {\"__proto__\": v};\n",
        "const big = {1n: v};\n",
        "const lone = {\"\\uD800\": v};\n",
        "let x: unknown;\n",
        "const src = {item: v, x: v};\n",
        "({item: x} = src);\n",
        "({x} = src);\n",
        "const __proto__ = v;\n",
        "const own = {__proto__};\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // V4b-2 (row 3): an async method is a modeled function, so its name
    // selects the field holding it.
    let result = selected(
        &project,
        at(&fixture, "app.ts", text, "m()", "m"),
        Direction::Sources,
    );
    assert_eq!(root(&fixture, &result)[0], "field");
    assert_eq!(result.results.len(), 1, "{result:?}");
    assert_eq!(result.results[0].site.kind, "function");
    // V4b-4 (row 17): a decorated class is admitted, so its private
    // auto-accessor selects its field. No construction exists, so only the
    // domain at the class's first decorator reaches it.
    let query = at(&fixture, "app.ts", text, "accessor #item = 1", "#item");
    for direction in [Direction::Sources, Direction::Sinks] {
        let result = selected(&project, query.clone(), direction);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert_eq!(root(&fixture, &result)[0], "field");
        assert!(result.results.is_empty(), "{result:?}");
        assert_eq!(
            unknowns(&fixture, &result),
            [(
                "unsupported_semantic_form".to_string(),
                "app.ts:3 @decorator".to_string()
            )]
        );
    }
    for (context, token, line) in [
        ("{__proto__", "__proto__", 4),
        ("\"__proto__\"", "\"__proto__\"", 5),
        ("1n", "1n", 6),
        ("({item", "item", 10),
        ("({x}", "x", 11),
    ] {
        let query = at(&fixture, "app.ts", text, context, token);
        for direction in [Direction::Sources, Direction::Sinks] {
            let result = selected(&project, query.clone(), direction);
            assert_eq!(result.outcome, Outcome::Partial, "{token}: {result:?}");
            assert_eq!(root(&fixture, &result)[0], "expression", "{token}");
            assert!(result.results.is_empty(), "{token}: {result:?}");
            assert_eq!(
                unknowns(&fixture, &result),
                [(
                    "unsupported_semantic_form".to_string(),
                    format!("app.ts:{line} {token}")
                )],
                "{token}: {result:?}"
            );
        }
    }
}

#[test]
fn member_roots_reach_both_cli_paths_with_field_identity_and_unchanged_exits() {
    // Line 3 `const box = {item: a};`: `{` at column 13, `item` at 14.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nconst box = {item: a};\nconst alias = box;\nalias.item = b;\nconst read = box.item;\nconst run = {go: () => 1};\nconst twin = {item: b};\n";
    let service = Service::modules(&[("app.ts", text)]);
    let project = service.fixture.load();
    for (direction, flag) in [
        (Direction::Sources, "--sources"),
        (Direction::Sinks, "--sinks"),
    ] {
        let document: Value = serde_json::from_slice(
            &delivered(
                &service.both(&["--value-flow", "--at", "app.ts:3:14", flag, "--json"]),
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
                        position: typescript_parser::source::SourcePosition {
                            line: 3,
                            column: 14,
                        },
                    },
                    direction,
                    false,
                ))
                .unwrap(),
        )
        .unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member], "{flag} {member}");
        }
        assert_eq!(document["root"]["kind"], "field");
        assert_eq!(document["root"]["key"], "item");
        assert_eq!(document["root"]["owner"]["kind"], "object_literal");
    }
    let text = String::from_utf8(
        delivered(
            &service.both(&["--value-flow", "--name", "box.item", "--sources"]),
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
    assert!(
        text.lines()
            .any(|l| l == "  via field_store \"item\" at app.ts:5:1"),
        "{text}"
    );

    // Refused: --returns on a data member holding a function.
    for json in [false, true] {
        let mut args = vec![
            "--value-flow",
            "--at",
            "app.ts:7:14",
            "--returns",
            "--sources",
        ];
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
    // Unselected: two `item` members.
    let output = service.both(&["--value-flow", "--name", "item", "--sources"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty() && !output.stderr.is_empty());

    // Partial: a field of an object that escapes to external code.
    let partial = Service::modules(&[(
        "app.ts",
        "declare function external(value: unknown): void;\nconst a = {tag: \"a\"};\nconst box = {item: a};\nexternal(box);\n",
    )]);
    for json in [false, true] {
        let mut args = vec!["--value-flow", "--at", "app.ts:3:14", "--sources"];
        if json {
            args.push("--json");
        }
        let output = delivered(&partial.both(&args), 1);
        let stdout = String::from_utf8(output.stdout.clone()).unwrap();
        if json {
            let document: Value = serde_json::from_str(&stdout).unwrap();
            assert_eq!(document["outcome"], "partial");
            assert_eq!(document["root"]["kind"], "field");
            assert!(
                document["results"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r["kind"] == "object_literal"
                        && r["location"]["start"] == json!({"line": 2, "column": 11})),
                "{document}"
            );
        } else {
            assert!(
                stdout.starts_with(
                    "value-flow sources of field \"item\" of object_literal app.ts:3:13 (app.ts:3:13): partial"
                ),
                "{stdout}"
            );
        }
    }
}
