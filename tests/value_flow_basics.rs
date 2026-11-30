//! Independently authored runtime expectations. tools/value-flow-oracle.mjs
//! executes fixtures/value-flow/basics and checks its observed slots as lower
//! bounds (docs/value-flow-v2-evidence.md, docs/value-flow-v3a-evidence.md);
//! its other rows and the inline programs here are static-only.
mod support;
use serde_json::{Value, json};
use support::{Fixture, QueryFailure};
use typescript_parser::analysis::{AnalysisError, QueryErrorKind};
use typescript_parser::project::{Project, ProjectRequest, ProjectResponse};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeQuery, TypeRequest};
use typescript_parser::value_flow::{
    Direction, Outcome, ValueFlowAnswer, ValueFlowRequest, ValueFlowResult,
};

fn fixture() -> Fixture {
    Fixture::copy_from_repository("fixtures/value-flow/basics")
}
fn named(name: &str) -> TypeQuery {
    TypeQuery::Name {
        name: name.into(),
        file: None,
    }
}
fn request(query: TypeQuery, direction: Direction, returns: bool) -> ValueFlowRequest {
    ValueFlowRequest {
        query,
        direction,
        returns,
    }
}
fn selected(
    project: &Project,
    query: TypeQuery,
    direction: Direction,
    returns: bool,
) -> ValueFlowResult {
    let request = request(query, direction, returns);
    let answer = project.value_flow(request.clone()).unwrap();
    assert_eq!(
        project.execute(ProjectRequest::ValueFlow(request)).unwrap(),
        ProjectResponse::ValueFlow(Box::new(answer.clone()))
    );
    match answer {
        ValueFlowAnswer::Selected(result) => *result,
        other => panic!("expected runtime relationships, got {other:?}"),
    }
}
fn snippet(fixture: &Fixture, location: &typescript_parser::references::Location) -> String {
    let text = std::fs::read_to_string(fixture.path(&location.file)).unwrap();
    let offset = |position| {
        (0..=text.len())
            .find(|&byte| text.is_char_boundary(byte) && support::position(&text, byte) == position)
            .unwrap()
    };
    text[offset(location.start)..offset(location.end)].into()
}
fn origins(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    json!(
        result
            .results
            .iter()
            .map(|r| json!([
                r.site.location.file,
                r.site.kind,
                snippet(fixture, &r.site.location)
            ]))
            .collect::<Vec<_>>()
    )
}
#[test]
fn frozen_runtime_sources_through_both_public_entries() {
    let fixture = fixture();
    let project = fixture.load();
    let expected: Value =
        serde_json::from_str(include_str!("../fixtures/value-flow/basics/expected.json")).unwrap();
    for case in expected["sources"].as_array().unwrap() {
        let query = if let Some(name) = case["name"].as_str() {
            named(name)
        } else {
            let at = &case["at"];
            TypeQuery::At {
                file: fixture.path(at[0].as_str().unwrap()),
                position: SourcePosition {
                    line: at[1].as_u64().unwrap() as usize,
                    column: at[2].as_u64().unwrap() as usize,
                },
            }
        };
        let result = selected(&project, query, Direction::Sources, false);
        assert_eq!(origins(&fixture, &result), case["origins"], "{case}");
        assert_eq!(result.outcome, Outcome::Complete, "{case}: {result:?}");
        assert!(result.coverage.unknowns.is_empty());
        assert_eq!(json!(result.coverage.assumptions), expected["assumptions"]);
        assert_eq!(result.coverage.universe.files, 3);
        assert_eq!(result.coverage.status, result.outcome);
    }
}
#[test]
fn identity_wrappers_are_sound_and_computation_does_not_transfer_identity() {
    let fixture = fixture();
    let project = fixture.load();
    let expected: Value =
        serde_json::from_str(include_str!("../fixtures/value-flow/basics/expected.json")).unwrap();
    for row in expected["wrapper_soundness"].as_array().unwrap() {
        let result = selected(
            &project,
            named(row["name"].as_str().unwrap()),
            Direction::Sources,
            false,
        );
        let own = format!("{{tag: {:?}}}", row["own_tag"].as_str().unwrap());
        let actual: Vec<_> = result
            .results
            .iter()
            .map(|r| snippet(&fixture, &r.site.location))
            .collect();
        assert_eq!(actual, [own], "{result:?}");
        assert_eq!(result.outcome, Outcome::Complete);
        assert!(
            result
                .results
                .iter()
                .all(|r| r.path.iter().any(|s| s.step == "argument")
                    && r.path.iter().any(|s| s.step == "return"))
        );
    }
    let result = selected(&project, named("first"), Direction::Sinks, false);
    let names: Vec<_> = result
        .results
        .iter()
        .filter_map(|r| r.site.name.as_deref())
        .collect();
    for name in expected["sinks_first_include"].as_array().unwrap() {
        assert!(
            names.contains(&name.as_str().unwrap()),
            "missing {name}: {result:?}"
        );
    }
    for name in expected["sinks_first_exclude"].as_array().unwrap() {
        assert!(
            !names.contains(&name.as_str().unwrap()),
            "unexpected {name}: {result:?}"
        );
    }
    assert_eq!(result.outcome, Outcome::Complete);
}
#[test]
fn ordinary_functions_have_object_roots_invocations_and_explicit_returns() {
    let fixture = fixture();
    let project = fixture.load();
    let object = selected(&project, named("identity"), Direction::Sources, false);
    assert_eq!(object.results.len(), 1);
    assert_eq!(object.results[0].site.kind, "function");
    let sinks = selected(&project, named("identity"), Direction::Sinks, false);
    assert_eq!(
        sinks
            .results
            .iter()
            .filter(|r| r.site.kind == "invoked")
            .count(),
        2
    );
    let returns = selected(&project, named("identity"), Direction::Sources, true);
    assert_eq!(returns.root.kind, "return");
    assert_eq!(
        origins(&fixture, &returns),
        json!([
            ["main.ts", "object_literal", "{tag: \"A\"}"],
            ["main.ts", "object_literal", "{tag: \"B\"}"]
        ])
    );
    assert!(
        selected(&project, named("noReturn"), Direction::Sources, true)
            .results
            .is_empty()
    );
    let error = project
        .value_flow(request(named("first"), Direction::Sources, true))
        .query_error();
    assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
}
#[test]
fn selections_match_type_candidates_and_type_only_targets_are_refused() {
    let fixture = fixture();
    let project = fixture.load();
    for name in ["missing", "duplicate"] {
        let query = named(name);
        let ValueFlowAnswer::Unselected(value) = project
            .value_flow(request(query.clone(), Direction::Sources, false))
            .unwrap()
        else {
            panic!("expected unselected")
        };
        let TypeAnswer::Unselected(types) = project.type_of(TypeRequest::new(query)).unwrap()
        else {
            panic!("expected unselected type")
        };
        assert_eq!(value.outcome, types.outcome);
    }
    for query in [
        named("OnlyType"),
        named("OnlyInterface.member"),
        TypeQuery::At {
            file: fixture.path("main.ts"),
            position: SourcePosition {
                line: 8,
                column: 26,
            },
        },
    ] {
        let error = project
            .value_flow(request(query, Direction::Sources, false))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
        assert_eq!(
            error.message,
            "types have no runtime value; select a runtime declaration or use"
        );
    }
    let result = selected(
        &project,
        TypeQuery::Name {
            name: "duplicate".into(),
            file: Some(fixture.path("other.ts")),
        },
        Direction::Sources,
        false,
    );
    assert_eq!(result.results[0].site.location.file, "other.ts");
}
#[test]
fn deferred_forms_include_unused_effects_and_callback_writes_as_located_unknowns() {
    // V4a2 (uncertainty design R5, R8, R9): external reads, stores and calls
    // are located, V4b-1 locates external construction (row 24) and V4b-2
    // iteration and `using` (rows 8, 23), so no form here starts the effect
    // envelope: `value` is partial only where it flows into a form. A store
    // of `value` into an external receiver is an exit of it only; an async
    // function's return is its resolution slot (row 3, V4c), no exit; the
    // external callback's literal write is a reported origin.
    for (operation, sources, sinks) in [
        ("holder.member;", false, false),
        ("holder.member = value;", false, true),
        ("new Factory();", false, false),
        ("for (const item of holder) {}", false, false),
        (
            "async function later() { return value; } later();",
            false,
            false,
        ),
        (
            "external(() => { value = {tag: 'callback'}; });",
            false,
            false,
        ),
        (
            "class Deferred { static { value = {tag: 'static'}; } }",
            false,
            false,
        ),
        ("using resource = holder;", false, false),
        ("const converted = +holder;", false, false),
    ] {
        let source = format!(
            "declare const holder: any; declare const Factory: any; declare function external(cb: any): void;\nlet value = {{tag: 'initial'}};\n{operation}\nconst observed = value;\n"
        );
        let fixture = support::module_project(&[("app.ts", &source)]);
        let project = fixture.load();
        for (direction, partial) in [(Direction::Sources, sources), (Direction::Sinks, sinks)] {
            let result = selected(&project, named("value"), direction, false);
            assert_eq!(
                result.coverage.assumptions,
                ["closed_project", "unmodified_builtins", "source_semantics"]
            );
            if !partial {
                assert_eq!(result.outcome, Outcome::Complete, "{operation}: {result:?}");
                if direction == Direction::Sources
                    && (operation.starts_with("class Deferred")
                        || operation.starts_with("external("))
                {
                    // Both flow-insensitive values: the static block's or the
                    // escaped callback's write, and the initial one.
                    assert_eq!(result.results.len(), 2, "{result:?}");
                    assert!(
                        result
                            .results
                            .iter()
                            .all(|r| r.site.kind == "object_literal")
                    );
                }
                continue;
            }
            assert_eq!(result.outcome, Outcome::Partial, "{operation}: {result:?}");
            assert!(
                result.coverage.unknowns.iter().any(|u| [
                    "unsupported_semantic_form",
                    "external_code"
                ]
                .contains(&u.reason.as_str())
                    && u.location.file == "app.ts"
                    && u.location.start.line == 3),
                "{operation}: {result:?}"
            );
        }
    }
}
#[test]
fn uncalled_exports_have_external_parameters_but_used_exports_are_closed_project() {
    let fixture = support::module_project(&[(
        "app.ts",
        "export function entry(input: unknown) { return input; }\n",
    )]);
    let project = fixture.load();
    let result = selected(&project, named("entry"), Direction::Sources, true);
    assert_eq!(result.outcome, Outcome::Partial);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code")
    );
}

