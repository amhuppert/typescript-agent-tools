//! A project refactoring must still be true when written.
mod support;
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Output, Stdio};
use support::service::Service;

fn text(out: Output, code: i32) -> String {
    let text = format!(
        "{}{}",
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap()
    );
    assert_eq!(out.status.code(), Some(code), "{text}");
    text
}

fn prepare(s: &Service, edits: Value, code: i32) -> String {
    std::fs::write(
        s.fixture.path("batch.json"),
        json!({"edits":edits}).to_string(),
    )
    .unwrap();
    let result = text(
        s.run(&["--edit-batch", "batch.json", "--plan", "plan.json"]),
        code,
    );
    assert_eq!(s.fixture.path("plan.json").exists(), code == 0);
    result
}

fn apply(s: &Service, code: i32) -> String {
    text(
        s.command().args(["--apply", "plan.json"]).output().unwrap(),
        code,
    )
}

fn read(s: &Service, path: &str) -> String {
    std::fs::read_to_string(s.fixture.path(path)).unwrap()
}

fn shown(s: &Service, row: &str) -> String {
    let mut child = s
        .command()
        .args(["--show", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{row}").unwrap();
    text(child.wait_with_output().unwrap(), 0)
}

fn delete(file: &str, name: &str) -> Value {
    json!({"operation":"delete_declaration","file":file,"name":name})
}

#[test]
fn refusal_rows_select_each_caller_once_and_their_entries_finish_the_batch() {
    let s = Service::new(&[
        ("a.ts", "export function run(){}\n"),
        ("index.ts", "export { run as go } from './a';\n"),
        (
            "app.ts",
            "import { go } from './index';\nexport function main(){ go(); go(); }\n",
        ),
        (
            "app.test.ts",
            "import { run as work } from './a';\ndescribe('group',()=>{\n  it('runs',()=>{work();});\n  it('other',()=>{});\n});\n",
        ),
    ]);
    let mut edits = vec![delete("a.ts", "run")];
    let refusal = prepare(&s, json!(edits), 1);
    let rows: Vec<_> = refusal
        .lines()
        .filter(|l| l.contains("\"operation\""))
        .collect();
    assert_eq!(rows.len(), 3, "{refusal}");
    for row in rows {
        let source = shown(&s, row);
        let entry: Value = serde_json::from_str(&row[row.find('{').unwrap()..]).unwrap();
        match entry["file"].as_str().unwrap() {
            "app.ts" => assert!(source.contains("function main"), "{source}"),
            "app.test.ts" => assert!(
                source.contains("it('runs'") && !source.contains("it('other'"),
                "{source}"
            ),
            "index.ts" => assert_eq!(entry["operation"], "remove_reexport"),
            other => panic!("{other}"),
        }
        edits.push(entry);
    }
    prepare(&s, json!(edits), 0);
    apply(&s, 0);
    for file in ["a.ts", "index.ts", "app.ts"] {
        assert_eq!(read(&s, file).trim(), "export {};");
    }
    assert!(read(&s, "app.test.ts").contains("describe('group',()=>{\n  it('other'"));
    assert!(!read(&s, "app.test.ts").contains("work"));
}

#[test]
fn delete_a_cycle_and_report_only_newly_unused_declarations() {
    let s = Service::new(&[
        (
            "a.ts",
            "import { external, shared, alreadyUnused } from './lib';\nfunction helper(){return external;}\nexport function a(){b(); helper(); shared();}\nexport function b(){a();}\nexport const kept=shared();\n",
        ),
        (
            "lib.ts",
            "export const external=1;\nexport function shared(){}\nexport const alreadyUnused=2;",
        ),
        ("mock.ts", "vi.mock('./a',()=>({a:vi.fn()}));"),
    ]);
    let result = prepare(&s, json!([delete("a.ts", "a"), delete("a.ts", "b")]), 0);
    assert!(
        result.contains("vi.mock")
            && result.contains("helper")
            && !result.lines().any(|l| l.starts_with("lib.ts:")),
        "{result}"
    );
    let after = apply(&s, 0);
    let row = after
        .lines()
        .find(|l| l.contains("helper"))
        .unwrap_or_else(|| panic!("{after}"));
    assert!(shown(&s, row).contains("function helper"));
    assert!(read(&s, "a.ts").starts_with("import { external, shared, alreadyUnused }"));
}

#[test]
fn deletion_reports_an_export_that_lost_its_last_outside_use() {
    let s = Service::new(&[
        ("lib.ts", "export const dep=1;\nexport const use=dep;\n"),
        (
            "a.ts",
            "import { dep } from './lib';\nexport const local=1;\nexport const gone=dep+local;\nexport const keep=local;\n",
        ),
    ]);
    prepare(&s, json!([delete("a.ts", "gone")]), 0);
    let report = apply(&s, 0);
    let rows: Vec<_> = report
        .lines()
        .filter(|l| l.contains("is now used only in its own file"))
        .collect();
    assert_eq!(rows.len(), 1, "{report}");
    assert!(shown(&s, rows[0]).contains("const dep=1"));
}

#[test]
fn last_uses_go_in_mixed_edits_and_imports_are_cleaned_across_files() {
    let s = Service::new(&[
        (
            "a.ts",
            "import { only, unused } from './lib';\nexport function run(){return only;}\n",
        ),
        ("lib.ts", "export const only=1; export const unused=0;"),
        (
            "app.ts",
            "import { run } from './a';\nexport const n=run();\n",
        ),
        ("types.ts", "export type Obsolete=number;"),
        (
            "use.ts",
            "import type { Obsolete } from './types';\nexport interface I{ old:Obsolete; keep:number; }",
        ),
    ]);
    let result = prepare(
        &s,
        json!([delete("a.ts","run"),delete("types.ts","Obsolete"),
 {"operation":"replace_text","file":"app.ts","name":"n","old":"run()","new":"1"},
 {"operation":"delete_member","file":"use.ts","name":"I","fragment":"old"}]),
        0,
    );
    assert!(
        result.contains("types.ts:1:1 has no declaration left"),
        "{result}"
    );
    let after = apply(&s, 0);
    assert_eq!(read(&s, "a.ts").trim(), "import { unused } from './lib';");
    assert_eq!(read(&s, "app.ts").trim(), "export const n=1;");
    assert!(!read(&s, "use.ts").contains("Obsolete"));
    let row = after
        .lines()
        .find(|l| l.starts_with("lib.ts:") && l.contains("only"))
        .unwrap_or_else(|| panic!("{after}"));
    assert!(shown(&s, row).contains("const only"));
}

#[test]
fn coverage_gaps_block_a_deletion() {
    let s = Service::new(&[
        ("a.ts", "export const a=1;"),
        (
            "use.ts",
            "import * as m from './a';\nObject.keys(m); Object.values(m);",
        ),
    ]);
    let result = prepare(&s, json!([delete("a.ts", "a")]), 1);
    assert!(
        result.contains("gap: ") && result.contains("2 places"),
        "{result}"
    );
}

#[test]
fn caller_rows_are_bounded_and_the_cut_is_announced() {
    for n in [49, 50, 51] {
        let callers = (0..n)
            .map(|i| format!("export function call{i}(){{run();}}\n"))
            .collect::<String>();
        let s = Service::new(&[("a.ts", &format!("export function run(){{}}\n{callers}"))]);
        let result = prepare(&s, json!([delete("a.ts", "run")]), 1);
        assert_eq!(
            result.matches("\"delete_declaration\"").count(),
            n.min(50),
            "{result}"
        );
        assert_eq!(result.contains("1 more"), n > 50, "{result}");
    }
}

#[test]
fn rename_accounts_for_module_objects_patterns_and_factory_names() {
    let s = Service::of(support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["es2020"],"types":[]}}"#,
        ),
        ("a.ts", "export function run(){}"),
        (
            "app.ts",
            "export async function f(){\n const { run }=await import('./a'); run();\n const m=await import('./a'); m.run(); (await import('./a')).run();\n}",
        ),
        (
            "test.ts",
            "declare const vi: {mock(path:string,factory:()=>unknown):void;fn():()=>void};\nvi.mock('./a',()=>({run:vi.fn()}));\nvi.mock('./a',()=>({other:vi.fn()}));",
        ),
    ]));
    let result = prepare(
        &s,
        json!([{"operation":"rename_symbol","file":"a.ts","name":"run","to":"launch"}]),
        0,
    );
    apply(&s, 0);
    let app = read(&s, "app.ts");
    assert!(
        app.contains("{ launch: run }")
            && app.contains("run();")
            && app.matches(".launch();").count() == 2,
        "{app}"
    );
    assert_eq!(result.matches("vi.mock").count(), 1, "{result}");
}

