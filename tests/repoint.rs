//! Project edits are proved by applying a plan and inspecting every affected file.
mod support;
use serde_json::{Value, json};
use support::service::Service;

fn plan(service: &Service, edits: Value, code: i32) -> String {
    std::fs::write(
        service.fixture.path("batch.json"),
        json!({"edits": edits}).to_string(),
    )
    .unwrap();
    let result = service.run(&["--edit-batch", "batch.json", "--plan", "plan.json"]);
    let text = format!(
        "{}{}",
        String::from_utf8(result.stdout).unwrap(),
        String::from_utf8(result.stderr).unwrap()
    );
    assert_eq!(result.status.code(), Some(code), "{text}");
    assert_eq!(
        service.fixture.path("plan.json").exists(),
        code == 0,
        "{text}"
    );
    if code == 0 {
        let applied = service
            .command()
            .args(["--apply", "plan.json"])
            .output()
            .unwrap();
        assert!(applied.status.success(), "{applied:?}");
    }
    text
}

fn with_promises(files: &[(&str, &str)]) -> Service {
    let config = r#"{ "compilerOptions": { "lib": ["es2020"], "types": [] } }"#;
    Service::of(support::Fixture::new(
        &[&[("tsconfig.json", config)], files].concat(),
    ))
}

fn read(service: &Service, path: &str) -> String {
    std::fs::read_to_string(service.fixture.path(path)).unwrap()
}

fn remove(name: &str) -> Value {
    json!({"operation":"remove_reexport","file":"index.ts","name":name})
}

#[test]
fn remove_reexports_splits_merges_and_follows_aliases_to_the_original_declaration() {
    let service = Service::new(&[
        (
            "lib.ts",
            "export function run() {}\nexport const more = 0;\nexport type Job = string;\n",
        ),
        ("via.ts", "export { run as go } from './lib';"),
        (
            "index.ts",
            "import type { Job } from './lib';\nexport { go as start, go as keep } from './via';\nexport type { Job };\n",
        ),
        (
            "use.ts",
            "import { start as call, keep, type Job } from './index';\nimport { more } from './lib';\ncall(); keep(); const job: Job = String(more);\n",
        ),
        ("next.ts", "export { start, keep } from './index';\n"),
        (
            "test.ts",
            "import type { Job as Task } from './index';\nexport type Result = Task;\n",
        ),
    ]);
    let result = plan(&service, json!([remove("start"), remove("Job")]), 0);
    assert_eq!(result.matches("2 importers").count(), 2, "{result}");
    assert_eq!(
        read(&service, "index.ts"),
        "export { go as keep } from './via';\n"
    );
    assert_eq!(
        read(&service, "use.ts"),
        "import { keep } from './index';\nimport { more, run as call, type Job } from './lib';\ncall(); keep(); const job: Job = String(more);\n"
    );
    let next = read(&service, "next.ts");
    assert!(
        next.contains("export { run as start } from './lib';")
            && next.contains("export { keep } from './index';"),
        "{next}"
    );
    assert!(read(&service, "test.ts").starts_with("import type { Job as Task } from './lib';"));
}

#[test]
fn dynamic_imports_repoint_together_and_unused_reexports_say_zero() {
    let service = with_promises(&[
        (
            "lib.ts",
            "export function run() {} export type Job = string; export const unused = 1;",
        ),
        (
            "index.ts",
            "export { run, type Job, unused } from './lib';\n",
        ),
        (
            "app.ts",
            "export type T = import('./index').Job;\nexport async function f() { const { run: go } = await import('./index'); go(); (await import('./index')).run(); }",
        ),
    ]);
    let result = plan(
        &service,
        json!([remove("run"), remove("Job"), remove("unused")]),
        0,
    );
    assert!(result.contains("0 importers"), "{result}");
    assert_eq!(
        read(&service, "app.ts").matches("import('./lib')").count(),
        3
    );
    assert!(!read(&service, "index.ts").contains("from"));
}

