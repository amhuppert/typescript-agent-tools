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
            // Every result and unknown, past the display caps.
            .args(["--limit", "all"])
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

// Display caps (design Part V, "Interface"): `--limit N|all` bounds the
// results, the unknowns and the steps of each path shown, and an ambiguous
// selection's candidates, as a rendering decision only. Under, at and over
// derive from the defaults `--value-flow --help --json` publishes.

/// The default bound of `list` that `--value-flow` publishes.
fn published(list: &str) -> usize {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--value-flow", "--help", "--json"])
        .output()
        .unwrap();
    let help: Value = serde_json::from_slice(&output.stdout).unwrap();
    help["limits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|limit| limit["list"] == list)
        .unwrap_or_else(|| panic!("--value-flow publishes no {list} limit: {help}"))["default"]
        .as_u64()
        .unwrap() as usize
}

/// One module whose roots each fill one capped list to a chosen size, so
/// one service answers every size. For each `n`: `r{n}` has `n`
/// destinations of one step each; `u{n}` escapes at `n` stores into an
/// ambient object, `n` unknowns; `s{n}_{n-1}` has one origin whose path is
/// `n` initializations; `t{n}_0` reaches `n - 1` aliases, whose paths have
/// 1 to `n - 1` steps, and one unknown store whose path has `n`; `d{n}` is
/// declared in `n` functions, `n` candidates.
fn capped_program(
    results: &[usize],
    unknowns: &[usize],
    steps: &[usize],
    candidates: &[usize],
) -> String {
    let mut text = String::from("declare const sink: any;\n");
    for &n in results {
        text.push_str(&format!("const r{n} = {{tag: {n}}};\n"));
        for i in 0..n {
            text.push_str(&format!("const r{n}_{i} = r{n};\n"));
        }
    }
    for &n in unknowns {
        text.push_str(&format!("const u{n} = {{tag: {n}}};\n"));
        for i in 0..n {
            text.push_str(&format!("sink.u{n}_{i} = u{n};\n"));
        }
    }
    for &n in steps {
        for name in ["s", "t"] {
            text.push_str(&format!("const {name}{n}_0 = {{tag: {n}}};\n"));
            for i in 1..n {
                text.push_str(&format!("const {name}{n}_{i} = {name}{n}_{};\n", i - 1));
            }
        }
        text.push_str(&format!("sink.t{n} = t{n}_{};\n", n - 1));
    }
    for &n in candidates {
        for i in 0..n {
            text.push_str(&format!(
                "function d{n}_{i}() {{ const d{n} = {{}}; return d{n}; }}\n"
            ));
        }
    }
    text
}

fn capped_service(sizes: [&[usize]; 4]) -> Service {
    let [results, unknowns, steps, candidates] = sizes;
    Service::modules(&[(
        "app.ts",
        &capped_program(results, unknowns, steps, candidates),
    )])
}

/// Under, at and over `cap`.
fn around(cap: usize) -> [usize; 3] {
    [cap - 1, cap, cap + 1]
}

/// The request for a root of one capped list of size `n`, and the list
/// whose size it fills.
fn capped_request(list: &str, n: usize) -> (String, &'static str) {
    match list {
        "results" => (format!("r{n}"), "--sinks"),
        "unknowns" => (format!("u{n}"), "--sinks"),
        "steps" => (format!("s{n}_{}", n - 1), "--sources"),
        "unknown steps" => (format!("t{n}_0"), "--sinks"),
        "candidates" => (format!("d{n}"), "--sources"),
        _ => unreachable!("{list}"),
    }
}

/// What `caps` (results, unknowns, steps) show of `whole`, an uncapped
/// document: the first results and unknowns, the first steps of each one's
/// path, and `omitted_steps` on a cut path. Everything else is the whole
/// answer's.
fn expected_cut(whole: &Value, results: usize, unknowns: usize, steps: usize) -> Value {
    let mut cut = whole.clone();
    for (pointer, shown) in [("/results", results), ("/coverage/unknowns", unknowns)] {
        let items = cut.pointer_mut(pointer).unwrap().as_array_mut().unwrap();
        items.truncate(shown);
        for item in items {
            let path = item["path"].as_array_mut().unwrap();
            let total = path.len();
            if total > steps {
                path.truncate(steps);
                item["omitted_steps"] = json!(total - steps);
            }
        }
    }
    cut
}

/// Steps in the paths of a document's results and unknowns.
fn steps_of(document: &Value) -> usize {
    document["results"]
        .as_array()
        .unwrap()
        .iter()
        .chain(document["coverage"]["unknowns"].as_array().unwrap())
        .map(|item| item["path"].as_array().unwrap().len())
        .sum()
}

/// Lines of `text` that start with one of `prefixes`.
fn lines_starting(text: &str, prefixes: &[&str]) -> usize {
    text.lines()
        .filter(|line| prefixes.iter().any(|prefix| line.starts_with(prefix)))
        .count()
}

/// Follow `command`, a printed command line, through `sh -c` from the
/// fixture's directory with this build first on `PATH`.
fn follow(service: &Service, command: &str) -> std::process::Output {
    let binary = std::path::Path::new(env!("CARGO_BIN_EXE_tsparse"));
    let path = format!(
        "{}:{}",
        binary.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let mut shell = std::process::Command::new("sh");
    shell
        .arg("-c")
        .arg(command)
        .current_dir(&service.fixture.root)
        .env("PATH", path)
        .env("TSPARSE_SERVICE_DIR", &service.runtime)
        .env("TSPARSE_SERVICE_IDLE_SECS", support::service::IDLE_SECS)
        .stdin(std::process::Stdio::null());
    shell.output().unwrap()
}

/// The command a cut line prints after `see all with: `, without the
/// spillover alternative that may follow it.
fn printed_command(line: &str) -> &str {
    let (_, command) = line
        .split_once("see all with: ")
        .unwrap_or_else(|| panic!("no command: {line}"));
    command
        .strip_suffix(", or write them to a file with -o FILE")
        .unwrap_or(command)
}

/// `text` without its last line, which a cut line is.
fn before_last_line(text: &str) -> &str {
    text.trim_end_matches('\n').rsplit_once('\n').unwrap().0
}

fn utf8(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Each list just under, at and over its published default, in text and
/// JSON, through the service and loaded directly: nothing is cut under or
/// at the cap; over it the first items in the answer's order are shown,
/// `display` names the cut in the shared shape, text ends with the line
/// naming it and the command that shows the rest, and the outcome, the
/// counts and the exit code stay the whole answer's. Following the printed
/// command, or the document's `display.next.argv`, shows every item.
#[test]
fn each_list_is_cut_only_past_its_published_default_and_the_cut_names_the_rest() {
    let caps = [
        ("results", published("results")),
        ("unknowns", published("unknowns")),
        ("steps", published("steps")),
        ("candidates", published("candidates")),
    ];
    assert_eq!(
        caps,
        [
            ("results", 200),
            ("unknowns", 50),
            ("steps", 16),
            ("candidates", 50)
        ]
    );
    let cap = |list: &str| caps.iter().find(|(name, _)| *name == list).unwrap().1;
    let service = capped_service([
        &around(cap("results")),
        &around(cap("unknowns")),
        &around(cap("steps")),
        &around(cap("candidates")),
    ]);
    let (r, u, s) = (cap("results"), cap("unknowns"), cap("steps"));
    for list in [
        "results",
        "unknowns",
        "steps",
        "unknown steps",
        "candidates",
    ] {
        let bound = cap(list.strip_prefix("unknown ").unwrap_or(list));
        for n in around(bound) {
            let (name, direction) = capped_request(list, n);
            let request = ["--value-flow", "--name", &name, direction];
            let all = |json: bool| {
                let mut args = request.to_vec();
                if json {
                    args.push("--json");
                }
                service.both(&[&args[..], &["--limit", "all"]].concat())
            };
            let whole_document = all(true);
            let whole_text = all(false);
            let code = whole_document.status.code().unwrap();
            assert_eq!(whole_text.status.code(), Some(code), "{list} {n}");
            let whole: Value = serde_json::from_slice(&whole_document.stdout).unwrap();
            assert!(whole.get("display").is_none(), "{whole}");
            let whole_text = utf8(if list == "candidates" {
                &whole_text.stderr
            } else {
                &whole_text.stdout
            });
            assert!(!whole_text.contains('…'), "{whole_text}");
            // Each root fills its list to exactly `n`.
            let filled = match list {
                "results" => whole["results"].as_array().unwrap().len(),
                "unknowns" => whole["coverage"]["unknowns"].as_array().unwrap().len(),
                "steps" => whole["results"][0]["path"].as_array().unwrap().len(),
                "unknown steps" => whole["coverage"]["unknowns"][0]["path"]
                    .as_array()
                    .unwrap()
                    .len(),
                _ => whole["candidates"].as_array().unwrap().len(),
            };
            assert_eq!(filled, n, "{list}: {whole}");
            let capped_document = service.both(&[&request[..], &["--json"]].concat());
            let capped_text = service.both(&request);
            assert_eq!(capped_document.status.code(), Some(code), "{list} {n}");
            assert_eq!(capped_text.status.code(), Some(code), "{list} {n}");
            let capped: Value = serde_json::from_slice(&capped_document.stdout).unwrap();
            let capped_text = utf8(if list == "candidates" {
                assert!(capped_text.stdout.is_empty());
                &capped_text.stderr
            } else {
                assert!(capped_text.stderr.is_empty());
                &capped_text.stdout
            });
            if n <= bound {
                assert_eq!(capped, whole, "{list} {n}");
                assert_eq!(capped_text, whole_text, "{list} {n}");
                continue;
            }
            // Over the cap.
            let command = format!(
                "tsparse --value-flow --name {name} {direction} --project tsconfig.json --limit all"
            );
            let mut argv: Vec<&str> = command.split(' ').collect();
            // `--json` where the request gave it, before `--project`.
            argv.insert(5, "--json");
            let (expected, total, returned, cut_line) = match list {
                "candidates" => {
                    let mut expected = whole.clone();
                    expected["candidates"]
                        .as_array_mut()
                        .unwrap()
                        .truncate(bound);
                    (
                        expected,
                        n,
                        bound,
                        format!(
                            "… 1 more candidate; narrow with --name a.b or --at FILE:LINE:COLUMN, or see all with: {command}"
                        ),
                    )
                }
                _ => {
                    let expected = expected_cut(&whole, r, u, s);
                    let (total, returned, cut_line) = match list {
                        "results" => (n, bound, "… 1 more result".to_string()),
                        "unknowns" => (n, bound, "… 1 more unknown".to_string()),
                        _ => (
                            steps_of(&whole),
                            steps_of(&expected),
                            "… 1 more step across the paths shown".to_string(),
                        ),
                    };
                    (
                        expected,
                        total,
                        returned,
                        format!(
                            "{cut_line}; see all with: {command}, or write them to a file with -o FILE"
                        ),
                    )
                }
            };
            let named = if list == "unknown steps" {
                "steps"
            } else {
                list
            };
            let mut expected = expected;
            expected["display"] = json!({
                "truncated": true,
                "next": {"argv": argv},
                named: {"total": total, "returned": returned},
            });
            assert_eq!(capped, expected, "{list} {n}");
            // Text: the whole answer's header, the first items, an inline
            // mark on a cut path, and the cut's line last.
            assert_eq!(
                capped_text.lines().next(),
                whole_text.lines().next(),
                "{list} {n}"
            );
            assert_eq!(capped_text.lines().last(), Some(cut_line.as_str()));
            match list {
                "results" => {
                    assert_eq!(lines_starting(&capped_text, &["destination "]), bound);
                    assert!(
                        whole_text.starts_with(before_last_line(&capped_text)),
                        "{capped_text}"
                    );
                }
                "unknowns" => {
                    assert_eq!(lines_starting(&capped_text, &["unknown "]), bound);
                    assert!(
                        whole_text.starts_with(before_last_line(&capped_text)),
                        "{capped_text}"
                    );
                }
                "candidates" => {
                    assert_eq!(lines_starting(&capped_text, &["  app.ts:"]), bound);
                    assert!(whole_text.starts_with(before_last_line(&capped_text)));
                }
                _ => {
                    assert_eq!(
                        lines_starting(&capped_text, &["  via "]),
                        steps_of(&expected),
                        "{capped_text}"
                    );
                    assert_eq!(
                        capped_text
                            .lines()
                            .filter(|line| *line == "  … 1 more step")
                            .count(),
                        1,
                        "{capped_text}"
                    );
                }
            }
            // The printed command and the document's argv show every item.
            let followed = follow(&service, printed_command(&cut_line));
            assert_eq!(followed.status.code(), Some(code));
            let followed_text = utf8(if list == "candidates" {
                &followed.stderr
            } else {
                &followed.stdout
            });
            assert_eq!(followed_text, whole_text, "{list} {n}");
            let quoted: Vec<String> = argv.iter().map(|arg| format!("'{arg}'")).collect();
            let followed = follow(&service, &quoted.join(" "));
            assert_eq!(followed.status.code(), Some(code));
            assert_eq!(
                serde_json::from_slice::<Value>(&followed.stdout).unwrap(),
                whole,
                "{list} {n}"
            );
        }
    }
}

/// `--limit N` bounds each list at `N` in one answer, `--limit all` shows
/// every item, and so does `-o` without `--limit`; an explicit limit also
/// cuts what `-o` receives.
#[test]
fn limit_n_bounds_each_list_and_all_or_an_output_file_shows_every_item() {
    let service = capped_service([&[], &[9], &[9], &[]]);
    let whole = document(
        &service.both(&[
            "--value-flow",
            "--name",
            "t9_0",
            "--sinks",
            "--json",
            "--limit",
            "all",
        ]),
        1,
    );
    assert_eq!(whole["outcome"], "partial");
    assert_eq!(whole["results"].as_array().unwrap().len(), 8);
    assert_eq!(whole["coverage"]["unknowns"].as_array().unwrap().len(), 1);
    // Paths of 1 to 8 steps, and the unknown's of 9: 45 steps.
    assert_eq!(steps_of(&whole), 45);
    let capped = document(
        &service.both(&[
            "--value-flow",
            "--name",
            "t9_0",
            "--sinks",
            "--json",
            "--limit",
            "3",
        ]),
        1,
    );
    let mut expected = expected_cut(&whole, 3, 3, 3);
    expected["display"] = json!({
        "truncated": true,
        "next": {"argv": ["tsparse", "--value-flow", "--name", "t9_0", "--sinks", "--json", "--limit", "all", "--project", "tsconfig.json"]},
        "results": {"total": 8, "returned": 3},
        "steps": {"total": 15, "returned": 9},
    });
    assert_eq!(capped, expected);
    assert_eq!(
        capped["coverage"]["unknowns"][0]["omitted_steps"],
        json!(6),
        "{capped}"
    );
    // Steps are counted across the paths shown: 1 + 2 + 3 + 9 listed and
    // 1 + 2 + 3 + 3 shown.
    let text = service.both(&["--value-flow", "--name", "t9_0", "--sinks", "--limit", "3"]);
    assert_eq!(text.status.code(), Some(1));
    let text = utf8(&text.stdout);
    let tail: Vec<&str> = text.lines().rev().take(2).collect();
    assert_eq!(
        tail,
        [
            "… 5 more results; see all with: tsparse --value-flow --name t9_0 --sinks --limit all --project tsconfig.json, or write them to a file with -o FILE",
            "… 6 more steps across the paths shown; see all with: tsparse --value-flow --name t9_0 --sinks --limit all --project tsconfig.json, or write them to a file with -o FILE",
        ]
    );
    assert!(
        text.lines().any(|line| line == "  … 6 more steps"),
        "{text}"
    );
    assert_eq!(lines_starting(&text, &["destination "]), 3);
    assert_eq!(lines_starting(&text, &["unknown "]), 1);
    // The unknowns are cut by the same N.
    let unknowns = document(
        &service.both(&[
            "--value-flow",
            "--name",
            "u9",
            "--sinks",
            "--json",
            "--limit",
            "4",
        ]),
        1,
    );
    assert_eq!(
        unknowns["coverage"]["unknowns"].as_array().unwrap().len(),
        4
    );
    assert_eq!(
        unknowns["display"]["unknowns"],
        json!({"total": 9, "returned": 4})
    );
    // A limit at the list's size cuts nothing.
    let at = document(
        &service.both(&[
            "--value-flow",
            "--name",
            "u9",
            "--sinks",
            "--json",
            "--limit",
            "9",
        ]),
        1,
    );
    assert!(at.get("display").is_none(), "{at}");
    // `-o` without `--limit` is the spillover channel: nothing is cut. An
    // explicit limit cuts what it receives too.
    for (limit, shown) in [(None, 8), (Some("2"), 2)] {
        let mut args = vec![
            "--value-flow",
            "--name",
            "t9_0",
            "--sinks",
            "--json",
            "-o",
            "out.json",
        ];
        if let Some(limit) = limit {
            args.extend(["--limit", limit]);
        }
        let output = service.run(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
        let written: Value =
            serde_json::from_slice(&std::fs::read(service.fixture.path("out.json")).unwrap())
                .unwrap();
        assert_eq!(written["results"].as_array().unwrap().len(), shown);
        assert_eq!(
            written.get("display").is_some(),
            limit.is_some(),
            "{written}"
        );
    }
}

/// A `--limit` value that is not a positive number or `all` is a usage
/// error, as for every other operation: exit 2, a diagnostic in text and
/// a usage document with `--json`, never an answer or an output file.
#[test]
fn an_invalid_limit_is_a_usage_error() {
    let service = service();
    for value in ["0", "-1", "two", "", "ALL", "1.5", "+3"] {
        let args = [
            "--value-flow",
            "--name",
            "first",
            "--sources",
            "--limit",
            value,
        ];
        let output = service.run(&args);
        assert_eq!(output.status.code(), Some(2), "{value:?}");
        assert!(output.stdout.is_empty());
        assert_eq!(
            utf8(&output.stderr),
            format!("usage.invalid_value: --limit expects a positive number or all, got {value}\n"),
        );
        let output = service.run(&[&args[..], &["--json", "-o", "unused.json"]].concat());
        let failure = document(&output, 2);
        assert_eq!(failure["error"]["category"], "usage");
        assert_eq!(failure["error"]["code"], "usage.invalid_value", "{failure}");
        assert!(!service.fixture.path("unused.json").exists());
    }
}

/// Capping leaves the answer as it is: a partial answer exits 1 whether
/// it is cut or not, in text, JSON and `-o`, and its outcome, coverage
/// status and counts are the whole answer's; a complete answer that is cut
/// still exits 0.
#[test]
fn a_cut_answer_keeps_the_outcome_counts_and_exit_code_of_the_whole_answer() {
    let service = capped_service([&[5], &[5], &[5], &[]]);
    for (name, direction, code) in [
        ("u5", "--sinks", 1),
        ("t5_0", "--sinks", 1),
        ("r5", "--sinks", 0),
    ] {
        let request = ["--value-flow", "--name", name, direction];
        let whole = document(
            &service.both(&[&request[..], &["--json", "--limit", "all"]].concat()),
            code,
        );
        let whole_text = service.both(&[&request[..], &["--limit", "all"]].concat());
        let header = utf8(&whole_text.stdout).lines().next().unwrap().to_string();
        for limit in ["1", "2", "all"] {
            let limited = [&request[..], &["--limit", limit]].concat();
            let capped = document(&service.both(&[&limited[..], &["--json"]].concat()), code);
            assert_eq!(capped["outcome"], whole["outcome"]);
            assert_eq!(capped["coverage"]["status"], whole["coverage"]["status"]);
            assert_eq!(capped["root"], whole["root"]);
            assert_eq!(capped["selection"], whole["selection"]);
            assert_eq!(
                capped["coverage"]["universe"],
                whole["coverage"]["universe"]
            );
            if let Some(display) = capped.get("display") {
                for (list, items) in [
                    ("results", &whole["results"]),
                    ("unknowns", &whole["coverage"]["unknowns"]),
                ] {
                    if let Some(cut) = display.get(list) {
                        assert_eq!(cut["total"], items.as_array().unwrap().len());
                    }
                }
                if let Some(cut) = display.get("steps") {
                    // Listed across the paths shown.
                    let shown = expected_cut(
                        &whole,
                        capped["results"].as_array().unwrap().len(),
                        capped["coverage"]["unknowns"].as_array().unwrap().len(),
                        usize::MAX,
                    );
                    assert_eq!(cut["total"], steps_of(&shown));
                    assert_eq!(cut["returned"], steps_of(&capped));
                }
            } else {
                assert_eq!(limit, "all");
            }
            let text = service.both(&limited);
            assert_eq!(text.status.code(), Some(code));
            assert!(text.stderr.is_empty());
            assert_eq!(utf8(&text.stdout).lines().next(), Some(header.as_str()));
            let output = service.run(&[&limited[..], &["-o", "out.txt"]].concat());
            assert_eq!(output.status.code(), Some(code));
            assert!(output.stdout.is_empty() && output.stderr.is_empty());
            assert!(
                std::fs::read_to_string(service.fixture.path("out.txt"))
                    .unwrap()
                    .starts_with(&header)
            );
        }
    }
}

/// One `--limit N` answer that cuts all three lists: `m0` reaches five
/// aliases (paths of 1 to 5 steps) and four stores into an ambient object
/// (paths of 6). `--limit 3` shows three of each list, the steps of the
/// paths shown cut at 3, and both forms' continuations, `--limit 3` made
/// `--limit all`, show the whole answer.
#[test]
fn one_limit_cuts_results_unknowns_and_steps_together_and_the_continuation_shows_all() {
    let mut program = String::from("declare const sink: any;\nconst m0 = {tag: 0};\n");
    for i in 1..=5 {
        program.push_str(&format!("const m{i} = m{};\n", i - 1));
    }
    for key in ["a", "b", "c", "d"] {
        program.push_str(&format!("sink.{key} = m5;\n"));
    }
    let service = Service::modules(&[("app.ts", &program)]);
    let request = ["--value-flow", "--name", "m0", "--sinks"];
    let whole = document(
        &service.both(&[&request[..], &["--json", "--limit", "all"]].concat()),
        1,
    );
    assert_eq!(whole["results"].as_array().unwrap().len(), 5, "{whole}");
    assert_eq!(whole["coverage"]["unknowns"].as_array().unwrap().len(), 4);
    assert_eq!(steps_of(&whole), 1 + 2 + 3 + 4 + 5 + 4 * 6, "{whole}");
    let whole_text = utf8(
        &service
            .both(&[&request[..], &["--limit", "all"]].concat())
            .stdout,
    );
    let capped = document(
        &service.both(&[&request[..], &["--json", "--limit", "3"]].concat()),
        1,
    );
    let mut expected = expected_cut(&whole, 3, 3, 3);
    expected["display"] = json!({
        "truncated": true,
        "next": {"argv": ["tsparse", "--value-flow", "--name", "m0", "--sinks", "--json", "--limit", "all", "--project", "tsconfig.json"]},
        "results": {"total": 5, "returned": 3},
        "unknowns": {"total": 4, "returned": 3},
        // Listed across the paths shown: 1 + 2 + 3 and three of 6; shown:
        // 1 + 2 + 3 and three of 3.
        "steps": {"total": 24, "returned": 15},
    });
    assert_eq!(capped, expected);
    let text = service.both(&[&request[..], &["--limit", "3"]].concat());
    assert_eq!(text.status.code(), Some(1));
    let text = utf8(&text.stdout);
    let command = "tsparse --value-flow --name m0 --sinks --limit all --project tsconfig.json";
    let tail: Vec<String> = text.lines().rev().take(3).map(str::to_string).collect();
    assert_eq!(
        tail,
        [
            format!(
                "… 2 more results; see all with: {command}, or write them to a file with -o FILE"
            ),
            format!(
                "… 1 more unknown; see all with: {command}, or write them to a file with -o FILE"
            ),
            format!(
                "… 9 more steps across the paths shown; see all with: {command}, or write them to a file with -o FILE"
            ),
        ]
    );
    assert_eq!(
        text.lines()
            .filter(|line| *line == "  … 3 more steps")
            .count(),
        3,
        "{text}"
    );
    let followed = follow(&service, printed_command(&tail[0]));
    assert_eq!(followed.status.code(), Some(1));
    assert_eq!(utf8(&followed.stdout), whole_text);
    let quoted: Vec<String> = capped["display"]["next"]["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| format!("'{}'", arg.as_str().unwrap()))
        .collect();
    let followed = follow(&service, &quoted.join(" "));
    assert_eq!(followed.status.code(), Some(1));
    assert_eq!(
        serde_json::from_slice::<Value>(&followed.stdout).unwrap(),
        whole
    );
}

/// Every form of a value-flow answer is the same bytes through the service
/// as loaded with `--direct` (`Service::both` compares the exit code,
/// stdout and stderr byte for byte): text and JSON, each with the default
/// caps and with `--limit all`; from sinks with more results than their cap
/// and from sources with a path longer than its cap; a function's
/// `--returns`; a partial answer, exit 1, with more unknowns than their
/// cap; and two failures, an unsupported target and a name nothing
/// declares. One service answers them all from one generation.
#[test]
fn every_form_of_a_value_flow_answer_is_the_same_bytes_through_the_service_and_direct() {
    let [results, unknowns, steps] =
        ["results", "unknowns", "steps"].map(|list| published(list) + 1);
    let mut program = capped_program(&[results], &[unknowns], &[steps], &[]);
    let give = program.lines().count() + 1;
    program.push_str(&format!(
        "function give() {{ return r{results}; }}\nconst given = give();\ntype Shape = {{}};\n"
    ));
    let service = Service::modules(&[("app.ts", &program)]);
    let returns = format!("app.ts:{give}:10");
    let (sinks, sources, partial) = (
        format!("r{results}"),
        format!("s{steps}_{}", steps - 1),
        format!("u{unknowns}"),
    );
    // Each request, its exit code, the outcome its document names, and
    // whether the default caps cut it.
    let requests: [(Vec<&str>, i32, &str, bool); 6] = [
        (vec!["--name", &sinks, "--sinks"], 0, "complete", true),
        (vec!["--name", &sources, "--sources"], 0, "complete", true),
        (vec!["--name", &partial, "--sinks"], 1, "partial", true),
        (
            vec!["--at", &returns, "--returns", "--sources"],
            0,
            "complete",
            false,
        ),
        (vec!["--name", "Shape", "--sources"], 1, "error", false),
        (vec!["--name", "missing", "--sinks"], 1, "not_found", false),
    ];
    for (request, code, outcome, capped) in requests {
        for json in [false, true] {
            for all in [false, true] {
                let mut args = vec!["--value-flow"];
                args.extend(&request);
                if json {
                    args.push("--json");
                }
                if all {
                    args.extend(["--limit", "all"]);
                }
                let output = service.both(&args);
                assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
                let cut = capped && !all;
                if json {
                    let answer = document(&output, code);
                    assert_eq!(answer["outcome"], outcome, "{args:?}");
                    assert_eq!(answer.get("display").is_some(), cut, "{args:?}: {answer}");
                } else if outcome == "error" || outcome == "not_found" {
                    assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
                    assert!(!output.stderr.is_empty(), "{args:?}");
                } else {
                    assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
                    let text = utf8(&output.stdout);
                    let last = text.lines().last().unwrap();
                    assert_eq!(last.contains("see all with: "), cut, "{args:?}: {last}");
                }
            }
        }
    }
    assert_eq!(service.generation(), 1);
}

/// The origins a value-flow document lists, as `file:line:column`.
fn origins(answer: &Value) -> Vec<String> {
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|result| {
            let at = &result["location"];
            format!(
                "{}:{}:{}",
                at["file"].as_str().unwrap(),
                at["start"]["line"],
                at["start"]["column"]
            )
        })
        .collect()
}

/// Through one service: the origins of a parameter's values follow edits to
/// its callers. Removing the only call takes its object out of the answer,
/// which becomes partial, since the exported function is then called only
/// from outside the project; a new file that calls the function brings its
/// own object in and makes the answer complete again. After each edit the
/// served answer, in JSON and text, is the direct answer on the edited
/// project, and the service has published one more generation.
#[test]
fn a_served_answer_follows_edits_that_remove_and_add_a_caller() {
    let service = Service::modules(&[
        (
            "lib.ts",
            "export function keep(value: unknown) { return value; }\n",
        ),
        (
            "a.ts",
            "import {keep} from \"./lib\";\nconst first = {tag: \"first\"};\nkeep(first);\n",
        ),
    ]);
    let request = ["--value-flow", "--at", "lib.ts:1:22", "--sources"];
    let answer = |service: &Service, code: i32| {
        let text = service.both(&request);
        assert_eq!(text.status.code(), Some(code), "{text:?}");
        let json = service.both(&[&request[..], &["--json", "--limit", "all"]].concat());
        let json = document(&json, code);
        let unknowns: Vec<String> = json["coverage"]["unknowns"]
            .as_array()
            .unwrap()
            .iter()
            .map(|unknown| unknown["reason"].as_str().unwrap().to_owned())
            .collect();
        (origins(&json), unknowns, utf8(&text.stdout))
    };
    let (before, unknowns, text) = answer(&service, 0);
    assert_eq!(before, ["a.ts:2:15"], "{text}");
    assert_eq!(unknowns, Vec::<String>::new(), "{text}");
    assert!(text.contains("a.ts:2:15"), "{text}");
    assert_eq!(service.generation(), 1);

    std::fs::write(
        service.fixture.path("a.ts"),
        "import {keep} from \"./lib\";\nconst first = {tag: \"first\"};\nexport {};\n",
    )
    .unwrap();
    let (removed, unknowns, text) = answer(&service, 1);
    assert_eq!(removed, Vec::<String>::new(), "{text}");
    assert_eq!(unknowns, ["external_code"], "{text}");
    assert!(!text.contains("a.ts:2:15"), "{text}");
    assert_eq!(service.generation(), 2);

    std::fs::write(
        service.fixture.path("b.ts"),
        "import {keep} from \"./lib\";\nconst second = {tag: \"second\"};\nkeep(second);\n",
    )
    .unwrap();
    let (added, unknowns, text) = answer(&service, 0);
    assert_eq!(added, ["b.ts:2:16"], "{text}");
    assert_eq!(unknowns, Vec::<String>::new(), "{text}");
    assert!(text.contains("b.ts:2:16"), "{text}");
    assert_eq!(service.generation(), 3);
}
