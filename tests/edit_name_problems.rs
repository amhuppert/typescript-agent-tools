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

fn patch(service: &Service, body: &str, options: &[&str]) -> Output {
    fs::write(
        service.fixture.path("change.patch"),
        format!("*** Begin Patch\n{body}\n*** End Patch\n"),
    )
    .unwrap();
    let output = service.run(&[&["--apply-patch", "change.patch"][..], options].concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    output
}

#[test]
fn a_patch_compares_warm_generations_and_only_reports_new_places() {
    let service = Service::of(project(&[(
        "src/broken.ts",
        "export const first = nowhere;\nexport const last = nowhere;\n",
    )]));
    let output = patch(
        &service,
        "*** Update File: src/broken.ts
@@
 export const first = nowhere;
+export const middle = nowhere;
*** Update File: src/host.ts
@@
-  return job.id;
+  return read(job.id);",
        &[],
    );
    let result = text(&output.stdout);
    assert!(
        result.contains("src/broken.ts:2:23 unresolved_name nowhere\n"),
        "{result}"
    );
    assert!(
        result.contains("src/host.ts:4:10 unresolved_name read; exported by src/types.ts:3:17"),
        "{result}"
    );
    assert!(
        result.ends_with("applied: 2 changes in 2 files; syntax ok; 2 new name problems\n"),
        "{result}"
    );
    let generation = service.generation();
    assert!(generation >= 2);
    let output = patch(
        &service,
        "*** Update File: src/host.ts\n-  return read(job.id);\n+  return job.id;",
        &[],
    );
    assert!(
        text(&output.stdout)
            .ends_with("applied: 1 change in 1 file; syntax ok; 0 new name problems\n"),
        "{output:?}"
    );
    assert_eq!(service.generation(), generation + 1);
    assert_eq!(
        fs::read_to_string(service.fixture.path("src/host.ts")).unwrap(),
        HOST
    );
}

#[test]
fn a_planned_project_has_the_same_files_and_importers_as_a_written_one() {
    let service = Service::of(project(&[
        (
            "src/remains.ts",
            "import { f } from './gone';\nexport const value = f() + oldMistake;\n",
        ),
        ("src/gone.ts", "export function f() { return 1; }\n"),
        ("src/setup.ts", "import './gone';\n"),
        (
            "src/waiting.ts",
            "import { later } from './new/tree';\nexport const val = later + existing;\n",
        ),
        (
            "src/unrelated.ts",
            "import { x } from './missing';\nexport const a = x + unresolved;\n",
        ),
    ]));
    let body = "*** Delete File: src/gone.ts
*** Update File: src/host.ts
*** Move to: src/other.ts
*** Add File: src/new/tree.ts
+export const another = 1;
*** Add File: src/more/sub/fresh.ts
+export const thing = missingInNew;";
    let planned = patch(&service, body, &["--plan", "saved", "--json"]);
    let preview: Value = serde_json::from_slice(&planned.stdout).unwrap();
    assert!(
        !service.fixture.path("src/new").exists() && !service.fixture.path("src/more").exists()
    );
    assert!(
        service.fixture.path("src/gone.ts").exists()
            && service.fixture.path("src/host.ts").exists()
    );
    let applied = patch(&service, body, &["--json"]);
    let actual: Value = serde_json::from_slice(&applied.stdout).unwrap();
    assert_eq!(
        preview["nameProblems"], actual["nameProblems"],
        "{preview} vs {actual}"
    );
    assert_eq!(preview["notJudged"], actual["notJudged"]);
    let rows: Vec<_> = actual["nameProblems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["file"].as_str().unwrap(), r["kind"].as_str().unwrap()))
        .collect();
    assert_eq!(
        rows,
        [
            ("src/more/sub/fresh.ts", "unresolved_name"),
            ("src/index.ts", "missing_module"),
            ("src/remains.ts", "missing_module"),
            ("src/setup.ts", "missing_module"),
            ("src/waiting.ts", "not_exported"),
        ],
        "{actual}"
    );
    assert!(
        service.fixture.path("src/other.ts").exists()
            && !service.fixture.path("src/gone.ts").exists()
    );
}

#[test]
fn a_failure_before_or_after_checking_names_does_not_undo_the_patch() {
    for (before, after) in [("{", "{}"), ("{}", "{")] {
        let service = Service::of(project(&[]));
        fs::write(service.fixture.path("tsconfig.json"), before).unwrap();
        let output = patch(
            &service,
            &format!("*** Update File: tsconfig.json\n-{before}\n+{after}"),
            &[],
        );
        let message = text(&output.stdout);
        let last = message.lines().last().unwrap();
        assert!(
            last.starts_with("applied:")
                && last.contains("names were not checked")
                && last.contains("tsconfig.json"),
            "{message}"
        );
        assert_eq!(
            fs::read_to_string(service.fixture.path("tsconfig.json")).unwrap(),
            after
        );
        if after == "{}" {
            let generation = service.generation();
            let checked = service.run(&["--check", "src/host.ts"]);
            assert_eq!(checked.status.code(), Some(0), "{checked:?}");
            assert_eq!(
                generation,
                service.generation(),
                "the repaired project should already be loaded"
            );
        }
    }
}

#[test]
fn a_cut_after_a_write_never_suggests_reapplying_the_patch() {
    let service = Service::of(project(&[]));
    let calls = (0..51)
        .map(|i| format!("+absent{i}();"))
        .collect::<Vec<_>>()
        .join("\n");
    let output = patch(
        &service,
        &format!("*** Update File: src/host.ts\n@@\n{calls}"),
        &[],
    );
    let result = text(&output.stdout);
    let notice = text(&output.stderr);
    assert_eq!(result.matches(" unresolved_name ").count(), 50, "{result}");
    assert!(result.ends_with("51 new name problems\n"), "{result}");
    assert!(
        notice.contains("51") && notice.contains("--check") && !notice.contains("--apply-patch"),
        "{notice}"
    );
}

#[test]
fn changing_project_paths_checks_imports_in_untouched_files() {
    for file in ["tsconfig.json", "base.json"] {
        let service = Service::of(project(&[(
            "src/alias.ts",
            "import { read } from '@/types';\nexport const value = read();\n",
        )]));
        let paths = r#""paths":{"@/*":["./src/*"]},"#;
        let config = CONFIG.replace("\"strict\":true,", &format!("\"strict\":true,\n{paths}\n"));
        if file != "tsconfig.json" {
            fs::write(
                service.fixture.path("tsconfig.json"),
                r#"{"extends":"./base.json"}"#,
            )
            .unwrap();
        }
        fs::write(service.fixture.path(file), config).unwrap();
        let body = format!(
            "*** Update File: {file}\n-{paths}\n+{}",
            paths.replace("src", "gone")
        );
        for options in [&["--plan", "saved"][..], &[]] {
            let output = patch(&service, &body, options);
            let result = text(&output.stdout);
            assert!(
                result.contains("missing_module \"@/types\"")
                    && result.contains("1 new name problem"),
                "{result}"
            );
        }
    }
}

#[test]
fn a_patch_counts_changed_files_outside_the_project_separately() {
    let service = Service::of(project(&[]));
    let body = "*** Add File: other.ts\n+export const value = unknownName;";
    let alone = text(&patch(&service, body, &["--plan", "saved"]).stdout);
    assert!(
        alone.contains("1 changed file not in the project")
            && !alone.contains("0 new name problems"),
        "{alone}"
    );
    let mixed =
        format!("{body}\n*** Update File: src/host.ts\n-  return job.id;\n+  return missing;");
    let result = text(&patch(&service, &mixed, &[]).stdout);
    let last = result.lines().last().unwrap();
    assert!(
        last.contains("1 new name problem") && last.contains("1 changed file not in the project"),
        "{result}"
    );
    assert!(
        result.contains("unresolved_name missing") && !result.contains("unknownName"),
        "{result}"
    );
}