#[test]
fn all_unrewritable_consumers_are_located_and_prevent_a_plan() {
    let original = "export { run, other } from './lib';\n";
    let service = with_promises(&[
        ("lib.ts", "export function run() {} export const other = 1;"),
        ("index.ts", original),
        ("ns.ts", "import * as m from './index';\nm.run();"),
        (
            "obj.ts",
            "export async function f() { const m = await import('./index'); m.run(); }",
        ),
        (
            "mix.ts",
            "export async function f() { const { run, other } = await import('./index'); run(); return other; }",
        ),
    ]);
    let result = plan(&service, json!([remove("run")]), 1);
    for file in ["ns.ts:", "obj.ts:", "mix.ts:"] {
        assert!(result.contains(file), "{result}");
    }
    assert_eq!(read(&service, "index.ts"), original);
}

fn moving(name: &str, to: &str) -> Value {
    json!({"operation":"move_declaration","file":"old.ts","name":name,"to":to})
}

#[test]
fn move_a_set_with_local_and_imported_dependencies_rebases_and_splits() {
    let service = with_promises(&[
        (
            "dep.ts",
            "export type Job = number; export const base = 1; export function log() {}",
        ),
        (
            "old.ts",
            "'use client';\n\nimport { type Job as Task, base, log } from './dep';\n\nexport const factor = 2;\nfunction helper(x: Task) { return base + x * factor; }\n/** Retry. */\nexport function retry(x: Task) { log(); return helper(x); }\nexport function twice(x: Task) { return retry(x) + retry(x); }\nexport const value = twice(1);\nlog();\n",
        ),
        (
            "client.ts",
            "import { retry as run, twice, factor } from './old';\nrun(factor); twice(2);\n",
        ),
        (
            "lazy.ts",
            "export async function f() {const { retry, twice } = await import('./old'); retry(1); twice(2);}",
        ),
    ]);
    let edits: Vec<_> = ["twice", "helper", "retry"]
        .map(|name| moving(name, "sub/new.ts"))
        .into();
    plan(&service, json!(edits), 0);
    let old = read(&service, "old.ts");
    let new = read(&service, "sub/new.ts");
    assert!(
        old.contains("import { log } from './dep';")
            && old.contains("import { twice } from './sub/new';")
            && !old.contains("retry")
            && !old.contains("helper"),
        "{old}"
    );
    assert!(
        new.starts_with("'use client';\n")
            && new.contains("import { type Job as Task, base, log } from '../dep';")
            && new.contains("import { factor } from '../old';"),
        "{new}"
    );
    assert!(
        new.contains("/** Retry. */\nexport function retry")
            && new.find("function helper") < new.find("function twice"),
        "{new}"
    );
    let client = read(&service, "client.ts");
    assert!(
        client.contains("import { factor } from './old';")
            && client.contains("import { retry as run, twice } from './sub/new';"),
        "{client}"
    );
    assert!(read(&service, "lazy.ts").contains("await import('./sub/new')"));
}

#[test]
fn move_into_an_importer_removes_the_self_import_and_reuses_its_dependencies() {
    let service = Service::new(&[
        ("dep.ts", "export const base = 2;"),
        (
            "old.ts",
            "\"use client\";\nimport { base } from \"./dep\";\nexport function run() { return base; }\n",
        ),
        (
            "new.ts",
            "import { base } from './dep'\nimport { run } from './old'\nexport function use() { return run()+base }\n",
        ),
        ("other.ts", "import { run } from './old'\nrun()\n"),
    ]);
    let text = plan(&service, json!([moving("run", "new.ts")]), 0);
    let new = read(&service, "new.ts");
    assert!(
        !new.contains("use client")
            && !new.contains("old")
            && new.matches("import").count() == 1
            && new.contains("function run"),
        "{new}"
    );
    assert_eq!(
        read(&service, "other.ts"),
        "import { run } from './new'\nrun()\n"
    );
    assert!(text.contains("old.ts has no declaration left"), "{text}");
}

