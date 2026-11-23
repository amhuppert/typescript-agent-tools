//! C-V0l final-answer proof for scoped ordinary boundaries and global
//! fallback, with V4a2's located boundaries: no external boundary is joined
//! to shared bindings, other boundaries' retained values, iterations,
//! membership tests or property reads (uncertainty design, section 3).
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use support::service::Service;
use typescript_parser::value_flow::{Direction, Outcome};

#[test]
fn a_shared_prototype_mutation_by_external_code_is_an_assumption_control() {
    // R8 (assumption): install() puts a getter on Object.prototype, a
    // built-in object, so under `unmodified_builtins` neither the read nor
    // the callback is reached by external code. The oracle credits the
    // runtime payload to that assumption (tools/value-flow-scoped-boundaries.test.mjs).
    let service = Service::of(support::Fixture::copy_from_repository(
        "fixtures/value-flow/scoped-boundary-stop",
    ));
    let project = service.fixture.load();
    for (direction, flag, name) in [
        (Direction::Sources, "--sources", "observed"),
        (Direction::Sinks, "--sinks", "payload"),
    ] {
        let result = selected(&project, named(name), direction);
        assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
        assert!(result.coverage.unknowns.is_empty(), "{result:?}");
        if direction == Direction::Sources {
            assert_eq!(
                origins(&service.fixture, &result),
                serde_json::json!([["object_literal", "main.ts:3 {tag: \"initial\"}"]])
            );
        }
        let output = service.both(&["--value-flow", "--name", name, flag, "--json"]);
        delivered(&output, 0);
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(document, serde_json::to_value(&result).unwrap());
    }
}

#[test]
fn ignored_ordinary_call_preserves_an_unrelated_local_literal() {
    let text = "export {};\ndeclare function external(value: unknown): unknown;\nfunction run() { const unrelated = 123; external(456); return unrelated; }\nrun();\n";
    let service = Service::new(&[("app.ts", text)]);
    let project = service.fixture.load();
    // Keep every span identical: only remove the external operation, so the
    // unaffected final answers can be compared structurally, including paths.
    let replacement = format!("{:width$}", "void 0", width = "external(456)".len());
    let clean = support::project(&[("app.ts", &text.replace("external(456)", &replacement))]);
    let clean_project = clean.load();
    for (direction, flag) in [
        (Direction::Sources, "--sources"),
        (Direction::Sinks, "--sinks"),
    ] {
        let mut result = selected(&project, named("unrelated"), direction);
        assert_eq!(
            result.outcome,
            Outcome::Complete,
            "{direction:?}: {result:?}"
        );
        assert!(result.coverage.unknowns.is_empty());
        let output = service.both(&["--value-flow", "--name", "unrelated", flag, "--json"]);
        delivered(&output, 0);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
            serde_json::to_value(&result).unwrap()
        );
        let mut unchanged = selected(&clean_project, named("unrelated"), direction);
        result.project.clear();
        unchanged.project.clear();
        assert_eq!(result, unchanged);
    }
}

fn located(
    fixture: &support::Fixture,
    project: &typescript_parser::project::Project,
    name: &str,
    direction: Direction,
    boundary: &str,
) {
    let text = std::fs::read_to_string(fixture.path("app.ts")).unwrap();
    let query = if let Some(offset) = text.find(&format!("{name}:")) {
        typescript_parser::types::TypeQuery::At {
            file: fixture.path("app.ts"),
            position: support::position(&text, offset),
        }
    } else {
        named(name)
    };
    let result = selected(project, query, direction);
    assert_eq!(
        result.outcome,
        Outcome::Partial,
        "{name} {direction:?}: {result:?}"
    );
    let unknown = result
        .coverage
        .unknowns
        .iter()
        .find(|unknown| {
            unknown.reason == "external_code" && spelled(fixture, &unknown.location) == boundary
        })
        .unwrap_or_else(|| panic!("{name} {direction:?} lacks {boundary}: {result:?}"));
    assert!(
        unknown
            .path
            .iter()
            .any(|step| step.location == unknown.location),
        "{unknown:?}"
    );
}

