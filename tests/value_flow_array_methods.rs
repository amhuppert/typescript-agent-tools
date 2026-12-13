//! Capability F Part V, V4h-1: summaries of the built-in array methods the
//! reference corpus calls most (docs/flow-design.md Part V, "Built-in
//! method summaries"; docs/value-flow-array-methods-evidence.md).
//!
//! A call `xs.m(…)` whose receiver is an array the project created (an array
//! literal, a rest array, or an array one of these summaries returns) and
//! whose method `m` the summary table lists carries values as ECMA-262
//! defines `Array.prototype.m`, under `unmodified_builtins`, instead of
//! entering external code: `push` adds its arguments to the receiver's
//! elements; the callback methods call their callback, through the ordinary
//! call machinery, with an element, an index and the receiver, and `thisArg`
//! as its `this`; `map`, `flatMap`, `filter`, `slice` and `flat` return one
//! new array per call site; `find` returns an element; the value-free
//! methods carry nothing and let nothing escape. Elements stay
//! index-insensitive. Every other receiver, every other method and a
//! callback that is not a project function keep today's answer, asserted
//! here. Every program keeps an unrelated read whose answer stays
//! `complete`.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::{Value, json};
use typescript_parser::types::TypeQuery;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer};

/// The unrelated read every program keeps beside its family.
const UNRELATED: &str = "const other = { p: 2 };\nconst unrelated = other.p;\n";
const CONFIG: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ESNext","module":"esnext","moduleResolution":"bundler","strict":true}}"#;

type Answer = (Outcome, Value, Vec<(String, String)>);

/// One loaded program, `main.ts` beside its configuration, queried many
/// times.
struct Program {
    fixture: support::Fixture,
    project: typescript_parser::project::Project,
    text: String,
}
impl Program {
    fn new(body: &str) -> Self {
        let text = format!("{body}{UNRELATED}");
        let fixture = support::project(&[("tsconfig.json", CONFIG), ("main.ts", &text)]);
        let project = fixture.load();
        let program = Self {
            fixture,
            project,
            text,
        };
        program.complete_sources(
            "unrelated",
            json!([program.site("literal", "const other = { p: 2 };", "2")]),
        );
        program.complete_sinks("other", &[]);
        program
    }
    fn query(&self, query: TypeQuery, label: &str, direction: Direction) -> Answer {
        let ValueFlowAnswer::Selected(result) = self
            .project
            .value_flow(request(query, direction, false))
            .unwrap()
        else {
            panic!("{label} selects nothing")
        };
        let mut reported = unknowns(&self.fixture, &result);
        reported.sort();
        (result.outcome, origins(&self.fixture, &result), reported)
    }
    /// The binding `name` in `main.ts`.
    fn flow(&self, name: &str, direction: Direction) -> Answer {
        self.query(
            TypeQuery::Name {
                name: name.into(),
                file: Some(self.fixture.path("main.ts")),
            },
            name,
            direction,
        )
    }
    /// The token `token` in the first `context` (`--at`).
    fn flow_at(&self, context: &str, token: &str, direction: Direction) -> Answer {
        self.query(
            at(&self.fixture, "main.ts", &self.text, context, token),
            &format!("{token} in {context}"),
            direction,
        )
    }
    /// `--sources` of `name`: `complete` with exactly `expected`.
    fn complete_sources(&self, name: &str, expected: Value) {
        let (outcome, found, reported) = self.flow(name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?} {found}");
        assert_eq!(found, expected, "{name}");
    }
    /// `--sinks` of `name`: `complete`, reaching (at least) the bindings
    /// `reached`, each spelled as its declaration's name.
    fn complete_sinks(&self, name: &str, reached: &[&str]) {
        let (outcome, found, reported) = self.flow(name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?} {found}");
        for binding in reached {
            assert!(
                reaches(&found, binding),
                "{name} reaches {binding}: {found}"
            );
        }
    }
    /// `--sources` of `name`: `partial` with exactly `expected` and the
    /// unknowns `unknowns`.
    fn partial_sources(&self, name: &str, expected: Value, unknowns: &[(String, String)]) {
        let (outcome, found, reported) = self.flow(name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}: {found}");
        assert_eq!(found, expected, "{name}");
        assert_eq!(reported, unknowns, "{name}");
    }
    /// `--sinks` of `name`: `partial` with exactly the unknowns `unknowns`.
    fn partial_sinks(&self, name: &str, unknowns: &[(String, String)]) {
        let (outcome, found, reported) = self.flow(name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}: {found}");
        assert_eq!(reported, unknowns, "{name}");
    }
    /// The 1-based line of the first line equal to `line`.
    fn line(&self, line: &str) -> usize {
        self.text
            .lines()
            .position(|candidate| candidate == line)
            .unwrap_or_else(|| panic!("{line:?}"))
            + 1
    }
    /// `main.ts:LINE SPAN` for `span` on the line `of`.
    fn at(&self, of: &str, span: &str) -> String {
        // A span over several lines starts on the line `of`.
        let first = span.lines().next().unwrap_or(span);
        assert!(of.contains(first), "{span:?} in {of:?}");
        format!("main.ts:{} {span}", self.line(of))
    }
    /// `[kind, "main.ts:LINE SPAN"]` for `span` on the line `of`.
    fn site(&self, kind: &str, of: &str, span: &str) -> Value {
        json!([kind, self.at(of, span)])
    }
    /// The object literal declared on the line `const NAME = { tag: "NAME" };`.
    fn object(&self, name: &str) -> Value {
        let span = format!("{{ tag: \"{name}\" }}");
        self.site("object_literal", &format!("const {name} = {span};"), &span)
    }
    /// The array a summarized method returns at the call `span` on `of`.
    fn result(&self, of: &str, span: &str) -> Value {
        self.site("array_method_result", of, span)
    }
    /// The `computed` value a summarized method returns at `span` on `of`.
    fn computed(&self, of: &str, span: &str) -> Value {
        self.site("computed", of, span)
    }
}
/// Whether the sinks `found` include the binding declared as `binding`.
fn reaches(found: &Value, binding: &str) -> bool {
    found.as_array().unwrap().iter().any(|row| {
        row[0] == "variable"
            && row[1]
                .as_str()
                .unwrap()
                .split_once(' ')
                .is_some_and(|(_, spelled)| spelled == binding)
    })
}
fn external(location: String) -> (String, String) {
    ("external_code".to_string(), location)
}

