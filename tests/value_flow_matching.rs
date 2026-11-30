mod support;

#[path = "support/value_flow_rows.rs"]
mod rows;
use rows::{named, selected, spelled};
use typescript_parser::value_flow::{Direction, Outcome};

const WRAPPER: &str = "function wrap(v) { return v; }
const x = 'first';
const y = 'second';
const a = wrap(x);
const b = wrap(y);
";

#[test]
fn sources_return_to_their_call() {
    let fixture = support::module_project(&[("main.ts", WRAPPER)]);
    let answer = selected(&fixture.load(), named("a"), Direction::Sources);
    assert_eq!(answer.outcome, Outcome::Complete);
    let sources: Vec<_> = answer
        .results
        .iter()
        .map(|r| spelled(&fixture, &r.site.location))
        .collect();
    assert_eq!(sources, ["main.ts:2 'first'"]);
}

#[test]
fn sinks_return_to_their_call() {
    let fixture = support::module_project(&[("main.ts", WRAPPER)]);
    let answer = selected(&fixture.load(), named("x"), Direction::Sinks);
    let names: Vec<_> = answer
        .results
        .iter()
        .filter_map(|r| r.site.name.as_deref())
        .collect();
    assert!(names.contains(&"a"));
    assert!(!names.contains(&"b"), "{names:?}");
}

#[test]
fn first_reachable_thrown_exit() {
    let text = "export {};
function wrap(v: string) { return v; }
const x = 'x';
const y = 'y';
async function first() {
    const a = wrap(x);
    const kept = a;
    throw kept;
}
first();
throw wrap(y);
";
    let longer = text.replace(
        "throw wrap(y);",
        "declare const choose: boolean;
const p1 = x, p2 = p1, p3 = p2, p4 = p3, p5 = p4, p6 = p5, p7 = p6, p8 = p7, p9 = p8;
throw choose ? wrap(y) : p9;",
    );
    for source in [text, longer.as_str()] {
        let fixture = support::module_project(&[("main.ts", source)]);
        let project = fixture.load();
        if source == longer {
            let file_exit = selected(&project, named("p1"), Direction::Sinks);
            assert_eq!(file_exit.coverage.unknowns.len(), 1);
            assert_eq!(file_exit.coverage.unknowns[0].location.start.line, 1);
        }
        for (name, line, message) in [
            (
                "x",
                5,
                "the host may receive an unhandled rejection from this async function",
            ),
            ("y", 1, "an uncaught top-level exception reaches the host"),
        ] {
            let answer = selected(&project, named(name), Direction::Sinks);
            assert_eq!(answer.outcome, Outcome::Partial);
            assert_eq!(answer.coverage.unknowns.len(), 1);
            let exit = &answer.coverage.unknowns[0];
            assert_eq!(
                (exit.location.start.line, exit.message.as_str()),
                (line, message)
            );
            assert_eq!(answer, selected(&project, named(name), Direction::Sinks));
        }
    }
}

/// Check the two callers' identities in both directions, including the
/// mirrored selection. Incidental local destinations (parameters, returns
/// and storage) are not interchangeable with either result binding.
fn caller_results(body: &str, calls: &str, x_site: &str, y_site: &str, combined: bool) {
    let text = format!("export {{}};\n{body}\n{calls}\n");
    let fixture = support::module_project(&[("main.ts", &text)]);
    let project = fixture.load();
    for (binding, own, other) in [("a", x_site, y_site), ("b", y_site, x_site)] {
        let answer = selected(&project, named(binding), Direction::Sources);
        let origins: Vec<_> = answer
            .results
            .iter()
            .map(|r| spelled(&fixture, &r.site.location))
            .collect();
        assert!(origins.iter().any(|s| s == own), "{binding}: {origins:?}");
        assert_eq!(
            origins.iter().any(|s| s == other),
            combined,
            "{binding}: {origins:?}"
        );
    }
    for (binding, own, other) in [("x", "a", "b"), ("y", "b", "a")] {
        let answer = selected(&project, named(binding), Direction::Sinks);
        let names: Vec<_> = answer
            .results
            .iter()
            .filter_map(|r| r.site.name.as_deref())
            .collect();
        assert!(names.contains(&own), "{binding}: {names:?}");
        assert_eq!(names.contains(&other), combined, "{binding}: {names:?}");
    }
}

