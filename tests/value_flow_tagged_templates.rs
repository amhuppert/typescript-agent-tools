//! Ordinary tagged-template calls (plan V3i). Expected answers come from
//! ECMA-262 EvaluateCall, ArgumentListEvaluation (a tagged template's
//! arguments are its template object, then each substitution's value),
//! GetTemplateObject, FunctionDeclarationInstantiation and design Part V,
//! before any product run. Each template site has one `template_strings`
//! array and one distinct `template_raw` array, both at the template span
//! (its backticks, without the tag or type arguments), shared by every
//! execution of the site; the strings array's own `raw` field holds the raw
//! array. Each literal piece is one `computed` origin at its token, which
//! both arrays' elements hold, except that an invalid escape leaves the
//! cooked element `undefined`, which has no origin. Substitutions pass
//! unchanged, without string conversion, as arguments 2 onward; the call's
//! value is what the tag returns. Each program is an isolated fixture with
//! no deferred effect that could mask a missing one, unless it tests one.
//! tools/value-flow-oracle.mjs executes fixtures/value-flow/tagged-templates
//! and checks its observed payloads as lower bounds
//! (docs/value-flow-v3i-evidence.md); the inline programs are static-only.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{at, delivered, named, origins, request, selected, unknowns, witnesses};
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
fn traced(project: &Project, fixture: &Fixture, name: &str, expected: Value) {
    let result = sources(project, name);
    assert_eq!(witnesses(fixture, &result), expected, "{name}: {result:?}");
    assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
}
fn literal(line: usize, tag: &str) -> Value {
    json!([
        "object_literal",
        format!("app.ts:{line} {{tag: \"{tag}\"}}")
    ])
}
fn initialize(line: usize, tag: &str) -> Value {
    json!([
        "initialize",
        format!("app.ts:{line} {tag} = {{tag: \"{tag}\"}}")
    ])
}
fn computed(line: usize, piece: &str) -> Value {
    json!(["computed", format!("app.ts:{line} {piece}")])
}