const PUSH: &str = "export {};\nconst a = { tag: \"a\" };\nconst b = { tag: \"b\" };\nconst c = { tag: \"c\" };\nconst xs = [a];\nconst more = [c];\nconst count = xs.push(b, ...more);\nconst fromXs = xs[0];\nfor (const item of xs) {\n  const fromLoop = item;\n}\n";

#[test]
fn push_adds_each_argument_and_each_spread_element_to_the_receivers_elements() {
    // ECMA-262 Array.prototype.push: each argument, a spread argument's
    // iterated elements included, is stored at the receiver's next index;
    // the result is the new length, a number.
    let p = Program::new(PUSH);
    let all = json!([p.object("a"), p.object("b"), p.object("c")]);
    p.complete_sources("fromXs", all.clone());
    p.complete_sources("fromLoop", all);
    p.complete_sources(
        "count",
        json!([p.computed("const count = xs.push(b, ...more);", "xs.push(b, ...more)")]),
    );
    // Nothing escapes at the call: the receiver, an argument and the
    // spread array stay in the project.
    p.complete_sinks("xs", &[]);
    p.complete_sinks("b", &["fromXs", "fromLoop"]);
    p.complete_sinks("c", &["fromXs"]);
    p.complete_sinks("more", &[]);
}

const PUSHED_IN_A_LOOP: &str = "export {};\nconst r = { tag: \"r\" };\nconst source = [r];\nconst rows: object[] = [];\nfor (const each of source) {\n  rows.push({ wrapped: each });\n}\nfunction collect(...parts: object[]) {\n  const out: object[] = [];\n  for (const part of parts) {\n    out.push(part);\n  }\n  return out;\n}\nconst s = { tag: \"s\" };\nconst collected = collect(s);\nconst firstRow = rows[0];\nconst firstCollected = collected[0];\nfor (const row of rows) {\n  const laterRow = row;\n}\n";

#[test]
fn an_array_filled_by_push_in_a_loop_is_read_later() {
    let p = Program::new(PUSHED_IN_A_LOOP);
    let wrapped = json!([p.site(
        "object_literal",
        "  rows.push({ wrapped: each });",
        "{ wrapped: each }"
    )]);
    p.complete_sources("firstRow", wrapped.clone());
    p.complete_sources("laterRow", wrapped);
    p.complete_sources("firstCollected", json!([p.object("s")]));
    p.complete_sinks("r", &[]);
    p.complete_sinks("s", &["firstCollected"]);
}

const CALLBACKS: &str = "export {};\nconst a = { tag: \"a\" };\nconst xs = [a];\nconst ys = xs.map((x) => ({ wrapped: x }));\nconst fromYs = ys[0];\nfunction wrap(v: object, i: number, all: object[]) {\n  const gotV = v;\n  const gotI = i;\n  const gotAll = all;\n  return v;\n}\nconst zs = xs.map(wrap);\nconst fromZs = zs[0];\nconst holder = { tag: \"holder\", pick(this: object, v: object) { const self = this; return v; } };\nconst ws = xs.map(holder.pick, holder);\nconst fromWs = ws[0];\nconst promises = xs.map(async (x) => x);\nconst firstPromise = promises[0];\n";

const HOLDER: &str = "const holder = { tag: \"holder\", pick(this: object, v: object) { const self = this; return v; } };";