#[test]
fn project_apply_sees_a_new_caller_outside_the_plan() {
    for op in ["rename_symbol", "move_declaration", "delete_declaration"] {
        let s = Service::new(&[
            ("a.ts", "export function run(){}"),
            ("app.ts", "export {};"),
        ]);
        let mut edit = delete("a.ts", "run");
        edit["operation"] = json!(op);
        if op != "delete_declaration" {
            edit["to"] = json!(if op == "rename_symbol" {
                "launch"
            } else {
                "new.ts"
            });
        }
        prepare(&s, json!([edit]), 0);
        std::fs::write(
            s.fixture.path("app.ts"),
            "import { run } from './a'; run();",
        )
        .unwrap();
        let result = apply(&s, 1);
        assert!(
            result.contains("app.ts")
                && result.contains("--edit-batch")
                && result.contains("--plan"),
            "{result}"
        );
        assert_eq!(read(&s, "a.ts"), "export function run(){}");
        assert!(!s.fixture.path("new.ts").exists());
        if op == "rename_symbol" {
            let command = result.lines().last().unwrap();
            let bin = std::path::Path::new(env!("CARGO_BIN_EXE_tsparse"))
                .parent()
                .unwrap();
            let output = std::process::Command::new("/bin/sh")
                .args(["-c", command])
                .current_dir(&s.fixture.root)
                .env("PATH", bin)
                .env("TSPARSE_SERVICE_DIR", &s.runtime)
                .output()
                .unwrap();
            assert!(text(output, 0).contains("app.ts"));
            assert!(s.fixture.path("plan.json.new").exists());
        }
    }
}

