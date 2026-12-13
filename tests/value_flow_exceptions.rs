//! Exceptions carry the identity of the thrown value across operation sites.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::{named, selected, spelled};
use typescript_parser::value_flow::{Direction, Outcome};

fn caught(body: &str) {
    caught_with_other_exits(body, &[]);
}

fn caught_with_other_exits(body: &str, expected_exits: &[&str]) {
    let text = format!("export {{}};\nconst payload = {{ tag: 1 }};\n{body}\n");
    let fixture = support::project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"target":"ESNext","strict":true}}"#,
        ),
        ("main.ts", &text),
    ]);
    let project = fixture.load();
    let src = selected(&project, named("observed"), Direction::Sources);
    let origins: Vec<_> = src
        .results
        .iter()
        .map(|r| spelled(&fixture, &r.site.location))
        .collect();
    assert_eq!(origins, ["main.ts:2 { tag: 1 }"], "{body}");
    assert!(
        src.coverage.unknowns.iter().any(
            |u| u.reason == "external_code" && spelled(&fixture, &u.location).contains("catch")
        ),
        "{body}"
    );
    let sink = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sink.results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("observed")),
        "{body}: {sink:?}"
    );
    let actual: Vec<_> = rows::unknowns(&fixture, &sink)
        .into_iter()
        .map(|(reason, site)| {
            assert_eq!(reason, "external_code");
            site.split_once(' ').unwrap().1.to_owned()
        })
        .collect();
    assert_eq!(actual, expected_exits, "{body}");
}

#[test]
fn same_function_and_only_inside_the_try_block() {
    caught("try { throw payload; } catch (e) { const observed = e; } throw 99;");
}

#[test]
fn one_call_up() {
    caught("function fail() { throw payload; } try { fail(); } catch (e) { const observed = e; }");
}

#[test]
fn two_calls_up() {
    caught(
        "function fail() { throw payload; } function relay() { fail(); } try { relay(); } catch (e) { const observed = e; }",
    );
}

#[test]
fn nested_catch_rethrows_its_binding_outward() {
    caught(
        "try { try { throw payload; } catch (inner) { throw inner; } } catch (e) { const observed = e; }",
    );
}

#[test]
fn throw_inside_catch_goes_outward() {
    caught("try { try { throw 0; } catch { throw payload; } } catch (e) { const observed = e; }");
}

#[test]
fn throw_inside_finally_goes_outward() {
    caught(
        "try { try {} catch (inner) {} finally { throw payload; } } catch (e) { const observed = e; }",
    );
}

#[test]
fn try_finally_has_no_handler() {
    caught("try { try { throw payload; } finally {} } catch (e) { const observed = e; }");
}

macro_rules! route {
    ($name:ident, $setup:literal, $operation:literal) => {
        #[test]
        fn $name() {
            caught(concat!(
                $setup,
                " try { ",
                $operation,
                " } catch (error) { const observed = error; }"
            ));
        }
    };
}
route!(
    constructor_body,
    "class Box { constructor() { throw payload; } }",
    "new Box();"
);
route!(
    default_argument,
    "function fail() { throw payload; } function run(x = fail()) {}",
    "run();"
);
route!(
    implicit_constructor_field,
    "function fail() { throw payload; } class Box { x = fail(); }",
    "new Box();"
);
route!(
    explicit_constructor_field,
    "function fail() { throw payload; } class Box { x = fail(); constructor() {} }",
    "new Box();"
);
route!(
    super_initializers,
    "function fail() { throw payload; } class Base { x = fail(); } class Box extends Base { constructor() { super(); } }",
    "new Box();"
);
route!(
    implicit_super_initializers,
    "function fail() { throw payload; } class Base { x = fail(); } class Box extends Base {}",
    "new Box();"
);
route!(
    getter_read,
    "const o = { get value() { throw payload; } };",
    "o.value;"
);
route!(
    setter_write,
    "const o = { set value(v: unknown) { throw payload; } };",
    "o.value = 1;"
);
route!(
    project_callback,
    "function visit(cb: () => void) { cb(); }",
    "visit(() => { throw payload; });"
);
route!(array_callback, "", "[1].forEach(() => { throw payload; });");
route!(
    class_static_block,
    "",
    "class Box { static { throw payload; } }"
);
route!(
    class_static_initializer,
    "function fail() { throw payload; }",
    "class Box { static x = fail(); }"
);
route!(
    class_computed_name,
    "function fail(): string { throw payload; }",
    "class Box { [fail()]() {} }"
);
route!(
    class_heritage,
    "function fail(): any { throw payload; }",
    "class Box extends fail() {}"
);

