mod support;
use serde_json::{Value, json};
use support::service::Service;

fn service() -> Service {
    Service::of(support::Fixture::copy_from_repository(
        "fixtures/value-flow/basics",
    ))
}
fn document(output: &std::process::Output, code: i32) -> Value {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}
#[test]
fn both_directions_reach_the_library_through_direct_and_service_text_and_json() {
    let service = service();
    for direction in ["--sources", "--sinks"] {
        let args = ["--value-flow", "--name", "first", direction];
        let output = service.both(&[&args[..], &["--json"]].concat());
        let result = document(&output, 0);
        assert_eq!(result["operation"], "value-flow");
        assert_eq!(result["outcome"], "complete");
        assert_eq!(
            result["coverage"]["assumptions"],
            json!(["closed_project", "unmodified_builtins", "source_semantics"])
        );
        assert!(!result["results"].as_array().unwrap().is_empty());
        let text = service.both(&args);
        assert_eq!(text.status.code(), Some(0));
        assert!(text.stderr.is_empty());
        let text = String::from_utf8(text.stdout).unwrap();
        assert!(
            text.contains(&format!("value-flow {}", &direction[2..]))
                && text.contains("closed project, unmodified built-ins, source semantics"),
            "{text}"
        );
        assert!(
            text.contains("main.ts:") && text.contains("via initialize"),
            "{text}"
        );
    }
    assert!(service.generation() > 0);
}
#[test]
fn usage_selection_and_refusal_keep_the_delivery_channels_and_exits() {
    let service = service();
    for args in [
        vec!["--value-flow", "--name", "first"],
        vec!["--value-flow", "--name", "first", "--sources", "--sinks"],
        vec!["--type", "--name", "first", "--returns"],
        vec![
            "--value-flow",
            "--name",
            "first",
            "--sources",
            "--limit",
            "1",
        ],
    ] {
        let output = service.run(&[&args[..], &["--json", "-o", "unused.json"]].concat());
        assert_eq!(document(&output, 2)["error"]["category"], "usage");
        assert!(!service.fixture.path("unused.json").exists());
    }
    for (name, returns, outcome) in [
        ("missing", false, "not_found"),
        ("duplicate", false, "ambiguous"),
        ("OnlyType", false, "error"),
        ("first", true, "error"),
    ] {
        let mut args = vec!["--value-flow", "--name", name, "--sources"];
        if returns {
            args.push("--returns");
        }
        let output = service.both(&[&args[..], &["--json"]].concat());
        let result = document(&output, 1);
        assert_eq!(result["outcome"], outcome);
        if outcome == "error" {
            assert_eq!(result["error"]["kind"], "UnsupportedTarget");
        }
        let output = service.both(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
#[test]
fn file_output_positions_returns_and_partial_results_use_shared_delivery() {
    let service = service();
    for direct in [false, true] {
        let mut args = vec![
            "--value-flow",
            "--at",
            "8:19",
            "main.ts",
            "--sources",
            "--json",
            "-o",
            "answer.json",
        ];
        if direct {
            args.push("--direct");
        }
        let output = service.run(&args);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
        let result: Value =
            serde_json::from_slice(&std::fs::read(service.fixture.path("answer.json")).unwrap())
                .unwrap();
        assert_eq!(result["results"].as_array().unwrap().len(), 2);
    }
    let output = service.both(&[
        "--value-flow",
        "--at",
        "main.ts:8:10",
        "--returns",
        "--sources",
        "--json",
    ]);
    assert_eq!(document(&output, 0)["root"]["kind"], "return");
    let partial = Service::modules(&[(
        "app.ts",
        "declare const external: any; let value = 1; external(value);\n",
    )]);
    for json in [false, true] {
        let mut args = vec!["--value-flow", "--name", "value", "--sinks"];
        if json {
            args.push("--json");
        }
        let output = partial.both(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stderr.is_empty());
        assert!(!output.stdout.is_empty());
        if json {
            assert_eq!(document(&output, 1)["outcome"], "partial");
        }
        let output = partial.run(&[&args[..], &["-o", "partial.out"]].concat());
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
        assert!(
            !std::fs::read(partial.fixture.path("partial.out"))
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn a_modest_program_with_deferred_effects_is_answered_within_the_request_deadline() {
    // Each statement passes `value` through its own ordinary identity function,
    // then stores the result into an ambient object: an external store. The
    // ECMA-262 transfers give every parameter, return and `a{i}` binding the
    // root object, and every store is a located unknown on its own line.
    const STATEMENTS: usize = 120;
    let mut text = String::from("declare const sink: any;\nlet value = {tag: \"root\"};\n");
    for i in 0..STATEMENTS {
        text.push_str(&format!(
            "function f{i}(x: unknown) {{ return x; }} const a{i} = f{i}(value); sink.p{i} = a{i};\n"
        ));
    }
    let service = Service::modules(&[("app.ts", &text)]);
    let run = |direct: bool| {
        let mut command = service.command();
        command
            .args(["--value-flow", "--name", "value", "--sinks", "--json"])
            .args(["--project", "tsconfig.json"])
            // An explicit deadline keeps the request's existing control in force.
            .env("TSPARSE_QUERY_TIMEOUT_MS", "20000");
        if direct {
            command.arg("--direct");
        }
        command.output().unwrap()
    };
    let served = run(false);
    let direct = run(true);
    for output in [&served, &direct] {
        let result = document(output, 1);
        assert_eq!(result["outcome"], "partial", "{result}");
        assert_eq!(
            result["coverage"]["assumptions"],
            json!(["closed_project", "unmodified_builtins", "source_semantics"])
        );
        let results = result["results"].as_array().unwrap();
        for i in 0..STATEMENTS {
            let line = i + 3;
            assert!(
                results.iter().any(|r| r["kind"] == "variable"
                    && r["name"] == format!("a{i}").as_str()
                    && r["location"]["start"]["line"] == line),
                "a{i}: {result}"
            );
            for kind in ["return", "variable"] {
                assert!(
                    results.iter().any(|r| r["kind"] == kind
                        && (kind == "return" || r["role"] == "parameter")
                        && r["location"]["start"]["line"] == line),
                    "{kind} on line {line}: {result}"
                );
            }
            assert!(
                result["coverage"]["unknowns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|u| u["location"]["start"]["line"] == line),
                "store on line {line}: {result}"
            );
        }
    }
    assert_eq!(served.stdout, direct.stdout);
}

#[test]
fn selection_echo_and_output_files_follow_the_value_flow_contract() {
    let service = service();
    let output = service.both(&["--value-flow", "--name", "first", "--sources", "--json"]);
    let result = document(&output, 0);
    assert_eq!(
        result["selection"],
        json!({"name":"first", "direction":"sources", "returns":false})
    );
    assert!(result.get("display").is_none());
    let output = service.both(&[
        "--value-flow",
        "--at",
        "main.ts:8:19",
        "--sources",
        "--json",
    ]);
    let result = document(&output, 0);
    assert_eq!(result["selection"]["at"]["line"], 8);
    assert_eq!(result["selection"]["at"]["column"], 19);
    // JSON names files relative to the configuration's directory, as every
    // location in the same document does, whatever the request spelled.
    assert_eq!(result["selection"]["at"]["file"], "main.ts", "{result}");
    let output = service.both(&[
        "--value-flow",
        "--at",
        "8:19",
        "main.ts",
        "--sources",
        "--json",
    ]);
    assert_eq!(document(&output, 0)["selection"]["at"]["file"], "main.ts");
    let output = service.both(&[
        "--value-flow",
        "--name",
        "first",
        "main.ts",
        "--sources",
        "--json",
    ]);
    assert_eq!(
        document(&output, 0)["selection"],
        json!({"name": "first", "file": "main.ts", "direction": "sources", "returns": false})
    );
    let output = service.both(&[
        "--value-flow",
        "--name",
        "missing",
        "main.ts",
        "--sources",
        "--json",
    ]);
    let result = document(&output, 1);
    assert_eq!(result["outcome"], "not_found");
    assert_eq!(result["selection"]["file"], "main.ts", "{result}");
    for name in ["missing", "duplicate", "OnlyType"] {
        for direct in [false, true] {
            std::fs::write(service.fixture.path("out.txt"), "sentinel").unwrap();
            let mut args = vec!["--value-flow", "--name", name, "--sources", "-o", "out.txt"];
            if direct {
                args.push("--direct");
            }
            let output = service.run(&args);
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty() && !output.stderr.is_empty());
            assert_eq!(
                std::fs::read_to_string(service.fixture.path("out.txt")).unwrap(),
                "sentinel"
            );
            args.push("--json");
            let output = service.run(&args);
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty() && output.stderr.is_empty());
            let result: Value =
                serde_json::from_slice(&std::fs::read(service.fixture.path("out.txt")).unwrap())
                    .unwrap();
            assert_eq!(
                result["outcome"],
                match name {
                    "missing" => "not_found",
                    "duplicate" => "ambiguous",
                    _ => "error",
                }
            );
        }
    }
}

#[test]
fn field_destinations_name_their_key_and_owner_in_json_and_text_through_both_paths() {
    // heap-fields main.ts: line 4 allocates the payload, line 5 stores it as
    // box's "item" (`{` at column 13, `item: payload` at 14), and line 7
    // reads it back through `alias.item` (column 14).
    let service = Service::of(support::Fixture::copy_from_repository(
        "fixtures/value-flow/heap-fields",
    ));
    // `--name payload` would also match the `ring.payload` member.
    let output = service.both(&["--value-flow", "--at", "main.ts:4:7", "--sinks", "--json"]);
    let result = document(&output, 0);
    assert_eq!(result["outcome"], "complete", "{result}");
    // The CLI document is the library answer.
    let library = service
        .fixture
        .load()
        .value_flow(typescript_parser::value_flow::ValueFlowRequest {
            query: typescript_parser::types::TypeQuery::At {
                file: service.fixture.path("main.ts"),
                position: typescript_parser::source::SourcePosition { line: 4, column: 7 },
            },
            direction: typescript_parser::value_flow::Direction::Sinks,
            returns: false,
        })
        .unwrap();
    let library = serde_json::to_value(library).unwrap();
    assert_eq!(result["results"], library["results"]);
    assert_eq!(result["coverage"], library["coverage"]);
    let results = result["results"].as_array().unwrap();
    let at = |line: u64, column: u64| json!({"line": line, "column": column});
    let field = results
        .iter()
        .find(|r| r["kind"] == "field" && r["location"]["start"] == at(5, 13))
        .unwrap_or_else(|| panic!("no field of box: {result}"));
    assert_eq!(field["key"], "item");
    assert_eq!(
        field["owner"],
        json!({"kind": "object_literal", "location": field["location"]})
    );
    assert!(
        field.get("name").is_none() && field.get("role").is_none(),
        "{field}"
    );
    assert_eq!(field["path"][0]["step"], "field_store");
    assert_eq!(field["path"][0]["key"], "item");
    assert_eq!(field["path"][0]["location"]["start"], at(5, 14));
    let read = results
        .iter()
        .find(|r| r["kind"] == "variable" && r["name"] == "read")
        .unwrap_or_else(|| panic!("no read: {result}"));
    assert!(
        read.get("key").is_none() && read.get("owner").is_none(),
        "{read}"
    );
    let steps: Vec<_> = read["path"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["step"].clone(), s.get("key").cloned()))
        .collect();
    assert_eq!(
        steps,
        [
            (json!("field_store"), Some(json!("item"))),
            (json!("field_load"), Some(json!("item"))),
            (json!("initialize"), None),
        ]
    );
    let text = service.both(&["--value-flow", "--at", "main.ts:4:7", "--sinks"]);
    assert_eq!(text.status.code(), Some(0));
    assert!(text.stderr.is_empty());
    let text = String::from_utf8(text.stdout).unwrap();
    for line in [
        "destination main.ts:5:13 field \"item\" of object_literal main.ts:5:13",
        "  via field_store \"item\" at main.ts:5:14",
        "  via field_load \"item\" at main.ts:7:14",
    ] {
        assert!(text.lines().any(|l| l == line), "missing {line:?}:\n{text}");
    }
}

#[test]
fn a_built_in_member_read_is_a_partial_answer_with_the_partial_exit_and_channels() {
    let partial = Service::modules(&[(
        "app.ts",
        "const own = {tag: \"own\"};\nconst o = {toString: own};\nconst read = o.toString;\n",
    )]);
    for json in [false, true] {
        let mut args = vec!["--value-flow", "--name", "read", "--sources"];
        if json {
            args.push("--json");
        }
        let output = partial.both(&args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stderr.is_empty(), "{output:?}");
        let stdout = String::from_utf8(output.stdout.clone()).unwrap();
        if json {
            let result = document(&output, 1);
            assert_eq!(result["outcome"], "partial");
            assert_eq!(result["coverage"]["unknowns"][0]["reason"], "external_code");
            assert_eq!(result["results"][0]["kind"], "object_literal");
        } else {
            assert!(stdout.contains("partial"), "{stdout}");
            assert!(
                stdout.contains("unknown app.ts:3:14 external_code"),
                "{stdout}"
            );
        }
    }
}

#[test]
fn an_assignment_target_selected_by_position_answers_the_written_value() {
    // heap-fields main.ts line 25 `lateBox.item = later;` (`item` at column
    // 9) writes the `later` payload (line 19, column 15) into lateBox's
    // literal (line 20, column 17), which readLate's `lateRead` reads.
    let service = Service::of(support::Fixture::copy_from_repository(
        "fixtures/value-flow/heap-fields",
    ));
    let sources = document(
        &service.both(&[
            "--value-flow",
            "--at",
            "main.ts:25:9",
            "--sources",
            "--json",
        ]),
        0,
    );
    assert_eq!(sources["outcome"], "complete", "{sources}");
    let origins: Vec<_> = sources["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["kind"].clone(), r["location"]["start"].clone()))
        .collect();
    assert_eq!(
        origins,
        [(json!("object_literal"), json!({"line": 19, "column": 15}))],
        "{sources}"
    );
    let sinks = document(
        &service.both(&["--value-flow", "--at", "main.ts:25:9", "--sinks", "--json"]),
        0,
    );
    let results = sinks["results"].as_array().unwrap();
    assert!(
        results.iter().any(|r| r["kind"] == "field"
            && r["key"] == "item"
            && r["owner"]["location"]["start"] == json!({"line": 20, "column": 17})),
        "{sinks}"
    );
    assert!(
        results
            .iter()
            .any(|r| r["kind"] == "variable" && r["name"] == "lateRead"),
        "{sinks}"
    );
}
