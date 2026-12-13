//! Ordinary rest-parameter arrays (plan V3g). Expected answers come from
//! ECMA-262 FunctionDeclarationInstantiation (a trailing rest parameter is
//! bound to a new array, CreateArrayFromList of the arguments after the
//! fixed parameters, even when there are none), EvaluateCall, [[Get]] and
//! [[Set]], and design Part V, before any product run: one array-kind `rest`
//! origin per function, at its parameter, owning V3e's one index-insensitive
//! elements slot. The binding holds that array, never its contents. Fixed
//! arguments keep their parameters; every extra argument enters the
//! elements under its one-based runtime argument index. Calls share their
//! function's array (context-insensitive) and two functions' arrays never
//! merge, whatever their names. TypeScript 7.0.2 erases a `this` parameter,
//! which takes no argument. Each program is an isolated fixture with no
//! deferred effect that could mask a missing one, unless it tests one.
//! tools/value-flow-oracle.mjs executes fixtures/value-flow/rest-parameters
//! and checks its observed payloads as lower bounds
//! (docs/value-flow-v3g-evidence.md); the inline programs are static-only.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{at, delivered, named, origins, request, selected, spelled, steps, unknowns, witnesses};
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
fn rest(line: usize, parameter: &str) -> Value {
    json!(["rest", format!("app.ts:{line} {parameter}")])
}

const SPLIT: &str = concat!(
    "const a = {tag: \"a\"};\n",
    "const b = {tag: \"b\"};\n",
    "const c = {tag: \"c\"};\n",
    "function split(head: object, ...tail: object[]) { const first = head; const items = tail; const item = tail[0]; return tail; }\n",
    "const all = split(a, b, c);\n",
    "const none = split(a);\n",
);