#[test]
fn an_empty_module_is_still_a_row_before_and_after() {
    for op in [delete("a.ts", "run"), moving("run", "new.ts")] {
        let s = Service::new(&[("a.ts", "/** docs */\nexport function run(){}\n")]);
        let result = prepare(&s, json!([op]), 0);
        let row = result
            .lines()
            .find(|l| l.contains("has no declaration left"))
            .expect("last declaration");
        assert!(
            row.contains("--apply-patch") && row.contains("*** Delete File: a.ts"),
            "{row}"
        );
        if op["operation"] == "delete_declaration" {
            assert!(shown(&s, row).contains("function run"));
            let result = apply(&s, 0);
            let row = result
                .lines()
                .find(|l| l.contains("has no declaration left"))
                .expect("empty module");
            assert!(shown(&s, row).contains("export {}"));
        }
    }
}

#[test]
fn deleting_the_last_call_also_drops_imports_consumed_by_the_replaced_text() {
    let s = Service::new(&[
        (
            "lib.ts",
            "export function run(x:number){return x;} export const arg=0; export const keep=1;",
        ),
        (
            "app.ts",
            "import { run, arg, keep } from './lib';\nexport const n=run(arg);",
        ),
    ]);
    prepare(
        &s,
        json!([delete("lib.ts","run"),{"operation":"replace_text","file":"app.ts","name":"n","old":"run(arg)","new":"0"}]),
        0,
    );
    apply(&s, 0);
    assert_eq!(
        read(&s, "app.ts"),
        "import { keep } from './lib';\nexport const n=0;"
    );
}

#[test]
fn an_unresolved_import_does_not_hide_the_reference_gap() {
    let s = Service::new(&[
        ("a.ts", "export function run(){}"),
        ("app.ts", "import { run } from './missing'; run();"),
    ]);
    let report = prepare(&s, json!([delete("a.ts", "run")]), 1);
    assert!(
        report.contains("gap: ") && report.contains("app.ts:"),
        "{report}"
    );
}

#[test]
fn deleting_a_caller_and_renaming_its_callee_share_one_reference_check() {
    let s = Service::new(&[(
        "a.ts",
        "export function run(){}\nexport function old(){run();}\nexport function keep(){run();}",
    )]);
    prepare(
        &s,
        json!([delete("a.ts","old"),{"operation":"rename_symbol","file":"a.ts","name":"run","to":"start"}]),
        0,
    );
    apply(&s, 0);
    assert_eq!(
        read(&s, "a.ts"),
        "export function start(){}\nexport function keep(){start();}"
    );
}