#[test]
fn ordinary_results_nested_storage_callbacks_and_captures_keep_located_paths() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "export {};\n",
            "declare function send(value: any): any;\n",
            "const payload = {tag: 'payload'};\n",
            "const box = {inner: {payload}, cb: callback};\n",
            "let captured: any;\n",
            "function callback(input: any) { captured = input; return box; }\n",
            "const answer = send(box);\n",
            "const read = box.inner.payload;\n",
            "function isolate() { const independent = 7; return independent; }\n",
            "isolate();\n",
        ),
    )]);
    let project = fixture.load();
    for name in ["answer", "read", "captured", "input"] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sources,
            "app.ts:7 send(box)",
        );
    }
    for name in ["payload", "box"] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sinks,
            "app.ts:7 send(box)",
        );
    }
    // R9 and R5: a captured binding reaches external code only through the
    // escaped body's edges, and a call's value is an entry only.
    for name in ["captured", "answer"] {
        assert_eq!(
            selected(&project, named(name), Direction::Sinks).outcome,
            Outcome::Complete,
            "{name}"
        );
    }
    for direction in [Direction::Sources, Direction::Sinks] {
        assert_eq!(
            selected(&project, named("independent"), direction).outcome,
            Outcome::Complete
        );
    }
}

#[test]
fn late_alias_key_receiver_and_callable_arrivals_replay_every_escape_site() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare function outside(argument: any): any;\n",
            "const payload = {tag: 'late'};\n",
            "let receiver: any; let key: any; let target: any;\n",
            "const result = target(receiver);\n",
            "receiver[key] = payload;\n",
            "const observed = receiver.item;\n",
            "receiver = {}; key = 'item'; target = outside;\n",
            "const alias = receiver;\n",
            "outside(alias);\n",
        ),
    )]);
    let project = fixture.load();
    for boundary in ["app.ts:4 target(receiver)", "app.ts:9 outside(alias)"] {
        located(&fixture, &project, "observed", Direction::Sources, boundary);
        located(&fixture, &project, "payload", Direction::Sinks, boundary);
    }
}

#[test]
fn function_owned_storage_returned_callbacks_and_actual_receivers_escape() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare function outside(argument: any): any;\n",
            "const payload = {tag: 'owned'}; let captured: any;\n",
            "function nested(value: any) { captured = value; return payload; }\n",
            "function callable() { return nested; }\n",
            "callable.item = {nested};\n",
            "const holder = {invoke: outside, callable};\n",
            "holder.invoke(callable);\n",
            "const observed = callable.item;\n",
        ),
    )]);
    let project = fixture.load();
    for name in ["value", "captured", "observed"] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sources,
            "app.ts:7 holder.invoke(callable)",
        );
    }
    for name in ["holder", "payload", "nested"] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sinks,
            "app.ts:7 holder.invoke(callable)",
        );
    }
}

#[test]
fn truly_uncalled_exported_callback_containers_enter_captures() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "let captured: any;\n",
            "function handler(input: any) { captured = input; return {next: handler}; }\n",
            "export const container = [{nested: {handler}}];\n",
            "const observed = captured;\n",
            "function local() { const independent = 9; return independent; } local();\n",
        ),
    )]);
    let project = fixture.load();
    for name in ["input", "captured", "observed"] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sources,
            "app.ts:2 function handler(input: any) { captured = input; return {next: handler}; }",
        );
    }
    for direction in [Direction::Sources, Direction::Sinks] {
        assert_eq!(
            selected(&project, named("independent"), direction).outcome,
            Outcome::Complete
        );
    }
}