#[test]
fn literal_null_is_a_runtime_origin_and_unmodeled_runtime_tokens_are_unknown() {
    let fixture = support::module_project(&[(
        "app.ts",
        "const value = null; function read() { return this; } const result = read();\n",
    )]);
    let project = fixture.load();
    let result = selected(&project, named("value"), Direction::Sources, false);
    assert!(
        result
            .results
            .iter()
            .any(|r| r.site.kind == "literal" && snippet(&fixture, &r.site.location) == "null"),
        "{result:?}"
    );
}
#[test]
fn unmodeled_this_is_unknown_even_when_its_expression_is_unused() {
    let fixture = support::module_project(&[(
        "app.ts",
        "function read() { return this; } const result = read();\n",
    )]);
    let project = fixture.load();
    let result = selected(&project, named("read"), Direction::Sources, true);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
}
#[test]
fn function_fields_and_external_stores_expose_uncertainty_to_callbacks_and_sinks() {
    let text = "function callback(input: unknown) { return input; } export const handlers = {entry: callback};\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(
        &project,
        TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(text, text.find("input:").unwrap()),
        },
        Direction::Sources,
        false,
    );
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    // V1 expected `unsupported_semantic_form` here: its terminal field unknown
    // stood in for every field destination. V3b models the field, so design
    // Part V's export rule decides: `callback` is export-reachable through
    // the exported object's `entry` field and no in-project call dispatches
    // to it, so its parameters are `external_code` at its declaration.
    assert!(result.results.is_empty(), "{result:?}");
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"
                && u.message
                    .starts_with("exported and not called inside the project")
                && u.location.start == support::position(text, 0)),
        "{result:?}"
    );
}
#[test]
fn external_stores_are_escapes() {
    let fixture = support::module_project(&[(
        "app.ts",
        "declare let outside: unknown; const value = {tag: 'stored'}; outside = value;\n",
    )]);
    let result = selected(&fixture.load(), named("value"), Direction::Sinks, false);
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{result:?}"
    );
}
#[test]
fn deferred_member_roots_and_type_alias_imports_cannot_look_complete() {
    // A data member selects its field (V3c, tests/value_flow_selection.rs).
    // An async method is a modeled function whose call value is its
    // `async_result` (row 3, V4c): its field holds the function, and its
    // call's value is that promise, located at the method.
    let text =
        "const object = {async method() { return 'value'; }};\nconst called = object.method();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(
        &project,
        TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(text, text.find("method").unwrap()),
        },
        Direction::Sources,
        false,
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "function", "async method() { return 'value'; }"]])
    );
    let result = selected(&project, named("called"), Direction::Sources, false);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([[
            "app.ts",
            "async_result",
            "async method() { return 'value'; }"
        ]])
    );
}
#[test]
fn imported_type_only_targets_use_the_exact_refusal() {
    let text = "import { OnlyType } from './types';\n";
    let fixture = support::module_project(&[
        ("app.ts", text),
        ("types.ts", "export interface OnlyType {}\n"),
    ]);
    let error = fixture
        .load()
        .value_flow(request(
            TypeQuery::At {
                file: fixture.path("app.ts"),
                position: support::position(text, text.find("OnlyType").unwrap()),
            },
            Direction::Sources,
            false,
        ))
        .query_error();
    assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
    assert_eq!(
        error.message,
        "types have no runtime value; select a runtime declaration or use"
    );
}