#[test]
fn each_site_has_one_strings_array_holding_its_own_raw_array_whatever_runs_it() {
    // make runs one site twice; other`same` is another site with the same
    // spelling. Each strings array holds its raw array under raw, and both
    // hold the site's one piece; raw.raw and other absent keys add nothing.
    let text = concat!(
        "function keep(strings: any) { return strings; }\n",
        "function make() { return keep`same`; }\n",
        "const first = make();\n",
        "const again = make();\n",
        "function other(strings: any) { return strings; }\n",
        "const different = other`same`;\n",
        "const raw = first.raw;\n",
        "const rawRaw = first.raw.raw;\n",
        "const piece = first[0];\n",
        "const rawPiece = first.raw[0];\n",
        "const size = first.length;\n",
        "const otherRaw = different.raw;\n",
        "const named = first.missing;\n",
        "const builtin = first.join;\n",
        "const rawBuiltin = first.raw.map;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let returned = |binding: &str, line: usize| {
        json!([[
            "template_strings",
            "app.ts:2 `same`",
            [
                ["argument", 1, "app.ts:2 keep`same`"],
                ["return", "app.ts:1 return strings;"],
                ["return", "app.ts:2 return keep`same`;"],
                ["initialize", format!("app.ts:{line} {binding} = make()")]
            ]
        ]])
    };
    traced(&project, &fixture, "first", returned("first", 3));
    traced(&project, &fixture, "again", returned("again", 4));
    traced(
        &project,
        &fixture,
        "different",
        json!([[
            "template_strings",
            "app.ts:6 `same`",
            [
                ["argument", 1, "app.ts:6 other`same`"],
                ["return", "app.ts:5 return strings;"],
                ["initialize", "app.ts:6 different = other`same`"]
            ]
        ]]),
    );
    traced(
        &project,
        &fixture,
        "raw",
        json!([[
            "template_raw",
            "app.ts:2 `same`",
            [
                ["field_store", "raw", "app.ts:2 `same`"],
                ["field_load", "raw", "app.ts:7 first.raw"],
                ["initialize", "app.ts:7 raw = first.raw"]
            ]
        ]]),
    );
    traced(
        &project,
        &fixture,
        "otherRaw",
        json!([[
            "template_raw",
            "app.ts:6 `same`",
            [
                ["field_store", "raw", "app.ts:6 `same`"],
                ["field_load", "raw", "app.ts:12 different.raw"],
                ["initialize", "app.ts:12 otherRaw = different.raw"]
            ]
        ]]),
    );
    // Raw and cooked elements share the piece's one computed origin; the
    // piece is never a literal and never the array.
    traced(
        &project,
        &fixture,
        "piece",
        json!([[
            "computed",
            "app.ts:2 `same`",
            [
                ["elements_store", "app.ts:2 `same`"],
                ["elements_load", "app.ts:9 first[0]"],
                ["initialize", "app.ts:9 piece = first[0]"]
            ]
        ]]),
    );
    traced(
        &project,
        &fixture,
        "rawPiece",
        json!([[
            "computed",
            "app.ts:2 `same`",
            [
                ["elements_store", "app.ts:2 `same`"],
                ["elements_load", "app.ts:10 first.raw[0]"],
                ["initialize", "app.ts:10 rawPiece = first.raw[0]"]
            ]
        ]]),
    );
    complete(
        &project,
        &fixture,
        "size",
        json!([computed(11, "first.length")]),
    );
    complete(&project, &fixture, "rawRaw", json!([]));
    complete(&project, &fixture, "named", json!([]));
    // Both arrays end their lookup at Array.prototype, which is external.
    for (name, read) in [
        ("builtin", "app.ts:14 first.join"),
        ("rawBuiltin", "app.ts:15 first.raw.map"),
    ] {
        let result = sources(&project, name);
        assert_eq!(origins(&fixture, &result), json!([]), "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Partial, "{name}: {result:?}");
        assert_eq!(
            unknowns(&fixture, &result),
            [("external_code".to_string(), read.to_string())],
            "{name}: {result:?}"
        );
    }
}

#[test]
fn strings_are_argument_one_and_substitutions_bind_fixed_and_rest_parameters_unchanged() {
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "const b = {tag: \"b\"};\n",
        "function fixed(strings: any, first: any, second: any) { const s = strings; const x = first; const y = second; return second; }\n",
        "const result = fixed`head${a}middle${b}tail`;\n",
        "function rest(strings: any, ...values: any[]) { const v = values[0]; const all = values; }\n",
        "rest`${a}${b}`;\n",
        "function only(strings: any) { const o = strings; }\n",
        "only`${a}`;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let call = "app.ts:4 fixed`head${a}middle${b}tail`";
    traced(
        &project,
        &fixture,
        "s",
        json!([[
            "template_strings",
            "app.ts:4 `head${a}middle${b}tail`",
            [
                ["argument", 1, call],
                ["initialize", "app.ts:3 s = strings"]
            ]
        ]]),
    );
    // Each substitution is its own object, never a string conversion.
    traced(
        &project,
        &fixture,
        "x",
        json!([[
            "object_literal",
            "app.ts:1 {tag: \"a\"}",
            [
                initialize(1, "a"),
                ["argument", 2, call],
                ["initialize", "app.ts:3 x = first"]
            ]
        ]]),
    );
    traced(
        &project,
        &fixture,
        "y",
        json!([[
            "object_literal",
            "app.ts:2 {tag: \"b\"}",
            [
                initialize(2, "b"),
                ["argument", 3, call],
                ["initialize", "app.ts:3 y = second"]
            ]
        ]]),
    );
    // The call's value is the tag's return, never the strings array.
    traced(
        &project,
        &fixture,
        "result",
        json!([[
            "object_literal",
            "app.ts:2 {tag: \"b\"}",
            [
                initialize(2, "b"),
                ["argument", 3, call],
                ["return", "app.ts:3 return second;"],
                [
                    "initialize",
                    "app.ts:4 result = fixed`head${a}middle${b}tail`"
                ]
            ]
        ]]),
    );
    // --at on the call's closing backtick selects the call's value.
    let value = selected(
        &project,
        at(&fixture, "app.ts", text, "tail`;", "`"),
        Direction::Sources,
    );
    assert_eq!(
        origins(&fixture, &value),
        json!([literal(2, "b")]),
        "{value:?}"
    );
    assert_eq!(value.outcome, Outcome::Complete, "{value:?}");
    let call = "app.ts:6 rest`${a}${b}`";
    let element = |line: usize, tag: &str, index: usize| {
        json!([
            "object_literal",
            format!("app.ts:{line} {{tag: \"{tag}\"}}"),
            [
                initialize(line, tag),
                ["argument", index, call],
                ["elements_load", "app.ts:5 values[0]"],
                ["initialize", "app.ts:5 v = values[0]"]
            ]
        ])
    };
    traced(
        &project,
        &fixture,
        "v",
        json!([element(1, "a", 2), element(2, "b", 3)]),
    );
    complete(
        &project,
        &fixture,
        "all",
        json!([["rest", "app.ts:5 ...values: any[]"]]),
    );
    traced(
        &project,
        &fixture,
        "o",
        json!([[
            "template_strings",
            "app.ts:8 `${a}`",
            [
                ["argument", 1, "app.ts:8 only`${a}`"],
                ["initialize", "app.ts:7 o = strings"]
            ]
        ]]),
    );
    // a is argument 2 of each call: fixed's first parameter, rest's
    // elements, and nothing of only, which has no parameter there.
    let a = sinks(&project, "a");
    assert_eq!(
        witnesses(&fixture, &a),
        json!([
            [
                "variable",
                "first",
                "app.ts:3 first",
                [["argument", 2, "app.ts:4 fixed`head${a}middle${b}tail`"]]
            ],
            [
                "variable",
                "x",
                "app.ts:3 x",
                [
                    ["argument", 2, "app.ts:4 fixed`head${a}middle${b}tail`"],
                    ["initialize", "app.ts:3 x = first"]
                ]
            ],
            [
                "elements",
                {"owner": ["rest", "app.ts:5 ...values: any[]"]},
                "app.ts:5 ...values: any[]",
                [["argument", 2, call]]
            ],
            [
                "variable",
                "v",
                "app.ts:5 v",
                [
                    ["argument", 2, call],
                    ["elements_load", "app.ts:5 values[0]"],
                    ["initialize", "app.ts:5 v = values[0]"]
                ]
            ]
        ]),
        "{a:?}"
    );
    assert_eq!(a.outcome, Outcome::Complete, "{a:?}");
}

#[test]
fn aliases_and_every_possible_tag_receive_the_call_and_return_their_own_results() {
    // chosen may hold left or right; left returns its strings array, right
    // its substitution. Returns are context-insensitive: left's return holds
    // both sites' arrays.
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "function left(strings: any, value: any) { const fromLeft = value; return strings; }\n",
        "function right(strings: any, value: any) { const fromRight = value; return value; }\n",
        "const alias = left;\n",
        "let chosen = left;\n",
        "chosen = right;\n",
        "const viaAlias = alias`x${a}`;\n",
        "const viaChosen = chosen`y${a}`;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "fromLeft", json!([literal(1, "a")]));
    complete(&project, &fixture, "fromRight", json!([literal(1, "a")]));
    let strings = |line: usize, template: &str| {
        json!(["template_strings", format!("app.ts:{line} {template}")])
    };
    complete(
        &project,
        &fixture,
        "viaAlias",
        json!([strings(7, "`x${a}`"), strings(8, "`y${a}`")]),
    );
    complete(
        &project,
        &fixture,
        "viaChosen",
        json!([
            literal(1, "a"),
            strings(7, "`x${a}`"),
            strings(8, "`y${a}`")
        ]),
    );
}

#[test]
fn spreading_strings_or_raw_passes_their_pieces_never_the_substitutions() {
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "function take(first: any, second: any) { const p0 = first; const p1 = second; }\n",
        "function pieces(strings: any, value: any) { take(...strings); take(...strings.raw); }\n",
        "pieces`one${a}two`;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let spread = |piece: &str| {
        json!([
            "computed",
            format!("app.ts:4 {piece}"),
            [
                ["elements_store", format!("app.ts:4 {piece}")],
                ["spread", "app.ts:3 ...strings"],
                ["argument", "app.ts:3 take(...strings)"],
                ["initialize", "app.ts:2 p0 = first"]
            ]
        ])
    };
    traced(
        &project,
        &fixture,
        "p0",
        json!([spread("`one${"), spread("}two`")]),
    );
    complete(
        &project,
        &fixture,
        "p1",
        json!([computed(4, "`one${"), computed(4, "}two`")]),
    );
    let a = sinks(&project, "a");
    assert_eq!(
        witnesses(&fixture, &a),
        json!([[
            "variable",
            "value",
            "app.ts:3 value",
            [["argument", 2, "app.ts:4 pieces`one${a}two`"]]
        ]]),
        "{a:?}"
    );
    assert_eq!(a.outcome, Outcome::Complete, "{a:?}");
}

