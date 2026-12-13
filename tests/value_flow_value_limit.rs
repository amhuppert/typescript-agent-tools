//! The value-set limit (adopted simplifying assumption 7, plan V7b). A slot
//! tracks at most a fixed number of distinct values, unknown markers
//! aside. A value that arrives at a slot already holding that many is not
//! stored: the slot becomes full and holds one `too_many_values` unknown
//! located at its own site, whose marker flows onward, and the value is
//! treated as reaching that unknown, as a value reaching an exit is. These
//! rows pin the final answers at `Project::value_flow` and the CLI:
//! - a value the full slot kept is followed out of it, and the answer names
//!   the slot; one it turned away stops there, naming it;
//! - a use downstream names the slot and lists only the values it kept;
//! - an operation that meets the slot's marker (a call, a store, a call
//!   spread, an `await`) names the slot, not itself;
//! - a selection whose root is a view of a full slot names it;
//! - a callback turned away is entered with the unknown;
//! - an object turned away makes no lookup on its class external;
//! - under and at the limit, each call returns its own argument. Above the
//!   limit the unknown appears. Markers do not count toward the limit.
//!
//! Expected answers come from the rule in `docs/flow-design.md` (Part V,
//! adopted assumptions) and, under and at the limit, from the pre-change
//! binary with other callers removed (`fixtures/value-flow/value-limit`).
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{at, origins, selected, unknowns};
use serde_json::Value;
use std::path::Path;
use std::process::Command;
use typescript_parser::project::Project;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowResult};

/// The limit `Graph::admits` applies. A test of fullness needs its value.
const LIMIT: usize = 256;
const TOO_MANY: &str = "too_many_values";

/// A loaded program, queried several times.
struct Program {
    text: String,
    fixture: support::Fixture,
    project: Project,
}
impl Program {
    fn new(text: String) -> Self {
        let fixture = support::module_project(&[("main.ts", &text)]);
        let project = fixture.load();
        Self {
            text,
            fixture,
            project,
        }
    }
    fn query(&self, context: &str, token: &str, direction: Direction) -> Answer<'_> {
        let selection = at(&self.fixture, "main.ts", &self.text, context, token);
        let result = selected(&self.project, selection, direction);
        Answer {
            fixture: &self.fixture,
            result,
        }
    }
    /// `FILE:LINE TEXT` of the first `text` after `context`.
    fn site(&self, context: &str, text: &str) -> String {
        let start = self
            .text
            .find(context)
            .unwrap_or_else(|| panic!("{context:?}"));
        let offset = start + self.text[start..].find(text).unwrap();
        let line = self.text[..offset].matches('\n').count() + 1;
        format!("main.ts:{line} {text}")
    }
}
struct Answer<'p> {
    fixture: &'p support::Fixture,
    result: ValueFlowResult,
}
impl Answer<'_> {
    fn unknowns(&self) -> Vec<(String, String)> {
        unknowns(self.fixture, &self.result)
    }
    /// Each result's location as `FILE:LINE TEXT`.
    fn sites(&self) -> Vec<String> {
        origins(self.fixture, &self.result)
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row.as_array().unwrap().last().unwrap().clone())
            .map(|text| match text {
                Value::String(text) => text,
                other => other.to_string(),
            })
            .collect()
    }
    fn has_site(&self, site: &str) -> bool {
        self.sites().iter().any(|listed| listed == site)
    }
    fn assert_partial(&self, expected: &[(String, String)]) {
        assert_eq!(
            self.result.outcome,
            Outcome::Partial,
            "{:?}",
            self.unknowns()
        );
        assert_eq!(self.unknowns(), expected);
    }
}
fn too_many(site: String) -> (String, String) {
    (TOO_MANY.into(), site)
}

/// `count` distinct objects, each passed once through one helper whose
/// parameter therefore receives `count` values, then the lines of `tail`.
/// Values arrive at the parameter in source order.
fn helper_program(count: usize, tail: &str) -> String {
    let mut text = String::from("function pass(value: object): object { return value; }\n");
    for index in 0..count {
        text.push_str(&format!(
            "const o{index} = {{ n: {index} }};\nconst r{index} = pass(o{index});\n"
        ));
    }
    text.push_str(tail);
    text
}
/// The line of `o{index}` and `r{index}` in `helper_program`.
fn object_line(index: usize) -> usize {
    2 + 2 * index
}
fn result_line(index: usize) -> usize {
    3 + 2 * index
}
fn parameter() -> (String, String) {
    too_many("main.ts:1 value".into())
}