#[test]
fn external_reads_and_script_shared_bindings_keep_their_own_sites() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "declare function outside(): any;\n",
            "let shared = 1;\n",
            "outside();\n",
            "function local() { const independent = 9; return independent; } local();\n",
        ),
    )]);
    let project = fixture.load();
    // R4: each script-global binding has one unknown at its declaration;
    // no external call is joined to it.
    for direction in [Direction::Sources, Direction::Sinks] {
        located(&fixture, &project, "shared", direction, "app.ts:2 shared");
        let result = selected(&project, named("shared"), direction);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .all(|u| spelled(&fixture, &u.location) == "app.ts:2 shared"),
            "{result:?}"
        );
        // `independent` returns from `local`, a script-global function that
        // another script may call: its value leaves at that declaration.
        if direction == Direction::Sources {
            assert_eq!(
                selected(&project, named("independent"), direction).outcome,
                Outcome::Complete
            );
        } else {
            located(
                &fixture,
                &project,
                "independent",
                direction,
                "app.ts:4 local",
            );
        }
    }
}

#[test]
fn deferred_forms_unresolved_captures_and_direct_eval_are_local() {
    // V4b-2 (rows 3, 4 and 5): an async function, a pattern and an
    // unresolved capture are located deferrals or reads, which `unrelated`
    // reaches in neither direction. V4b-4 (row 19): a direct eval's domain is
    // the environment of its call, here the module scope, which does not
    // hold `local`'s binding: it no longer starts the effect envelope. It
    // may call `local`, a binding it sees, so what `local` returns reaches
    // the eval, and nothing else does.
    for deferred in [
        "async function deferred() { return 1; }",
        "const {item} = {};",
        "function unresolved() { return missingCapture; }",
        "declare function eval(text: string): any; eval('unrelated = 2');",
    ] {
        let text = format!(
            "export {{}}; declare function outside(): any;\n{deferred}\nfunction local() {{ const unrelated = 1; return unrelated; }}\nlocal(); outside();\n"
        );
        let fixture = support::project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("unrelated"), Direction::Sources);
        assert_eq!(result.outcome, Outcome::Complete, "{deferred}: {result:?}");
        let result = selected(&project, named("unrelated"), Direction::Sinks);
        if deferred.contains("eval") {
            assert_eq!(result.outcome, Outcome::Partial, "{result:?}");
            assert_eq!(result.coverage.unknowns.len(), 1, "{result:?}");
            assert_eq!(
                spelled(&fixture, &result.coverage.unknowns[0].location),
                "app.ts:2 eval('unrelated = 2')"
            );
        } else {
            assert_eq!(result.outcome, Outcome::Complete, "{deferred}: {result:?}");
        }
    }
}

#[test]
fn an_external_property_read_keeps_its_own_unknown_and_the_original_read() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare const outside: any;\n",
            "const read = outside.item;\n",
            "function local() { const independent = 9; return independent; } local();\n",
        ),
    )]);
    let project = fixture.load();
    located(
        &fixture,
        &project,
        "read",
        Direction::Sources,
        "app.ts:2 outside.item",
    );
    located(
        &fixture,
        &project,
        "read",
        Direction::Sources,
        "app.ts:2 outside",
    );
    // R5: an external value is an entry where it is read; a binding holding
    // it is no exit (V4a2 removed the back edge from slots holding it).
    assert_eq!(
        selected(&project, named("read"), Direction::Sinks).outcome,
        Outcome::Complete
    );
    for direction in [Direction::Sources, Direction::Sinks] {
        assert_eq!(
            selected(&project, named("independent"), direction).outcome,
            Outcome::Complete
        );
    }
}