#[test]
fn moves_do_not_capture_globals_or_leave_local_uses() {
    for (old, new, reason) in [
        (
            "export function run(){ return shared; }",
            "export const shared=1;",
            "shared",
        ),
        (
            "export function run(){ return missing; }",
            "export {};",
            "missing",
        ),
    ] {
        let s = Service::new(&[
            ("global.ts", "const shared=2;"),
            ("old.ts", old),
            ("new.ts", new),
        ]);
        let text = plan(&s, json!([moving("run", "new.ts")]), 1);
        assert!(text.contains(reason), "{text}");
        assert_eq!(read(&s, "old.ts"), old);
    }
    let s = Service::new(&[(
        "old.ts",
        "function helper() {}\nexport function run(){ helper(); }\nhelper();",
    )]);
    let text = plan(
        &s,
        json!([moving("run", "new.ts"), moving("helper", "new.ts")]),
        1,
    );
    assert!(text.contains("old.ts:3:"), "{text}");
}

#[test]
fn explicitly_forward_an_export_without_changing_importers() {
    let client = "import type { Job } from './old'; export type Task=Job;";
    let s = Service::new(&[("old.ts", "export type Job=string;"), ("client.ts", client)]);
    let mut edit = moving("Job", "new.ts");
    edit["reexport"] = json!(true);
    plan(&s, json!([edit]), 0);
    assert!(read(&s, "old.ts").contains("export type { Job }"));
    assert_eq!(read(&s, "client.ts"), client);
}

#[test]
fn only_mocks_of_the_old_path_and_moved_name_are_rows() {
    let test = "vi.mock('./old', () => ({ run: vi.fn() }));\njest.mock('./old');\nvi.mock('./old', () => ({ keep: vi.fn() }));\nvi.mock('./elsewhere');\n";
    let s = Service::new(&[
        ("old.ts", "export function run(){}\nexport const keep = 1;"),
        ("old.test.ts", test),
    ]);
    let text = plan(&s, json!([moving("run", "new.ts")]), 0);
    assert_eq!(
        text.matches("still names the old module").count(),
        2,
        "{text}"
    );
    assert!(
        text.contains("old.test.ts:1:1 vi.mock") && text.contains("old.test.ts:2:1 jest.mock"),
        "{text}"
    );
    assert_eq!(read(&s, "old.test.ts"), test);
}

#[test]
fn match_each_importers_module_style_and_merge_into_value_imports() {
    let s = Service::of(support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"paths":{"@/*":["./src/*"]}}}"#,
        ),
        ("src/index.ts", "export type { Task } from './lib';"),
        (
            "src/lib.ts",
            "export type Task = number; export const value=1;",
        ),
        (
            "src/use.ts",
            "import type { Task } from '@/index';\nimport { value } from '@/lib';\nexport const x: Task=value;",
        ),
        (
            "src/alias.ts",
            "import type { Task } from '@/index';\nexport type A=Task;",
        ),
        (
            "src/relative.ts",
            "import type { Task } from './index';\nexport type A=Task;",
        ),
    ]));
    let mut edit = remove("Task");
    edit["file"] = json!("src/index.ts");
    plan(&s, json!([edit]), 0);
    assert!(read(&s, "src/alias.ts").contains("from '@/lib'"));
    assert!(read(&s, "src/relative.ts").contains("from './lib'"));
    assert!(read(&s, "src/use.ts").starts_with("import { value, type Task } from '@/lib';"));
}

#[test]
fn replace_the_last_import_when_the_old_file_needs_a_moved_name() {
    let s = Service::new(&[
        ("dep.ts", "export const a=1;"),
        (
            "old.ts",
            "import { a } from './dep';\n\nexport function run() {return a;}\n\nexport const x=run();\n",
        ),
    ]);
    plan(&s, json!([moving("run", "new.ts")]), 0);
    assert_eq!(
        read(&s, "old.ts"),
        "import { run } from './new';\n\nexport const x=run();\n"
    );
}

#[test]
fn dropping_an_import_preserves_the_next_declarations_initial_jsdoc() {
    let s = Service::new(&[
        (
            "old.ts",
            "import { value } from './dep';\n\n/** Stays. */\nexport const x=2;\nexport function run(){ return value; }\n",
        ),
        ("dep.ts", "export const value=1;"),
    ]);
    plan(&s, json!([moving("run", "new.ts")]), 0);
    assert_eq!(read(&s, "old.ts"), "/** Stays. */\nexport const x=2;\n");
}