#[test]
fn fixed_arguments_bind_their_parameters_and_extra_arguments_enter_the_rest_elements() {
    // `split(a, b, c)`: `a` is argument 1, bound to `head`; `b` and `c` are
    // arguments 2 and 3, the rest array's elements. `split(a)` passes no
    // extra argument, yet still allocates the array: the binding holds it,
    // never `b` or `c`, and returning it returns the array.
    let fixture = support::module_project(&[("app.ts", SPLIT)]);
    let project = fixture.load();
    let parameter = "app.ts:4 ...tail: object[]";
    let item = sources(&project, "item");
    let through = |line: usize, tag: &str, index: usize| {
        json!([
            "object_literal",
            format!("app.ts:{line} {{tag: \"{tag}\"}}"),
            [
                [
                    "initialize",
                    format!("app.ts:{line} {tag} = {{tag: \"{tag}\"}}")
                ],
                ["argument", index, "app.ts:5 split(a, b, c)"],
                ["elements_load", "app.ts:4 tail[0]"],
                ["initialize", "app.ts:4 item = tail[0]"]
            ]
        ])
    };
    assert_eq!(
        witnesses(&fixture, &item),
        json!([through(2, "b", 2), through(3, "c", 3)]),
        "{item:?}"
    );
    assert_eq!(item.outcome, Outcome::Complete, "{item:?}");
    let items = sources(&project, "items");
    assert_eq!(
        witnesses(&fixture, &items),
        json!([[
            "rest",
            parameter,
            [["rest", parameter], ["initialize", "app.ts:4 items = tail"]]
        ]]),
        "{items:?}"
    );
    assert_eq!(items.outcome, Outcome::Complete, "{items:?}");
    for (name, line, call) in [("all", 5, "split(a, b, c)"), ("none", 6, "split(a)")] {
        let result = sources(&project, name);
        assert_eq!(
            witnesses(&fixture, &result),
            json!([[
                "rest",
                parameter,
                [
                    ["rest", parameter],
                    ["return", "app.ts:4 return tail;"],
                    ["initialize", format!("app.ts:{line} {name} = {call}")]
                ]
            ]]),
            "{name}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
    }
    complete(&project, &fixture, "first", json!([literal(1, "a")]));

    // Sinks: the fixed argument reaches the parameter and its use, never
    // the elements; each extra argument reaches the elements, located at
    // the rest parameter, and the element read.
    let a = sinks(&project, "a");
    assert_eq!(
        witnesses(&fixture, &a),
        json!([
            [
                "variable",
                "head",
                "app.ts:4 head",
                [["argument", 1, "app.ts:5 split(a, b, c)"]]
            ],
            [
                "variable",
                "first",
                "app.ts:4 first",
                [
                    ["argument", 1, "app.ts:5 split(a, b, c)"],
                    ["initialize", "app.ts:4 first = head"]
                ]
            ]
        ]),
        "{a:?}"
    );
    assert_eq!(a.outcome, Outcome::Complete, "{a:?}");
    for (name, index) in [("b", 2), ("c", 3)] {
        let result = sinks(&project, name);
        assert_eq!(
            witnesses(&fixture, &result),
            json!([
                [
                    "elements",
                    {"owner": ["rest", parameter]},
                    parameter,
                    [["argument", index, "app.ts:5 split(a, b, c)"]]
                ],
                [
                    "variable",
                    "item",
                    "app.ts:4 item",
                    [
                        ["argument", index, "app.ts:5 split(a, b, c)"],
                        ["elements_load", "app.ts:4 tail[0]"],
                        ["initialize", "app.ts:4 item = tail[0]"]
                    ]
                ]
            ]),
            "{name}: {result:?}"
        );
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
    }

    // The parameter itself (`--at` its name): its one array, and where the
    // array goes. The element read is no destination of the array.
    let tail = at(&fixture, "app.ts", SPLIT, "...tail", "tail");
    let own = selected(&project, tail.clone(), Direction::Sources);
    assert_eq!(own.root.role.as_deref(), Some("parameter"), "{own:?}");
    assert_eq!(
        witnesses(&fixture, &own),
        json!([["rest", parameter, [["rest", parameter]]]]),
        "{own:?}"
    );
    assert_eq!(own.outcome, Outcome::Complete, "{own:?}");
    let reaches = selected(&project, tail, Direction::Sinks);
    let rows: Vec<_> = reaches
        .results
        .iter()
        .map(|r| {
            json!([
                r.site.kind,
                r.site.name,
                spelled(&fixture, &r.site.location)
            ])
        })
        .collect();
    assert_eq!(
        json!(rows),
        json!([
            [
                "return",
                null,
                "app.ts:4 function split(head: object, ...tail: object[]) { const first = head; const items = tail; const item = tail[0]; return tail; }"
            ],
            ["variable", "items", "app.ts:4 items"],
            ["variable", "all", "app.ts:5 all"],
            ["variable", "none", "app.ts:6 none"]
        ]),
        "{reaches:?}"
    );
    assert_eq!(reaches.outcome, Outcome::Complete, "{reaches:?}");
}

#[test]
fn calls_share_their_functions_rest_array_and_two_functions_never_share_one() {
    // Context insensitivity: both calls of `left` allocate at one site, so
    // `one` and `two` are one origin and its elements hold both payloads.
    // `right`'s parameter has the same name and annotation, at another site.
    let text = concat!(
        "const p = {tag: \"p\"};\n",
        "const q = {tag: \"q\"};\n",
        "const r = {tag: \"r\"};\n",
        "function left(...xs: object[]) { return xs; }\n",
        "function right(...xs: object[]) { return xs; }\n",
        "const one = left(p);\n",
        "const two = left(q);\n",
        "const three = right(r);\n",
        "const fromOne = one[0];\n",
        "const fromThree = three[0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["one", "two"] {
        complete(
            &project,
            &fixture,
            name,
            json!([rest(4, "...xs: object[]")]),
        );
    }
    complete(
        &project,
        &fixture,
        "three",
        json!([rest(5, "...xs: object[]")]),
    );
    complete(
        &project,
        &fixture,
        "fromOne",
        json!([literal(1, "p"), literal(2, "q")]),
    );
    complete(&project, &fixture, "fromThree", json!([literal(3, "r")]));
    let r = sinks(&project, "r");
    assert_eq!(
        witnesses(&fixture, &r),
        json!([
            [
                "elements",
                {"owner": ["rest", "app.ts:5 ...xs: object[]"]},
                "app.ts:5 ...xs: object[]",
                [["argument", 1, "app.ts:8 right(r)"]]
            ],
            [
                "variable",
                "fromThree",
                "app.ts:10 fromThree",
                [
                    ["argument", 1, "app.ts:8 right(r)"],
                    ["elements_load", "app.ts:10 three[0]"],
                    ["initialize", "app.ts:10 fromThree = three[0]"]
                ]
            ]
        ]),
        "{r:?}"
    );
    assert_eq!(r.outcome, Outcome::Complete, "{r:?}");
}

#[test]
fn declarations_expressions_and_arrows_each_allocate_their_own_rest_array() {
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "function declared(...ds: object[]) { return ds; }\n",
        "const expressed = function (...es: object[]) { return es; };\n",
        "const named = function inner(...ns: object[]) { return ns; };\n",
        "const arrow = (...rs: object[]) => rs;\n",
        "const fromDeclared = declared(v);\n",
        "const fromExpressed = expressed(v);\n",
        "const fromNamed = named(v);\n",
        "const fromArrow = arrow(v);\n",
        "const declaredItem = fromDeclared[0];\n",
        "const expressedItem = fromExpressed[0];\n",
        "const namedItem = fromNamed[0];\n",
        "const arrowItem = fromArrow[0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, line, parameter) in [
        ("fromDeclared", 2, "...ds: object[]"),
        ("fromExpressed", 3, "...es: object[]"),
        ("fromNamed", 4, "...ns: object[]"),
        ("fromArrow", 5, "...rs: object[]"),
    ] {
        complete(&project, &fixture, name, json!([rest(line, parameter)]));
    }
    for name in ["declaredItem", "expressedItem", "namedItem", "arrowItem"] {
        complete(&project, &fixture, name, json!([literal(1, "v")]));
    }
}