#[test]
fn a_deleted_consumer_needs_neither_a_repointed_nor_a_renamed_import() {
    for op in ["move_declaration", "rename_symbol"] {
        let s = Service::new(&[
            (
                "a.ts",
                "export function run(){}\nexport function old(){run();}\n",
            ),
            (
                "app.ts",
                "import { run } from './a';\nexport function useRun(){run();}\n",
            ),
        ]);
        let to = if op == "move_declaration" {
            "new.ts"
        } else {
            "start"
        };
        prepare(
            &s,
            json!([delete("app.ts","useRun"),delete("a.ts","old"),
                {"operation":op,"file":"a.ts","name":"run","to":to}]),
            0,
        );
        apply(&s, 0);
        assert_eq!(read(&s, "app.ts").trim(), "export {};");
        if op == "move_declaration" {
            assert_eq!(read(&s, "a.ts").trim(), "export {};");
            assert!(read(&s, "new.ts").contains("function run"));
        } else {
            assert!(read(&s, "a.ts").contains("function start"));
        }
    }
}

#[test]
fn removing_a_local_export_in_a_deletion_batch_keeps_a_shared_import() {
    let s = Service::new(&[
        ("a.ts", "export function run(){}"),
        (
            "index.ts",
            "import { run } from './a';\nexport { run };\nexport const keep=run();\nexport const obsolete=1;",
        ),
    ]);
    let result = prepare(
        &s,
        json!([delete("index.ts","obsolete"),{"operation":"remove_reexport","file":"index.ts","name":"run"}]),
        0,
    );
    assert!(result.contains("0 importers"), "{result}");
    apply(&s, 0);
    assert_eq!(
        read(&s, "index.ts"),
        "import { run } from './a';\nexport const keep=run();\n"
    );
}

fn moving(name: &str, to: &str) -> Value {
    json!({"operation":"move_declaration","file":"a.ts","name":name,"to":to})
}

#[test]
fn adjacent_comments_belong_to_the_moved_or_deleted_declaration() {
    let source = "// File header\n\n// About run\n// Second line\nexport function run(){}\n\n// About keep\nexport const keep=1;\n";
    for op in [moving("run", "new.ts"), delete("a.ts", "run")] {
        let s = Service::new(&[("a.ts", source)]);
        prepare(&s, json!([op]), 0);
        apply(&s, 0);
        assert_eq!(
            read(&s, "a.ts"),
            "// File header\n\n// About keep\nexport const keep=1;\n"
        );
        if op["operation"] == "move_declaration" {
            assert!(
                read(&s, "new.ts").starts_with("// About run\n// Second line\nexport function run")
            );
        }
    }
}

#[test]
fn exporting_a_shared_binding_only_inserts_the_modifier() {
    let s = Service::new(&[(
        "a.ts",
        "type Field =\n  | string\n  | number;\nexport type Keep=Field;\nexport type Move=Field;\n",
    )]);
    prepare(&s, json!([moving("Move", "new.ts")]), 0);
    apply(&s, 0);
    assert!(read(&s, "a.ts").starts_with("export type Field =\n  | string\n  | number;"));
}

#[test]
fn a_documented_shared_variable_keeps_its_jsdoc_on_the_new_modifier() {
    let s = Service::new(&[(
        "a.ts",
        "/** A key */\nconst key=1;\nexport const keep=key;\nexport const move=key;\n",
    )]);
    prepare(&s, json!([moving("move", "new.ts")]), 0);
    apply(&s, 0);
    assert!(read(&s, "a.ts").starts_with("/** A key */\nexport const key=1;"));
}

#[test]
fn default_and_named_type_imports_stay_separate() {
    let s = Service::new(&[
        ("a.ts", "export type N=number;"),
        ("dest.ts", "export default class D {}"),
        (
            "app.ts",
            "import type D from './dest';\nimport type { N } from './a';\nexport type Pair=[D,N];",
        ),
    ]);
    prepare(&s, json!([moving("N", "dest.ts")]), 0);
    apply(&s, 0);
    assert_eq!(
        read(&s, "app.ts"),
        "import type D from './dest';\nimport type { N } from './dest';\nexport type Pair=[D,N];"
    );
}