#[test]
fn catch_reads_the_field_of_a_project_error() {
    // The existing external base-construction and prototype-read boundaries
    // also receive field contents. The catch itself is never an exit.
    caught_with_other_exits(
        "class Failure extends Error { detail = payload; } try { throw new Failure(); } catch (e) { const observed = (e as Failure).detail; }",
        &[
            "class Failure extends Error { detail = payload; }",
            "detail = payload;",
            "(e as Failure).detail",
        ],
    );
}

fn boundaries(body: &str, expected: &[&str]) {
    let text = format!("export {{}};\nconst payload = {{ tag: 1 }};\n{body}");
    let fixture = support::project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"target":"ESNext","strict":true}}"#,
        ),
        ("main.ts", &text),
    ]);
    let project = fixture.load();
    let sink = selected(&project, named("payload"), Direction::Sinks);
    let mut sites: Vec<_> = rows::unknowns(&fixture, &sink)
        .into_iter()
        .map(|(reason, site)| {
            assert_eq!(reason, "external_code", "{body} {site}");
            site.split_once(' ').unwrap().1.to_owned()
        })
        .collect();
    sites.sort();
    let mut want: Vec<_> = expected
        .iter()
        .map(|s| if *s == "<file>" { text.as_str() } else { s })
        .collect();
    want.sort();
    assert_eq!(sites, want, "{body}");
    assert_eq!(
        sink.outcome,
        if expected.is_empty() {
            Outcome::Complete
        } else {
            Outcome::Partial
        }
    );
}

#[test]
fn external_callback_throws_at_the_escaped_function() {
    boundaries(
        "declare function register(cb: () => void): void;\nregister(() => { throw payload; });",
        &["() => { throw payload; }"],
    );
}
#[test]
fn uncalled_export_throws_at_its_entry() {
    let entry = "export function fail() { throw payload; }";
    boundaries(entry, &[entry]);
}
#[test]
fn top_level_throws_at_the_file() {
    boundaries("throw payload;", &["<file>"]);
}
#[test]
fn unawaited_rejection_reaches_host_at_function() {
    boundaries(
        "async function fail() { throw payload; }\nfail();",
        &["async function fail() { throw payload; }"],
    );
}

#[test]
fn await_catches_rejection_and_async_return_bypasses_its_try() {
    let text = "export {};\nconst payload = { tag: 1 };\nasync function fail() { throw payload; }\nasync function relay() { try { return fail(); } catch (wrong) { const missed = wrong; } }\nasync function run() { try { await relay(); } catch (right) { const observed = right; } }\nrun();";
    let fixture = support::project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"target":"ESNext"}}"#,
        ),
        ("main.ts", text),
    ]);
    let project = fixture.load();
    let source = selected(&project, named("observed"), Direction::Sources);
    assert_eq!(
        rows::origins(&fixture, &source),
        serde_json::json!([["object_literal", "main.ts:2 { tag: 1 }"]])
    );
    let missed = selected(&project, named("missed"), Direction::Sources);
    assert!(missed.results.is_empty());
    let sink = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sink.results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("observed"))
    );
    assert!(
        sink.results
            .iter()
            .all(|r| r.site.name.as_deref() != Some("missed"))
    );
    let mut lines: Vec<_> = sink
        .coverage
        .unknowns
        .iter()
        .map(|u| {
            assert_eq!(u.reason, "external_code");
            u.location.start.line
        })
        .collect();
    lines.sort();
    assert_eq!(lines, [3]);
}