#[test]
fn a_value_the_full_slot_kept_is_followed_out_of_the_helper_and_names_the_slot() {
    let program = Program::new(helper_program(LIMIT + 3, ""));
    let answer = program.query("const o0 =", "o0", Direction::Sinks);
    answer.assert_partial(&[parameter()]);
    let r0 = format!("main.ts:{} r0", result_line(0));
    assert!(answer.has_site(&r0), "{:?}", answer.sites());
}

#[test]
fn a_value_the_full_slot_turned_away_stops_there() {
    let last = LIMIT + 2;
    let program = Program::new(helper_program(LIMIT + 3, ""));
    let answer = program.query(
        &format!("const o{last} ="),
        &format!("o{last}"),
        Direction::Sinks,
    );
    answer.assert_partial(&[parameter()]);
    assert_eq!(answer.sites(), Vec::<String>::new());
    // The unknown's witness reaches it through the parameter.
    let unknown = &answer.result.coverage.unknowns[0];
    assert!(!unknown.path.is_empty(), "{unknown:?}");
}

#[test]
fn a_use_of_the_helpers_result_names_the_slot_and_lists_only_what_it_kept() {
    let last = LIMIT + 2;
    let program = Program::new(helper_program(LIMIT + 3, ""));
    for index in [0, last] {
        let context = format!("const r{index} =");
        let answer = program.query(&context, &format!("r{index}"), Direction::Sources);
        answer.assert_partial(&[parameter()]);
        let expected = if index == 0 {
            vec![format!("main.ts:{} {{ n: 0 }}", object_line(0))]
        } else {
            Vec::new()
        };
        assert_eq!(answer.sites(), expected, "r{index}");
    }
}

/// Under and at the limit the fixtures keep the V7a answers from
/// `f96e33a`, with only the other call sites removed for V6. The shared
/// parameter still reaches every caller. Compare the entire CLI output.
#[test]
fn answers_under_and_at_the_limit_match_the_paired_fixtures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/value-flow/value-limit");
    let requests: Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("requests.json")).unwrap())
            .unwrap();
    let requests = requests["requests"].as_array().unwrap();
    assert_eq!(requests.len(), 12);
    for request in requests {
        let name = request["fixture"].as_str().unwrap();
        let label = request["label"].as_str().unwrap();
        let directory = root.join(name);
        let output = Command::new(env!("CARGO_BIN_EXE_tsparse"))
            .current_dir(&directory)
            .args([
                "--value-flow",
                "--project",
                "tsconfig.json",
                "--direct",
                "--json",
                // The recorded answers are whole, past the display caps.
                "--limit",
                "all",
            ])
            .args(["--at", request["at"].as_str().unwrap()])
            .arg(format!("--{}", request["direction"].as_str().unwrap()))
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(request["exit"].as_i64().unwrap() as i32),
            "{name} {label}"
        );
        let project = directory.join("tsconfig.json");
        let project = serde_json::to_string(project.to_str().unwrap()).unwrap();
        let text = String::from_utf8(output.stdout).unwrap();
        let text = text.replace(&project[1..project.len() - 1], "<project>");
        let expected =
            std::fs::read_to_string(directory.join("expected").join(format!("{label}.json")))
                .unwrap();
        assert!(text == expected, "{name} {label}: the answer differs");
    }
}

#[test]
fn over_the_limit_the_unknown_appears() {
    let count = LIMIT + 1;
    let program = Program::new(helper_program(count, ""));
    let last = count - 1;
    let sinks = program.query(
        &format!("const o{last} ="),
        &format!("o{last}"),
        Direction::Sinks,
    );
    sinks.assert_partial(&[parameter()]);
    let sources = program.query("const r0 =", "r0", Direction::Sources);
    sources.assert_partial(&[parameter()]);
    let o0 = format!("main.ts:{} {{ n: 0 }}", object_line(0));
    assert!(sources.has_site(&o0), "{:?}", sources.sites());
}