#[test]
fn rename_changes_documentation_links_to_the_same_binding_only() {
    let s = Service::new(&[
        (
            "a.ts",
            "export function run(){}\n/** See {@link run}. */\nexport const info='{@link run}';",
        ),
        (
            "use.ts",
            "import { run } from './a';\n/** See {@link run}. */\nexport const task=run;",
        ),
        (
            "other.ts",
            "import { run as work } from './a';\n/** See {@link run} and {@link work}. */\nexport function run(){ work(); }",
        ),
    ]);
    prepare(
        &s,
        json!([{"operation":"rename_symbol","file":"a.ts","name":"run","to":"start"}]),
        0,
    );
    apply(&s, 0);
    assert!(
        read(&s, "a.ts").contains("/** See {@link start}. */\nexport const info='{@link run}';")
    );
    assert!(read(&s, "use.ts").contains("{@link start}"));
    assert!(read(&s, "other.ts").contains("{@link run} and {@link work}"));
}

#[test]
fn one_import_name_never_wraps() {
    let to = format!("{}.ts", "a".repeat(76));
    let s = Service::new(&[
        ("a.ts", "export function run(){}"),
        ("app.ts", "import { run } from './a';\nrun();"),
    ]);
    prepare(&s, json!([moving("run", &to)]), 0);
    apply(&s, 0);
    assert!(read(&s, "app.ts").starts_with("import { run } from './"));
}

#[test]
fn a_cut_keeps_the_only_separator_between_surviving_neighbours() {
    let s = Service::new(&[(
        "a.ts",
        "export const first=1;\nexport const second=2;\n\nexport const third=3;\n",
    )]);
    prepare(&s, json!([moving("second", "new.ts")]), 0);
    apply(&s, 0);
    assert_eq!(
        read(&s, "a.ts"),
        "export const first=1;\n\nexport const third=3;\n"
    );
}

#[test]
fn a_file_header_passes_over_a_dropped_import() {
    let s = Service::new(&[
        (
            "a.ts",
            "/** File header */\nimport { n } from './lib';\n\nexport const keep=1;\nexport const moved=n;\n",
        ),
        ("lib.ts", "export const n=2;"),
    ]);
    prepare(&s, json!([moving("moved", "new.ts")]), 0);
    apply(&s, 0);
    assert!(read(&s, "a.ts").starts_with("/** File header */\n"));
    assert!(!read(&s, "new.ts").contains("File header"));
}

#[test]
fn a_detached_header_after_the_imports_survives_deleting_the_first_declaration() {
    let s = Service::new(&[
        (
            "a.ts",
            "import './init';\n\n/** File header */\n\nconst key=1;\n\nexport const keep=2;\n",
        ),
        ("init.ts", "export {};"),
    ]);
    prepare(&s, json!([delete("a.ts", "key")]), 0);
    apply(&s, 0);
    assert_eq!(
        read(&s, "a.ts"),
        "import './init';\n\n/** File header */\n\nexport const keep=2;\n"
    );
}

#[test]
fn a_moved_declaration_rebases_its_own_module_references() {
    let s = Service::of(support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["es2020"],"types":[]}}"#,
        ),
        (
            "a.ts",
            "export function load():Promise<typeof import('./data')>{return import('./data');}\nexport type Item=import('./data').Item;",
        ),
        ("data.ts", "export type Item=number;"),
        ("nested/data.ts", "export type Item=string;"),
    ]));
    prepare(
        &s,
        json!([
            moving("load", "nested/new.ts"),
            moving("Item", "nested/new.ts")
        ]),
        0,
    );
    apply(&s, 0);
    assert_eq!(
        read(&s, "nested/new.ts")
            .matches("import('../data')")
            .count(),
        3
    );
}

#[test]
fn only_private_mutable_dependencies_can_move() {
    for shared in [false, true] {
        let other = if shared {
            "export const prev=counter;"
        } else {
            "export const prev=1;"
        };
        let s = Service::new(&[(
            "a.ts",
            &format!("let counter=0;\nexport function next(){{return ++counter;}}\n{other}"),
        )]);
        prepare(&s, json!([moving("next", "new.ts")]), i32::from(shared));
        if !shared {
            apply(&s, 0);
            assert!(read(&s, "new.ts").contains("let counter=0;"));
        }
    }
}

fn entries(report: &str) -> Vec<Value> {
    report
        .lines()
        .filter_map(|line| {
            line.find("{\"")
                .map(|index| serde_json::from_str(&line[index..]).unwrap())
        })
        .collect()
}