#[test]
fn applied_mock_rows_use_the_new_line_even_when_an_import_splits() {
    let s = Service::new(&[
        ("old.ts", "export function run(){} export const keep=1;"),
        (
            "test.ts",
            "import { run, keep } from './old';\nvi.mock('./old');\nrun(); void keep;",
        ),
    ]);
    let edit = json!({"edits":[moving("run","new.ts")]});
    std::fs::write(s.fixture.path("batch.json"), edit.to_string()).unwrap();
    let preview = s.run(&["--edit-batch", "batch.json", "--plan", "m.json"]);
    assert!(preview.status.success(), "{preview:?}");
    let applied = s.command().args(["--apply", "m.json"]).output().unwrap();
    let text = String::from_utf8(applied.stdout).unwrap();
    assert!(
        applied.status.success() && text.contains("test.ts:3:1 vi.mock"),
        "{text}"
    );
    assert_eq!(
        read(&s, "test.ts").lines().nth(2),
        Some("vi.mock('./old');")
    );
}

#[test]
fn a_reexport_can_lead_to_a_named_default_or_a_locally_exported_declaration() {
    let s = Service::new(&[
        (
            "lib.ts",
            "export default function render(){}\nfunction f(){}\nexport { f as run };",
        ),
        (
            "index.ts",
            "export { default as Widget, run as start } from './lib';",
        ),
        (
            "client.ts",
            "import { Widget, start } from './index';\nWidget(); start();",
        ),
    ]);
    plan(&s, json!([remove("Widget"), remove("start")]), 0);
    let client = read(&s, "client.ts");
    assert!(
        client.contains("default as Widget")
            && client.contains("run as start")
            && client.contains("from './lib'"),
        "{client}"
    );
}

#[test]
fn another_route_to_the_same_declaration_does_not_need_repointing() {
    let other = "import * as mod from './lib';\nmod.run();";
    let s = Service::new(&[
        ("lib.ts", "export function run(){}"),
        ("index.ts", "export { run } from './lib';"),
        ("app.ts", "import { run } from './index'; run();"),
        ("other.ts", other),
    ]);
    let report = plan(&s, json!([remove("run")]), 0);
    assert!(report.contains("1 importer"), "{report}");
    assert_eq!(read(&s, "other.ts"), other);
}

#[test]
fn a_mock_can_be_the_only_mention_of_a_module_alias() {
    let s = Service::of(support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"paths":{"@/*":["./src/*"]}}}"#,
        ),
        ("src/old.ts", "export function run(){}"),
        ("src/test.ts", "vi.mock('@/old', () => ({ run: vi.fn() }));"),
    ]));
    let mut edit = moving("run", "src/new.ts");
    edit["file"] = json!("src/old.ts");
    let report = plan(&s, json!([edit]), 0);
    assert!(
        report.contains("src/test.ts:1:1 vi.mock('@/old') still names the old module"),
        "{report}"
    );
}

#[test]
fn moving_into_a_file_with_only_an_import_removes_the_self_import() {
    let s = Service::new(&[
        ("old.ts", "export function run(){}"),
        ("new.ts", "import { run } from './old';\n"),
    ]);
    plan(&s, json!([moving("run", "new.ts")]), 0);
    assert_eq!(read(&s, "new.ts"), "export function run(){}\n");
}

#[test]
fn repoint_a_dynamic_alias_without_changing_the_destructured_local() {
    let s = with_promises(&[
        ("lib.ts", "export function run(){}"),
        ("index.ts", "export { run as start } from './lib';"),
        (
            "app.ts",
            "export async function f(){ const { start } = await import('./index'); start(); (await import('./index')).start(); }",
        ),
    ]);
    plan(&s, json!([remove("start")]), 0);
    let app = read(&s, "app.ts");
    assert!(
        app.contains("{ run: start } = await import('./lib')")
            && app.contains("(await import('./lib')).run();"),
        "{app}"
    );
}

#[test]
fn a_local_or_carried_import_must_not_duplicate_a_destination_binding() {
    for (source, names) in [
        (
            "function helper() {}\nexport function run(){helper();}",
            vec!["run", "helper"],
        ),
        (
            "import { helper } from './dep';\nexport function run(){helper();}",
            vec!["run"],
        ),
    ] {
        let dest = "export function helper() {}";
        let s = Service::new(&[
            ("old.ts", source),
            ("new.ts", dest),
            ("dep.ts", "export function helper(){}"),
        ]);
        let edits: Vec<_> = names.iter().map(|name| moving(name, "new.ts")).collect();
        let report = plan(&s, json!(edits), 1);
        assert!(report.contains("helper"), "{report}");
        assert_eq!(read(&s, "new.ts"), dest);
    }
}