const MARKERS: &str = "declare function external(): object;\n\
function* generate() { yield 1; }\n\
const fromExternal = pass(external());\n\
const fromGenerator = pass(generate());\n";

#[test]
fn markers_do_not_count_toward_the_limit() {
    // The parameter holds the limit's objects and two markers: it is not
    // full, so no value is turned away.
    let program = Program::new(helper_program(LIMIT, MARKERS));
    let answer = program.query("const r0 =", "r0", Direction::Sources);
    assert_eq!(answer.result.outcome, Outcome::Complete);
    assert!(answer.unknowns().is_empty());
    let shared = program.query("function pass(value: object)", "value", Direction::Sources);
    let unknowns = shared.unknowns();
    let reasons: Vec<_> = unknowns.iter().map(|(reason, _)| reason.as_str()).collect();
    assert_eq!(
        reasons,
        ["external_code", "unsupported_semantic_form"],
        "{unknowns:?}"
    );
    let last = LIMIT - 1;
    let sinks = program.query(
        &format!("const o{last} ="),
        &format!("o{last}"),
        Direction::Sinks,
    );
    assert_eq!(
        sinks.result.outcome,
        Outcome::Complete,
        "{:?}",
        sinks.unknowns()
    );
}

#[test]
fn a_full_slot_still_takes_markers() {
    // The markers arrive after the slot filled and still flow onward.
    let program = Program::new(helper_program(LIMIT + 1, MARKERS));
    let answer = program.query("const r0 =", "r0", Direction::Sources);
    answer.assert_partial(&[parameter()]);
    let shared = program.query("function pass(value: object)", "value", Direction::Sources);
    let unknowns = shared.unknowns();
    let reasons: Vec<_> = unknowns.iter().map(|(reason, _)| reason.as_str()).collect();
    assert_eq!(
        reasons,
        [
            "too_many_values",
            "external_code",
            "unsupported_semantic_form"
        ],
        "{unknowns:?}"
    );
    assert!(unknowns.contains(&parameter()), "{unknowns:?}");
}

/// A registry field that more callbacks are stored into than the limit,
/// and one call of whatever it holds.
fn registry_program(count: usize) -> String {
    let mut text = String::from(
        "type Handler = (event: string) => void;\n\
const registry: { handler: Handler } = { handler: (initial) => {} };\n",
    );
    for index in 0..count {
        text.push_str(&format!(
            "registry.handler = (event{index}: string) => {{ const seen{index} = event{index}; }};\n"
        ));
    }
    text.push_str("registry.handler(\"tick\");\n");
    text
}

#[test]
fn a_callback_registered_after_the_registry_filled_is_entered_with_its_unknown() {
    let count = LIMIT + 2;
    let program = Program::new(registry_program(count));
    let field = too_many("main.ts:2 { handler: (initial) => {} }".into());
    let last = count - 1;
    let answer = program.query(
        &format!("const seen{last} = event{last}"),
        &format!("event{last}"),
        Direction::Sources,
    );
    answer.assert_partial(std::slice::from_ref(&field));
    assert_eq!(answer.sites(), Vec::<String>::new());
    // A callback the registry kept receives the call's argument. The
    // callee read also carries the registry's marker, so the call also
    // relays to the registry's unknown, where the registry and the
    // callbacks it holds escape: no external code is involved.
    let answer = program.query("const seen0 = event0", "event0", Direction::Sources);
    answer.assert_partial(&[field]);
    let tick = format!("main.ts:{} \"tick\"", count + 3);
    assert!(answer.has_site(&tick), "{:?}", answer.sites());
}

#[test]
fn a_call_through_a_full_callee_names_the_callees_slot() {
    // The first 256 functions return `shared`; the last, turned away at
    // `f`, returns `other`, which the call cannot follow.
    let mut text = String::from(
        "export {};\nfunction invoke(f: () => object): object { const got = f(); return got; }\n\
const shared = { s: 1 };\nconst other = { o: 1 };\n",
    );
    for index in 0..=LIMIT {
        let value = if index < LIMIT { "shared" } else { "other" };
        text.push_str(&format!("invoke(() => {value});\n"));
    }
    let program = Program::new(text);
    let answer = program.query("const got = f()", "got", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("function invoke(", "f"))]);
    assert!(
        answer.has_site(&program.site("const shared", "{ s: 1 }")),
        "{:?}",
        answer.sites()
    );
}