#[test]
fn bindingless_catch_consumes_the_value() {
    boundaries(
        "try { try { throw payload; } catch {} } catch (e) { throw e; }",
        &[],
    );
}

#[test]
fn deferred_disposal_async_iteration_promise_and_generator_operations() {
    for (body, name, direction, reason, at) in [
        (
            "const resource = { [Symbol.dispose]() {} }; { using held = resource; }",
            "resource",
            Direction::Sinks,
            "unsupported_semantic_form",
            "held = resource",
        ),
        (
            "async function run() { const resource = { [Symbol.asyncDispose]() {} }; await using held = resource; } run();",
            "resource",
            Direction::Sinks,
            "unsupported_semantic_form",
            "held = resource",
        ),
        (
            "async function run() { for await (const item of [1]) { const got = item; } } run();",
            "got",
            Direction::Sources,
            "unsupported_semantic_form",
            "for await (const item of [1]) { const got = item; }",
        ),
        (
            "declare const p: Promise<any>; const got = p.catch(e => e);",
            "got",
            Direction::Sources,
            "external_code",
            "p.catch(e => e)",
        ),
        (
            "declare const p: Promise<any>; const got = p.then(x => x, e => e);",
            "got",
            Direction::Sources,
            "external_code",
            "p.then(x => x, e => e)",
        ),
        (
            "const got = Promise.reject({});",
            "got",
            Direction::Sources,
            "external_code",
            "Promise.reject({})",
        ),
        (
            "const got = Promise.all([]);",
            "got",
            Direction::Sources,
            "external_code",
            "Promise.all([])",
        ),
        (
            "function* gen() { yield 1; } const got = gen().throw(3);",
            "got",
            Direction::Sources,
            "external_code",
            "gen().throw(3)",
        ),
        (
            "function* gen() { yield 1; } const got = gen().return(3);",
            "got",
            Direction::Sources,
            "external_code",
            "gen().return(3)",
        ),
    ] {
        let text = format!("export {{}};\n{body}");
        let fixture = support::project(&[
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"target":"ESNext","lib":["esnext"],"strict":true}}"#,
            ),
            ("main.ts", &text),
        ]);
        let result = selected(&fixture.load(), named(name), direction);
        assert_eq!(
            rows::unknowns(&fixture, &result),
            [(reason.to_string(), format!("main.ts:2 {at}"))]
        );
        let expected = if name == "resource" {
            serde_json::json!([["variable", "main.ts:2 held"]])
        } else {
            serde_json::json!([])
        };
        assert_eq!(rows::origins(&fixture, &result), expected);
    }
}

#[test]
fn thrown_slot_reports_the_first_overflow_at_the_function() {
    for count in [255, 256, 257] {
        let mut body = String::from("export {};\nfunction fail(choice: number) {\n");
        for i in 0..count {
            body.push_str(&format!("if (choice === {i}) throw {{ id: {i} }};\n"));
        }
        body.push_str("}\ntry { fail(0); } catch (error) { const observed = error; }");
        let fixture = support::project(&[
            ("tsconfig.json", r#"{"compilerOptions":{"noLib":true}}"#),
            ("main.ts", &body),
        ]);
        let result = selected(&fixture.load(), named("observed"), Direction::Sources);
        assert_eq!(result.results.len(), count.min(256));
        let full: Vec<_> = result
            .coverage
            .unknowns
            .iter()
            .filter(|u| u.reason == "too_many_values")
            .collect();
        assert_eq!(full.len(), usize::from(count > 256));
        if let Some(unknown) = full.first() {
            assert_eq!(unknown.location.start.line, 2);
        }
    }
}

#[test]
fn dynamic_import_keeps_its_existing_rejection_boundary() {
    let fixture = support::project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true}}"#,
        ),
        (
            "main.ts",
            "export {};\ntry { await import('./dep'); } catch (error) { const observed = error; }",
        ),
        ("dep.ts", "export {};\nconst payload = {};\nthrow payload;"),
    ]);
    let project = fixture.load();
    let source = selected(&project, named("observed"), Direction::Sources);
    assert!(source.results.is_empty());
    assert_eq!(
        rows::unknowns(&fixture, &source),
        [(
            "external_code".into(),
            "main.ts:2 catch (error) { const observed = error; }".into()
        )]
    );
    let sink = selected(&project, named("payload"), Direction::Sinks);
    assert_eq!(
        rows::unknowns(&fixture, &sink),
        [(
            "external_code".into(),
            "dep.ts:1 export {};\nconst payload = {};\nthrow payload;".into()
        )]
    );
}