#[test]
fn ambiguous_member_candidates_use_existing_binder_identity_and_name_sites() {
    let fixture = support::module_project(&[(
        "app.ts",
        "interface I { same: number } interface J { same: number }\nclass A { get item() { return 1; } set item(value: number) {} } class B { item = 2; }\n",
    )]);
    let project = fixture.load();
    for name in ["same", "item"] {
        let ValueFlowAnswer::Unselected(value) = project
            .value_flow(request(named(name), Direction::Sources, false))
            .unwrap()
        else {
            panic!("expected ambiguous")
        };
        let TypeAnswer::Unselected(types) = project.type_of(TypeRequest::new(named(name))).unwrap()
        else {
            panic!("expected ambiguous type")
        };
        assert_eq!(value.outcome, types.outcome);
    }
}
#[test]
fn a_json_module_in_the_universe_is_its_json_module_value() {
    // Row 25 (V4d): the default import of a JSON module is its one
    // `json_module` origin, located at its value, and nothing reaches the
    // read that the module's value does not.
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"module":"esnext","moduleResolution":"bundler","resolveJsonModule":true},"files":["app.ts"]}"#,
        ),
        (
            "app.ts",
            "import data from './data.json'; const value = data;\n",
        ),
        ("data.json", "{\"tag\":\"json\"}\n"),
    ]);
    let result = selected(&fixture.load(), named("value"), Direction::Sources, false);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["data.json", "json_module", "{\"tag\":\"json\"}"]])
    );
}