#[test]
fn an_invalid_escape_leaves_its_cooked_element_without_an_origin_and_keeps_its_raw_piece() {
    // The parser's invalid-escape flag, per piece: the sole token, a head, a
    // middle and a tail, for unicode, hexadecimal, decimal and braced
    // escapes; a valid escape keeps its cooked piece.
    let text = concat!(
        "function cooked(strings: any) { const value = strings[0]; const raw = strings.raw[0]; }\n",
        "cooked`\\unicode`;\n",
        "cooked`\\xyz${0}middle${0}tail`;\n",
        "cooked`head${0}\\1${0}tail`;\n",
        "cooked`head${0}middle${0}\\u{zz}`;\n",
        "cooked`fine\\n`;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "value",
        json!([
            computed(3, "}middle${"),
            computed(3, "}tail`"),
            computed(4, "`head${"),
            computed(4, "}tail`"),
            computed(5, "`head${"),
            computed(5, "}middle${"),
            computed(6, "`fine\\n`"),
        ]),
    );
    complete(
        &project,
        &fixture,
        "raw",
        json!([
            computed(2, "`\\unicode`"),
            computed(3, "`\\xyz${"),
            computed(3, "}middle${"),
            computed(3, "}tail`"),
            computed(4, "`head${"),
            computed(4, "}\\1${"),
            computed(4, "}tail`"),
            computed(5, "`head${"),
            computed(5, "}middle${"),
            computed(5, "}\\u{zz}`"),
            computed(6, "`fine\\n`"),
        ]),
    );
}