fn observed_promise(adoption: &str) {
    let text = format!(
        "export {{}};\nconst payload = {{ tag: 1 }};\nasync function fail() {{ throw payload; }}\nconst p = fail(); void p.catch(() => {{}});\n{adoption}\ntry {{ await result; }} catch (e) {{ const observed = e; }}"
    );
    let fixture = support::project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"target":"ESNext","strict":true}}"#,
        ),
        ("main.ts", &text),
    ]);
    let project = fixture.load();
    let sources = selected(&project, named("observed"), Direction::Sources);
    assert_eq!(
        rows::origins(&fixture, &sources),
        serde_json::json!([["object_literal", "main.ts:2 { tag: 1 }"]])
    );
    assert!(
        sources
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.line == 6)
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("observed"))
    );
    assert!(
        sinks
            .results
            .iter()
            .all(|r| r.site.name.as_deref() != Some("wrong"))
    );
}

#[test]
fn awaiting_an_observed_project_promise_preserves_its_rejection() {
    observed_promise("const result = p;");
}

#[test]
fn adopting_an_observed_project_promise_preserves_its_rejection() {
    observed_promise(
        "async function relay() { try { return p; } catch (e) { const wrong = e; } } const result = relay();",
    );
}

fn generator_boundary(setup: &str, generator: &str, consume: &str, asynchronous: bool) {
    let text = format!(
        "export {{}};\nconst payload = {{ tag: 1 }};\n{setup}\n{generator}\ntry {{ {consume} }} catch (e) {{ const observed = e; }}"
    );
    let fixture = support::project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"target":"ESNext","strict":true}}"#,
        ),
        ("main.ts", &text),
    ]);
    let project = fixture.load();
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let unknowns = rows::unknowns(&fixture, &sinks);
    assert!(
        unknowns
            .iter()
            .any(|(reason, site)| reason == "unsupported_semantic_form"
                && site.ends_with(" records()")),
        "{unknowns:?}"
    );
    if asynchronous {
        assert!(
            unknowns.contains(&("external_code".into(), format!("main.ts:4 {generator}"))),
            "{unknowns:?}"
        );
    }
    let sources = selected(&project, named("observed"), Direction::Sources);
    assert!(sources.results.is_empty());
    assert_eq!(sources.coverage.unknowns.len(), 1);
    assert_eq!(sources.coverage.unknowns[0].reason, "external_code");
}

#[test]
fn sync_generator_throw_keeps_its_iteration_boundary() {
    generator_boundary(
        "",
        "function* records() { throw payload; }",
        "for (const value of records()) { void value; }",
        false,
    );
}

#[test]
fn async_generator_throw_keeps_its_iteration_and_host_boundaries() {
    generator_boundary(
        "",
        "async function* records() { throw payload; }",
        "for await (const value of records()) { void value; }",
        true,
    );
}

#[test]
fn function_called_from_generator_throws_to_its_iteration_boundary() {
    generator_boundary(
        "function checkDeadline() { throw payload; }",
        "function* records() { checkDeadline(); }",
        "records().next();",
        false,
    );
}