#[test]
fn only_explicit_reexports_can_be_removed_and_forwarding_is_optional() {
    let s = Service::new(&[
        ("lib.ts", "export function run(){}"),
        ("index.ts", "export * from './lib';"),
    ]);
    let report = plan(&s, json!([remove("run")]), 1);
    assert!(report.contains("export *"), "{report}");
    let s = Service::new(&[("old.ts", "export function run(){}")]);
    let mut edit = moving("run", "new.ts");
    edit["reexport"] = Value::Null;
    plan(&s, json!([edit]), 0);
    assert!(!read(&s, "old.ts").contains("run"));
}

#[test]
fn split_operations_preserve_the_order_and_merge_new_groups() {
    let s = Service::new(&[
        (
            "lib.ts",
            "export function run(){}\nexport type Task=number;",
        ),
        ("index.ts", "export { run, type Task } from './lib';"),
        (
            "client.ts",
            "import { run } from './index';\nimport type { Task } from './index';\nrun(); export type Job=Task;",
        ),
    ]);
    plan(&s, json!([remove("run"), remove("Task")]), 0);
    let client = read(&s, "client.ts");
    assert!(
        client.starts_with("import { run, type Task } from './lib';\nrun();"),
        "{client}"
    );
}

#[test]
fn a_forwarded_export_keeps_importers_but_still_reports_the_old_mock() {
    let test = "vi.mock('./old');\nimport { run } from './old';\nrun();";
    let s = Service::new(&[
        ("old.ts", "export function run() {}"),
        ("app.test.ts", test),
    ]);
    let mut edit = moving("run", "new.ts");
    edit["reexport"] = json!(true);
    let report = plan(&s, json!([edit]), 0);
    assert!(report.contains("app.test.ts:1:1 vi.mock"), "{report}");
    assert_eq!(read(&s, "app.test.ts"), test);
}

#[test]
fn carried_imports_reuse_an_existing_path_to_the_same_module() {
    let s = Service::of(support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"paths":{"@/*":["./src/*"]}}}"#,
        ),
        ("src/dep.ts", "export const base = 1;"),
        (
            "src/old.ts",
            "import { base } from '@/dep';\nexport function run(){return base;}",
        ),
        (
            "src/new.ts",
            "import { base } from './dep';\nexport const seed=base;",
        ),
    ]));
    let mut edit = moving("run", "src/new.ts");
    edit["file"] = json!("src/old.ts");
    plan(&s, json!([edit]), 0);
    let new = read(&s, "src/new.ts");
    assert_eq!(new.matches("import").count(), 1, "{new}");
    assert!(
        new.contains("from './dep'") && new.contains("return base;"),
        "{new}"
    );
}

#[test]
fn a_final_group_takes_its_blank_separator_with_it() {
    let s = Service::new(&[(
        "old.ts",
        "export const kept = 1;\n\n/** Moves. */\nexport function run(){}\n\nexport function again(){ run(); }\n",
    )]);
    plan(
        &s,
        json!([moving("run", "new.ts"), moving("again", "new.ts")]),
        0,
    );
    assert_eq!(read(&s, "old.ts"), "export const kept = 1;\n");
}

#[test]
fn private_dependencies_follow_their_users_and_only_shared_ones_become_exports() {
    let s = Service::new(&[(
        "old.ts",
        "interface IconProps { size: number }\nfunction size(x: IconProps){return x.size;}\nfunction helper(x: IconProps){return size(x);}\nexport function run(x: IconProps){return helper(x);}\nexport function other(x: IconProps){return run(x);}\n",
    )]);
    let result = plan(&s, json!([moving("run", "new.ts")]), 0);
    let old = read(&s, "old.ts");
    let new = read(&s, "new.ts");
    assert!(
        old.contains("export interface IconProps")
            && !old.contains("helper")
            && !old.contains("function size"),
        "{old}"
    );
    assert!(
        new.contains("import type { IconProps }")
            && new.contains("function size")
            && new.contains("function helper"),
        "{new}"
    );
    for label in [
        "old.ts:1:11 IconProps is now exported",
        "old.ts:2:10 size moves along",
        "old.ts:3:10 helper moves along",
    ] {
        assert!(result.contains(label), "{result}");
    }
    assert!(
        !result.contains("import values from each other"),
        "{result}"
    );
}

