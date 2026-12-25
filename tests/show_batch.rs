//! End-to-end contract for reading several declarations in one invocation.
mod support;

use serde_json::{Value, json};
use std::process::{Command, Output, Stdio};
use support::Fixture;

const HOST: &str = "\
export class Host {
  run() { return 42; }
}
function load(s: string): void;
function load(s: unknown) {}
";

const MIXED: &str = r#"{"selections":[
    {"file":"host.ts","name":"Host.run"},
    {"file":"host.ts","name":"missing"},
    {"file":"host.ts","name":"load"},
    {"at":"other.ts:2:14"}
]}"#;

fn fixture() -> Fixture {
    Fixture::new(&[
        ("host.ts", HOST),
        ("other.ts", "// second file\nexport const result = 7;\n"),
        ("reads.json", MIXED),
    ])
}

fn command(fixture: &Fixture) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
    command
        .current_dir(&fixture.root)
        .env("TSPARSE_SERVICE_DIR", fixture.path("services"))
        .stdin(Stdio::null());
    command
}

fn result(output: Output, code: i32) -> String {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn misses_and_ambiguities_survive_between_excerpts_and_fail_the_batch() {
    let fixture = fixture();
    let run = |args: &[&str]| {
        result(
            command(&fixture)
                .args(["--show-batch", "reads.json"])
                .args(args)
                .output()
                .unwrap(),
            1,
        )
    };
    let text = run(&[]);
    let mut rest = text.as_str();
    for part in [
        "2 | run() { return 42; }",
        "no declaration matches `missing`",
        "`load` matches 2 declarations",
        "host.ts:4:10",
        "host.ts:5:10",
        "2 | export const result = 7;",
    ] {
        rest = rest
            .split_once(part)
            .unwrap_or_else(|| panic!("missing {part} in {text}"))
            .1;
    }
    let doc: Value = serde_json::from_str(&run(&["--json"])).unwrap();
    assert_eq!(doc["operation"], "show-batch");
    assert_eq!(doc["outcome"], "partial");
    let results = doc["results"].as_array().unwrap();
    assert_eq!(results.len(), 4);
    for (item, outcome) in results
        .iter()
        .zip(["found", "not_found", "ambiguous", "found"])
    {
        assert_eq!(item["outcome"], outcome);
    }
    assert_eq!(results[0]["source"], "run() { return 42; }");
    assert_eq!(results[1]["query"], json!({"name":"missing"}));
    assert_eq!(results[2]["candidates"].as_array().unwrap().len(), 2);
    assert_eq!(results[3]["source"], "export const result = 7;");
    assert!(!fixture.path("services").exists());
}

fn piped(fixture: &Fixture, args: &[&str], input: &str) -> Output {
    use std::io::Write as _;
    let mut child = command(fixture)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn batch(fixture: &Fixture, request: &str, code: i32) -> Value {
    let output = piped(fixture, &["--show-batch", "-", "--json"], request);
    serde_json::from_str(&result(output, code)).unwrap()
}

/// A pipe has no second copy of the source. Reading it again would see
/// EOF, even if the repeated path is spelled differently.
#[cfg(unix)]
#[test]
fn nonadjacent_selections_and_duplicates_read_one_copy_of_the_file() {
    let fixture = fixture();
    std::os::unix::fs::symlink("/dev/stdin", fixture.path("once.ts")).unwrap();
    let request = json!({"selections": [
        {"name":"Host.run","file":"once.ts"},
        {"name":"result","file":"other.ts"},
        {"at":"4:10","file":"./once.ts"},
        {"name":"Host.run","file":fixture.path("once.ts")}
    ]});
    std::fs::write(fixture.path("reads.json"), request.to_string()).unwrap();
    let output = piped(
        &fixture,
        &["--show-batch", "reads.json", "--json", "--pretty"],
        HOST,
    );
    let doc: Value = serde_json::from_str(&result(output, 0)).unwrap();
    assert_eq!(doc["outcome"], "ok");
    assert_eq!(doc["found"], 4);
    let results = &doc["results"];
    assert_eq!(results[0], results[3]);
    assert_eq!(results[1]["source"], "export const result = 7;");
    assert_eq!(results[2]["source"], "function load(s: string): void;");
    assert_eq!(results[2]["query"], json!({"at":{"line":4,"column":10}}));
}

#[test]
fn a_file_failure_affects_its_selections_only_and_a_bad_position_only_itself() {
    let fixture = fixture();
    std::fs::write(fixture.path("broken.ts"), "const = 1;").unwrap();
    let request = r#"{"selections":[
        {"file":"missing.ts","name":"first"},
        {"at":"host.ts:99:1"},
        {"file":"broken.ts","name":"load"},
        {"at":"missing.ts:1:2"},
        {"file":"reads.json","name":"data"},
        {"file":"host.ts","at":"6:1"},
        {"file":"host.ts","name":"Host.run"}
    ]}"#;
    let doc = batch(&fixture, request, 2);
    assert_eq!(doc["outcome"], "partial");
    assert_eq!(doc["found"], 1);
    let results = doc["results"].as_array().unwrap();
    assert_eq!(results.len(), 7);
    for (item, kind) in results
        .iter()
        .zip(["Io", "InvalidPosition", "Syntax", "Io", "Unsupported"])
    {
        assert_eq!(item["outcome"], "error");
        assert_eq!(item["error"]["kind"], kind);
    }
    assert_eq!(results[0]["query"], json!({"name":"first"}));
    assert_eq!(results[3]["query"], json!({"at":{"line":1,"column":2}}));
    assert_eq!(results[5]["outcome"], "not_found");
    assert_eq!(results[6]["source"], "run() { return 42; }");
    let output = piped(&fixture, &["--show-batch", "-", "-o", "out.txt"], request);
    assert!(result(output, 2).is_empty());
    let text = std::fs::read_to_string(fixture.path("out.txt")).unwrap();
    assert!(text.starts_with("1 of 7 selections found"));
    assert!(text.contains("missing.ts"));
    assert!(text.contains("2 | run() { return 42; }"));
}