#[test]
fn a_callback_given_as_an_arrow_a_function_reference_or_a_method_reference_with_this_arg_is_called()
{
    // ECMA-262 Array.prototype.map: Call(callbackfn, thisArg, « kValue,
    // 𝔽(k), O »), each result stored in a new array (ArraySpeciesCreate of
    // an ordinary array is an ordinary array, `unmodified_builtins`).
    let p = Program::new(CALLBACKS);
    p.complete_sources(
        "fromYs",
        json!([p.site(
            "object_literal",
            "const ys = xs.map((x) => ({ wrapped: x }));",
            "{ wrapped: x }"
        )]),
    );
    p.complete_sources(
        "ys",
        json!([p.result(
            "const ys = xs.map((x) => ({ wrapped: x }));",
            "xs.map((x) => ({ wrapped: x }))"
        )]),
    );
    p.complete_sources("gotV", json!([p.object("a")]));
    p.complete_sources(
        "gotI",
        json!([p.computed("const zs = xs.map(wrap);", "xs.map(wrap)")]),
    );
    p.complete_sources(
        "gotAll",
        json!([p.site("array_literal", "const xs = [a];", "[a]")]),
    );
    p.complete_sources("fromZs", json!([p.object("a")]));
    p.complete_sources("fromWs", json!([p.object("a")]));
    // `thisArg` is the callback's `this`.
    p.complete_sources(
        "self",
        json!([p.site(
            "object_literal",
            HOLDER,
            "{ tag: \"holder\", pick(this: object, v: object) { const self = this; return v; } }"
        )]),
    );
    // An async callback returns its promise, which the new array holds.
    p.complete_sources(
        "firstPromise",
        json!([p.site(
            "async_result",
            "const promises = xs.map(async (x) => x);",
            "async (x) => x"
        )]),
    );
    // The method's read itself still yields the built-in member: selecting
    // it answers the terminus, while the call's value is the new array.
    let (outcome, found, reported) =
        p.flow_at("const zs = xs.map(wrap);", "map", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{found}");
    assert_eq!(found, json!([]));
    assert_eq!(
        reported,
        vec![external(p.at("const zs = xs.map(wrap);", "xs.map"))]
    );
    p.complete_sinks("a", &["gotV", "fromZs", "fromWs"]);
    p.complete_sinks("xs", &["gotAll"]);
    p.complete_sinks("holder", &["self"]);
}

const METHODS: &str = "export {};\nconst a = { tag: \"a\" };\nconst b = { tag: \"b\" };\nconst xs = [a];\nconst kept = xs.filter((x) => {\n  const inFilter = x;\n  return true;\n});\nconst fromKept = kept[0];\nconst found = xs.find((x) => {\n  const inFind = x;\n  return x === a;\n});\nconst none = xs.forEach((x) => {\n  const inEach = x;\n});\nconst anyOf = xs.some((x) => {\n  const inSome = x;\n  return false;\n});\nconst allOf = xs.every((x) => {\n  const inEvery = x;\n  return true;\n});\nconst flatMapped = xs.flatMap((x) => [{ inner: x }]);\nconst fromFlatMapped = flatMapped[0];\nconst flatMappedPlain = xs.flatMap((x) => x);\nconst fromPlain = flatMappedPlain[0];\nconst sliced = xs.slice(1);\nconst fromSliced = sliced[0];\nconst nested = [[a], b];\nconst flattened = nested.flat();\nconst fromFlat = flattened[0];\nconst has = xs.includes(b);\nconst position = xs.indexOf(b);\nconst text = xs.join(b as any);\n";

#[test]
fn every_summarized_method_carries_the_values_its_definition_carries() {
    let p = Program::new(METHODS);
    let a = json!([p.object("a")]);
    for name in [
        "inFilter",
        "fromKept",
        "inFind",
        "found",
        "inEach",
        "inSome",
        "inEvery",
        "fromPlain",
        "fromSliced",
    ] {
        p.complete_sources(name, a.clone());
    }
    p.complete_sources(
        "kept",
        json!([p.result(
            "const kept = xs.filter((x) => {",
            "xs.filter((x) => {\n  const inFilter = x;\n  return true;\n})"
        )]),
    );
    // forEach returns undefined: no project value.
    p.complete_sources("none", json!([]));
    for (name, of, span) in [
        (
            "anyOf",
            "const anyOf = xs.some((x) => {",
            "xs.some((x) => {\n  const inSome = x;\n  return false;\n})",
        ),
        (
            "allOf",
            "const allOf = xs.every((x) => {",
            "xs.every((x) => {\n  const inEvery = x;\n  return true;\n})",
        ),
        ("has", "const has = xs.includes(b);", "xs.includes(b)"),
        (
            "position",
            "const position = xs.indexOf(b);",
            "xs.indexOf(b)",
        ),
        (
            "text",
            "const text = xs.join(b as any);",
            "xs.join(b as any)",
        ),
    ] {
        p.complete_sources(name, json!([p.computed(of, span)]));
    }
    // flatMap flattens one level of what the callback returns.
    p.complete_sources(
        "fromFlatMapped",
        json!([p.site(
            "object_literal",
            "const flatMapped = xs.flatMap((x) => [{ inner: x }]);",
            "{ inner: x }"
        )]),
    );
    // flat flattens one level of the receiver's elements: an array element
    // gives its elements, any other element itself.
    p.complete_sources("fromFlat", json!([p.object("a"), p.object("b")]));
    p.complete_sources(
        "sliced",
        json!([p.result("const sliced = xs.slice(1);", "xs.slice(1)")]),
    );
    // Nothing escapes at any of these calls, and a value-free method's
    // argument does not escape.
    p.complete_sinks("xs", &[]);
    p.complete_sinks("nested", &[]);
    p.complete_sinks("b", &["fromFlat"]);
    p.complete_sinks("a", &["inFilter", "found", "fromFlat"]);
}

const CHAIN: &str = "export {};\nconst a = { tag: \"a\" };\nconst xs = [a];\nfunction keep(x: object) {\n  return x !== undefined;\n}\nfunction wrap(x: object) {\n  return { wrapped: x };\n}\nconst chained = xs.filter(keep).map(wrap);\nconst fromChained = chained[0];\nconst sliced = xs.slice().filter(keep).slice();\nconst fromSliced = sliced[0];\nconst kept = xs.filter(keep);\nkept.push({ tag: \"late\" });\nconst late = kept.find(keep);\n";

#[test]
fn a_chain_of_methods_follows_each_new_array() {
    let p = Program::new(CHAIN);
    p.complete_sources(
        "fromChained",
        json!([p.site(
            "object_literal",
            "  return { wrapped: x };",
            "{ wrapped: x }"
        )]),
    );
    p.complete_sources(
        "chained",
        json!([p.result(
            "const chained = xs.filter(keep).map(wrap);",
            "xs.filter(keep).map(wrap)"
        )]),
    );
    p.complete_sources("fromSliced", json!([p.object("a")]));
    // A summary's new array takes a later push like any project array.
    p.complete_sources(
        "late",
        json!([
            p.object("a"),
            p.site(
                "object_literal",
                "kept.push({ tag: \"late\" });",
                "{ tag: \"late\" }"
            )
        ]),
    );
    p.complete_sinks("a", &["fromSliced", "late"]);
}

const OTHER_RECEIVERS: &str = "export {};\ndeclare const external: object[];\ndeclare const flag: boolean;\nconst a = { tag: \"a\" };\nconst xs = [a];\nconst fromExternal = external.map((x) => {\n  const inExternal = x;\n  return x;\n});\nconst text = \"ab\";\nconst piece = text.slice(1);\nconst mixed = flag ? xs : external;\nconst fromMixed = mixed.map((x) => {\n  const inMixed = x;\n  return x;\n});\ndeclare const transform: (x: object) => object;\nconst t = { tag: \"t\" };\nconst ts = [t];\nconst mapped = ts.map(transform);\nconst fromMapped = mapped[0];\n";

#[test]
fn a_receiver_that_is_not_a_project_array_or_a_callback_that_is_not_a_project_function_keeps_todays_answer()
 {
    let p = Program::new(OTHER_RECEIVERS);
    let call = |of: &str, span: &str| external(p.at(of, span));
    // An external array: the call is external, its callback's parameter is
    // the call's unknown and its value is that unknown.
    let at_external = call(
        "const fromExternal = external.map((x) => {",
        "external.map((x) => {\n  const inExternal = x;\n  return x;\n})",
    );
    p.partial_sources(
        "fromExternal",
        json!([]),
        std::slice::from_ref(&at_external),
    );
    p.partial_sources("inExternal", json!([]), &[at_external]);
    // A string's `slice` is String.prototype.slice: external, as today.
    let at_slice = call("const piece = text.slice(1);", "text.slice(1)");
    p.partial_sources("piece", json!([]), &[at_slice]);
    // A receiver slot holding a project array and an external value: the
    // summary for the array beside today's external call for the rest.
    let at_mixed = call(
        "const fromMixed = mixed.map((x) => {",
        "mixed.map((x) => {\n  const inMixed = x;\n  return x;\n})",
    );
    p.partial_sources(
        "inMixed",
        json!([p.object("a")]),
        std::slice::from_ref(&at_mixed),
    );
    p.partial_sources(
        "fromMixed",
        json!([p.result(
            "const fromMixed = mixed.map((x) => {",
            "mixed.map((x) => {\n  const inMixed = x;\n  return x;\n})"
        )]),
        &[at_mixed],
    );
    // A callback that is not a project function is a call to an unknown:
    // the elements and the receiver escape there, so external code may
    // have replaced the escaped receiver's `map` and the call is external
    // too, and its value is that unknown, whose read may reach external
    // code: today's answer.
    let at_transform = call("const mapped = ts.map(transform);", "ts.map(transform)");
    p.partial_sources(
        "fromMapped",
        json!([]),
        &[
            at_transform.clone(),
            (
                "external_code".to_string(),
                p.at("const fromMapped = mapped[0];", "mapped[0]"),
            ),
        ],
    );
    p.partial_sinks("t", &[at_transform]);
    // The method's read on an external or a mixed receiver answers as
    // before in both directions: the external value's read unknown at the
    // read (review round 1: `--sinks` had turned `complete`). The mixed
    // read's sources also hold the built-in member its array reaches.
    for (context, read) in [
        ("const fromExternal = external.map((x) => {", "external.map"),
        ("const fromMixed = mixed.map((x) => {", "mixed.map"),
    ] {
        let unknown = external(p.at(context, read));
        let (outcome, found, reported) = p.flow_at(context, "map", Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{read}: {found}");
        assert_eq!(found, json!([]), "{read}");
        assert_eq!(reported, vec![unknown.clone()], "{read}");
        let (outcome, found, reported) = p.flow_at(context, "map", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{read}: {found}");
        assert_eq!(found, json!([]), "{read}");
        assert!(reported.contains(&unknown), "{read}: {reported:?}");
    }
}

const NOT_SUMMARIZED: &str = "export {};\nconst a = { tag: \"a\" };\nconst xs = [a];\nconst sorted = xs.toSorted();\nconst fromXs = xs[0];\nconst ys = [a];\nconst m = ys.map;\nconst viaRead = m.call(ys, (y: object) => y);\nconst own: any = [a];\nown.find = function (this: object, f: object) {\n  const ownThis = this;\n  return f;\n};\nconst viaOwn = own.find((x: object) => x);\n";

#[test]
fn a_method_that_is_not_summarized_or_a_method_read_that_is_not_called_keeps_todays_answer() {
    let p = Program::new(NOT_SUMMARIZED);
    // `toSorted` is not summarized (V4h-3 summarizes `sort`).
    let at_sort = external(p.at("const sorted = xs.toSorted();", "xs.toSorted()"));
    p.partial_sources("sorted", json!([]), std::slice::from_ref(&at_sort));
    // The receiver escaped at `toSorted`, so a later read of its elements holds
    // that call's unknown beside its own element.
    p.partial_sources("fromXs", json!([p.object("a")]), &[at_sort]);
    // `ys.map` read and called later is the built-in terminus, external
    // code as today.
    let (outcome, _, reported) = p.flow("viaRead", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert!(
        reported.iter().all(|(reason, _)| reason == "external_code"),
        "{reported:?}"
    );
    let (outcome, _, _) = p.flow_at("const m = ys.map;", "map", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    // An own function stored under a summarized name is called beside the
    // summary, with the array as `this` (flow-insensitive: the store may
    // have run), and the read's sinks reach that call.
    p.complete_sources(
        "ownThis",
        json!([p.site("array_literal", "const own: any = [a];", "[a]")]),
    );
    p.complete_sources(
        "viaOwn",
        json!([
            p.object("a"),
            p.site(
                "function",
                "const viaOwn = own.find((x: object) => x);",
                "(x: object) => x"
            )
        ]),
    );
    let (_, found, _) = p.flow_at(
        "const viaOwn = own.find((x: object) => x);",
        "find",
        Direction::Sinks,
    );
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[0] == "invoked"),
        "{found}"
    );
}

const OTHER_READS: &str = "export {};\ndeclare const ext: { find(f: (x: object) => boolean): object | undefined; items: object[] };\ndeclare const a: object;\nconst set = new Set<object>();\nconst m = new Map<string, object>();\nconst r0 = ext.find((x) => x === a);\nconst r1 = ext.items.find((x) => x === a);\nconst r2 = \"a,b\".slice(1).indexOf(\"b\");\nset.forEach((x) => {});\nm.forEach((x) => {});\nconst r3 = Object.keys(a).map((k) => k);\ndeclare const deps: { list(): Promise<object[]> };\nasync function load() {\n  const threads = await deps.list();\n  return threads.map((thread) => ({ ...thread }));\n}\nload();\n";

#[test]
fn a_summarized_name_read_on_any_other_receiver_keeps_its_unknown_in_both_directions() {
    // Review round 1: a method read spelled with a summarized name on a
    // receiver that is no project array (an external object, its field, a
    // string, `Object.keys`'s result, an awaited external
    // array, as `threads.map` in `src/lib/notepads/service.ts`) answers
    // `partial` with an unknown at the read in both directions, as before.
    let p = Program::new(OTHER_READS);
    for (context, token) in [
        ("const r0 = ext.find((x) => x === a);", "find"),
        ("const r1 = ext.items.find((x) => x === a);", "find"),
        ("const r2 = \"a,b\".slice(1).indexOf(\"b\");", "indexOf"),
        ("const r3 = Object.keys(a).map((k) => k);", "map"),
        ("  return threads.map((thread) => ({ ...thread }));", "map"),
    ] {
        for direction in [Direction::Sinks, Direction::Sources] {
            let (outcome, _, reported) = p.flow_at(context, token, direction);
            assert_eq!(
                outcome,
                Outcome::Partial,
                "{token} in {context} {direction:?}"
            );
            assert!(
                reported.iter().all(|(reason, _)| reason == "external_code"),
                "{token} in {context} {direction:?}: {reported:?}"
            );
        }
    }
    for (context, member) in [
        ("set.forEach((x) => {});", "set.forEach"),
        ("m.forEach((x) => {});", "m.forEach"),
    ] {
        let (outcome, _, reported) = p.flow_at(context, "forEach", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial);
        assert_eq!(
            reported,
            vec![
                external(p.at(context, member)),
                external(p.at(context, context.trim_end_matches(';')))
            ]
        );
        let (outcome, found, _) = p.flow_at(context, "forEach", Direction::Sinks);
        assert_eq!((outcome, found), (Outcome::Complete, json!([])));
    }
    // A string literal's `slice` read: its sources are the built-in member,
    // and nothing leaves it, as before.
    let context = "const r2 = \"a,b\".slice(1).indexOf(\"b\");";
    let (outcome, _, reported) = p.flow_at(context, "slice", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, vec![external(p.at(context, "\"a,b\".slice"))]);
    let (outcome, found, _) = p.flow_at(context, "slice", Direction::Sinks);
    assert_eq!((outcome, found), (Outcome::Complete, json!([])));
}

// V4h-3: the remaining array methods the corpus calls on project arrays,
// and `Array.from` of a project iterable (docs/value-flow-summaries-v4h3-evidence.md).

const REMAINING: &str = "export {};\nconst a = { tag: \"a\" };\nconst b = { tag: \"b\" };\nconst c = { tag: \"c\" };\nconst xs = [a];\nconst sorted = xs.sort((x, y) => {\n  const left = x;\n  const right = y;\n  return 0;\n});\nconst plainSorted = xs.sort();\nconst reversed = xs.reverse();\nconst atOne = xs.at(0);\nconst shifted = xs.shift();\nconst popped = xs.pop();\nconst last = xs.findLast((x) => {\n  const inFindLast = x;\n  return true;\n});\nconst index = xs.findIndex((x) => {\n  const inFindIndex = x;\n  return true;\n});\nconst lastIndex = xs.findLastIndex((x) => {\n  const inFindLastIndex = x;\n  return true;\n});\nconst ys = [a];\nconst count = ys.unshift(b);\nconst fromYs = ys[0];\nconst zs = [a];\nconst removed = zs.splice(0, 1, c);\nconst fromRemoved = removed[0];\nconst fromZs = zs[0];\n";

#[test]
fn sort_reverse_at_shift_pop_find_last_find_index_unshift_and_splice_carry_their_values() {
    // ECMA-262 Array.prototype.sort (CompareArrayElements calls comparefn
    // with two elements) and reverse return the receiver; at, shift, pop
    // and findLast return an element; findIndex and findLastIndex call
    // their callbacks and return a number; unshift stores its arguments and
    // returns the new length; splice stores its items (not start or
    // deleteCount) and returns a new array of removed elements. Removal is
    // not modeled.
    let p = Program::new(REMAINING);
    let a = json!([p.object("a")]);
    for name in [
        "left",
        "right",
        "atOne",
        "shifted",
        "popped",
        "last",
        "inFindLast",
        "inFindIndex",
        "inFindLastIndex",
    ] {
        p.complete_sources(name, a.clone());
    }
    let xs = json!([p.site("array_literal", "const xs = [a];", "[a]")]);
    for name in ["sorted", "plainSorted", "reversed"] {
        p.complete_sources(name, xs.clone());
    }
    for (name, of, span) in [
        (
            "index",
            "const index = xs.findIndex((x) => {",
            "xs.findIndex((x) => {\n  const inFindIndex = x;\n  return true;\n})",
        ),
        (
            "lastIndex",
            "const lastIndex = xs.findLastIndex((x) => {",
            "xs.findLastIndex((x) => {\n  const inFindLastIndex = x;\n  return true;\n})",
        ),
        ("count", "const count = ys.unshift(b);", "ys.unshift(b)"),
    ] {
        p.complete_sources(name, json!([p.computed(of, span)]));
    }
    p.complete_sources("fromYs", json!([p.object("a"), p.object("b")]));
    p.complete_sources(
        "removed",
        json!([p.result("const removed = zs.splice(0, 1, c);", "zs.splice(0, 1, c)")]),
    );
    let zs = json!([p.object("a"), p.object("c")]);
    p.complete_sources("fromRemoved", zs.clone());
    p.complete_sources("fromZs", zs);
    // Nothing escapes at any of these calls.
    p.complete_sinks("xs", &["sorted", "plainSorted", "reversed"]);
    p.complete_sinks("ys", &[]);
    p.complete_sinks("zs", &[]);
    // The predicates of `findLast`, `findIndex` and `findLastIndex` are
    // destinations of the elements too.
    p.complete_sinks(
        "a",
        &[
            "left",
            "right",
            "atOne",
            "shifted",
            "popped",
            "last",
            "inFindLast",
            "inFindIndex",
            "inFindLastIndex",
        ],
    );
    p.complete_sinks("b", &["fromYs"]);
    p.complete_sinks("c", &["fromZs", "fromRemoved"]);
}

const REDUCE_AND_ENTRIES: &str = "export {};\nconst a = { tag: \"a\" };\nconst init = { tag: \"init\" };\nconst xs = [a];\nconst total = xs.reduce((acc, x, i, all) => {\n  const inAcc = acc;\n  const inX = x;\n  const inI = i;\n  const inAll = all;\n  return { sum: acc };\n}, init);\nconst first = xs.reduce((acc, x) => {\n  const firstAcc = acc;\n  return x;\n});\nfor (const [i, x] of xs.entries()) {\n  const entryIndex = i;\n  const entryValue = x;\n}\nconst iterator = xs.entries();\nconst [pair] = iterator;\n";

#[test]
fn reduce_threads_its_accumulator_and_entries_yields_index_element_pairs() {
    // ECMA-262 Array.prototype.reduce: the accumulator starts at
    // initialValue (without it, the first element), the callback receives
    // it, an element, the index and the receiver, its result becomes the
    // accumulator, and the call returns it. Array.prototype.entries:
    // CreateArrayIterator(O, key+value) yields « 𝔽(index), element » pairs.
    let p = Program::new(REDUCE_AND_ENTRIES);
    let sum = p.site("object_literal", "  return { sum: acc };", "{ sum: acc }");
    let accumulated = json!([p.object("init"), sum]);
    p.complete_sources("total", accumulated.clone());
    p.complete_sources("inAcc", accumulated);
    p.complete_sources("inX", json!([p.object("a")]));
    p.complete_sources(
        "inI",
        json!([p.computed(
            "const total = xs.reduce((acc, x, i, all) => {",
            "xs.reduce((acc, x, i, all) => {\n  const inAcc = acc;\n  const inX = x;\n  const inI = i;\n  const inAll = all;\n  return { sum: acc };\n}, init)"
        )]),
    );
    p.complete_sources(
        "inAll",
        json!([p.site("array_literal", "const xs = [a];", "[a]")]),
    );
    p.complete_sources("first", json!([p.object("a")]));
    p.complete_sources("firstAcc", json!([p.object("a")]));
    let pair = json!([
        p.object("a"),
        p.computed("for (const [i, x] of xs.entries()) {", "xs.entries()")
    ]);
    p.complete_sources("entryIndex", pair.clone());
    p.complete_sources("entryValue", pair);
    p.complete_sources(
        "iterator",
        json!([p.site(
            "array_iterator",
            "const iterator = xs.entries();",
            "xs.entries()"
        )]),
    );
    p.complete_sources(
        "pair",
        json!([p.site(
            "entry_pair",
            "const iterator = xs.entries();",
            "xs.entries()"
        )]),
    );
    p.complete_sinks("init", &["inAcc", "total"]);
    p.complete_sinks("a", &["inX", "first", "entryValue"]);
    p.complete_sinks("xs", &["inAll"]);
}

const ARRAY_FROM: &str = "export {};\nconst a = { tag: \"a\" };\nconst b = { tag: \"b\" };\nconst k = { tag: \"k\" };\nconst set = new Set([a]);\nconst fromSet = Array.from(set);\nconst fromSetItem = fromSet[0];\nconst map = new Map([[k, b]]);\nconst fromMapItem = Array.from(map)[0];\nconst fromArrayItem = Array.from([a])[0];\nconst fromValuesItem = Array.from(map.values())[0];\nconst fromEntriesItem = Array.from([b].entries())[0];\nconst holder = { tag: \"holder\" };\nconst mapped = Array.from(set, function (this: object, v: object, i: number) {\n  const inMapFn = v;\n  const inIndex = i;\n  const inThis = this;\n  return { wrapped: v };\n}, holder);\nconst fromMappedItem = mapped[0];\nconst viaArrow = Array.from(map.keys(), (key) => key)[0];\nconst mapReplacement = { tag: \"mapReplacement\" };\nconst mappedMapItem = Array.from(map, (entry) => {\n  const inMapEntry = entry;\n  return mapReplacement;\n})[0];\nconst arrayReplacement = { tag: \"arrayReplacement\" };\nconst mappedArrayItem = Array.from([a], (v) => {\n  const inArrayMapFn = v;\n  return arrayReplacement;\n})[0];\nconst iteratorReplacement = { tag: \"iteratorReplacement\" };\nconst mappedIteratorItem = Array.from(map.keys(), (key) => {\n  const inIteratorMapFn = key;\n  return iteratorReplacement;\n})[0];\nfromSet.push(b);\nconst later = fromSet.find((x) => x === b);\n";

#[test]
fn array_from_of_a_project_set_map_array_or_iterator_is_a_new_array_of_what_it_yields() {
    // ECMA-262 Array.from: a new array of what iterating `items` yields
    // (GetIterator, IteratorStepValue), or with mapfn of what
    // Call(mapfn, thisArg, « nextValue, 𝔽(k) ») returns.
    let p = Program::new(ARRAY_FROM);
    p.complete_sources(
        "fromSet",
        json!([p.result("const fromSet = Array.from(set);", "Array.from(set)")]),
    );
    // The new array also holds what a later `push` stores
    // (flow-insensitive).
    p.complete_sources("fromSetItem", json!([p.object("a"), p.object("b")]));
    // A Map yields one entry pair per iteration site.
    p.complete_sources(
        "fromMapItem",
        json!([p.site(
            "entry_pair",
            "const fromMapItem = Array.from(map)[0];",
            "Array.from(map)"
        )]),
    );
    p.complete_sources("fromArrayItem", json!([p.object("a")]));
    // The array literal entry gives the Map both positions (V4h-2).
    p.complete_sources("fromValuesItem", json!([p.object("b"), p.object("k")]));
    p.complete_sources(
        "fromEntriesItem",
        json!([p.site(
            "entry_pair",
            "const fromEntriesItem = Array.from([b].entries())[0];",
            "[b].entries()"
        )]),
    );
    p.complete_sources("inMapFn", json!([p.object("a")]));
    p.complete_sources(
        "inIndex",
        json!([p.computed(
            "const mapped = Array.from(set, function (this: object, v: object, i: number) {",
            "Array.from(set, function (this: object, v: object, i: number) {\n  const inMapFn = v;\n  const inIndex = i;\n  const inThis = this;\n  return { wrapped: v };\n}, holder)"
        )]),
    );
    p.complete_sources("inThis", json!([p.object("holder")]));
    p.complete_sources(
        "fromMappedItem",
        json!([p.site(
            "object_literal",
            "  return { wrapped: v };",
            "{ wrapped: v }"
        )]),
    );
    p.complete_sources("viaArrow", json!([p.object("b"), p.object("k")]));
    // With mapFn the new array holds only what mapFn returns, for a Map, an
    // array and an iterator alike; mapFn receives what iterating yields.
    p.complete_sources("mappedMapItem", json!([p.object("mapReplacement")]));
    p.complete_sources(
        "inMapEntry",
        json!([p.site(
            "entry_pair",
            "const mappedMapItem = Array.from(map, (entry) => {",
            "Array.from(map, (entry) => {\n  const inMapEntry = entry;\n  return mapReplacement;\n})"
        )]),
    );
    p.complete_sources("mappedArrayItem", json!([p.object("arrayReplacement")]));
    p.complete_sources("inArrayMapFn", json!([p.object("a")]));
    p.complete_sources(
        "mappedIteratorItem",
        json!([p.object("iteratorReplacement")]),
    );
    p.complete_sources("inIteratorMapFn", json!([p.object("b"), p.object("k")]));
    p.complete_sinks("mapReplacement", &["mappedMapItem"]);
    p.complete_sinks("arrayReplacement", &["mappedArrayItem"]);
    p.complete_sinks("iteratorReplacement", &["mappedIteratorItem"]);
    // The new array is a project array: a later push and find are summarized.
    p.complete_sources("later", json!([p.object("a"), p.object("b")]));
    p.complete_sinks(
        "a",
        &[
            "fromSetItem",
            "fromArrayItem",
            "inMapFn",
            "inArrayMapFn",
            "later",
        ],
    );
    p.complete_sinks("set", &[]);
    p.complete_sinks("map", &[]);
    p.complete_sinks("holder", &["inThis"]);
}

const V4H3_KEPT: &str = "export {};\ndeclare const external: object[];\ndeclare const outsideSet: Set<object>;\ndeclare const flag: boolean;\nconst a = { tag: \"a\" };\nconst xs = [a];\nconst mixed = flag ? xs : external;\nconst sortedMixed = mixed.sort();\nconst set = new Set([a]);\nconst mixedFrom = Array.from(flag ? set : outsideSet);\nconst extSorted = external.sort();\nconst likeFrom = Array.from({ length: 2 }, (_, i) => i);\nconst extFrom = Array.from(external);\nconst textFrom = Array.from(\"ab\");\nconst ys = [a];\nconst copied = ys.toSorted();\nconst fromYs = ys[0];\nconst zs = [a];\nconst sortRead = zs.sort;\nconst viaSortRead = sortRead.call(zs);\nfunction scope() {\n  const Array = { from(v: object) { return v; } };\n  const shadowed = Array.from(a);\n  return shadowed;\n}\nscope();\nconst spreadFrom = Array.from(...[set] as [Set<object>]);\n";

#[test]
fn v4h3_receivers_methods_and_arguments_outside_the_summaries_keep_todays_answer() {
    let p = Program::new(V4H3_KEPT);
    let call = |of: &str, span: &str| external(p.at(of, span));
    // A receiver slot mixing a project array and an external array: the
    // summary for the array beside today's external call for the rest.
    let at_mixed = call("const sortedMixed = mixed.sort();", "mixed.sort()");
    p.partial_sources(
        "sortedMixed",
        json!([p.site("array_literal", "const xs = [a];", "[a]")]),
        &[at_mixed],
    );
    // `Array.from` of a slot mixing a project Set and an external one: the
    // new array beside today's external call, into which the slot escapes.
    let from_mixed = "const mixedFrom = Array.from(flag ? set : outsideSet);";
    let (outcome, found, reported) = p.flow("mixedFrom", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{found}");
    assert_eq!(
        found,
        json!([p.result(from_mixed, "Array.from(flag ? set : outsideSet)")])
    );
    assert_eq!(
        reported,
        vec![call(from_mixed, "Array.from(flag ? set : outsideSet)")]
    );
    // `set` also escapes into the spread argument's external call below.
    let spread_from = "const spreadFrom = Array.from(...[set] as [Set<object>]);";
    p.partial_sinks(
        "set",
        &[
            call(from_mixed, "Array.from(flag ? set : outsideSet)"),
            call(spread_from, "Array.from(...[set] as [Set<object>])"),
        ],
    );
    // An external receiver, an array-like object, an external iterable, a
    // string, an unlisted method (`toSorted`), a method read called later,
    // and a spread argument: today's external call.
    for (name, of, span) in [
        (
            "extSorted",
            "const extSorted = external.sort();",
            "external.sort()",
        ),
        (
            "likeFrom",
            "const likeFrom = Array.from({ length: 2 }, (_, i) => i);",
            "Array.from({ length: 2 }, (_, i) => i)",
        ),
        (
            "extFrom",
            "const extFrom = Array.from(external);",
            "Array.from(external)",
        ),
        (
            "textFrom",
            "const textFrom = Array.from(\"ab\");",
            "Array.from(\"ab\")",
        ),
        ("copied", "const copied = ys.toSorted();", "ys.toSorted()"),
        (
            "spreadFrom",
            "const spreadFrom = Array.from(...[set] as [Set<object>]);",
            "Array.from(...[set] as [Set<object>])",
        ),
    ] {
        p.partial_sources(name, json!([]), &[call(of, span)]);
    }
    // The receiver escaped at `toSorted`, so a later element read holds
    // that call's unknown.
    p.partial_sources(
        "fromYs",
        json!([p.object("a")]),
        &[call("const copied = ys.toSorted();", "ys.toSorted()")],
    );
    let (outcome, _, reported) = p.flow("viaSortRead", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert!(
        reported.iter().all(|(reason, _)| reason == "external_code"),
        "{reported:?}"
    );
    // A local `Array` is not the library global: an ordinary call.
    p.complete_sources("shadowed", json!([p.object("a")]));
}

const REMOVED_THEN_DEFAULTED: &str = "export {};\nconst d = { tag: \"d\" };\nconst p0 = [{ tag: \"p0\" }];\nconst [plain = d] = p0;\nconst p1 = [{ tag: \"p1\" }];\np1.pop();\nconst [afterPop = d] = p1;\nconst p2 = [{ tag: \"p2\" }];\np2.shift();\nconst [afterShift = d] = p2;\nconst p3 = [{ tag: \"p3\" }];\np3.splice(0, 1);\nconst [afterSplice = d] = p3;\nconst p4 = [void 0, { tag: \"p4\" }];\np4.reverse();\nconst [, afterReverse = d] = p4;\nconst p5 = [void 0, { tag: \"p5\" }];\np5.unshift({ tag: \"u5\" });\nconst [, afterUnshift = d] = p5;\nconst p6 = [{ tag: \"p6\" }, void 0];\np6.sort();\nconst [afterSort = d] = p6;\nconst p7 = [{ tag: \"p7\" }];\np7.at(0);\nconst [afterAt = d] = p7;\n";

#[test]
fn a_method_that_removes_or_moves_elements_lets_a_pattern_default_apply() {
    // Removal is not modeled in the elements, but `shift`, `pop` and
    // `splice` may empty an index the literal defined, and `unshift`,
    // `reverse` and `sort` may move an `undefined` element there (ECMA-262
    // IteratorBindingInitialization then binds the default): each, like an
    // ArraySetLength, makes the array `resized`. At run time the defaults
    // after `pop`, `shift`, `splice`, `reverse` and `unshift` apply; after
    // `sort` (which moves `undefined` last) the answer over-approximates.
    // Without a call, or after `at`, the literal's element is present.
    let p = Program::new(REMOVED_THEN_DEFAULTED);
    let literal = |n: usize| {
        let of = format!("const p{n} = [");
        let line = p
            .text
            .lines()
            .find(|line| line.starts_with(&of))
            .unwrap()
            .to_string();
        let span = format!("{{ tag: \"p{n}\" }}");
        p.site("object_literal", &line, &span)
    };
    p.complete_sources("plain", json!([literal(0)]));
    p.complete_sources("afterAt", json!([literal(7)]));
    for (name, n) in [
        ("afterPop", 1),
        ("afterShift", 2),
        ("afterSplice", 3),
        ("afterReverse", 4),
        ("afterSort", 6),
    ] {
        p.complete_sources(name, json!([p.object("d"), literal(n)]));
    }
    p.complete_sources(
        "afterUnshift",
        json!([
            p.object("d"),
            literal(5),
            p.site(
                "object_literal",
                "p5.unshift({ tag: \"u5\" });",
                "{ tag: \"u5\" }"
            )
        ]),
    );
    p.complete_sinks("d", &["afterPop", "afterShift", "afterSort"]);
}