#[test]
fn a_late_prototype_store_stays_local_to_the_escaped_receiver() {
    // V4b (row 14): the `__proto__` setter stores the receiver's prototype
    // links. It no longer starts the effect envelope, which promoted the
    // earlier external read and call into every answer: `unrelated` is
    // complete. The stored prototype is storage of `box`, which escaped, so
    // it reaches that call.
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare function outside(value: any): any;\n",
            "const box = {};\n",
            "outside(box);\n",
            "const proto = {}; (box as any).__proto__ = proto;\n",
            "function local() { const unrelated = 1; return unrelated; } local();\n",
        ),
    )]);
    let project = fixture.load();
    for direction in [Direction::Sources, Direction::Sinks] {
        let result = selected(&project, named("unrelated"), direction);
        assert_eq!(
            result.outcome,
            Outcome::Complete,
            "{direction:?}: {result:?}"
        );
    }
    located(
        &fixture,
        &project,
        "proto",
        Direction::Sinks,
        "app.ts:3 outside(box)",
    );
}

#[test]
fn public_and_private_storage_never_merge_their_real_origins() {
    let fixture = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare function outside(value: any): any;\n",
            "const secret = {tag: 'secret'}; const publicValue = {tag: 'public'};\n",
            "class Box { #item = secret; item = publicValue; read() { return this.#item; } }\n",
            "const box = new Box();\n",
            "outside(box);\n",
            "const privateRead = box.read(); const publicRead = box.item;\n",
        ),
    )]);
    let project = fixture.load();
    for (name, expected, excluded) in [
        ("privateRead", "{tag: 'secret'}", "{tag: 'public'}"),
        ("publicRead", "{tag: 'public'}", "{tag: 'secret'}"),
    ] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sources,
            "app.ts:5 outside(box)",
        );
        let result = selected(&project, named(name), Direction::Sources);
        assert!(
            result
                .results
                .iter()
                .any(|result| spelled(&fixture, &result.site.location).ends_with(expected)),
            "{result:?}"
        );
        assert!(
            !result
                .results
                .iter()
                .any(|result| spelled(&fixture, &result.site.location).ends_with(excluded)),
            "{result:?}"
        );
    }
    for name in ["secret", "publicValue"] {
        located(
            &fixture,
            &project,
            name,
            Direction::Sinks,
            "app.ts:5 outside(box)",
        );
    }
}

#[test]
fn shared_prototype_consumers_include_dynamic_keys_arrays_and_implicit_conversion() {
    for (container, operation) in [
        ("{callback}", "container['other']"),
        ("[callback]", "container[dynamicKey]"),
        ("{callback}", "+container"),
    ] {
        let text = format!(
            "export {{}}; declare function outside(): any; declare const dynamicKey: any;\nlet captured: any;\nfunction callback(input: any) {{ captured = input; }}\nconst container = {container};\noutside();\nconst result = {operation};\nfunction local() {{ const independent = 8; return independent; }} local();\n"
        );
        let fixture = support::project(&[("app.ts", &text)]);
        let project = fixture.load();
        for direction in [Direction::Sources, Direction::Sinks] {
            // R8 (assumption): outside() cannot reach the never-passed
            // container. Only `+container` hands it to external code: the
            // built-in conversion hooks run there with it as receiver.
            if operation == "+container" && direction == Direction::Sources {
                located(
                    &fixture,
                    &project,
                    "captured",
                    direction,
                    "app.ts:6 +container",
                );
                let result = selected(&project, named("captured"), direction);
                assert!(
                    result
                        .coverage
                        .unknowns
                        .iter()
                        .all(|u| spelled(&fixture, &u.location) == "app.ts:6 +container"),
                    "{result:?}"
                );
            } else {
                assert_eq!(
                    selected(&project, named("captured"), direction).outcome,
                    Outcome::Complete,
                    "{operation}"
                );
            }
            assert_eq!(
                selected(&project, named("independent"), direction).outcome,
                Outcome::Complete,
                "{operation}"
            );
        }
    }
}