#[test]
fn an_erased_this_takes_no_argument_and_defaults_and_overloads_keep_their_contract() {
    // TS 7.0.2 erases `this: unknown`, so `x` is argument 1 (`first`) and
    // `y` argument 2, the first extra one. A default still initializes its
    // fixed parameter, never the rest array; a missing fixed argument and
    // no extra one add nothing. Calls bind to the overload implementation.
    let text = concat!(
        "const d = {tag: \"d\"};\n",
        "const x = {tag: \"x\"};\n",
        "const y = {tag: \"y\"};\n",
        "function withThis(this: unknown, first: object, ...others: object[]) { const got = first; const extra = others[0]; }\n",
        "withThis(x, y);\n",
        "function withDefault(first: object = d, ...others: object[]) { const chosen = first; const spare = others[0]; }\n",
        "withDefault(x, y);\n",
        "withDefault();\n",
        "function over(head: object): object[];\n",
        "function over(head: object, ...more: object[]): object[];\n",
        "function over(head: object, ...more: object[]) { return more; }\n",
        "const overloaded = over(x, y);\n",
        "const overItem = overloaded[0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "got", json!([literal(2, "x")]));
    let extra = sources(&project, "extra");
    assert_eq!(
        witnesses(&fixture, &extra),
        json!([[
            "object_literal",
            "app.ts:3 {tag: \"y\"}",
            [
                ["initialize", "app.ts:3 y = {tag: \"y\"}"],
                ["argument", 2, "app.ts:5 withThis(x, y)"],
                ["elements_load", "app.ts:4 others[0]"],
                ["initialize", "app.ts:4 extra = others[0]"]
            ]
        ]]),
        "{extra:?}"
    );
    assert_eq!(extra.outcome, Outcome::Complete, "{extra:?}");
    complete(
        &project,
        &fixture,
        "chosen",
        json!([literal(1, "d"), literal(2, "x")]),
    );
    complete(&project, &fixture, "spare", json!([literal(3, "y")]));
    complete(
        &project,
        &fixture,
        "overloaded",
        json!([rest(11, "...more: object[]")]),
    );
    complete(&project, &fixture, "overItem", json!([literal(3, "y")]));
}

#[test]
fn rest_arrays_flow_through_aliases_returns_reassignment_and_nested_containers() {
    // `alias` is `collect`'s array, so its store joins the argument. `items
    // = [n]` makes the binding hold a second array too. `wrap(wrap(m))`
    // passes `wrap`'s own array as an extra argument to `wrap`, so its
    // elements hold `m` and itself: one origin for both calls.
    let text = concat!(
        "const m = {tag: \"m\"};\n",
        "const n = {tag: \"n\"};\n",
        "function collect(...list: object[]) { const alias = list; alias[5] = n; return alias; }\n",
        "const got = collect(m);\n",
        "const fromGot = got[0];\n",
        "function swap(...items: object[]) { items = [n]; return items; }\n",
        "const swapped = swap(m);\n",
        "const fromSwapped = swapped[0];\n",
        "function wrap(...xs: unknown[]) { return xs; }\n",
        "const wrapped: any = wrap(wrap(m));\n",
        "const twice = wrapped[0][0];\n",
        "const outer = [got];\n",
        "const nested = outer[0][0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let both = json!([literal(1, "m"), literal(2, "n")]);
    complete(
        &project,
        &fixture,
        "got",
        json!([rest(3, "...list: object[]")]),
    );
    complete(&project, &fixture, "fromGot", both.clone());
    complete(
        &project,
        &fixture,
        "swapped",
        json!([
            rest(6, "...items: object[]"),
            ["array_literal", "app.ts:6 [n]"]
        ]),
    );
    complete(&project, &fixture, "fromSwapped", both.clone());
    complete(
        &project,
        &fixture,
        "wrapped",
        json!([rest(9, "...xs: unknown[]")]),
    );
    complete(
        &project,
        &fixture,
        "twice",
        json!([literal(1, "m"), rest(9, "...xs: unknown[]")]),
    );
    complete(&project, &fixture, "nested", both);
}

#[test]
fn functions_held_in_or_dispatched_through_rest_arrays_use_ordinary_calls() {
    let text = concat!(
        "const arg = {tag: \"arg\"};\n",
        "const extra = {tag: \"extra\"};\n",
        "function callback(input: unknown) { const received = input; return received; }\n",
        "function invokeFirst(...handlers: Array<(value: unknown) => unknown>) { return handlers[0](arg); }\n",
        "const result = invokeFirst(callback);\n",
        "function gather(...parts: unknown[]) { return parts; }\n",
        "const table = [gather];\n",
        "const viaTable = table[0](arg, extra);\n",
        "const tableItem = viaTable[0];\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "received", json!([literal(1, "arg")]));
    complete(&project, &fixture, "result", json!([literal(1, "arg")]));
    let handlers = "app.ts:4 ...handlers: Array<(value: unknown) => unknown>";
    let callback = sinks(&project, "callback");
    assert_eq!(
        witnesses(&fixture, &callback),
        json!([
            [
                "elements",
                {"owner": ["rest", handlers]},
                handlers,
                [["argument", 1, "app.ts:5 invokeFirst(callback)"]]
            ],
            [
                "invoked",
                "app.ts:4 handlers[0](arg)",
                [
                    ["argument", 1, "app.ts:5 invokeFirst(callback)"],
                    ["elements_load", "app.ts:4 handlers[0]"]
                ]
            ]
        ]),
        "{callback:?}"
    );
    assert_eq!(callback.outcome, Outcome::Complete, "{callback:?}");
    complete(
        &project,
        &fixture,
        "viaTable",
        json!([rest(6, "...parts: unknown[]")]),
    );
    let item = sources(&project, "tableItem");
    let through = |line: usize, tag: &str, index: usize| {
        json!([
            "object_literal",
            format!("app.ts:{line} {{tag: \"{tag}\"}}"),
            [
                [
                    "initialize",
                    format!("app.ts:{line} {tag} = {{tag: \"{tag}\"}}")
                ],
                ["argument", index, "app.ts:8 table[0](arg, extra)"],
                ["elements_load", "app.ts:9 viaTable[0]"],
                ["initialize", "app.ts:9 tableItem = viaTable[0]"]
            ]
        ])
    };
    assert_eq!(
        witnesses(&fixture, &item),
        json!([through(1, "arg", 1), through(2, "extra", 2)]),
        "{item:?}"
    );
    assert_eq!(item.outcome, Outcome::Complete, "{item:?}");
}

#[test]
fn rest_arrays_keep_array_keys_length_and_built_in_reads() {
    // A rest array is an array (Part V's terminus table): numeric names
    // address its elements, other keys are named fields, `length` is
    // computed and an Array.prototype key reads external code.
    let text = concat!(
        "const v = {tag: \"v\"};\n",
        "const w = {tag: \"w\"};\n",
        "function keyed(...list: any) { list.extra = w; list[\"01\"] = w; const indexed = list[\"0\"]; const decimal = list[1.5]; const named = list.extra; const leading = list[\"01\"]; const size = list.length; const mapped = list.map; const missing = list.missing; }\n",
        "keyed(v);\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["indexed", "decimal"] {
        complete(&project, &fixture, name, json!([literal(1, "v")]));
    }
    for name in ["named", "leading"] {
        complete(&project, &fixture, name, json!([literal(2, "w")]));
    }
    complete(
        &project,
        &fixture,
        "size",
        json!([["computed", "app.ts:3 list.length"]]),
    );
    complete(&project, &fixture, "missing", json!([]));
    let mapped = sources(&project, "mapped");
    assert_eq!(origins(&fixture, &mapped), json!([]), "{mapped:?}");
    assert_eq!(mapped.outcome, Outcome::Partial, "{mapped:?}");
    assert_eq!(
        unknowns(&fixture, &mapped),
        [("external_code".to_string(), "app.ts:3 list.map".to_string())],
        "{mapped:?}"
    );
    let w = sinks(&project, "w");
    let rows: Vec<_> = w
        .results
        .iter()
        .map(|r| {
            json!([
                r.site.kind,
                r.site.key.as_ref().or(r.site.name.as_ref()),
                r.site.owner.as_ref().map(|o| o.kind.clone())
            ])
        })
        .collect();
    assert_eq!(
        json!(rows),
        json!([
            ["field", "01", "rest"],
            ["field", "extra", "rest"],
            ["variable", "named", null],
            ["variable", "leading", null]
        ]),
        "{w:?}"
    );
    assert_eq!(w.outcome, Outcome::Complete, "{w:?}");
}

const EXTERNAL: &str =
    "exported and not called inside the project; callers outside the project are not examined";

#[test]
fn uncalled_exports_supply_external_elements_and_keep_their_rest_array() {
    // External callers' arguments enter the elements; the binding still
    // holds only the array the function allocates, so the container is
    // complete and its contents are uncertain at the entry.
    let text = concat!(
        "export function entry(first: unknown, ...rest: unknown[]) { const head = first; const items = rest; const item = rest[0]; }\n",
        "export const arrow = (...args: unknown[]) => { const all = args; const one = args[0]; };\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let entry = "app.ts:1 export function entry(first: unknown, ...rest: unknown[]) { const head = first; const items = rest; const item = rest[0]; }";
    let arrow = "app.ts:2 (...args: unknown[]) => { const all = args; const one = args[0]; }";
    complete(
        &project,
        &fixture,
        "items",
        json!([rest(1, "...rest: unknown[]")]),
    );
    complete(
        &project,
        &fixture,
        "all",
        json!([rest(2, "...args: unknown[]")]),
    );
    for (name, function, path) in [
        (
            "item",
            entry,
            json!([
                ["argument", entry],
                ["elements_load", "app.ts:1 rest[0]"],
                ["initialize", "app.ts:1 item = rest[0]"]
            ]),
        ),
        (
            "one",
            arrow,
            json!([
                ["argument", arrow],
                ["elements_load", "app.ts:2 args[0]"],
                ["initialize", "app.ts:2 one = args[0]"]
            ]),
        ),
        (
            "head",
            entry,
            json!([["argument", entry], ["initialize", "app.ts:1 head = first"]]),
        ),
    ] {
        let result = sources(&project, name);
        assert_eq!(origins(&fixture, &result), json!([]), "{name}: {result:?}");
        assert_eq!(result.outcome, Outcome::Partial, "{name}: {result:?}");
        // Each read reports its own function's entry only: R8 no longer
        // joins the other export's entry to every element read (V4a2).
        let entries = [function];
        assert_eq!(
            unknowns(&fixture, &result),
            entries
                .iter()
                .map(|site| ("external_code".to_string(), site.to_string()))
                .collect::<Vec<_>>()
        );
        for unknown in &result.coverage.unknowns {
            assert_eq!(unknown.message, EXTERNAL);
            let expected = path.clone();
            assert_eq!(
                steps(&fixture, &unknown.path),
                expected,
                "{name}: {result:?}"
            );
        }
        assert!(entries.contains(&function));
    }
}

#[test]
fn escaped_functions_supply_external_elements_and_keep_their_rest_array() {
    // `handler` is called here, so it is no uncalled export, but the
    // uncalled export `provide` returns it to external code, which may call
    // it with any arguments: they enter the elements through the escape.
    let text = concat!(
        "const local = {tag: \"local\"};\n",
        "function handler(...args: unknown[]) { const items = args; const item = args[0]; }\n",
        "handler(local);\n",
        "export function provide() { return handler; }\n",
    );
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // C-V0l keeps rest-array identity complete while its elements and
    // public consumers retain the external entry and shared-prototype effects.
    let items = sources(&project, "items");
    assert_eq!(
        origins(&fixture, &items),
        json!([rest(2, "...args: unknown[]")])
    );
    assert_eq!(items.outcome, Outcome::Complete);
    let item = sources(&project, "item");
    assert_eq!(
        origins(&fixture, &item),
        json!([literal(1, "local")]),
        "{item:?}"
    );
    assert_eq!(item.outcome, Outcome::Partial, "{item:?}");
    // Only the escape through `provide` supplies external arguments; R8 no
    // longer joins the in-project call's boundary to the element read.
    let provide = "app.ts:4 export function provide() { return handler; }";
    assert_eq!(
        unknowns(&fixture, &item),
        [("external_code".to_string(), provide.to_string())],
        "{item:?}"
    );
    assert_eq!(
        steps(&fixture, &item.coverage.unknowns[0].path),
        json!([
            ["escape", provide],
            ["elements_load", "app.ts:2 args[0]"],
            ["initialize", "app.ts:2 item = args[0]"]
        ]),
        "{item:?}"
    );
}

#[test]
fn functions_without_rest_ignore_extras_and_unsupported_rest_forms_stay_deferred() {
    // Without a rest parameter, an extra argument binds nothing.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nfunction plain(first: object) { const got = first; }\nplain(a, b);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "got", json!([literal(1, "a")]));
    let b = sinks(&project, "b");
    assert_eq!(witnesses(&fixture, &b), json!([]), "{b:?}");
    assert_eq!(b.outcome, Outcome::Complete, "{b:?}");

    // A comma inside a comment is no trailing comma: the rest is valid.
    let text = "const a = {tag: \"a\"};\nfunction commented(...xs: object[] /* , */) { const got = xs; const item = xs[0]; }\ncommented(a);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(
        &project,
        &fixture,
        "got",
        json!([rest(2, "...xs: object[]")]),
    );
    complete(&project, &fixture, "item", json!([literal(1, "a")]));

    // A spread call passes the array's elements, never the array, to the
    // rest elements (V3h, tests/value_flow_spread_arguments.rs).
    let text = "const a = {tag: \"a\"};\nfunction spread(...xs: object[]) { const got = xs[0]; const own = xs; }\nconst list = [a];\nspread(...list);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    complete(&project, &fixture, "got", json!([literal(1, "a")]));
    complete(
        &project,
        &fixture,
        "own",
        json!([rest(2, "...xs: object[]")]),
    );

    // A rest pattern iterates the rest array (V4e-2, rows 4 and 8): its
    // name receives every argument from its position on. Until V4e-2 it was
    // the pattern's deferral, `app.ts:2 [first]`.
    let text = "const a = {tag: \"a\"};\nfunction pattern(...[first]: object[]) { const got = first; }\npattern(a);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    complete(&fixture.load(), &fixture, "got", json!([literal(1, "a")]));

    // Other function kinds and the rest forms TypeScript 7.0.2 rejects (not
    // last TS1014, a trailing comma TS1013, `?` TS1047, an initializer
    // TS1048) stay located deferred effects, with no rest origin. No
    // argument enters the binding either: at runtime it would hold an array
    // (TypeScript erases `?`), never the payload `a`.
    for (program, site) in [
        (
            "function early(...xs: object[], last: object) { const got = xs; }\nearly(a, a);\n",
            "app.ts:2 ...xs: object[]",
        ),
        (
            "function trailing(...xs: object[],) { const got = xs; }\ntrailing(a);\n",
            "app.ts:2 ...xs: object[]",
        ),
        (
            "function initialized(...xs: object[] = []) { const got = xs; }\ninitialized(a);\n",
            "app.ts:2 ...xs: object[] = []",
        ),
        (
            "function optional(...xs?: object[]) { const got = xs; }\noptional(a);\n",
            "app.ts:2 ...xs?: object[]",
        ),
    ] {
        let text = format!("const a = {{tag: \"a\"}};\n{program}");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = sources(&fixture.load(), "got");
        assert_eq!(result.outcome, Outcome::Partial, "{program}: {result:?}");
        assert!(
            unknowns(&fixture, &result)
                .contains(&("unsupported_semantic_form".to_string(), site.to_string())),
            "{program}: {result:?}"
        );
        assert!(
            result
                .results
                .iter()
                .all(|r| !matches!(r.site.kind.as_str(), "rest" | "object_literal")),
            "{program}: {result:?}"
        );
    }
    // A parameter after a rejected rest keeps its runtime position.
    let text = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nfunction early(...xs: object[], last: object) { const kept = last; }\nearly(a, b);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let kept = sources(&fixture.load(), "kept");
    assert_eq!(
        origins(&fixture, &kept),
        json!([literal(2, "b")]),
        "{kept:?}"
    );
    // V4b-2 (row 31): the rejected rest is a deferral at its parameter,
    // which `last` does not reach.
    assert_eq!(kept.outcome, Outcome::Complete, "{kept:?}");
    // V4b-2 (row 3): an async function's parameters are an ordinary
    // function's, so a valid rest parameter holds its own array.
    for program in [
        "async function later(...xs: object[]) { const got = xs; }\nlater(a);\n",
        "const o = {async m(...xs: object[]) { const got = xs; }};\no.m(a);\n",
    ] {
        let text = format!("const a = {{tag: \"a\"}};\n{program}");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = sources(&fixture.load(), "got");
        assert_eq!(result.outcome, Outcome::Complete, "{program}: {result:?}");
        assert!(
            result.results.iter().all(|r| r.site.kind == "rest"),
            "{program}: {result:?}"
        );
        assert_eq!(result.results.len(), 1, "{program}: {result:?}");
    }
}

#[test]
fn the_rest_parameters_fixture_answers_its_frozen_projection() {
    let fixture = Fixture::copy_from_repository("fixtures/value-flow/rest-parameters");
    let project = fixture.load();
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/value-flow/rest-parameters/expected.json"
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
fn rest_relationships_reach_the_library_direct_cli_and_service_with_one_document_and_text() {
    let complete = "const a = {tag: \"a\"};\nconst b = {tag: \"b\"};\nfunction split(head: object, ...tail: object[]) { const items = tail; const item = tail[0]; }\nsplit(a, b);\n";
    let partial = "export function entry(...rest: unknown[]) { const item = rest[0]; }\n";
    let column = |text: &str, token: &str| support::position(text, text.find(token).unwrap());
    let parameter = column(complete, "...tail");
    let read = column(complete, "tail[0]");
    for (text, root, direction, code, lines) in [
        (
            complete,
            "b",
            "--sinks",
            0,
            vec![
                format!(
                    "destination app.ts:3:{0} elements of rest app.ts:3:{0}",
                    parameter.column
                ),
                "  via argument 2 at app.ts:4:1".to_string(),
                format!("  via elements_load at app.ts:3:{}", read.column),
            ],
        ),
        (
            complete,
            "item",
            "--sources",
            0,
            vec![
                "origin app.ts:2:11 object_literal".to_string(),
                "  via argument 2 at app.ts:4:1".to_string(),
                format!("  via elements_load at app.ts:3:{}", read.column),
            ],
        ),
        (
            complete,
            "items",
            "--sources",
            0,
            vec![
                format!("origin app.ts:3:{} rest", parameter.column),
                format!("  via rest at app.ts:3:{}", parameter.column),
            ],
        ),
        (
            partial,
            "item",
            "--sources",
            1,
            vec![
                format!("unknown app.ts:1:1 external_code: {EXTERNAL}"),
                "  via argument at app.ts:1:1".to_string(),
                "  via elements_load at app.ts:1:58".to_string(),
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
        let text = String::from_utf8(text_output.stdout).unwrap();
        for line in &lines {
            assert!(text.lines().any(|l| l == line), "missing {line:?}:\n{text}");
        }
        let results = document["results"].as_array().unwrap();
        if direction == "--sinks" {
            let elements = results
                .iter()
                .find(|r| r["kind"] == "elements")
                .unwrap_or_else(|| panic!("no elements: {document}"));
            assert_eq!(
                elements["owner"],
                json!({"kind": "rest", "location": elements["location"]})
            );
            assert!(
                ["key", "name", "role"]
                    .iter()
                    .all(|m| elements.get(m).is_none()),
                "{elements}"
            );
            assert_eq!(
                elements["path"],
                json!([{"step": "argument", "index": 2, "location": elements["path"][0]["location"]}]),
                "{elements}"
            );
        }
        if root == "items" {
            assert_eq!(results.len(), 1, "{document}");
            let origin = &results[0];
            assert_eq!(origin["kind"], "rest", "{origin}");
            assert!(
                ["key", "name", "role", "owner"]
                    .iter()
                    .all(|m| origin.get(m).is_none()),
                "{origin}"
            );
        }
    }
}