#[test]
fn all_misses_keep_import_hints_and_test_positions_read_statements() {
    let fixture = Fixture::new(&[(
        "suite.test.ts",
        "import { it } from 'vitest';\nit('works', () => {});\n",
    )]);
    let miss = r#"{"selections":[{"file":"suite.test.ts","name":"it"}]}"#;
    let doc = batch(&fixture, miss, 1);
    assert_eq!(doc["found"], 0);
    assert_eq!(doc["results"][0]["specifiers"][0]["kind"], "import");
    let output = piped(&fixture, &["--show-batch", "-"], miss);
    assert!(result(output, 1).contains("--definition --project TSCONFIG --at"));
    let doc = batch(
        &fixture,
        r#"{"selections":[{"at":"suite.test.ts:2:1"}]}"#,
        0,
    );
    assert_eq!(doc["results"][0]["source"], "it('works', () => {});");
}

#[test]
fn stdin_limits_cut_individual_results_and_the_recovery_commands_run_without_stdin() {
    let fixture = fixture();
    // Too long to print, so that the candidates are listed.
    let load = format!("function load() {{\n{}}}\n", "  work();\n".repeat(49));
    std::fs::write(fixture.path("long.ts"), load.repeat(2)).unwrap();
    let request = r#"{"selections":[{"at":"host.ts:1:14"},{"name":"load","file":"long.ts"}]}"#;
    let output = piped(
        &fixture,
        &["--show-batch", "-", "--limit", "1", "--json"],
        request,
    );
    let doc: Value = serde_json::from_str(&result(output, 1)).unwrap();
    let items = &doc["results"];
    assert_eq!(items[0]["source"], "export class Host {");
    assert_eq!(
        items[0]["display"]["lines"],
        json!({"returned":1,"total":3})
    );
    assert_eq!(
        items[1]["display"]["candidates"],
        json!({"returned":1,"total":2})
    );
    for (i, code) in [(0, 0), (1, 1)] {
        let argv = items[i]["display"]["next"]["argv"].as_array().unwrap();
        assert_eq!(argv[1], "--show");
        let out = command(&fixture)
            .args(argv[1..].iter().map(|word| word.as_str().unwrap()))
            .output()
            .unwrap();
        let full: Value = serde_json::from_str(&result(out, code)).unwrap();
        assert!(full.get("display").is_none());
        if i == 0 {
            assert_eq!(
                full["source"],
                "export class Host {\n  run() { return 42; }\n}"
            );
        } else {
            assert_eq!(full["candidates"].as_array().unwrap().len(), 2);
        }
    }
}

#[test]
fn invalid_requests_list_every_issue_before_selecting_any_source() {
    let fixture = fixture();
    let request = r#"{"selections":[
        {"file":"absent.ts","name":"valid"},
        {"name":"needsFile"},
        {"file":"a.ts","at":"a.ts:1:1"},
        {"file":"a.ts","name":"a","name":"b","extra":false},
        {"file":"a.ts","at":"0:1"},
        {"name":"x","at":"1:2","file":"a.ts"},
        {"at":"1:2"}, 3
    ]}"#;
    let doc = batch(&fixture, request, 2);
    assert_eq!(doc["outcome"], "error");
    assert!(doc.get("results").is_none());
    let error = &doc["error"];
    assert_eq!(error["code"], "input.batch");
    assert_eq!(
        error["next"]["argv"],
        json!(["tsparse", "--show-batch", "--help"])
    );
    let paths = error["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["path"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        [
            "selections[1].file",
            "selections[2].file",
            "selections[3].name",
            "selections[3].extra",
            "selections[4].at",
            "selections[5]",
            "selections[6].at",
            "selections[7]"
        ]
    );
    for invalid in [
        "{",
        "{}",
        r#"{"selections":[]}"#,
        r#"{"selections":[{"at":"-:2:3"}]}"#,
    ] {
        assert_eq!(batch(&fixture, invalid, 2)["error"]["code"], "input.batch");
    }
    let output = command(&fixture)
        .args(["--show-batch", "absent.json", "--json"])
        .output()
        .unwrap();
    let doc: Value = serde_json::from_str(&result(output, 2)).unwrap();
    assert_eq!(doc["error"]["code"], "input.read");
    let output = command(&fixture)
        .args(["--show-batch", "--help"])
        .output()
        .unwrap();
    assert!(result(output, 0).contains(r#"{"selections":["#));
}

#[test]
fn grouping_paths_keeps_the_trailing_separator_that_changes_file_classification() {
    let fixture = fixture();
    let doc = batch(
        &fixture,
        r#"{"selections":[
        {"file":"host.ts","name":"Host.run"},
        {"file":"host.ts/","name":"Host.run"}
    ]}"#,
        1,
    );
    assert_eq!(doc["results"][0]["outcome"], "found");
    assert_eq!(doc["results"][1]["error"]["kind"], "Unsupported");
}