#[test]
fn erased_overload_signatures_do_not_create_runtime_function_origins() {
    // TS 7.0.2 emit erases bodyless signatures; only this implementation
    // constructs a function object. This does not require overload dispatch.
    let fixture = support::module_project(&[(
        "app.ts",
        "function pick(value: unknown): unknown;\nfunction pick(value: unknown) { return value; }\nconst input = {}; const output = pick(input);\n",
    )]);
    let result = selected(&fixture.load(), named("pick"), Direction::Sources, false);
    assert_eq!(result.outcome, Outcome::Complete);
    assert_eq!(
        origins(&fixture, &result),
        json!([[
            "app.ts",
            "function",
            "function pick(value: unknown) { return value; }"
        ]])
    );
}

#[test]
fn unexamined_global_reads_and_stores_expose_possible_accessor_effects() {
    // Ambient declarations emit no binding. Runtime global resolution can
    // reach [[Get]]/[[Set]] on an external accessor which reads/writes value.
    // The fixture is a script, so `value` is a mutable script-global binding
    // that another script may read or replace: its unknown is at its
    // declaration on line 2 (R4).
    for declaration in [
        "declare let external: unknown;",
        "// runtime-supplied global",
    ] {
        for operation in ["external;", "external = value;"] {
            let fixture = support::project(&[(
                "app.ts",
                &format!("{declaration}\nlet value = {{}};\n{operation}\n"),
            )]);
            let project = fixture.load();
            for direction in [Direction::Sources, Direction::Sinks] {
                let result = selected(&project, named("value"), direction, false);
                assert_eq!(
                    result.outcome,
                    Outcome::Partial,
                    "{declaration} {operation} {direction:?}"
                );
                assert!(
                    result
                        .coverage
                        .unknowns
                        .iter()
                        .any(|unknown| unknown.reason == "external_code"
                            && unknown.location.file == "app.ts"
                            && unknown.location.start.line == 2)
                );
            }
        }
    }
}