#[test]
fn tagged_structure_adds_no_conversion_while_untagged_templates_and_types_keep_their_rules() {
    // Type arguments and template literal types are erased; an untagged
    // no-substitution template is still a literal, also as a substitution.
    // Nothing here is deferred, so every answer is complete.
    let text = concat!(
        "const a = {tag: \"a\"};\n",
        "function pass<T>(strings: any, value: T) { const s = strings; return value; }\n",
        "const same = pass`${a}`;\n",
        "const typed = pass<object>`x${a}`;\n",
        "type Shape = `x${string}`;\n",
        "const plain = `text`;\n",
        "function nest(strings: any, value: any) { const nested = value; }\n",
        "nest`outer${`inner`}`;\n",
        "const quiet = a;\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "s",
        json!([
            ["template_strings", "app.ts:3 `${a}`"],
            ["template_strings", "app.ts:4 `x${a}`"]
        ]),
    );
    traced(
        &project,
        &fixture,
        "same",
        json!([[
            "object_literal",
            "app.ts:1 {tag: \"a\"}",
            [
                initialize(1, "a"),
                ["argument", 2, "app.ts:3 pass`${a}`"],
                ["return", "app.ts:2 return value;"],
                ["initialize", "app.ts:3 same = pass`${a}`"]
            ]
        ]]),
    );
    complete(&project, &fixture, "typed", json!([literal(1, "a")]));
    complete(
        &project,
        &fixture,
        "plain",
        json!([["literal", "app.ts:6 `text`"]]),
    );
    complete(
        &project,
        &fixture,
        "nested",
        json!([["literal", "app.ts:8 `inner`"]]),
    );
    complete(&project, &fixture, "quiet", json!([literal(1, "a")]));
}