const SITES: &str = "const x = 'first', y = 'second';\nconst a = wrap(x), b = wrap(y);";

fn strings(body: &str, calls: &str, combined: bool) {
    let line = body.lines().count() + 2;
    caller_results(
        body,
        calls,
        &format!("main.ts:{line} 'first'"),
        &format!("main.ts:{line} 'second'"),
        combined,
    );
}

#[test]
fn nested_calls_and_local_binding() {
    strings(
        "function inner(v) { return v; }\nfunction wrap(v) { const kept = inner(v); return kept; }",
        SITES,
        false,
    );
}

#[test]
fn nested_calls_of_the_same_function_keep_both_call_sites() {
    let text = "function wrap(v) { return v; }
const x = 'x', y = 'y';
const first = wrap(wrap(x)), second = wrap(y);";
    let fixture = support::module_project(&[("main.ts", text)]);
    let project = fixture.load();
    let sources = selected(&project, named("first"), Direction::Sources);
    assert_eq!(sources.outcome, Outcome::Complete);
    assert_eq!(sources.results.len(), 1);
    assert_eq!(
        spelled(&fixture, &sources.results[0].site.location),
        "main.ts:2 'x'"
    );
    let sinks = selected(&project, named("x"), Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Complete);
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("second"))
    );
    let first = sinks
        .results
        .iter()
        .find(|r| r.site.name.as_deref() == Some("first"))
        .unwrap();
    for path in [&sources.results[0].path, &first.path] {
        let arguments: Vec<_> = path
            .iter()
            .filter(|s| s.step == "argument")
            .map(|s| spelled(&fixture, &s.location))
            .collect();
        assert_eq!(arguments, ["main.ts:3 wrap(x)", "main.ts:3 wrap(wrap(x))"]);
    }
}

#[test]
fn calls_of_one_function_at_identical_ranges_in_two_files() {
    let fixture = support::module_project(&[
        ("wrap.ts", "export function wrap(v) { return v; }"),
        (
            "one.ts",
            "import { wrap } from './wrap';\nconst x = 'x';\nconst a = wrap(x);",
        ),
        (
            "two.ts",
            "import { wrap } from './wrap';\nconst y = 'y';\nconst b = wrap(y);",
        ),
    ]);
    let project = fixture.load();
    for (input, result, other, origin) in [
        ("x", "a", "b", "one.ts:2 'x'"),
        ("y", "b", "a", "two.ts:2 'y'"),
    ] {
        let sources = selected(&project, named(result), Direction::Sources);
        assert_eq!(sources.outcome, Outcome::Complete);
        assert_eq!(sources.results.len(), 1, "{result}");
        assert_eq!(spelled(&fixture, &sources.results[0].site.location), origin);
        let sinks = selected(&project, named(input), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Complete);
        let names: Vec<_> = sinks
            .results
            .iter()
            .filter_map(|r| r.site.name.as_deref())
            .collect();
        assert!(
            names.contains(&result) && !names.contains(&other),
            "{input}: {names:?}"
        );
    }
}

#[test]
fn method_returns_its_receiver() {
    caller_results(
        "class Box { own() { return this; } }",
        "const x = new Box();\nconst y = new Box();\nconst a = x.own(), b = y.own();",
        "main.ts:3 new Box()",
        "main.ts:4 new Box()",
        false,
    );
}

#[test]
fn construction_and_factory_returns() {
    caller_results(
        "class Box { constructor(v) { return v; } }\nfunction wrap(v) { return new Box(v); }",
        "const x = {first: 1}, y = {second: 2};\nconst a = wrap(x), b = wrap(y);",
        "main.ts:4 {first: 1}",
        "main.ts:4 {second: 2}",
        false,
    );
}

#[test]
fn mapped_elements_follow_their_callback_call() {
    strings(
        "function same(v) { return v; }",
        "const x = 'first', y = 'second';\nconst a = [x].map(same)[0], b = [y].map(same)[0];",
        false,
    );
}