#[test]
fn delegated_generator_throw_keeps_its_iteration_boundary() {
    generator_boundary(
        "function* relay() { yield* records(); }",
        "function* records() { throw payload; }",
        "relay().next();",
        false,
    );
}

#[test]
fn a_thrown_object_keeps_its_handler_and_exposes_its_storage_once() {
    let fixture = support::project(&[
        ("tsconfig.json", r#"{"compilerOptions":{"strict":true}}"#),
        (
            "main.ts",
            "export {};\nconst stored = {};\nconst payload = { detail: stored };\n\
             async function fail() { throw payload; }\n\
             async function relay() { await fail(); }\n\
             export async function entry() { await relay(); }\n\
             try { await relay(); } catch (e) { const observed = e; }\n\
             const read = payload.detail;",
        ),
    ]);
    let project = fixture.load();
    let query = |name, direction| selected(&project, named(name), direction);
    let caught = query("observed", Direction::Sources);
    assert_eq!(
        rows::origins(&fixture, &caught),
        serde_json::json!([["object_literal", "main.ts:3 { detail: stored }"]])
    );
    let sink = query("payload", Direction::Sinks);
    assert!(
        sink.results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("observed"))
    );
    assert_eq!(sink.outcome, Outcome::Partial);
    assert_eq!(
        rows::unknowns(&fixture, &sink),
        [(
            "external_code".into(),
            "main.ts:4 async function fail() { throw payload; }".into()
        )]
    );
    let read = query("read", Direction::Sources);
    assert_eq!(
        rows::origins(&fixture, &read),
        serde_json::json!([["object_literal", "main.ts:2 {}"]])
    );
    for answer in [read, query("stored", Direction::Sinks)] {
        assert_eq!(answer.outcome, Outcome::Partial);
        assert_eq!(
            rows::unknowns(&fixture, &answer),
            [(
                "external_code".into(),
                "main.ts:3 { detail: stored }".into(),
            )]
        );
    }
}

#[test]
fn a_callable_thrown_from_a_file_receives_external_arguments() {
    let source = "export {};\nconst f = (arg: unknown) => arg;\nthrow f;";
    let fixture = support::project(&[("tsconfig.json", "{}"), ("main.ts", source)]);
    let project = fixture.load();

    let arg = rows::at(&fixture, "main.ts", source, "arg: unknown", "arg");
    let parameter = selected(&project, arg, Direction::Sources);
    assert_eq!(parameter.outcome, Outcome::Partial);
    assert!(parameter.results.is_empty());
    assert_eq!(
        rows::unknowns(&fixture, &parameter),
        [(
            "external_code".into(),
            "main.ts:2 (arg: unknown) => arg".into()
        )]
    );

    let callable = selected(&project, named("f"), Direction::Sinks);
    assert_eq!(callable.outcome, Outcome::Partial);
    assert_eq!(
        rows::unknowns(&fixture, &callable),
        [("external_code".into(), format!("main.ts:1 {source}"))]
    );
}

#[test]
fn a_throw_caught_before_any_exit_keeps_storage_and_sinks_complete() {
    let fixture = support::project(&[
        ("tsconfig.json", "{}"),
        (
            "main.ts",
            "export {}; const stored = {}; const payload = { detail: stored };\n\
             function fail() { throw payload; }\n\
             try { fail(); } catch (e) { const observed = e; }\n\
             const read = payload.detail;",
        ),
    ]);
    let project = fixture.load();
    let sink = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sink.results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("observed"))
    );
    let read = selected(&project, named("read"), Direction::Sources);
    assert_eq!(
        rows::origins(&fixture, &read),
        serde_json::json!([["object_literal", "main.ts:1 {}"]])
    );
    for answer in [
        sink,
        read,
        selected(&project, named("stored"), Direction::Sinks),
    ] {
        assert_eq!(answer.outcome, Outcome::Complete);
        assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    }
}