#[test]
fn untagged_templates_external_tags_deferred_substitutions_and_escapes_stay_located() {
    // (program, root, its expected origins, the unknowns it must report).
    let quiet = "const a = {tag: \"a\"};\nconst quiet = a;\n";
    let keep =
        "const a = {tag: \"a\"};\nfunction keep(strings: any, value: any) { const got = value; }\n";
    for (program, root, expected, reported) in [
        // Untagged ToString now calls conversion hooks at the expression;
        // Object.prototype's terminus preserves external uncertainty.
        (
            format!("{quiet}const text = `x${{a}}y`;\n"),
            "quiet",
            json!([literal(1, "a")]),
            vec![("external_code", "app.ts:3 `x${a}y`")],
        ),
        // So does one that is a tagged template's substitution, which the
        // tag receives as it is. In this script the global tag binding is
        // shared with other scripts, which may call it: its parameter takes
        // the binding's unknown at its declaration (R4).
        (
            format!("{keep}keep`outer${{`inner${{a}}`}}`;\n"),
            "got",
            json!([computed(3, "`inner${a}`")]),
            vec![
                ("external_code", "app.ts:2 keep"),
                ("external_code", "app.ts:3 `inner${a}`"),
            ],
        ),
        // Conversion retains its own site.
        (
            format!("{keep}keep`${{+a}}`;\n"),
            "got",
            json!([computed(3, "+a")]),
            vec![
                ("external_code", "app.ts:2 keep"),
                ("external_code", "app.ts:3 +a"),
            ],
        ),
        // An external tag is an external call, as is a tag that is no
        // function.
        (
            format!(
                "{quiet}export function entry(external: any) {{ const result = external`x${{a}}`; }}\n"
            ),
            "quiet",
            json!([literal(1, "a")]),
            vec![("external_code", "app.ts:3 external`x${a}`")],
        ),
        (
            format!("{quiet}const box = {{tag: \"box\"}};\nbox`x${{a}}`;\n"),
            "quiet",
            json!([literal(1, "a")]),
            vec![("external_code", "app.ts:4 box`x${a}`")],
        ),
        // A strings array returned by an uncalled export escapes, as any
        // array does.
        (
            format!(
                "{quiet}function keep(strings: any) {{ return strings; }}\nexport function make() {{ return keep`x`; }}\n"
            ),
            "quiet",
            json!([literal(1, "a")]),
            vec![
                (
                    "external_code",
                    "app.ts:4 export function make() { return keep`x`; }",
                ),
                ("external_code", "app.ts:4 keep`x`"),
            ],
        ),
    ] {
        // The global tag's cases are about script-global bindings.
        let fixture = if program.contains("function keep(") {
            support::project(&[("app.ts", &program)])
        } else {
            support::module_project(&[("app.ts", &program)])
        };
        let result = sources(&fixture.load(), root);
        assert_eq!(
            origins(&fixture, &result),
            expected,
            "{program}: {result:?}"
        );
        // C-V0l: external calls can mutate a's storage, not replace the
        // immutable identity returned by this independent alias.
        assert_eq!(
            result.outcome,
            if root == "quiet" {
                Outcome::Complete
            } else {
                Outcome::Partial
            },
            "{program}: {result:?}"
        );
        let reported = if root == "quiet" { vec![] } else { reported };
        let reported: Vec<_> = reported
            .iter()
            .map(|&(reason, site)| (reason.to_string(), site.to_string()))
            .collect();
        assert_eq!(
            unknowns(&fixture, &result),
            reported,
            "{program}: {result:?}"
        );
    }
}

