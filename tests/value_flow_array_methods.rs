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

const NOT_SUMMARIZED: &str = "export {};\nconst a = { tag: \"a\" };\nconst xs = [a];\nconst sorted = xs.sort();\nconst fromXs = xs[0];\nconst ys = [a];\nconst m = ys.map;\nconst viaRead = m.call(ys, (y: object) => y);\nconst own: any = [a];\nown.find = function (this: object, f: object) {\n  const ownThis = this;\n  return f;\n};\nconst viaOwn = own.find((x: object) => x);\n";

#[test]
fn a_method_that_is_not_summarized_or_a_method_read_that_is_not_called_keeps_todays_answer() {
    let p = Program::new(NOT_SUMMARIZED);
    let at_sort = external(p.at("const sorted = xs.sort();", "xs.sort()"));
    p.partial_sources("sorted", json!([]), std::slice::from_ref(&at_sort));
    // The receiver escaped at `sort`, so a later read of its elements holds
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