#[test]
fn unrelated_file_failures_stay_whole_query_failures() {
    use typescript_parser::analysis::InputErrorKind;
    use typescript_parser::project::Project;
    let local = "export {}; declare function outside(): any; outside(); const independent = 9;\n";
    let nested = format!("{}{}", "function f() {".repeat(205), "}".repeat(205));
    for (broken, expected) in [
        ("const = ;", InputErrorKind::Syntax),
        (
            "export {}; let duplicate = 1; let duplicate = 2;",
            InputErrorKind::Binding,
        ),
        (
            "declare const obj: any; with (obj) {}",
            InputErrorKind::Unsupported,
        ),
        (nested.as_str(), InputErrorKind::ResourceLimit),
    ] {
        let service = Service::new(&[("app.ts", local), ("unrelated.ts", broken)]);
        let error = Project::load(&service.fixture.path("tsconfig.json"))
            .map_err(support::input_error)
            .unwrap_err();
        assert_eq!(error.kind, expected);
        assert!(error.path.unwrap().ends_with("unrelated.ts"));
        let output = service.both(&[
            "--value-flow",
            "--name",
            "independent",
            "--sources",
            "--json",
        ]);
        delivered(&output, 1);
        let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(answer["outcome"], "error", "{answer}");
        assert_eq!(answer["error"]["kind"], format!("{expected:?}"));
        assert!(answer.get("coverage").is_none());
    }
    let service = Service::new(&[("app.ts", local), ("unrelated.ts", "export {};")]);
    // Invalid UTF-8 is a real read failure, not a missing path that discovery
    // can legitimately omit from an include glob.
    std::fs::write(service.fixture.path("unrelated.ts"), [0xff]).unwrap();
    let error = Project::load(&service.fixture.path("tsconfig.json"))
        .map_err(support::input_error)
        .unwrap_err();
    assert_eq!(error.kind, InputErrorKind::Io);
    let output = service.both(&["--value-flow", "--name", "independent", "--sinks", "--json"]);
    delivered(&output, 2);
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["outcome"], "error");
    assert_eq!(answer["error"]["kind"], "Io");
}

#[test]
fn external_binding_writes_keep_the_whole_escape_site() {
    let f = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare let outside: any;\n",
            "let captured: any; function callback(input: any) { captured = input; }\n",
            "outside = callback;\n",
            "function local() { const independent = 1; return independent; } local();\n",
        ),
    )]);
    let p = f.load();
    located(
        &f,
        &p,
        "captured",
        Direction::Sources,
        "app.ts:3 outside = callback",
    );
    located(
        &f,
        &p,
        "callback",
        Direction::Sinks,
        "app.ts:3 outside = callback",
    );
    assert_eq!(
        selected(&p, named("independent"), Direction::Sources).outcome,
        Outcome::Complete
    );
}

#[test]
fn immutable_shared_and_captured_bindings_keep_their_value_identity() {
    let f = support::project(&[(
        "app.ts",
        concat!(
            "declare function outside(value: any): any;\n",
            "const key = 'fixed';\n",
            "function callback() { const captured = key; return captured; }\n",
            "outside(callback);\n",
        ),
    )]);
    let p = f.load();
    for name in ["key", "captured"] {
        assert_eq!(
            selected(&p, named(name), Direction::Sources).outcome,
            Outcome::Complete
        );
        located(&f, &p, name, Direction::Sinks, "app.ts:4 outside(callback)");
    }
}

#[test]
fn implicit_external_calls_keep_computed_result_uncertainty() {
    for operation in [
        "+outside",
        "outside + 1",
        "`${outside}`",
        "({}) instanceof outside",
    ] {
        let text = format!(
            "export {{}}; declare const outside: any;\nconst result = {operation};\nfunction local() {{ const independent = 7; return independent; }} local();\n"
        );
        let f = support::project(&[("app.ts", &text)]);
        let p = f.load();
        located(
            &f,
            &p,
            "result",
            Direction::Sources,
            &format!("app.ts:2 {operation}"),
        );
        assert_eq!(
            selected(&p, named("independent"), Direction::Sources).outcome,
            Outcome::Complete
        );
    }
}