fn at(fixture: &Fixture, file: &str, text: &str, token: &str) -> TypeQuery {
    TypeQuery::At {
        file: fixture.path(file),
        position: support::position(text, text.find(token).unwrap()),
    }
}

#[test]
fn an_anonymous_default_export_is_an_uncalled_export_unless_the_project_calls_it() {
    // `export default function` exports the function object itself (ES
    // module emit); with no in-project caller, a framework may call it.
    let route =
        "export default function (req: unknown) { const received = req; return received; }\n";
    let fixture = support::module_project(&[("route.ts", route)]);
    let project = fixture.load();
    for query in [named("received"), at(&fixture, "route.ts", route, "req:")] {
        let result = selected(&project, query, Direction::Sources, false);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(result.results.is_empty(), "{result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"
                    && u.location.file == "route.ts"
                    && u.message
                        .starts_with("exported and not called inside the project")),
            "{result:?}"
        );
    }
    // An in-project default import is the same live binding; its call is the
    // closed-project answer.
    let fixture = support::module_project(&[
        ("route.ts", route),
        (
            "app.ts",
            "import handle from './route';\nconst input = {tag: 'in'};\nconst output = handle(input);\n",
        ),
    ]);
    let result = selected(
        &fixture.load(),
        named("received"),
        Direction::Sources,
        false,
    );
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert_eq!(
        origins(&fixture, &result),
        json!([["app.ts", "object_literal", "{tag: 'in'}"]])
    );
}

#[test]
fn declaration_file_bindings_are_external_values_not_examined_definitions() {
    // Declaration files emit nothing: their values come from external code.
    let declarations = "export const supplied: {tag: string};\nexport let mutable: {tag: string};\nexport interface Shape { tag: string }\n";
    let app = "import { supplied, mutable } from './runtime';\nconst fromDecl = supplied;\nconst fromLet = mutable;\n";
    let fixture = support::module_project(&[("runtime.d.ts", declarations), ("app.ts", app)]);
    let project = fixture.load();
    for query in [
        named("fromDecl"),
        named("fromLet"),
        at(&fixture, "runtime.d.ts", declarations, "supplied"),
    ] {
        let result = selected(&project, query, Direction::Sources, false);
        assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
        assert!(result.results.is_empty(), "{result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code" && u.location.file == "app.ts"),
            "{result:?}"
        );
    }
    // Type declarations in the same file keep the exact type-only refusal.
    let error = project
        .value_flow(request(named("Shape.tag"), Direction::Sources, false))
        .query_error();
    assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
    assert_eq!(
        error.message,
        "types have no runtime value; select a runtime declaration or use"
    );
}