#[test]
fn a_tagged_template_in_an_optional_chain_stays_deferred_as_typescript_rejects_it() {
    // TypeScript checkGrammarTaggedTemplateChain (TS1358) rejects a tag
    // after `?.` and a tag inside an optional chain, which JavaScript cannot
    // parse; parentheses end the chain, so their tag is an ordinary call.
    let program = |call: &str| {
        format!(
            "const a = {{tag: \"a\"}};\nconst quiet = a;\nfunction keep(strings: any, value: any) {{ const got = value; }}\nconst o = {{keep}};\n{call};\n"
        )
    };
    // V4b-2 (row 31): the form is a deferral at its site, into which the tag
    // and each substitution escape; an unrelated `quiet` stays `complete`.
    let message = "a tagged template in an optional chain, which TypeScript rejects (TS1358), is a deferral here";
    for call in ["keep?.`x${a}`", "o?.keep`x${a}`"] {
        let fixture = support::module_project(&[("app.ts", &program(call))]);
        let project = fixture.load();
        let result = sources(&project, "quiet");
        assert_eq!(
            origins(&fixture, &result),
            json!([literal(1, "a")]),
            "{call}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{call}: {result:?}");
        let sinks = selected(&project, named("a"), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Partial, "{call}: {sinks:?}");
        assert_eq!(
            unknowns(&fixture, &sinks),
            [(
                "unsupported_semantic_form".to_string(),
                format!("app.ts:5 {call}")
            )],
            "{call}: {sinks:?}"
        );
        assert_eq!(sinks.coverage.unknowns[0].message, message, "{call}");
        let got = sources(&project, "got");
        assert_eq!(origins(&fixture, &got), json!([]), "{call}: {got:?}");
    }
    let fixture = support::module_project(&[("app.ts", &program("(o?.keep)`x${a}`"))]);
    complete(&fixture.load(), &fixture, "got", json!([literal(1, "a")]));
}