#[test]
fn a_store_into_a_full_receiver_names_the_receivers_slot() {
    let mut text = String::from(
        "export {};\nfunction put(o: { x?: object }, payload: object): void { o.x = payload; }\n\
const payload = { p: 1 };\n",
    );
    for index in 0..=LIMIT {
        text.push_str(&format!("put({{}}, payload); // {index}\n"));
    }
    let program = Program::new(text);
    let answer = program.query("const payload =", "payload", Direction::Sinks);
    answer.assert_partial(&[too_many(program.site("function put(", "o"))]);
}

#[test]
fn a_call_spread_of_a_full_parameter_names_the_parameter() {
    let mut text = String::from(
        "export {};\nfunction first(...xs: object[]): object { return xs[0]; }\n\
function spread(items: object[]): object { const got = first(...items); return got; }\n",
    );
    for index in 0..=LIMIT {
        text.push_str(&format!("spread([{{ n: {index} }}]);\n"));
    }
    let program = Program::new(text);
    let answer = program.query("const got = first", "got", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("function spread(", "items"))]);
}

#[test]
fn an_await_of_a_full_parameter_names_the_parameter() {
    let mut text = String::from(
        "export {};\nasync function settle(p: Promise<object>): Promise<object> { const got = await p; return got; }\n",
    );
    for index in 0..=LIMIT {
        text.push_str(&format!(
            "async function make{index}(): Promise<object> {{ return {{ m: {index} }}; }}\nsettle(make{index}());\n"
        ));
    }
    let program = Program::new(text);
    let answer = program.query("const got = await", "got", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("async function settle(", "p"))]);
}

#[test]
fn a_view_of_a_full_field_names_the_field() {
    // The computed-key write makes the field's selection a projection.
    let mut text = String::from(
        "export {};\nconst options: { mode: object; [k: string]: object } = {\n  mode: { init: 1 },\n};\n\
function put(key: string, extra: object): void { options[key + \"!\"] = extra; }\n\
put(\"x\", { other: 1 });\n",
    );
    for index in 0..LIMIT {
        text.push_str(&format!("options.mode = {{ v: {index} }};\n"));
    }
    text.push_str("const cur = options.mode;\n");
    let program = Program::new(text);
    let answer = program.query("  mode: { init", "mode", Direction::Sinks);
    assert_eq!(
        answer.result.outcome,
        Outcome::Partial,
        "{:?}",
        answer.result
    );
    // The field is located at its owning literal, which spans lines 2 to 4.
    let found = answer.unknowns();
    assert!(
        found
            .iter()
            .any(|(reason, site)| reason == TOO_MANY && site.starts_with("main.ts:2 {")),
        "{found:?}"
    );
}

#[test]
fn a_view_of_an_alias_whose_value_fills_a_parameter_names_the_parameter() {
    let mut text = String::from("export {};\nfunction log(message: string): void {}\n");
    for index in 0..LIMIT {
        text.push_str(&format!("log(\"text {index}\");\n"));
    }
    text.push_str(
        "enum Color { Red = \"red\" }\nimport R = Color.Red;\nconst viaAlias = log(R);\n",
    );
    let program = Program::new(text);
    let answer = program.query("import R =", "R", Direction::Sinks);
    answer.assert_partial(&[too_many(program.site("function log(", "message"))]);
}

#[test]
fn a_selected_full_computed_field_names_the_field() {
    let mut text = String::from(
        "export {};\nconst key = \"entry\";\nconst box: { [k: string]: number } = { [key]: 0 };\n",
    );
    for index in 1..=LIMIT {
        text.push_str(&format!("box.entry = {index};\n"));
    }
    text.push_str("const read = box.entry;\n");
    let program = Program::new(text);
    let answer = program.query("{ [key]: 0 }", "[", Direction::Sinks);
    answer.assert_partial(&[too_many(program.site("const box", "{ [key]: 0 }"))]);
}