#[test]
fn recursive_summary_reaches_its_base_case() {
    strings(
        "function wrap(v, again = true) { return again ? wrap(v, false) : v; }",
        SITES,
        false,
    );
}

#[test]
fn the_second_argument_reaches_the_result_only_through_recursion() {
    let text = "function pick(a, b, again) { return again ? pick(b, a, false) : a; }
const y = 'y';
const result = pick('x', y, true);
const other = pick('p', 'q', true);";
    let fixture = support::module_project(&[("main.ts", text)]);
    let project = fixture.load();
    let sources = selected(&project, named("result"), Direction::Sources);
    assert_eq!(sources.outcome, Outcome::Complete);
    let origins: Vec<_> = sources
        .results
        .iter()
        .map(|r| spelled(&fixture, &r.site.location))
        .collect();
    assert_eq!(origins, ["main.ts:2 'y'", "main.ts:3 'x'"]);
    let sinks = selected(&project, named("y"), Direction::Sinks);
    assert_eq!(sinks.outcome, Outcome::Complete);
    let names: Vec<_> = sinks
        .results
        .iter()
        .filter_map(|r| r.site.name.as_deref())
        .collect();
    assert!(
        names.contains(&"result") && !names.contains(&"other"),
        "{names:?}"
    );
}

#[test]
fn unknown_on_another_callers_path() {
    let text = "export {};\ndeclare function ext(arg?: unknown): unknown;\nfunction wrap(v) { return v; }\nconst x = 'first';\nconst a = wrap(x), b = wrap(ext());\next(b);";
    let fixture = support::module_project(&[("main.ts", text)]);
    let project = fixture.load();
    for (name, dir) in [("x", Direction::Sinks), ("a", Direction::Sources)] {
        let answer = selected(&project, named(name), dir);
        assert_eq!(answer.outcome, Outcome::Complete, "{answer:?}");
        assert!(answer.coverage.unknowns.is_empty());
    }
    let answer = selected(&project, named("b"), Direction::Sources);
    assert_eq!(answer.outcome, Outcome::Partial);
    assert!(
        answer
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"
                && spelled(&fixture, &u.location).ends_with("ext()"))
    );
}

#[test]
fn fields_lose_the_call() {
    strings(
        "function wrap(v) { const obj = {held: v}; return obj.held; }",
        SITES,
        true,
    );
}

#[test]
fn elements_lose_the_call() {
    strings(
        "function wrap(v) { const arr = [v]; return arr[0]; }",
        SITES,
        true,
    );
}

#[test]
fn captured_binding_loses_the_call_even_on_a_direct_read() {
    strings(
        "function wrap(v) { const held = v; function capture() { return held; } return held; }",
        SITES,
        true,
    );
}

#[test]
fn callback_dispatch_combines_callers() {
    strings(
        "function wrap(cb) { return cb(1); }",
        "const x = 'first', y = 'second';\nfunction first() { return x; } function second() { return y; }\nconst a = wrap(first), b = wrap(second);",
        true,
    );
}

#[test]
fn async_resolution_and_await_stay_free() {
    strings(
        "async function wrap(v) { return v; }",
        "const x = 'first', y = 'second';\nconst a = await wrap(x), b = await wrap(y);",
        true,
    );
}

#[test]
fn thrown_slots_and_catches_stay_free() {
    strings(
        "function raise(v) { throw v; }\nfunction wrap(v) { try { raise(v); } catch (caught) { return caught; } }",
        SITES,
        true,
    );
}

#[test]
fn accessor_calls_stay_free() {
    caller_results(
        "class Box { get own() { return this; } }",
        "const x = new Box();\nconst y = new Box();\nconst a = x.own, b = y.own;",
        "main.ts:3 new Box()",
        "main.ts:4 new Box()",
        true,
    );
}

#[test]
fn escaped_function_stays_free() {
    strings(
        "declare function retain(arg: unknown): void;\nfunction wrap(v) { return v; }\nretain(wrap);",
        SITES,
        true,
    );
}