#[test]
fn tagged_relationships_reach_the_library_direct_cli_and_service_with_one_document_and_text() {
    let complete = concat!(
        "const a = {tag: \"a\"};\n",
        "function tag(strings: any, value: any) { const s = strings; const got = value; return strings.raw; }\n",
        "const raw = tag`x${a}`;\n",
    );
    let partial = concat!(
        "const a = {tag: \"a\"};\n",
        "const quiet = a;\n",
        "export function entry(external: any) { const result = external`x${a}`; }\n",
    );
    // An invalid escape leaves its cooked element without an origin.
    let escaped = concat!(
        "const a = {tag: \"a\"};\n",
        "function tag(strings: any, value: any) { const cooked = strings[0]; const rawPiece = strings.raw[0]; }\n",
        "tag`\\unicode${a}ok`;\n",
    );
    let column =
        |text: &str, token: &str| support::position(text, text.find(token).unwrap()).column;
    let template = column(complete, "`x${a}`");
    let call = column(complete, "tag`x");
    let s = column(complete, "s = strings");
    let read = column(complete, "strings.raw");
    let returned = column(complete, "return strings.raw");
    let value = column(complete, "value: any");
    let head = column(escaped, "`\\unicode");
    let tail = column(escaped, "}ok`");
    let load = column(escaped, "strings[0]");
    for (text, root, direction, code, lines) in [
        (
            complete,
            "s",
            "--sources",
            0,
            vec![
                format!("origin app.ts:3:{template} template_strings"),
                format!("  via argument 1 at app.ts:3:{call}"),
                format!("  via initialize at app.ts:2:{s}"),
            ],
        ),
        (
            complete,
            "raw",
            "--sources",
            0,
            vec![
                format!("origin app.ts:3:{template} template_raw"),
                format!("  via field_store \"raw\" at app.ts:3:{template}"),
                format!("  via field_load \"raw\" at app.ts:2:{read}"),
                format!("  via return at app.ts:2:{returned}"),
                "  via initialize at app.ts:3:7".to_string(),
            ],
        ),
        (
            complete,
            "a",
            "--sinks",
            0,
            vec![
                format!("destination app.ts:2:{value} variable value"),
                format!("  via argument 2 at app.ts:3:{call}"),
            ],
        ),
        (partial, "quiet", "--sources", 0, vec![]),
        (
            escaped,
            "cooked",
            "--sources",
            0,
            vec![
                format!("origin app.ts:3:{tail} computed"),
                format!("  via elements_store at app.ts:3:{tail}"),
                format!("  via elements_load at app.ts:2:{load}"),
            ],
        ),
        (
            escaped,
            "rawPiece",
            "--sources",
            0,
            vec![
                format!("origin app.ts:3:{head} computed"),
                format!("origin app.ts:3:{tail} computed"),
            ],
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
        let printed = String::from_utf8(text_output.stdout).unwrap();
        for line in &lines {
            assert!(
                printed.lines().any(|l| l == line),
                "missing {line:?}:\n{printed}"
            );
        }
        let results = document["results"].as_array().unwrap();
        match root {
            "s" | "raw" => {
                let [origin] = &results[..] else {
                    panic!("{document}")
                };
                let kind = if root == "s" {
                    "template_strings"
                } else {
                    "template_raw"
                };
                assert_eq!(origin["kind"], kind, "{document}");
                // The template span, without the tag.
                assert_eq!(
                    origin["location"]["start"],
                    json!({"line": 3, "column": template}),
                    "{document}"
                );
                if root == "s" {
                    assert_eq!(origin["path"][0]["step"], "argument", "{origin}");
                    assert_eq!(origin["path"][0]["index"], 1, "{origin}");
                } else {
                    assert_eq!(origin["path"][0]["step"], "field_store", "{origin}");
                    assert_eq!(origin["path"][0]["key"], "raw", "{origin}");
                }
            }
            "a" => {
                let names: Vec<_> = results.iter().filter_map(|r| r["name"].as_str()).collect();
                assert_eq!(names, ["value", "got"], "{document}");
                assert_eq!(results[0]["path"][0]["index"], 2, "{document}");
            }
            "cooked" | "rawPiece" => {
                let pieces: Vec<_> = results
                    .iter()
                    .map(|r| (r["kind"].clone(), r["location"]["start"]["column"].clone()))
                    .collect();
                let mut expected = vec![(json!("computed"), json!(tail))];
                if root == "rawPiece" {
                    expected.insert(0, (json!("computed"), json!(head)));
                }
                assert_eq!(pieces, expected, "{document}");
            }
            _ => {}
        }
    }
}

#[test]
fn the_tagged_templates_fixture_answers_its_frozen_projection() {
    let fixture = Fixture::copy_from_repository("fixtures/value-flow/tagged-templates");
    let project = fixture.load();
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/value-flow/tagged-templates/expected.json"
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

#[test]
fn a_spread_copies_a_template_objects_own_raw() {
    // GetTemplateObject defines `raw` on the strings array, an own
    // property a copy takes (V4p-1's copies follow own properties only).
    let text = "function tag(s: any) { return { ...s }; }\nconst got = tag`a`.raw;\n";
    let fixture = support::module_project(&[("main.ts", text)]);
    let project = fixture.load();
    let result = sources(&project, "got");
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert!(
        result.results.iter().any(|r| r.site.kind == "template_raw"),
        "{result:?}"
    );
}