#[test]
fn an_object_turned_away_makes_no_lookup_on_its_class_external() {
    let mut text = String::from(
        "export {};\nclass Box {\n  v: object;\n  constructor(v: object) { this.v = v; }\n  get(): object { return this.v; }\n}\n",
    );
    for index in 0..=LIMIT + 2 {
        text.push_str(&format!(
            "const c{index} = {{ c: {index} }};\nconst b{index} = new Box(c{index});\nconst d{index} = b{index}.v;\nconst g{index} = b{index}.get();\n"
        ));
    }
    let program = Program::new(text);
    for (context, token) in [("const d0 =", "d0"), ("const g0 =", "g0")] {
        let answer = program.query(context, token, Direction::Sources);
        assert_eq!(answer.result.outcome, Outcome::Partial, "{token}");
        let found = answer.unknowns();
        assert!(
            !found.is_empty() && found.iter().all(|(reason, _)| reason == TOO_MANY),
            "{token}: {found:?}"
        );
        assert!(
            answer.has_site(&program.site("const c0", "{ c: 0 }")),
            "{token}: {:?}",
            answer.sites()
        );
    }
}

// Review round 2 of V7b: each row failed on candidate 2.

#[test]
fn a_query_fills_no_slot_that_stayed_under_the_limit_while_solving() {
    // `box.b`'s read holds 129 values. Selecting `a` builds a view of `a`
    // and of the computed-key field, whose read edges reach that read too;
    // the view's values must not fill it.
    let mut text = String::from(
        "export {};\nconst suffix = \"x\";\nconst box: { a: number; b: number; [k: string]: number } = { a: 0, b: 0, [\"k\" + suffix]: 0 };\n",
    );
    for index in 1..=128 {
        text.push_str(&format!("box.a = {index};\n"));
    }
    for index in 1..=128 {
        text.push_str(&format!("box.b = {};\n", 1000 + index));
    }
    text.push_str("const readA = box.a;\nconst readB = box.b;\n");
    let program = Program::new(text);
    let answer = program.query("= { a: 0", "a", Direction::Sinks);
    assert_eq!(
        answer.result.outcome,
        Outcome::Complete,
        "{:?}",
        answer.unknowns()
    );
    assert_eq!(
        answer.sites(),
        [
            program.site("const readA", "readA"),
            program.site("const readB", "readB")
        ]
    );
}

#[test]
fn a_getters_receiver_that_crossed_a_full_parameter_names_it() {
    // `first` is kept by `o`, which then fills; its getter saves `this`.
    let mut text = String::from(
        "export {};\nlet seen: object = {};\nfunction read(o: { tag: object }): object { return o.tag; }\n\
const first = { get tag(): object { seen = this; return {}; } };\nread(first);\n",
    );
    for index in 1..=LIMIT {
        text.push_str(&format!(
            "const d{index} = {{ tag: {{ t: {index} }} }};\nread(d{index});\n"
        ));
    }
    let program = Program::new(text);
    let answer = program.query("let seen", "seen", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("function read(", "o"))]);
    assert!(
        answer.has_site(&program.site(
            "const first",
            "{ get tag(): object { seen = this; return {}; } }"
        )),
        "{:?}",
        answer.sites()
    );
}

#[test]
fn a_call_through_two_full_helpers_names_both() {
    let mut text = String::from(
        "export {};\nfunction id1(f: () => object): () => object { return f; }\n\
function id2(f: () => object): () => object { return f; }\nconst c = { c: 1 };\n",
    );
    for index in 0..LIMIT {
        text.push_str(&format!(
            "const f{index} = () => c;\nid1(f{index});\nid2(f{index});\n"
        ));
    }
    text.push_str(
        "const late1 = () => ({ l: 1 });\nconst late2 = () => ({ l: 2 });\nlet g = id1(late1);\ng = id2(late2);\nconst result = g();\n",
    );
    let program = Program::new(text);
    let answer = program.query("const result", "result", Direction::Sources);
    answer.assert_partial(&[
        too_many(program.site("function id1(", "f")),
        too_many(program.site("function id2(", "f")),
    ]);
}