#[test]
fn deletion_suggests_a_suite_helper_and_absorbs_nested_entries() {
    let s = Service::new(&[(
        "a.test.ts",
        "function run(){}\ndescribe('suite',()=>{\n  const helper=()=>run();\n  it('one',()=>{helper();run();});\n  it('two',()=>{});\n});\n",
    )]);
    let mut edits = vec![delete("a.test.ts", "run")];
    let refusal = prepare(&s, json!(edits), 1);
    edits.extend(entries(&refusal));
    assert!(edits.iter().any(|v| v["at"] == "3:9"), "{refusal}");
    prepare(&s, json!(edits), 0);
    apply(&s, 0);
    assert_eq!(
        read(&s, "a.test.ts"),
        "describe('suite',()=>{\n  it('two',()=>{});\n});\n"
    );
}

#[test]
fn a_later_enclosing_deletion_includes_earlier_cuts() {
    let s = Service::new(&[(
        "a.ts",
        "export function run(){\n  function inner(){}\n  inner();\n}\n",
    )]);
    prepare(
        &s,
        json!([delete("a.ts", "inner"), delete("a.ts", "run")]),
        0,
    );
    apply(&s, 0);
    assert_eq!(read(&s, "a.ts").trim(), "export {};");
}

#[test]
fn default_export_entries_can_be_added_verbatim() {
    let s = Service::new(&[("a.ts", "const meta={};\nexport default meta;\n")]);
    let mut edits = vec![delete("a.ts", "meta")];
    let refusal = prepare(&s, json!(edits), 1);
    edits.extend(entries(&refusal));
    prepare(&s, json!(edits), 0);
    apply(&s, 0);
    assert_eq!(read(&s, "a.ts").trim(), "export {};");
}

#[test]
fn destructuring_entries_check_users_of_every_binding() {
    let s = Service::new(&[(
        "a.ts",
        "export const pair={a:1,b:2};\nconst {a,b}=pair;\nexport const value=b;\n",
    )]);
    let mut edits = vec![delete("a.ts", "pair")];
    edits.extend(entries(&prepare(&s, json!(edits), 1)));
    let again = prepare(&s, json!(edits), 1);
    assert!(again.contains("value"), "{again}");
    edits.extend(entries(&again));
    prepare(&s, json!(edits), 0);
    apply(&s, 0);
    assert_eq!(read(&s, "a.ts").trim(), "export {};");
}

#[test]
fn a_refusal_explains_how_to_keep_the_remaining_user() {
    let s = Service::new(&[("a.ts", "export const item=1;\nexport const CATALOG=[item];")]);
    let refusal = prepare(&s, json!([delete("a.ts", "item")]), 1);
    assert!(
        refusal.contains("CATALOG")
            && refusal.contains("still use")
            && refusal.contains("same batch")
            && !refusal.contains("Add these entries"),
        "{refusal}"
    );
}

#[test]
fn whole_module_refusals_point_to_a_checked_patch() {
    for edit in [
        delete("a.ts", "run"),
        json!({"operation":"rename_symbol","file":"a.ts","name":"run","to":"launch"}),
    ] {
        let s = Service::new(&[
            ("a.ts", "export function run(){}"),
            ("app.ts", "import * as all from './a'; Object.keys(all);"),
        ]);
        let refusal = prepare(&s, json!([edit]), 1);
        assert!(
            refusal.contains("--apply-patch")
                && refusal.contains("--project")
                && refusal.matches("app.ts:").count() == 1,
            "{refusal}"
        );
    }
}

#[test]
fn a_dependency_with_incomplete_coverage_gets_a_reason() {
    let s = Service::new(&[
        (
            "a.ts",
            "import { dep } from './lib';\nexport const run=dep;",
        ),
        ("lib.ts", "export const dep=1;"),
        ("app.ts", "import * as all from './lib'; Object.keys(all);"),
    ]);
    let preview = prepare(&s, json!([delete("a.ts", "run")]), 0);
    assert!(
        preview.contains("dep not judged: app.ts:1:43:") && preview.contains("whole"),
        "{preview}"
    );
}

#[test]
fn recursion_does_not_keep_a_private_helper_used() {
    let s = Service::new(&[(
        "a.ts",
        "function helper(n:number): number{return n?helper(n-1):0;}\nexport const run=helper(1);",
    )]);
    prepare(&s, json!([delete("a.ts", "run")]), 0);
    let report = apply(&s, 0);
    assert!(report.contains("helper is now unused"), "{report}");
}