#[test]
fn shared_array_iteration_and_membership_are_implicit_consumers() {
    let f = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare function outside(): any;\n",
            "let captured: any; function callback(input: any) { captured = input; }\n",
            "const payload = {tag:'payload'}; const list = [callback, payload];\n",
            "outside();\n",
            "function take(value: any) { const received = value; } take(...list);\n",
            "const has = 'probe' in list;\n",
            "function local() { const independent = 1; return independent; } local();\n",
        ),
    )]);
    let p = f.load();
    // R6, R7 (assumption): with built-ins unmodified, outside() cannot replace
    // the array iterator or install a Proxy prototype, so the spread yields
    // the elements and the membership test is a computed boolean.
    for (name, direction) in [
        ("captured", Direction::Sources),
        ("received", Direction::Sources),
        ("has", Direction::Sources),
        ("payload", Direction::Sinks),
    ] {
        assert_eq!(
            selected(&p, named(name), direction).outcome,
            Outcome::Complete,
            "{name}"
        );
    }
    assert_eq!(
        origins(&f, &selected(&p, named("received"), Direction::Sources)),
        serde_json::json!([
            [
                "function",
                "app.ts:2 function callback(input: any) { captured = input; }"
            ],
            ["object_literal", "app.ts:3 {tag:'payload'}"]
        ])
    );
    assert_eq!(
        selected(&p, named("independent"), Direction::Sources).outcome,
        Outcome::Complete
    );
}

#[test]
fn later_external_calls_can_enter_previously_escaped_callbacks() {
    let f = support::project(&[(
        "app.ts",
        concat!(
            "export {}; declare function retain(value: any): any; declare function invoke(): any;\n",
            "let captured: any; function callback(input: any) { captured = input; }\n",
            "retain(callback);\n",
            "invoke();\n",
            "function local() { const independent = 1; return independent; } local();\n",
        ),
    )]);
    let p = f.load();
    // R5: the callback escaped at retain(); a later external call is covered
    // by that site and is not reported.
    for (name, direction) in [
        ("captured", Direction::Sources),
        ("callback", Direction::Sinks),
    ] {
        located(&f, &p, name, direction, "app.ts:3 retain(callback)");
        let result = selected(&p, named(name), direction);
        assert!(
            !result
                .coverage
                .unknowns
                .iter()
                .any(|u| spelled(&f, &u.location).starts_with("app.ts:4")),
            "{result:?}"
        );
    }
    assert_eq!(
        selected(&p, named("independent"), Direction::Sources).outcome,
        Outcome::Complete
    );
}

#[test]
fn global_declaration_environments_include_function_and_class_names() {
    for module in [false, true] {
        let text = format!(
            "{}declare function outside(): void;\nfunction target() {{ return 1; }}\nclass Klass {{}}\noutside();\nconst observed = target();\nconst classRead = Klass;\n",
            if module { "export {};\n" } else { "" }
        );
        let service = Service::new(&[("app.ts", &text)]);
        let project = service.fixture.load();
        if !module {
            // R4: each script-global binding's unknown is at its declaration.
            for (name, declaration) in [("target", "app.ts:2 target"), ("Klass", "app.ts:3 Klass")]
            {
                for direction in [Direction::Sources, Direction::Sinks] {
                    located(&service.fixture, &project, name, direction, declaration);
                }
            }
        }
        for name in ["observed", "classRead"] {
            let result = selected(&project, named(name), Direction::Sources);
            if module {
                assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
            } else {
                let boundary = if name == "observed" {
                    "app.ts:5 target()"
                } else {
                    "app.ts:3 Klass"
                };
                located(
                    &service.fixture,
                    &project,
                    name,
                    Direction::Sources,
                    boundary,
                );
            }
            let output = service.both(&["--value-flow", "--name", name, "--sources", "--json"]);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
                serde_json::to_value(&result).unwrap()
            );
        }
    }
}