#[test]
fn a_value_refused_beside_a_kept_one_is_not_listed_downstream() {
    let mut text =
        String::from("export {};\nfunction pass(value: object): object { return value; }\n");
    for index in 0..LIMIT {
        text.push_str(&format!(
            "const o{index} = {{ n: {index} }};\npass(o{index});\n"
        ));
    }
    text.push_str(
        "const fresh = { f: 1 };\nlet both: object = o0;\nboth = fresh;\nconst out = pass(both);\n",
    );
    let program = Program::new(text);
    let answer = program.query("const out", "out", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("function pass(", "value"))]);
    assert_eq!(answer.sites(), [program.site("const o0", "{ n: 0 }")]);
}

#[test]
fn a_marker_the_full_slot_takes_is_followed_past_it() {
    // `mix` holds an external value, which `value` takes, and an object it
    // turns away: `res` still receives the external value.
    let mut text = String::from(
        "export {};\ndeclare function ext(): object;\nfunction pass(value: object): object { return value; }\n",
    );
    for index in 0..LIMIT {
        text.push_str(&format!("pass({{ n: {index} }});\n"));
    }
    text.push_str("let mix: object = ext();\nmix = { m: 1 };\nconst res = pass(mix);\n");
    let program = Program::new(text);
    let answer = program.query("let mix", "mix", Direction::Sinks);
    answer.assert_partial(&[too_many(program.site("function pass(", "value"))]);
    assert!(
        answer.has_site(&program.site("const res", "res")),
        "{:?}",
        answer.sites()
    );
}

#[test]
fn a_key_read_on_a_full_parameter_reaches_no_external_code() {
    let mut text = String::from(
        "export {};\nconst key = \"k\";\nfunction get(o: { [k: string]: object }): object { return o[key]; }\n",
    );
    for index in 0..=LIMIT {
        text.push_str(&format!("get({{ k: {{ v: {index} }} }});\n"));
    }
    text.push_str("const used = key;\n");
    let program = Program::new(text);
    let answer = program.query("const key", "key", Direction::Sinks);
    assert_eq!(
        answer.result.outcome,
        Outcome::Complete,
        "{:?}",
        answer.unknowns()
    );
    assert_eq!(answer.sites(), [program.site("const used", "used")]);
}

#[test]
fn awaiting_a_refused_promise_through_its_own_binding_names_the_parameter() {
    let mut text = String::from("export {};\nfunction take(p: Promise<object>): void {}\n");
    for index in 0..LIMIT {
        text.push_str(&format!(
            "async function make{index}(): Promise<object> {{ return {{ m: {index} }}; }}\ntake(make{index}());\n"
        ));
    }
    text.push_str(
        "async function late(): Promise<object> { return { late: 1 }; }\nconst p = late();\ntake(p);\n\
async function use(): Promise<void> { const got = await p; }\n",
    );
    let program = Program::new(text);
    let answer = program.query("const got", "got", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("function take(", "p"))]);
}

// Review round 3 of V7b: each row failed on candidate 3.

#[test]
fn a_method_of_an_instance_a_full_parameter_turned_away_is_entered_with_its_unknown() {
    let mut text = String::from(
        "export {};\nfunction run(x: { handle(event: string): void }): void { x.handle(\"tick\"); }\n\
const shared = (event: string): void => {};\n",
    );
    for index in 0..LIMIT {
        text.push_str(&format!("run({{ handle: shared, n: {index} }});\n"));
    }
    text.push_str(
        "class Late { handle(event: string): void { const seen = event; } }\nrun(new Late());\n",
    );
    let program = Program::new(text);
    let answer = program.query("const seen", "seen", Direction::Sources);
    answer.assert_partial(&[too_many(program.site("function run(", "x"))]);
}

