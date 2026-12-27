//! The name problems that an edit with `--project` makes (`docs/editing.md`,
//! "New name problems"): those that the check of `--check --project` finds with
//! the proposed text and not without it. Every expected problem is what
//! TypeScript 7.0.2 reports once the edit is made.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::process::Output;
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{"compilerOptions":{"target":"es2022","lib":["es2022"],
"module":"esnext","moduleResolution":"bundler","strict":true,"noEmit":true,
"noUnusedLocals":true,"types":[],"isolatedModules":true,"skipLibCheck":true},
"include":["src"]}"#;

const TYPES: &str = "export interface Job { id: string }
export interface Log { line: string }
export function read(): string { return \"\"; }
";

const HOST: &str = "import type { Job } from \"./types\";

export function launch(job: Job): string {
  return job.id;
}

export function stop(): void {}
";

const APP: &str = "import { launch } from \"./index\";
export const a = launch({ id: \"1\" });
";

fn project(files: &[(&str, &str)]) -> Fixture {
    let mut all = vec![
        ("tsconfig.json", CONFIG),
        ("src/types.ts", TYPES),
        ("src/host.ts", HOST),
        ("src/index.ts", "export { launch } from \"./host\";\n"),
        ("src/app.ts", APP),
    ];
    all.extend(files);
    Fixture::new(&all)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// `edits` as one batch in the project, with the `more` arguments.
fn batch(service: &Service, edits: Value, more: &[&str]) -> Output {
    let file = service.fixture.path("edits.json");
    fs::write(file, json!({ "edits": edits }).to_string()).unwrap();
    service.run(&[&["--edit-batch", "edits.json"], more].concat())
}

const VALIDATED: &str = "validated: syntax, edit boundaries and names; not type-checked\n";

/// The lines that a preview of `edits` prints of names, which are those between
/// the last edit's line and the line of what was validated.
fn names(service: &Service, edits: Value) -> String {
    let count = edits.as_array().unwrap().len();
    let output = batch(service, edits, &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(text(&output.stderr), "");
    let printed = text(&output.stdout);
    let (before, _) = printed
        .split_once(VALIDATED)
        .unwrap_or_else(|| panic!("{printed}"));
    let lines = before.lines().skip(count).map(|line| format!("{line}\n"));
    lines.collect()
}

fn body(file: &str, name: &str, body: &str) -> Value {
    json!({"operation": "replace_body", "file": file, "name": name, "fragment": body})
}

fn declaration(file: &str, name: &str, text: &str) -> Value {
    json!({"operation": "replace_declaration", "file": file, "name": name, "fragment": text})
}

fn after(file: &str, name: &str, text: &str) -> Value {
    json!({"operation": "insert_after", "file": file, "name": name, "fragment": text})
}

fn import(operation: &str, file: &str, text: &str) -> Value {
    json!({"operation": operation, "file": file, "fragment": text})
}

/// The rows are those of `--check --project`, at their places in the proposed
/// text, and the edit is previewed as it was.
#[test]
fn an_edit_prints_the_names_that_it_leaves_unresolved() {
    let service = Service::of(project(&[]));
    let fragment = service.fixture.path("body.ts");
    fs::write(
        &fragment,
        "{\n  const log: Log = { line: \"\" };\n  const other: Log = log;\n  retry(other);\n}\n",
    )
    .unwrap();
    let args = ["--replace-body", "--name", "stop", "--from", "body.ts"];
    let output = service.both(&args);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(text(&output.stderr), "");
    let printed = text(&output.stdout);
    let expected = format!(
        "new name problems: 2
src/host.ts:8:14 unresolved_name Log; exported by src/types.ts:2:18; 2 places
src/host.ts:10:3 unresolved_name retry
{VALIDATED}--- src/host.ts
"
    );
    assert!(printed.contains(&expected), "{printed}");
    assert_eq!(
        fs::read_to_string(service.fixture.path("src/host.ts")).unwrap(),
        HOST
    );
}

#[test]
fn an_import_that_an_edit_leaves_over_is_new() {
    let service = Service::of(project(&[]));
    let launch = declaration(
        "src/host.ts",
        "launch",
        "export function launch(id: { id: string }): string { return id.id; }",
    );
    assert_eq!(
        names(&service, json!([launch])),
        "new name problems: 1\nsrc/host.ts:1:15 unused_import Job from \"./types\"\n"
    );
    let gone = import(
        "remove_import",
        "src/host.ts",
        "import type { Job } from './types';",
    );
    assert_eq!(names(&service, json!([launch, gone])), "");
}

#[test]
fn a_use_with_its_import_in_one_batch_is_no_problem() {
    let service = Service::of(project(&[]));
    let stop = body("src/host.ts", "stop", "{ read(); }");
    let read = import(
        "add_import",
        "src/host.ts",
        "import { read } from \"./types\";",
    );
    assert_eq!(names(&service, json!([stop, read])), "");
    assert_eq!(
        names(&service, json!([stop])),
        "new name problems: 1
src/host.ts:7:32 unresolved_name read; exported by src/types.ts:3:17
"
    );
}

/// The row is at the file that imports the name, which the edit does not
/// change.
#[test]
fn an_export_that_an_edit_removes_is_missed_where_it_is_imported() {
    let service = Service::of(project(&[]));
    let launch = declaration(
        "src/host.ts",
        "launch",
        "function launch(job: Job): string { return job.id; }",
    );
    assert_eq!(
        names(&service, json!([launch])),
        "new name problems: 1
src/index.ts:1:10 not_exported launch from \"./host\"; declared there without export
"
    );
}

/// A script's declarations are for every file, until an edit makes a module of
/// it.
#[test]
fn a_global_that_an_edit_takes_away_is_missed_in_every_file() {
    let service = Service::of(project(&[
        ("src/global.ts", "const version = \"1\";\n"),
        ("src/uses.ts", "export const a = version;\n"),
    ]));
    assert_eq!(
        names(
            &service,
            json!([after("src/global.ts", "version", "export {};")])
        ),
        "new name problems: 1\nsrc/uses.ts:1:18 unresolved_name version\n"
    );
}

#[test]
fn what_a_move_or_a_rename_repoints_is_no_problem() {
    let service = Service::of(project(&[("src/to.ts", "export const to = 1;\n")]));
    let moved = json!([{"operation": "move_declaration", "file": "src/types.ts",
        "name": "read", "to": "src/to.ts"}]);
    let output = batch(&service, moved, &["--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["nameProblems"], json!([]));
    assert_eq!(document["notJudged"], json!({ "names": 0, "modules": [] }));
    let renamed = json!([{"operation": "rename_symbol", "file": "src/host.ts",
        "name": "launch", "to": "start"}]);
    let output = batch(&service, renamed, &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let printed = text(&output.stdout);
    assert!(printed.contains(VALIDATED), "{printed}");
    assert!(!printed.contains("new name"), "{printed}");
}

/// Problems that were there before are none of the edit's, also where it moves
/// their lines; of one more of the same name, that one is new.
#[test]
fn a_problem_that_was_there_before_is_not_new() {
    let service = Service::of(project(&[(
        "src/broken.ts",
        "import { Job, Log } from \"./types\";
export const first = nowhere;
export const second = nowhere;
",
    )]));
    let between = |text: &str| json!([after("src/broken.ts", "first", text)]);
    assert_eq!(
        names(
            &service,
            between("export const x = 1;\nexport const y = 2;")
        ),
        ""
    );
    assert_eq!(
        names(&service, between("export const x = nowhere;")),
        "new name problems: 1\nsrc/broken.ts:3:18 unresolved_name nowhere\n"
    );
    // Of an import statement that nothing used one name is used, and the
    // other stays what it was.
    assert_eq!(
        names(&service, between("export const x: Job = { id: \"\" };")),
        ""
    );
}

#[test]
fn a_name_that_an_edit_puts_behind_a_missing_module_is_not_judged() {
    let service = Service::of(project(&[]));
    let edits = json!([
        import(
            "add_import",
            "src/host.ts",
            "import { draft } from \"./draft\";"
        ),
        body("src/host.ts", "stop", "{ draft(); }"),
    ]);
    assert_eq!(
        names(&service, edits.clone()),
        "new name problems: 1
src/host.ts:3:23 missing_module \"./draft\"
new names not judged: 1 (missing module \"./draft\")
"
    );
    let output = batch(&service, edits, &["--json"]);
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        document["notJudged"],
        json!({ "names": 1, "modules": ["./draft"] })
    );
}

/// A document has every place, as that of `--check --project` does.
#[test]
fn a_document_has_the_rows_of_the_check() {
    let service = Service::of(project(&[]));
    let edits = json!([body("src/host.ts", "stop", "{ read(read); }")]);
    let output = batch(&service, edits, &["--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    let row = |column: usize| {
        json!({"file": "src/host.ts", "line": 7, "column": column,
        "kind": "unresolved_name", "name": "read", "module": null, "code": 2304,
        "exportedBy": [{"file": "src/types.ts", "line": 3, "column": 17}],
        "suggestion": null})
    };
    assert_eq!(document["nameProblems"], json!([row(32), row(37)]));
}

#[test]
fn a_long_list_is_cut_and_says_so() {
    let service = Service::of(project(&[]));
    let uses: Vec<String> = (0..60).map(|index| format!("absent{index}();")).collect();
    let edits = json!([body(
        "src/host.ts",
        "stop",
        &format!("{{ {} }}", uses.join(" "))
    )]);
    let output = batch(&service, edits.clone(), &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let printed = text(&output.stdout);
    assert!(printed.contains("\nnew name problems: 60\n"), "{printed}");
    assert_eq!(printed.matches(" unresolved_name ").count(), 50);
    assert_eq!(
        text(&output.stderr),
        "new name problems: 60 rows, the first 50 shown; see all with: tsparse --edit-batch \
         edits.json --project tsconfig.json --limit all\n"
    );
    let output = batch(&service, edits, &["--json"]);
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["nameProblems"].as_array().unwrap().len(), 50);
    assert_eq!(
        document["display"]["problems"],
        json!({ "total": 60, "returned": 50 })
    );
}

/// An edit is not refused for names that cannot be checked, and does not say
/// that they were.
#[test]
fn a_proposal_that_does_not_load_says_that_its_names_were_not_checked() {
    // A package without types, which TypeScript refuses under `strict` (7016).
    let service = Service::of(project(&[
        ("node_modules/untyped/package.json", r#"{"name":"untyped"}"#),
        ("node_modules/untyped/index.js", "exports.make = 1;\n"),
    ]));
    let edits = json!([import(
        "add_import",
        "src/host.ts",
        "import { make } from \"untyped\";"
    )]);
    let output = batch(&service, edits.clone(), &[]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let printed = text(&output.stdout);
    assert!(
        printed.contains("\nnames were not checked: src/host.ts:3:22: "),
        "{printed}"
    );
    assert!(
        printed.contains("\nvalidated: syntax and edit boundaries; not type-checked\n"),
        "{printed}"
    );
    let output = batch(&service, edits, &["--json"]);
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["nameProblems"], Value::Null);
    assert_eq!(document["notJudged"], Value::Null);
    assert!(document["namesError"]["message"].is_string(), "{document}");
}

/// The first edit is applied with its problem and the second solves it. No
/// plan holds anything of names.
#[test]
fn a_plan_has_nothing_of_names_and_applies() {
    let service = Service::of(project(&[]));
    let stop = json!([body("src/host.ts", "stop", "{ read(); }")]);
    let read = json!([import(
        "add_import",
        "src/host.ts",
        "import { read } from \"./types\";"
    )]);
    for (edits, plan, has_new) in [(stop, "one.json", true), (read, "two.json", false)] {
        let output = batch(&service, edits, &["--plan", plan]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let printed = text(&output.stdout);
        assert_eq!(
            printed.contains("new name problems: 1\n"),
            has_new,
            "{printed}"
        );
        let saved: Value =
            serde_json::from_slice(&fs::read(service.fixture.path(plan)).unwrap()).unwrap();
        let fields: BTreeSet<&str> = saved
            .as_object()
            .unwrap()
            .keys()
            .map(|key| &**key)
            .collect();
        assert_eq!(
            fields,
            BTreeSet::from(["build", "files", "format", "project", "version"])
        );
        let applied = service.command().args(["--apply", plan]).output().unwrap();
        assert_eq!(applied.status.code(), Some(0), "{applied:?}");
        assert_eq!(text(&applied.stdout), "applied: src/host.ts changed\n");
    }
    let output = service.run(&["--check", "src/host.ts"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}
