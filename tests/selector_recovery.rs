//! Exact selectors and recovery in the real CLI, with and without a snapshot.
mod support;

use serde_json::{Value, json};
use std::process::{Command, Output};
use support::service::Service;

/// Blank lines that make a declaration too long for a show to print, so that
/// it is listed with the command that reads it.
fn long() -> String {
    "\n".repeat(100)
}

fn document(output: Output, code: i32) -> Value {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn local(service: &Service, args: &[&str]) -> Output {
    service.command().args(args).output().unwrap()
}

fn follow(service: &Service, argv: &Value, code: i32) -> Value {
    let words: Vec<_> = argv
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(words[0], "tsparse");
    let mut command = service.command();
    command.args(&words[1..]);
    if !words.contains(&"--json") {
        command.arg("--json");
    }
    document(command.output().unwrap(), code)
}

#[test]
fn thirteen_launch_sites_narrow_before_ambiguity_in_every_reader() {
    let mut source = String::from(
        "export function launch() { return 1; }\nrun(() => { function launch() {} });\n",
    );
    for i in 0..11 {
        source.push_str(&format!("const mock{i} = {{ launch() {{{}}} }};\n", long()));
    }
    let service = Service::new(&[("a.ts", &source), ("b.ts", "export const launch = 2;")]);
    let run = |args: &[&str]| {
        local(
            &service,
            &[&["--show", "--json", "--name", "launch", "a.ts"][..], args].concat(),
        )
    };
    assert_eq!(
        document(run(&[]), 1)["candidates"]
            .as_array()
            .unwrap()
            .len(),
        13
    );
    let filters = ["--kind", "function", "--top-level"];
    let hit = document(run(&filters), 0);
    assert_eq!(hit["source"], "export function launch() { return 1; }");
    assert_eq!(document(run(&["--top-level"]), 0), hit);
    assert_eq!(
        document(run(&["--kind", "class"]), 1)["outcome"],
        "not_found"
    );
    let project = |args: &[&str], code| {
        document(
            service.both(&[&["--show", "--json", "--name", "launch"][..], args].concat()),
            code,
        )
    };
    assert_eq!(project(&filters, 0)["source"], hit["source"]);
    assert_eq!(
        project(&["a.ts", "--top-level"], 0)["source"],
        hit["source"]
    );
    let both = project(&["--kind", "function"], 1);
    assert_eq!(both["query"], json!({"name":"launch","kind":"function"}));
    for (i, item) in both["candidates"].as_array().unwrap().iter().enumerate() {
        assert_eq!(item["anchor"]["line"], i + 1);
        assert_eq!(
            follow(&service, &item["next"]["argv"], 0)["declaration"]["anchor"],
            item["anchor"]
        );
    }
    assert_eq!(both["candidates"].as_array().unwrap().len(), 2);
    assert_eq!(
        project(&["--top-level"], 1)["candidates"][1]["file"],
        "b.ts"
    );
    let batch = json!({"selections":[{"file":"a.ts","name":"launch","kind":"function","top_level":true},
        {"file":"a.ts","name":"launch","kind":"method"},{"file":"a.ts","name":"mock0.launch","kind":"method","top_level":false}]});
    std::fs::write(service.fixture.path("reads.json"), batch.to_string()).unwrap();
    let reads = document(
        local(
            &service,
            &["--show-batch", "reads.json", "--json", "--limit", "1"],
        ),
        1,
    );
    assert_eq!(reads["results"][0]["source"], hit["source"]);
    let methods = follow(&service, &reads["results"][1]["display"]["next"]["argv"], 1);
    assert_eq!(methods["candidates"].as_array().unwrap().len(), 11);
    assert_eq!(reads["results"][2]["source"], "launch() {");
}

#[cfg(unix)]
#[test]
fn retries_reuse_the_service_for_the_original_project_spelling() {
    let source = format!(
        "function launch(): number;\nfunction launch() {{ return 1;{}}}\n",
        long()
    );
    let service = Service::new(&[("app.ts", &source)]);
    let spelling = "my dir/../tsconfig.json";
    std::fs::create_dir(service.fixture.path("my dir")).unwrap();
    let _link = service.stops(&service.fixture.root, spelling);
    let status = || {
        document(
            local(
                &service,
                &["--references-status", "--project", spelling, "--json"],
            ),
            0,
        )
    };
    for (flag, value, list) in [
        ("--name", "launch", "candidates"),
        ("--at", "app.ts:2:28", "suggestions"),
    ] {
        let args = ["--show", "--project", spelling, flag, value, "--json"];
        let doc = document(local(&service, &args), 1);
        let pid = status()["pid"].as_u64().unwrap();
        let item = &doc[list][0];
        let next = &item["next"]["argv"];
        let found = follow(&service, next, 0);
        assert_eq!(found["declaration"]["anchor"], item["anchor"]);
        assert_eq!(
            service.status()["running"],
            false,
            "retry started another service"
        );
        assert_eq!(status()["pid"], pid);
        assert_eq!(next[3], spelling);
        let text = String::from_utf8(local(&service, &args[..5]).stderr).unwrap();
        assert!(
            text.contains("--project 'my dir/../tsconfig.json' --at"),
            "{text}"
        );
    }
}

#[test]
fn retries_quote_paths_and_reselect_only_the_suggested_site() {
    let file = "it's $here; x.ts";
    let blank = long();
    let source = format!(
        "it('walks', () => {{{blank}  run();\n}});\n\nfunction launch(): void;\nfunction launch() {{{blank}}}\n"
    );
    let service = Service::new(&[(file, &source)]);
    for (flag, value, list, count) in [
        ("--at", "1:17", "suggestions", 2),
        ("--name", "launch", "candidates", 2),
    ] {
        let args = ["--show", flag, value, file];
        let output = local(&service, &args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let text = String::from_utf8(output.stderr).unwrap();
        let args = [&args[..], &["--json"]].concat();
        let doc = document(local(&service, &args), 1);
        let items = doc[list].as_array().unwrap();
        assert_eq!(items.len(), count);
        let project = document(service.both(&args), 1);
        let commands: Vec<_> = text
            .lines()
            .filter_map(|line| line.split_once("tsparse --show ").map(|pair| pair.1))
            .collect();
        assert_eq!(commands.len(), count, "{text}");
        for (i, item) in items.iter().enumerate() {
            let hit = follow(&service, &item["next"]["argv"], 0);
            assert_eq!(hit["declaration"]["anchor"], item["anchor"]);
            assert_eq!(hit["declaration"]["kind"], item["kind"]);
            assert_eq!(
                follow(&service, &project[list][i]["next"]["argv"], 0)["source"],
                hit["source"]
            );
            let shell = Command::new("sh")
                .current_dir(&service.fixture.root)
                .args([
                    "-c",
                    &format!("exec \"$1\" --show {} --json", commands[i]),
                    "sh",
                    env!("CARGO_BIN_EXE_tsparse"),
                ])
                .output()
                .unwrap();
            assert_eq!(document(shell, 0), hit);
        }
        if flag == "--at" {
            assert_eq!(items[0]["kind"], "statement");
            assert_eq!(items[1]["anchor"], json!({"line":1,"column":13}));
        }
    }
    let at = |position, code| {
        document(
            local(&service, &["--show", "--at", position, file, "--json"]),
            code,
        )
    };
    assert_eq!(at("103:1", 1)["suggestions"][0]["anchor"]["line"], 104);
    assert_eq!(at("1:90", 2)["error"]["kind"], "InvalidPosition");
}

#[test]
fn specifiers_decode_the_module_and_distinguish_local_exports() {
    let service = Service::new(&[
        (
            "a.ts",
            r#"import { item } from "./\u006cib";
export { item };"#,
        ),
        ("barrel.ts", "export { item } from './lib';"),
        ("lib.ts", "export const item=1;"),
    ]);
    let args = ["--show", "--name", "item", "a.ts"];
    let request = [&args[..], &["--json"]].concat();
    for output in [local(&service, &request), service.both(&request)] {
        let doc = document(output, 1);
        let items = &doc["specifiers"];
        assert_eq!(items[0]["module"], "./lib");
        assert!(items[1].get("module").is_none());
        assert_eq!(items.as_array().unwrap().len(), 2);
    }
    let text = String::from_utf8(local(&service, &args).stderr).unwrap();
    assert!(text.contains("imported from \"./lib\""), "{text}");
    assert!(text.contains("exported locally at"), "{text}");
    let barrel = ["--show", "--name", "item", "barrel.ts"];
    let result = document(service.both(&[&barrel[..], &["--json"]].concat()), 1);
    assert_eq!(result["specifiers"][0]["module"], "./lib");
    let text = String::from_utf8(local(&service, &barrel).stderr).unwrap();
    assert!(text.contains("re-exported from \"./lib\""), "{text}");
}

#[test]
fn nested_paths_survive_line_shifts_and_mix_with_other_batch_selectors() {
    let file = "suite.test.ts";
    let source = r#"describe('a.b / >', () => {
  beforeEach(() => {});
  it("it's \"x\"", () => {
    work();
  });
  it(title, fn);
  it(title, fn);
  test(`a
b`, fn);
  test(`ab`, fn);
});
"#;
    let service = Service::new(&[(file, source)]);
    std::fs::write(service.fixture.path("tsconfig.json"), "{").unwrap();
    let outline = document(local(&service, &["--test-outline", file, "--json"]), 0);
    let children = &outline["entries"][0]["children"];
    let path = &children[1]["test_path"];
    assert_eq!(*path, json!(["describe 'a.b / >'", r#"it "it's \"x\"""#]));
    assert_eq!(children[0]["test_path"][1], "beforeEach");
    assert_ne!(children[4]["test_path"], children[5]["test_path"]);
    let text = String::from_utf8(local(&service, &["--test-outline", file]).stdout).unwrap();
    let suffix = text
        .lines()
        .find(|line| line.contains("3:3 it "))
        .unwrap()
        .split_once("  --test-path ")
        .unwrap()
        .1;
    std::fs::write(
        service.fixture.path(file),
        format!("const named = 1;\n\n{source}"),
    )
    .unwrap();
    let shown = document(
        local(
            &service,
            &["--show", file, "--test-path", &path.to_string(), "--json"],
        ),
        0,
    );
    let copied = Command::new("sh")
        .current_dir(&service.fixture.root)
        .args([
            "-c",
            &format!(r#"exec "$1" --show "$2" --test-path {suffix} --json"#),
            "sh",
            env!("CARGO_BIN_EXE_tsparse"),
            file,
        ])
        .output()
        .unwrap();
    assert_eq!(document(copied, 0), shown);
    assert_eq!(shown["declaration"]["kind"], "statement");
    assert_eq!(shown["declaration"]["anchor"]["line"], 5);
    let excerpt = document(
        local(
            &service,
            &[
                "--show",
                file,
                "--test-path",
                &path.to_string(),
                "--match",
                "work",
                "--context",
                "0",
                "--json",
            ],
        ),
        0,
    );
    assert_eq!(
        excerpt["spans"],
        json!([{"start":6, "end":6, "source":"    work();"}])
    );
    let batch = json!({"selections":[
        {"file":file,"name":"named"},{"file":file,"test_path":path},{"at":"suite.test.ts:4:3"},
        {"file":file,"test_path":children[2]["test_path"]},{"file":file,"test_path":["it title"]},
        {"file":file,"test_path":children[0]["test_path"]},{"file":file,"test_path":children[4]["test_path"]}
    ]});
    std::fs::write(service.fixture.path("reads.json"), batch.to_string()).unwrap();
    let doc = document(
        local(
            &service,
            &["--show-batch", "reads.json", "--json", "--limit", "1"],
        ),
        1,
    );
    assert_eq!(doc["found"], 5);
    let results = &doc["results"];
    assert_eq!(results[0]["source"], "const named = 1;");
    assert_eq!(
        follow(&service, &results[1]["display"]["next"]["argv"], 0)["source"],
        shown["source"]
    );
    assert_eq!(results[2]["source"], results[5]["source"]);
    let repeated = &results[3];
    assert_eq!(repeated["outcome"], "ambiguous");
    assert_eq!(repeated["candidates"].as_array().unwrap().len(), 2);
    for (index, item) in repeated["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(
            follow(&service, &item["next"]["argv"], 0)["declaration"]["anchor"]["line"],
            8 + index
        );
    }
    assert_eq!(results[4]["outcome"], "not_found");
    assert_eq!(results[6]["source"], "test(`a");
    std::fs::write(
        service.fixture.path("reads.json"),
        json!({"selections":[{"at":"suite.test.ts:6:9"}]}).to_string(),
    )
    .unwrap();
    let args = ["--show-batch", "reads.json", "--json"];
    let doc = document(local(&service, &args), 1);
    let suggestion = &doc["results"][0]["suggestions"][0];
    assert_eq!(
        follow(&service, &suggestion["next"]["argv"], 0)["source"],
        "work();"
    );
    let text = local(&service, &args[..2]);
    assert_eq!(text.status.code(), Some(1));
    assert!(
        String::from_utf8(text.stdout)
            .unwrap()
            .contains("suite.test.ts:6:5 statement")
    );
    assert!(!service.runtime.exists());
}

#[test]
fn read_only_filters_never_relax_edits_or_invalid_requests() {
    let file = "app.ts";
    let source = "function launch() {}\nrun(() => { function launch() {} });";
    let service = Service::new(&[(file, source), ("body.ts", "{}")]);
    for args in [
        &["--show", "--at", "1:10", "--top-level", file][..],
        &["--show", "--name", "launch", "--kind", "Function", file],
        &["--show", "--name", "launch", "--kind", "statement", file],
        &["--show", "--test-path", "[]", file],
        &["--show", "--test-path", "[1]", file],
        &[
            "--show",
            "--test-path",
            "[\"it\"]",
            "--name",
            "launch",
            file,
        ],
        &[
            "--show",
            "--test-path",
            "[\"it\"]",
            "--project",
            "tsconfig.json",
            file,
        ],
        &[
            "--references",
            "--project",
            "tsconfig.json",
            "--name",
            "launch",
            "--kind",
            "function",
        ],
        &[
            "--replace-body",
            "--name",
            "launch",
            "--top-level",
            "--from",
            "body.ts",
            file,
        ],
        &[
            "--insert-after",
            "--test-path",
            "[\"it\"]",
            "--from",
            "body.ts",
            file,
        ],
    ] {
        let error = document(local(&service, &[args, &["--json"]].concat()), 2);
        assert_eq!(error["error"]["category"], "usage", "{args:?}");
    }
    assert!(!service.runtime.exists());
    let edit = [
        "--replace-body",
        "--name",
        "launch",
        file,
        "--from",
        "body.ts",
        "--plan",
        "plan.json",
        "--json",
    ];
    for output in [local(&service, &edit), service.both(&edit)] {
        let answer = document(output, 1);
        assert_eq!(answer["outcome"], "ambiguous");
        assert_eq!(answer["effect"], "none");
        assert!(answer["candidates"][0].get("next").is_none());
    }
    assert!(!service.fixture.path("plan.json").exists());
    assert_eq!(
        std::fs::read_to_string(service.fixture.path(file)).unwrap(),
        source
    );
    for request in [
        r#"{"file":"app.ts","test_path":[]}"#,
        r#"{"file":"app.ts","test_path":["a",false]}"#,
        r#"{"file":"app.ts","test_path":["it"],"test_path":["it"]}"#,
        r#"{"file":"app.ts","test_path":["it"],"name":"launch"}"#,
        r#"{"file":"app.ts","top_level":true,"at":"1:1"}"#,
        r#"{"file":"app.ts","name":"launch","kind":"Function"}"#,
        r#"{"file":"app.ts","name":"launch","top_level":"true"}"#,
    ] {
        std::fs::write(
            service.fixture.path("reads.json"),
            format!(r#"{{"selections":[{request}]}}"#),
        )
        .unwrap();
        let error = document(
            local(&service, &["--show-batch", "reads.json", "--json"]),
            2,
        );
        assert_eq!(error["error"]["code"], "input.batch", "{request}");
    }
    let miss = local(
        &service,
        &[
            "--show",
            "--name",
            "launch",
            "--kind",
            "method",
            "--top-level",
            file,
        ],
    );
    assert_eq!(miss.status.code(), Some(1));
    assert!(
        String::from_utf8(miss.stderr)
            .unwrap()
            .contains("--kind method --top-level")
    );
}

#[test]
fn unusable_module_names_fail_only_the_affected_read() {
    let service = Service::new(&[(
        "app.ts",
        r#"import bad from "\uD800"; import ok from "\uFFFD"; export const good = 1;"#,
    )]);
    let batch = json!({"selections":[{"file":"app.ts","name":"bad"},{"file":"app.ts","name":"ok"},{"file":"app.ts","name":"good"}]});
    std::fs::write(service.fixture.path("reads.json"), batch.to_string()).unwrap();
    let doc = document(
        local(&service, &["--show-batch", "reads.json", "--json"]),
        1,
    );
    assert_eq!(doc["results"][0]["error"]["kind"], "Unsupported");
    assert_eq!(doc["results"][1]["specifiers"][0]["module"], "�");
    assert_eq!(doc["results"][2]["outcome"], "found");
}

#[test]
fn paths_match_the_whole_ancestry_and_preserve_repeated_hooks() {
    let file = "hooks.ts";
    let service = Service::new(&[(
        file,
        "describe(a, () => { describe(b, () => { beforeEach(f); beforeEach(g); }); });\ndescribe(c, () => { describe(b, () => { beforeEach(h); }); });",
    )]);
    let outline = document(local(&service, &["--test-outline", file, "--json"]), 0);
    let read = |index: usize, code| {
        let path = &outline["entries"][index]["children"][0]["children"][0]["test_path"];
        document(
            local(
                &service,
                &["--show", file, "--test-path", &path.to_string(), "--json"],
            ),
            code,
        )
    };
    let repeated = read(0, 1);
    let candidates = repeated["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(
        follow(&service, &candidates[0]["next"]["argv"], 0)["source"],
        "beforeEach(f);"
    );
    assert_eq!(
        follow(&service, &candidates[1]["next"]["argv"], 0)["source"],
        "beforeEach(g);"
    );
    assert_eq!(read(1, 0)["source"], "beforeEach(h);");
}