/// A registry field of handler objects, each of its own class, and one
/// call through it; and the same handlers passed to a dispatching helper.
fn handlers_program(registry: bool) -> String {
    let mut text = String::from("export {};\ninterface Handler { handle(e: object): object }\n");
    if registry {
        text.push_str(
            "class First { handle(e: object): object { return e; } }\n\
const registry: { handler: Handler } = { handler: new First() };\nconst event = { event: 1 };\n",
        );
    } else {
        text.push_str(
            "function run(h: Handler, e: object): object { const out = h.handle(e); return out; }\n\
const event = { event: 1 };\n",
        );
    }
    for index in 0..=LIMIT {
        text.push_str(&format!(
            "class H{index} {{ handle(e{index}: object): object {{ const seen{index} = e{index}; const self{index} = this; const made{index} = {{ from: {index} }}; return made{index}; }} }}\n"
        ));
        if registry {
            text.push_str(&format!("registry.handler = new H{index}();\n"));
        } else {
            text.push_str(&format!("const r{index} = run(new H{index}(), event);\n"));
        }
    }
    if registry {
        text.push_str("const result = registry.handler.handle(event);\n");
    }
    text
}

#[test]
fn a_method_of_a_class_whose_instance_a_full_registry_turned_away_is_entered() {
    let program = Program::new(handlers_program(true));
    let last = LIMIT;
    let answer = program.query(
        &format!("const seen{last} = e{last}"),
        &format!("e{last}"),
        Direction::Sources,
    );
    answer.assert_partial(&[too_many(
        program.site("const registry", "{ handler: new First() }"),
    )]);
}

#[test]
fn a_method_of_a_class_whose_instance_a_full_helper_turned_away_is_entered() {
    let program = Program::new(handlers_program(false));
    let last = LIMIT;
    let parameter = too_many(program.site("function run(", "h"));
    let this = program.query(
        &format!("const self{last} = this"),
        "this",
        Direction::Sources,
    );
    this.assert_partial(std::slice::from_ref(&parameter));
    // What the method returns reaches the helper's unknown: the call
    // through `h` does not dispatch to the turned-away instance's method.
    let made = program.query(
        &format!("const made{last} ="),
        &format!("made{last}"),
        Direction::Sinks,
    );
    made.assert_partial(&[parameter]);
}

#[test]
fn a_value_one_full_slot_kept_and_the_next_turned_away_stops_at_the_second() {
    // `a` keeps `x` and turns `y` away; `b` keeps `y` and turns `x` away.
    let mut text = String::from(
        "export {};\nfunction a(v: object): object { return v; }\nfunction b(v: object): object { return v; }\n",
    );
    for index in 0..LIMIT - 1 {
        text.push_str(&format!(
            "const k{index} = {{ k: {index} }};\na(k{index});\nb(k{index});\n"
        ));
    }
    text.push_str(
        "const x = { x: 1 };\nconst y = { y: 1 };\na(x);\nb(y);\nlet mixed: object = x;\nmixed = y;\nconst out = b(a(mixed));\n",
    );
    let program = Program::new(text);
    let answer = program.query("let mixed", "mixed", Direction::Sinks);
    answer.assert_partial(&[
        too_many(program.site("function a(", "v")),
        too_many(program.site("function b(", "v")),
    ]);
    assert!(
        !answer.has_site(&program.site("const out", "out")),
        "{:?}",
        answer.sites()
    );
}

#[test]
fn a_computed_delete_on_a_full_parameter_reaches_no_external_code() {
    let mut text = String::from(
        "export {};\nconst key = \"entry\";\nfunction remove(o: { [k: string]: object }): void { delete o[key]; }\n",
    );
    for index in 0..=LIMIT {
        text.push_str(&format!("remove({{ entry: {{ e: {index} }} }});\n"));
    }
    text.push_str("const used = key;\n");
    let program = Program::new(text);
    let answer = program.query("const key", "key", Direction::Sinks);
    assert_eq!(
        answer.result.outcome,
        Outcome::Complete,
        "{:?}",
        answer.unknowns()
    );
    assert_eq!(answer.sites(), [program.site("const used", "used")]);
}

#[test]
fn a_computed_field_initializer_names_the_full_construction_receiver() {
    let mut text = String::from(
        "export {};\nconst key = \"item\";\nconst payload = { p: 1 };\nclass Box { [key] = payload; }\n",
    );
    for index in 0..=LIMIT {
        text.push_str(&format!("const b{index} = new Box();\n"));
    }
    let program = Program::new(text);
    let answer = program.query("const payload", "payload", Direction::Sinks);
    answer.assert_partial(&[too_many(
        program.site("class Box", "class Box { [key] = payload; }"),
    )]);
}