#[test]
fn a_new_value_cycle_is_a_warning() {
    let s = Service::new(&[(
        "old.ts",
        "export const base=1;\nexport function run(){return base;}\nexport const other=run();",
    )]);
    let text = plan(&s, json!([moving("run", "new.ts")]), 0);
    assert!(
        text.contains("old.ts and new.ts import values from each other"),
        "{text}"
    );
}

#[test]
fn a_move_name_only_selects_top_level_declarations() {
    let s = Service::new(&[(
        "old.ts",
        "export function run(){}\nexport function f(){ function run(){} run(); }",
    )]);
    plan(&s, json!([moving("run", "new.ts")]), 0);
    assert_eq!(read(&s, "new.ts"), "export function run(){}\n");
    assert!(read(&s, "old.ts").contains("function f(){ function run(){} run(); }"));
}

#[test]
fn a_whole_module_consumer_blocks_only_repointing() {
    let client =
        "import * as mod from './old';\nconst a = Object.keys(mod);\nconst b = Object.keys(mod);";
    let s = Service::new(&[("old.ts", "export function run(){}"), ("client.ts", client)]);
    let mut edit = moving("run", "new.ts");
    let refusal = plan(&s, json!([edit]), 1);
    assert!(
        refusal.contains("reexport")
            && refusal.contains("2 places")
            && refusal.matches("gap: ").count() == 1,
        "{refusal}"
    );
    edit["reexport"] = json!(true);
    plan(&s, json!([edit]), 0);
    assert_eq!(read(&s, "client.ts"), client);
    assert!(read(&s, "old.ts").contains("export { run }"));
}

#[test]
fn repointing_follows_the_replaced_specifier_among_unrelated_imports() {
    let s = Service::of(support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"paths":{"@/*":["./src/*"]}}}"#,
        ),
        ("src/index.ts", "export { run } from './lib';"),
        ("src/lib.ts", "export function run(){}"),
        ("src/a.ts", "export {};"),
        ("src/b.ts", "export {};"),
        (
            "src/use.ts",
            "import '@/a';\nimport '@/b';\nimport { run } from './index';\nrun();",
        ),
        (
            "src/alias.ts",
            "import './a';\nimport './b';\nimport { run } from '@/index';\nrun();",
        ),
    ]));
    let mut edit = remove("run");
    edit["file"] = json!("src/index.ts");
    plan(&s, json!([edit]), 0);
    assert!(read(&s, "src/use.ts").contains("from './lib'"));
    assert!(read(&s, "src/alias.ts").contains("from '@/lib'"));
}

#[test]
fn a_new_value_cycle_can_close_an_existing_import_and_the_applied_helper_row_follows_it() {
    let s = Service::new(&[
        (
            "old.ts",
            "export const base=1;\nfunction helper(){return 1;}\nexport function run(){return helper();}\nexport const x=run();",
        ),
        (
            "new.ts",
            "import { base } from './old';\nexport const seed=base;\n",
        ),
    ]);
    std::fs::write(
        s.fixture.path("batch.json"),
        json!({"edits":[moving("run","new.ts")]}).to_string(),
    )
    .unwrap();
    let preview = s.run(&["--edit-batch", "batch.json", "--plan", "p.json"]);
    assert!(preview.status.success(), "{preview:?}");
    let applied = s.command().args(["--apply", "p.json"]).output().unwrap();
    let result = String::from_utf8(applied.stdout).unwrap();
    assert!(
        result.contains("old.ts and new.ts import values from each other"),
        "{result}"
    );
    let line = read(&s, "new.ts")
        .lines()
        .position(|line| line.starts_with("function helper"))
        .unwrap()
        + 1;
    assert!(
        result.contains(&format!("new.ts:{line}:10 helper moves along")),
        "{result}"
    );
}