#[test]
fn a_move_reports_side_effect_imports_that_stay_behind() {
    let s = Service::new(&[
        ("a.ts", "import './init';\nexport function run(){}"),
        ("init.ts", "export {};"),
    ]);
    let preview = prepare(&s, json!([moving("run", "new.ts")]), 0);
    assert!(
        preview.lines().any(|l| l.starts_with("a.ts:1:1")
            && l.contains("side effect")
            && l.contains("./init")),
        "{preview}"
    );
    apply(&s, 0);
    assert!(read(&s, "a.ts").contains("import './init'"));
}

#[test]
fn a_removed_reexport_reports_the_old_mock() {
    let s = Service::new(&[
        ("a.ts", "export { run } from './lib';"),
        ("lib.ts", "export function run(){}"),
        ("test.ts", "vi.mock('./a',()=>({run:vi.fn()}));"),
    ]);
    let preview = prepare(
        &s,
        json!([{"operation":"remove_reexport","file":"a.ts","name":"run"}]),
        0,
    );
    assert!(
        preview.contains("vi.mock('./a') still names the old module"),
        "{preview}"
    );
}

#[test]
fn project_preview_budgets_are_shared_with_stdin_and_prioritize_the_move() {
    let s = Service::new(&[("a.ts", "export const item=1;\n")]);
    for i in 0..52 {
        std::fs::write(
            s.fixture.path(&format!("app{i}.ts")),
            "import { item } from './a';\nexport const n=item;\n",
        )
        .unwrap();
    }
    let input = json!({"edits":[moving("item","z.ts")]}).to_string();
    let preview = |extra: &[&str]| {
        let mut child = s
            .command()
            .args(["--edit-batch", "-", "--project", "tsconfig.json"])
            .args(extra)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{input}").unwrap();
        text(child.wait_with_output().unwrap(), 0)
    };
    let short = preview(&["--plan", "plan.json"]);
    let full = preview(&["--limit", "all"]);
    assert!(
        short.contains("54 files") && short.contains("4 more") && short.contains("--limit all"),
        "{}",
        &short[..short.len().min(480)]
    );
    assert_eq!(
        short
            .lines()
            .filter(|l| l.ends_with(" place") || l.ends_with(" places"))
            .count(),
        50
    );
    assert!(short.find("--- a.ts").unwrap() < short.find("--- app0.ts").unwrap());
    assert!(short.find("+++ z.ts").unwrap() < short.find("--- app0.ts").unwrap());
    assert_eq!(full.matches("--- ").count(), 54);
    let applied = apply(&s, 0);
    assert!(
        applied.contains("4 more") && applied.contains("git diff"),
        "{applied}"
    );
}

#[test]
fn a_project_diff_has_one_budget_for_all_files() {
    let source = (0..130)
        .map(|i| format!("export const item{i}=value;\n"))
        .collect::<String>();
    let app = format!("import {{ value }} from './a';\n{source}");
    let s = Service::new(&[
        ("a.ts", "export const value=1;\n"),
        ("b.ts", &app),
        ("c.ts", &app),
    ]);
    let result = prepare(
        &s,
        json!([{"operation":"rename_symbol","file":"a.ts","name":"value","to":"next"}]),
        0,
    );
    assert!(
        result.contains("--limit all")
            && result.contains("diff lines")
            && result
                .lines()
                .filter(|l| l.starts_with(['-', '+', '@', ' ']))
                .count()
                <= 400
    );
}

#[test]
fn batch_help_lists_public_operations_on_separate_lines() {
    let s = Service::new(&[("a.ts", "export {};")]);
    let help = text(
        s.command()
            .args(["--edit-batch", "--help"])
            .output()
            .unwrap(),
        0,
    );
    for op in [
        "replace_body",
        "insert_after",
        "replace_text",
        "replace_declaration",
        "insert_member",
        "replace_member",
        "delete_member",
        "add_import",
        "remove_import",
        "move_declaration",
        "remove_reexport",
        "rename_symbol",
        "delete_declaration",
    ] {
        assert!(
            help.lines().any(|line| line.trim_start().starts_with(op)),
            "{op}"
        );
    }
}