#[test]
fn inherited_unknowns_keep_the_lookup_reason_for_exact_and_dynamic_reads() {
    for prototype in ["obtainThis()", "[].__proto__"] {
        for read in ["instance.item", "instance[key]"] {
            let text = format!(
                "function obtainThis() {{ return this; }}\nfunction C() {{}}\nC.prototype = {prototype};\nconst instance = new C();\nconst key = 'item' + '';\nconst observed = {read};\n"
            );
            let service = Service::modules(&[("app.ts", &text)]);
            let project = service.fixture.load();
            let result = selected(&project, named("observed"), Direction::Sources);
            let reason = if prototype == "obtainThis()" {
                "unsupported_semantic_form"
            } else {
                "external_code"
            };
            // R8a: a lookup through an unknown prototype gets one unknown at
            // the read, of the prototype's reason.
            let location = format!("app.ts:6 {read}");
            let unknown = result
                .coverage
                .unknowns
                .iter()
                .find(|u| u.reason == reason && spelled(&service.fixture, &u.location) == location)
                .unwrap_or_else(|| panic!("missing {reason} at {location}: {result:?}"));
            // A dynamic read's own built-in member unknown has the same site
            // and reason as an external candidate's, and one unknown is
            // reported per (reason, site): its witness is the read's value.
            let expected = if read == "instance.item" {
                serde_json::json!([
                    ["field_load", "item", format!("app.ts:6 {read}")],
                    ["initialize", format!("app.ts:6 observed = {read}")]
                ])
            } else if reason == "external_code" {
                serde_json::json!([["initialize", format!("app.ts:6 observed = {read}")]])
            } else {
                serde_json::json!([
                    ["unknown_key_load", format!("app.ts:6 {read}")],
                    ["initialize", format!("app.ts:6 observed = {read}")]
                ])
            };
            assert_eq!(steps(&service.fixture, &unknown.path), expected);
            let output =
                service.both(&["--value-flow", "--name", "observed", "--sources", "--json"]);
            delivered(&output, 1);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
                serde_json::to_value(&result).unwrap()
            );
        }
    }
}

#[test]
fn indexed_histories_preserve_ordered_answers_and_replay_with_and_without_a_proto_store() {
    // C-V0m candidate 2 supplies the expected located witnesses. Only the
    // prototype write differs. V4b (row 14): the `__proto__` setter stores
    // the receiver's prototype links and no longer starts the effect
    // envelope, so `independent` is complete in both programs.
    for mode in ["without-proto-store", "with-proto-store"] {
        let service = Service::of(support::Fixture::copy_from_repository(&format!(
            "fixtures/value-flow/indexed-replay/{mode}"
        )));
        let project = service.fixture.load();
        for name in ["independent", "observed", "captured", "payload"] {
            for (direction, flag) in [
                (Direction::Sources, "--sources"),
                (Direction::Sinks, "--sinks"),
            ] {
                let result = selected(&project, named(name), direction);
                if name == "independent" {
                    let expected: Vec<&str> = vec![];
                    assert_eq!(result.outcome, Outcome::Complete, "{mode}: {result:?}");
                    assert_eq!(
                        result
                            .coverage
                            .unknowns
                            .iter()
                            .map(|u| spelled(&service.fixture, &u.location))
                            .collect::<Vec<_>>(),
                        expected
                    );
                    for unknown in &result.coverage.unknowns {
                        assert_eq!(
                            steps(&service.fixture, &unknown.path),
                            serde_json::json!([[
                                "escape",
                                spelled(&service.fixture, &unknown.location)
                            ]])
                        );
                    }
                }
                let expected = serde_json::to_value(&result).unwrap();
                // Repeated queries on one loaded library and service generation
                // retain the complete ordered result and canonical witnesses.
                for _ in 0..2 {
                    assert_eq!(selected(&project, named(name), direction), result);
                    let output = service.both(&["--value-flow", "--name", name, flag, "--json"]);
                    delivered(
                        &output,
                        if result.outcome == Outcome::Complete {
                            0
                        } else {
                            1
                        },
                    );
                    assert_eq!(
                        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
                        expected
                    );
                }
            }
        }
    }
}