#[test]
fn full_parameter_in_a_matched_call() {
    let mut text = String::from(
        "export {};\nfunction wrap(v) { return v; }\nconst x = 'first';\nconst first = wrap(x);\n",
    );
    for i in 1..256 {
        text.push_str(&format!("const r{i} = wrap({i});\n"));
    }
    text.push_str("const last = 'last';\nconst rejected = wrap(last);\n");
    let fixture = support::module_project(&[("main.ts", &text)]);
    let project = fixture.load();
    let first = selected(&project, named("first"), Direction::Sources);
    assert_eq!(first.outcome, Outcome::Partial);
    assert_eq!(first.results.len(), 1);
    assert_eq!(
        spelled(&fixture, &first.results[0].site.location),
        "main.ts:3 'first'"
    );
    let rejected = selected(&project, named("last"), Direction::Sinks);
    assert_eq!(rejected.outcome, Outcome::Partial);
    assert!(
        !rejected
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("rejected"))
    );
    let first = selected(&project, named("x"), Direction::Sinks);
    assert!(
        first
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("first"))
    );
    assert!(
        !first
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("r1"))
    );
}

#[test]
fn generator_entry_and_yield_stay_free() {
    let text = "function* twice(v) { yield v; return v; }\nconst x = 'first';\nconst a = twice(x), b = twice('second');\n";
    let fixture = support::module_project(&[("main.ts", text)]);
    let project = fixture.load();
    for (name, end) in [("a", "twice(x)"), ("b", "twice('second')")] {
        let answer = selected(&project, named(name), Direction::Sources);
        assert_eq!(answer.outcome, Outcome::Partial);
        assert!(answer.results.is_empty());
        assert_eq!(answer.coverage.unknowns.len(), 1);
        let exit = &answer.coverage.unknowns[0];
        assert_eq!(exit.reason, "unsupported_semantic_form");
        assert!(spelled(&fixture, &exit.location).ends_with(end));
    }
    let answer = selected(&project, named("x"), Direction::Sinks);
    assert_eq!(answer.outcome, Outcome::Partial);
    assert!(
        answer
            .coverage
            .unknowns
            .iter()
            .any(|exit| spelled(&fixture, &exit.location).ends_with("yield v"))
    );
}

#[test]
fn captured_parameter_and_write_only_capture_stay_free() {
    for body in [
        "function wrap(v) { function capture() { return v; } return v; }",
        "function wrap(v) { let kept = v; function capture() { kept = 0; } return kept; }",
    ] {
        strings(body, SITES, true);
    }
}

#[test]
fn an_arrow_captures_the_outer_receiver() {
    caller_results(
        "class Box { own() { const read = () => this; return this; } }",
        "const x = new Box();\nconst y = new Box();\nconst a = x.own(), b = y.own();",
        "main.ts:3 new Box()",
        "main.ts:4 new Box()",
        true,
    );
}

#[test]
fn super_construction_through_the_shared_receiver_stays_free() {
    for derived in [
        "class Box extends Base { constructor(v) { super(v); } }",
        "class Box extends Base {}",
    ] {
        caller_results(
            &format!("class Base {{ constructor(v) {{ return v; }} }}\n{derived}"),
            "const x = {first: 1}, y = {second: 2};\nconst a = new Box(x), b = new Box(y);",
            "main.ts:4 {first: 1}",
            "main.ts:4 {second: 2}",
            true,
        );
    }
}

#[test]
fn conversion_hook_receiver_and_computed_result() {
    let text = "export {};\nfunction hook() { const received = this; return this; }\nconst x = {valueOf: hook}, y = {valueOf: hook};\nconst a = +x, b = +y;\n";
    let fixture = support::module_project(&[("main.ts", text)]);
    let project = fixture.load();
    let received = selected(&project, named("received"), Direction::Sources);
    let objects: Vec<_> = received
        .results
        .iter()
        .map(|r| r.site.location.start.column)
        .collect();
    assert_eq!(objects, [11, 32]);
    for (value, result) in [("x", "a"), ("y", "b")] {
        let answer = selected(&project, named(value), Direction::Sinks);
        assert!(
            answer
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("received"))
        );
        let computed = selected(&project, named(result), Direction::Sources);
        assert_eq!(computed.results.len(), 1);
        assert_eq!(computed.results[0].site.kind, "computed");
    }
}