#[test]
fn returns_address_the_selected_callable_and_refuse_bindings_that_hold_functions() {
    let text = "export function register(callback = function () { return {tag: \"default\"}; }) { const chosen = callback; return chosen; }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    // A variable or parameter is not a callable declaration, even when it may
    // hold a function: an external callback could return anything.
    for query in [named("chosen"), at(&fixture, "app.ts", text, "callback =")] {
        let error = project
            .value_flow(request(query, Direction::Sources, true))
            .query_error();
        assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
    }
    let result = selected(&project, named("register"), Direction::Sources, true);
    assert_eq!(result.root.kind, "return");
    assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
    assert!(
        result.results.iter().any(|r| r.site.kind == "function"
            && snippet(&fixture, &r.site.location) == "function () { return {tag: \"default\"}; }"),
        "{result:?}"
    );
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{result:?}"
    );
    // A method's, a class's and an async function's returns are their own
    // slots: an async function's is its resolution slot (row 3, V4c); a
    // setter has no return value.
    let text = "class Box { open() { return {}; } }\nclass Store { set value(next: unknown) {} }\nasync function later() { return {}; }\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, returned) in [
        ("Box.open", Some("{}")),
        ("Box", None),
        ("later", Some("{}")),
    ] {
        let result = selected(&project, named(name), Direction::Sources, true);
        assert_eq!(result.outcome, Outcome::Complete, "{name}: {result:?}");
        let found: Vec<_> = result
            .results
            .iter()
            .map(|r| snippet(&fixture, &r.site.location))
            .collect();
        assert_eq!(found, returned.into_iter().collect::<Vec<_>>(), "{name}");
    }
    // Its call's value is the function's promise, which no code awaits, so
    // the resolution slot reaches nothing and nothing escapes.
    let result = selected(&project, named("later"), Direction::Sinks, true);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    assert!(result.results.is_empty(), "{result:?}");
    let error = project
        .value_flow(request(named("Store.value"), Direction::Sources, true))
        .query_error();
    assert_eq!(error.kind, QueryErrorKind::UnsupportedTarget);
}

#[test]
fn function_expression_and_arrow_returns_are_traced_through_their_calls() {
    // The shared selector selects declarations, never a function expression or
    // arrow, so V1 has no --returns root for them: each such request is an
    // explicit exit-1 outcome. A call's value traces what its callee returns
    // (ECMA-262 EvaluateCall), at the call's closing parenthesis.
    let text = "const named = function inner() { return {tag: \"inner\"}; };\nconst arrow = () => ({tag: \"arrow\"});\nconst fromNamed = named();\nconst fromArrow = arrow();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for query in [
        named("named"),
        named("arrow"),
        at(&fixture, "app.ts", text, "inner"),
        at(&fixture, "app.ts", text, "function inner"),
        at(&fixture, "app.ts", text, "() =>"),
        at(&fixture, "app.ts", text, "=> ("),
    ] {
        match project.value_flow(request(query, Direction::Sources, true)) {
            Ok(ValueFlowAnswer::Unselected(_)) => {}
            Err(AnalysisError::Query(error)) if error.kind == QueryErrorKind::UnsupportedTarget => {
            }
            other => panic!("expected no selection or a refusal: {other:?}"),
        }
    }
    for (call, tag) in [("named()", "inner"), ("arrow()", "arrow")] {
        let close = text.find(call).unwrap() + call.len() - 1;
        let query = TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(text, close),
        };
        let result = selected(&project, query, Direction::Sources, false);
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        assert_eq!(
            origins(&fixture, &result),
            json!([["app.ts", "object_literal", format!("{{tag: \"{tag}\"}}")]])
        );
    }
}
