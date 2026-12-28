//! New named edits must survive both preparation and replay of a saved plan.
mod support;
use serde_json::{Value, json};
use std::process::Command;
use support::Fixture;

fn run(f: &Fixture, args: &[&str], code: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(args)
        .arg("--json")
        .current_dir(&f.root)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(code), "{args:?} {output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn prepare(f: &Fixture, edits: Value, code: i32) -> Value {
    std::fs::write(f.path("edits.json"), json!({"edits":edits}).to_string()).unwrap();
    let doc = run(
        f,
        &["--edit-batch", "edits.json", "--plan", "plan.json"],
        code,
    );
    assert_eq!(f.path("plan.json").exists(), code == 0, "{doc}");
    doc
}

fn apply(source: &str, edit: Value) -> String {
    let f = Fixture::new(&[("app.ts", source)]);
    prepare(&f, json!([edit]), 0);
    assert_eq!(std::fs::read_to_string(f.path("app.ts")).unwrap(), source);
    run(&f, &["--apply", "plan.json"], 0);
    std::fs::read_to_string(f.path("app.ts")).unwrap()
}

fn import(operation: &str, fragment: &str) -> Value {
    json!({"operation":operation,"file":"app.ts","fragment":fragment})
}

#[test]
fn named_imports_match_exact_modules_aliases_and_type_kinds() {
    let original = "import D, { A, type B as T, C } from './lib';\nexport { D, A, C };\n";
    let with_new = apply(
        original,
        import("add_import", "import { foo as bar } from \"./lib\";"),
    );
    assert_eq!(with_new, original.replace("T, C", "T, C, foo as bar"));
    for (spec, expected) in [
        ("A", "type B as T, C"),
        ("type B as T", "A, C"),
        ("C", "A, type B as T"),
    ] {
        let result = apply(
            original,
            import(
                "remove_import",
                &format!("import {{ {spec} }} from './lib';"),
            ),
        );
        assert_eq!(result, original.replace("A, type B as T, C", expected));
    }
    let result = apply(
        "import D, { a } from './lib';\nD();",
        import("remove_import", "import {a} from './lib';"),
    );
    assert_eq!(result, "import D from './lib';\nD();");
    let result = apply(
        "import type { X } from './x';\nexport {};",
        import("remove_import", "import type { X } from './x';"),
    );
    assert_eq!(result.trim(), "export {};");
    for source in ["", "export {};", "'use client';\nexport {};"] {
        let added = apply(
            source,
            import("add_import", "import type { Foo } from './lib';"),
        );
        assert!(
            added.contains("import type { Foo } from './lib';"),
            "{added}"
        );
        if source.starts_with("'use client'") {
            assert!(added.starts_with("'use client';"));
        }
    }
}

#[test]
fn duplicate_wrong_or_ambiguous_imports_never_write_a_plan() {
    let source = "import { a, type B as T } from './m';\nconst taken=1;";
    for (op, fragment) in [
        ("add_import", "import { a } from './x';"),
        ("add_import", "import { c as taken } from './m';"),
        ("add_import", "import { b } from './m'; foo();"),
        ("remove_import", "import {a} from './M';"),
        ("remove_import", "import {B as T} from './m';"),
        ("remove_import", "import {type B} from './m';"),
    ] {
        let f = Fixture::new(&[("app.ts", source)]);
        prepare(&f, json!([import(op, fragment)]), 1);
        assert_eq!(std::fs::read_to_string(f.path("app.ts")).unwrap(), source);
    }
    let f = Fixture::new(&[("app.ts", "import {a} from './m'; import {b} from './m';")]);
    prepare(
        &f,
        json!([import("add_import", "import {c} from './m';")]),
        1,
    );
}

#[test]
fn named_imports_share_stale_checks_with_body_edits() {
    let original = "import { a } from './m';\nfunction run(){return a()}";
    let f = Fixture::new(&[("app.ts", original)]);
    prepare(
        &f,
        json!([import("add_import","import { b } from './m';"),{"operation":"replace_body","file":"app.ts","name":"run","fragment":"{return b()}"}]),
        0,
    );
    std::fs::write(f.path("app.ts"), "// changed").unwrap();
    run(&f, &["--apply", "plan.json"], 1);
    assert_eq!(
        std::fs::read_to_string(f.path("app.ts")).unwrap(),
        "// changed"
    );
}

fn property(action: &str, owner: &str, fragment: &str) -> Value {
    json!({"operation":action,"name":owner,"file":"app.ts","fragment":fragment})
}

#[test]
fn object_members_stay_with_the_selected_owner_including_zod_calls() {
    for source in [
        "const obj = { a: 1, b: 2 };",
        "const obj = z.object({ a: 1, b: 2 });",
        "const obj = { a: 1, b: 2 } as const;",
    ] {
        for (op, fragment, expected) in [
            (
                "insert_member",
                "c: z.string()",
                "a: 1, b: 2, c: z.string()",
            ),
            ("replace_member", "a: 9", "a: 9, b: 2"),
            ("delete_member", "b", "a: 1"),
        ] {
            assert_eq!(
                apply(source, property(op, "obj", fragment)),
                source.replace("a: 1, b: 2", expected)
            );
        }
    }
    assert_eq!(
        apply("const obj={a: 1,}", property("delete_member", "obj", "a")),
        "const obj={}"
    );
    assert_eq!(
        apply("const obj={}", property("insert_member", "obj", "a: 1")),
        "const obj={a: 1}"
    );
}

#[test]
fn interfaces_and_type_aliases_can_change_one_member_without_changing_the_next() {
    for source in [
        "interface Shape { a: string; b?: number }",
        "type Shape = { a: string; b?: number };",
    ] {
        for (operation, fragment, expected) in [
            (
                "insert_member",
                "c: boolean",
                "a: string; b?: number; c: boolean",
            ),
            ("replace_member", "a: number", "a: number; b?: number"),
            ("delete_member", "b", "a: string; "),
        ] {
            assert_eq!(
                apply(source, property(operation, "Shape", fragment)),
                source.replace("a: string; b?: number", expected)
            );
        }
    }
}

#[test]
fn member_selection_refuses_duplicate_keys_dynamic_keys_and_nonunique_owners() {
    for (source, op, fragment) in [
        ("const obj={a:1}", "insert_member", "'a': 2"),
        ("const obj={'a':1,a:2}", "delete_member", "a"),
        ("const obj={...other, a: 1}", "delete_member", "a"),
        ("const obj={ [name]:1 }", "insert_member", "a: 3"),
        ("const obj={x:1}", "replace_member", "y: 2"),
        ("const obj={a:1}", "replace_member", "a:0, b:2"),
        ("const obj=z.merge({},{})", "insert_member", "a:2"),
        (
            "function a(){ const obj={} } function b(){ const obj={} }",
            "insert_member",
            "a:1",
        ),
        ("interface obj { a: 1 }", "insert_member", "a:2"),
    ] {
        let f = Fixture::new(&[("app.ts", source)]);
        prepare(&f, json!([property(op, "obj", fragment)]), 1);
    }
}

#[test]
fn member_fragments_follow_the_target_file_grammar() {
    assert_eq!(
        apply(
            "const obj={}",
            property("insert_member", "obj", "n: <number>value")
        ),
        "const obj={n: <number>value}"
    );
    let f = Fixture::new(&[("app.tsx", "const obj={}")]);
    prepare(
        &f,
        json!([{"operation":"insert_member","file":"app.tsx","name":"obj","fragment":"render: <div />"}]),
        0,
    );
    run(&f, &["--apply", "plan.json"], 0);
    assert_eq!(
        std::fs::read_to_string(f.path("app.tsx")).unwrap(),
        "const obj={render: <div />}"
    );
}

#[test]
fn replace_one_complete_declaration_and_its_signature() {
    let before =
        "/** doc */\nexport function process(a: number): number { return a; }\nconst after = 3;";
    let replacement = "export function process(a: string, b: number): string { return a + b; }";
    assert_eq!(
        apply(
            before,
            property("replace_declaration", "process", replacement)
        ),
        format!("/** doc */\n{replacement}\nconst after = 3;")
    );
    let var = "export const fn = (n: number) => n;";
    let changed = "export const fn = (n: number, fallback: number) => n || fallback;";
    assert_eq!(
        apply(var, property("replace_declaration", "fn", changed)),
        changed
    );
    let f = Fixture::new(&[("app.ts", before)]);
    for bad in [
        "function wrong(){}",
        "function process(){} extra()",
        "const process=1;",
        "function process(",
    ] {
        prepare(
            &f,
            json!([property("replace_declaration", "process", bad)]),
            1,
        );
    }
    let f = Fixture::new(&[("app.ts", "const x = 1, y = 2;")]);
    prepare(
        &f,
        json!([property("replace_declaration", "x", "const x = 42;")]),
        1,
    );
}

fn project_preview(service: &support::service::Service, edit: Value, code: i32) -> Value {
    let f = &service.fixture;
    std::fs::write(f.path("edits.json"), json!({"edits":[edit]}).to_string()).unwrap();
    let args = ["--edit-batch", "edits.json", "--json"];
    let output = service.both(&args);
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let doc: Value = serde_json::from_slice(&output.stdout).unwrap();
    let plan = service.run(&[&args[..], &["--plan", "plan.json"]].concat());
    assert_eq!(plan.status.code(), Some(code), "{plan:?}");
    assert_eq!(f.path("plan.json").exists(), code == 0);
    doc
}

#[test]
fn a_move_imports_a_name_still_used_in_the_old_file_and_binds_its_callers() {
    let source = "export function run(n: number) { return n + 1; }\nexport const value = run(1);";
    let dest = "export const untouched = true;\n";
    let service = support::service::Service::new(&[
        ("old.ts", source),
        ("new.ts", dest),
        ("client.ts", "import { run as go } from './old'; go(2);"),
    ]);
    let doc = project_preview(
        &service,
        json!({"operation":"move_declaration","name":"run","file":"old.ts","to":"new.ts"}),
        0,
    );
    let f = &service.fixture;
    assert!(doc.to_string().contains("import { run } from"), "{doc}");
    assert_eq!(std::fs::read_to_string(f.path("old.ts")).unwrap(), source);
    assert_eq!(std::fs::read_to_string(f.path("new.ts")).unwrap(), dest);
    run(f, &["--apply", "plan.json"], 0);
    let moved = std::fs::read_to_string(f.path("new.ts")).unwrap();
    assert!(moved.contains("export function run(n: number)"), "{moved}");
    let after = service.both(&["--references", "--name", "run", "new.ts", "--json"]);
    assert!(after.status.success(), "{after:?}");
    let answer: Value = serde_json::from_slice(&after.stdout).unwrap();
    assert_eq!(
        answer["groups"][0]["declarations"][0]["location"]["file"],
        "new.ts"
    );
    assert!(
        answer["groups"][0]["occurrences"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["name"] == "go")
    );
}

#[test]
fn moves_reject_collisions_captures_and_stale_destinations() {
    for (source, dest) in [
        ("export function run(){}", "const run=1;"),
        ("function run(){}", "export {};"),
    ] {
        let service = support::service::Service::new(&[("old.ts", source), ("new.ts", dest)]);
        project_preview(
            &service,
            json!({"operation":"move_declaration","name":"run","file":"old.ts","to":"new.ts"}),
            1,
        );
    }
    let source = "export function run(){}";
    let service = support::service::Service::new(&[("old.ts", source), ("new.ts", "export {};")]);
    project_preview(
        &service,
        json!({"operation":"move_declaration","name":"run","file":"old.ts","to":"new.ts"}),
        0,
    );
    let f = &service.fixture;
    std::fs::write(f.path("new.ts"), "// changed").unwrap();
    run(f, &["--apply", "plan.json"], 1);
    assert_eq!(std::fs::read_to_string(f.path("old.ts")).unwrap(), source);
}

#[test]
fn a_move_preserves_type_only_exports_and_requires_a_distinct_project_destination() {
    let svc = support::service::Service::new(&[
        ("old.ts", "export interface Args { n: number }"),
        ("sub/new.ts", "export {};"),
        (
            "use.ts",
            "import type { Args } from './old'; const value:Args={n:1};",
        ),
    ]);
    project_preview(
        &svc,
        json!({"operation":"move_declaration","file":"old.ts","name":"Args","to":"sub/new.ts"}),
        0,
    );
    run(&svc.fixture, &["--apply", "plan.json"], 0);
    let source = std::fs::read_to_string(svc.fixture.path("old.ts")).unwrap();
    assert!(!source.contains("Args"), "{source}");
    let importer = std::fs::read_to_string(svc.fixture.path("use.ts")).unwrap();
    assert!(
        importer.contains("import type { Args } from './sub/new';"),
        "{importer}"
    );
    let f = Fixture::new(&[
        ("old.ts", "export function f(){}"),
        ("new.ts", "export {};"),
    ]);
    prepare(
        &f,
        json!([{"operation":"move_declaration","file":"old.ts","name":"f","to":"new.ts"}]),
        1,
    );
    let svc = support::service::Service::new(&[
        ("old.ts", "export function f(){}"),
        ("new.ts", "export {};"),
    ]);
    project_preview(
        &svc,
        json!({"operation":"move_declaration","file":"old.ts","name":"f","to":"old.ts"}),
        1,
    );
}

#[test]
fn rename_checks_the_rebound_project_and_keeps_aliases_comments_and_shadows() {
    let service = support::service::Service::new(&[
        ("lib.ts", "export function run(){return 'run'} // run"),
        ("barrel.ts", "export { run } from './lib';"),
        (
            "app.ts",
            "import { run as start } from './barrel'; start(); function shadow(run:number) {return run;}",
        ),
        ("test.ts", "import { run } from './lib'; run();"),
    ]);
    let doc = project_preview(
        &service,
        json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
        0,
    );
    assert!(doc.to_string().contains("launch"));
    assert_eq!(
        doc["verification"],
        json!({"renamed":5,"remaining":0,"scope":"references"})
    );
    let f = &service.fixture;
    run(f, &["--apply", "plan.json"], 0);
    assert_eq!(
        std::fs::read_to_string(f.path("lib.ts")).unwrap(),
        "export function launch(){return 'run'} // run"
    );
    assert_eq!(
        std::fs::read_to_string(f.path("barrel.ts")).unwrap(),
        "export { launch } from './lib';"
    );
    assert_eq!(
        std::fs::read_to_string(f.path("app.ts")).unwrap(),
        "import { launch as start } from './barrel'; start(); function shadow(run:number) {return run;}"
    );
    assert_eq!(
        std::fs::read_to_string(f.path("test.ts")).unwrap(),
        "import { launch } from './lib'; launch();"
    );
    let remaining = service.both(&["--references", "--name", "run", "lib.ts", "--json"]);
    assert_eq!(remaining.status.code(), Some(1), "{remaining:?}");
    let answer: Value = serde_json::from_slice(&remaining.stdout).unwrap();
    assert_eq!(answer["outcome"], "not_found");
    assert_eq!(answer["candidates"], json!([]));
    // Only the parameter of `shadow` still has the name.
    assert_eq!(answer["declaredElsewhere"], true);
}

#[test]
fn rename_refuses_capture_bad_names_and_ambiguous_selections() {
    let service = support::service::Service::new(&[
        ("lib.ts", "export function run(){}"),
        (
            "app.ts",
            "import { run } from './lib'; function f(launch:()=>void){run();}",
        ),
        ("other.ts", "export function run(){}"),
    ]);
    for name in ["launch", "not valid", "return", "run"] {
        project_preview(
            &service,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":name}),
            1,
        );
    }
    project_preview(
        &service,
        json!({"operation":"rename_symbol","name":"run","to":"go"}),
        1,
    );
}

#[test]
fn renaming_one_binding_checks_utf16_coordinates_and_refuses_shorthands() {
    let service = support::service::Service::new(&[
        ("lib.ts", "export const value=3;"),
        (
            "app.ts",
            "import { value } from './lib'; const s='😀'; export const f=value+value;",
        ),
    ]);
    project_preview(
        &service,
        json!({"operation":"rename_symbol","file":"lib.ts","name":"value","to":"π"}),
        0,
    );
    run(&service.fixture, &["--apply", "plan.json"], 0);
    assert_eq!(
        std::fs::read_to_string(service.fixture.path("app.ts")).unwrap(),
        "import { π } from './lib'; const s='😀'; export const f=π+π;"
    );
    let service =
        support::service::Service::new(&[("lib.ts", "export const value=3; const obj={value};")]);
    project_preview(
        &service,
        json!({"operation":"rename_symbol","file":"lib.ts","name":"value","to":"price"}),
        1,
    );
}

#[test]
fn a_move_cannot_capture_an_existing_use_or_change_import_meta() {
    for (source, destination) in [
        ("export function run(){}", "export const val=run();"),
        (
            "export function run(){return import.meta.url;}",
            "export {};",
        ),
    ] {
        let svc = support::service::Service::new(&[
            ("old.ts", source),
            ("nested/new.ts", destination),
            ("data.ts", "export type Item=number;"),
            ("nested/data.ts", "export type Item=string;"),
        ]);
        project_preview(
            &svc,
            json!({"operation":"move_declaration","file":"old.ts","name":"run","to":"nested/new.ts"}),
            1,
        );
    }
    let svc = support::service::Service::new(&[
        (
            "old.ts",
            "export function run(n:number):number{return n==0?0:run(n-1)}",
        ),
        ("new.ts", "export {};"),
    ]);
    project_preview(
        &svc,
        json!({"operation":"move_declaration","file":"old.ts","name":"run","to":"new.ts"}),
        0,
    );
}

#[test]
fn new_imports_preserve_file_pragmas_and_the_first_declarations_docs() {
    for eol in ["\r", "\n", "\r\n", "\u{2028}", "\u{2029}"] {
        let header = [
            "#!/usr/bin/env node",
            "/// <reference path='./defs.ts' />",
            "// @ts-check",
            "/* @jsxRuntime automatic */",
        ]
        .join(eol);
        let body = format!("/** keep this */{eol}export const value = 1;");
        let add = "import { run } from './lib';";
        // JSDoc after a token requires CR or LF in TypeScript, even
        // though the other two separators end a line comment.
        let body = if eol.contains(['\r', '\n']) {
            body
        } else {
            let f = Fixture::new(&[("app.ts", &format!("{header}{eol}{body}"))]);
            let rejected = prepare(&f, json!([import("add_import", add)]), 1);
            assert_eq!(rejected["error"]["kind"], "Attachment");
            "export const value = 1;".to_owned()
        };
        let source = format!("{header}{eol}{body}");
        assert_eq!(
            apply(&source, import("add_import", add)),
            format!("{header}{eol}{add}{eol}{body}")
        );
    }
}

#[test]
fn removing_a_binding_cannot_erase_default_comments_or_activate_late_pragmas() {
    for source in [
        "import D /* keep */, { a } from './lib';",
        "import {a} from './lib';\n// @ts-nocheck\nconst x = 2;",
    ] {
        let f = Fixture::new(&[("app.ts", source)]);
        prepare(
            &f,
            json!([import("remove_import", "import {a} from './lib';")]),
            1,
        );
    }
}

#[test]
fn imports_check_lexical_scope_and_preserve_separators() {
    let add = import("add_import", "import {x} from './m';");
    for source in [
        "export default config({x:1});",
        "if(cond){const x=1;}",
        "declare module 'x' {}",
        "const f=function x(){};",
    ] {
        assert!(apply(source, add.clone()).contains("import { x }"));
    }
    for source in [
        "if(cond){var x=1;}",
        "const {a:x}=o;",
        "import x from './x';",
        "import * as x from './x';",
        "export class x {}",
    ] {
        let f = Fixture::new(&[("app.ts", source)]);
        prepare(&f, json!([add]), 1);
    }
    for prefix in ["export import", "declare import", "import defer"] {
        let f = Fixture::new(&[("app.ts", "export {};")]);
        prepare(
            &f,
            json!([import("add_import", &format!("{prefix} {{x}} from './m';"))]),
            1,
        );
    }
    let remove = import("remove_import", "import {x} from './m';");
    for (source, result) in [
        ("import D,{x}from './m';", "import D from './m';"),
        (
            "import {a,\u{feff}x} from './m';",
            "import { a } from './m';",
        ),
    ] {
        assert_eq!(apply(source, remove.clone()), result);
    }
}

#[test]
fn member_separators_belong_to_the_syntax_before_comments() {
    for (source, op, fragment, expected) in [
        (
            "interface obj { a: string; b: number }",
            "replace_member",
            "a: number // note",
            "interface obj { a: number; // note\n b: number }",
        ),
        (
            "type obj = { a: string; }",
            "replace_member",
            "a: number; /* note */",
            "type obj = { a: number; /* note */ }",
        ),
        (
            "const obj={a:1,b:2}",
            "replace_member",
            "a:9,",
            "const obj={a:9,b:2}",
        ),
        (
            "const obj={a:1,}",
            "insert_member",
            "b:2,",
            "const obj={a:1, b:2,}",
        ),
        (
            "const obj={}",
            "insert_member",
            "a:1 // note",
            "const obj={a:1 // note\n}",
        ),
        (
            "const obj={a:1\u{feff},}",
            "delete_member",
            "a",
            "const obj={}",
        ),
        (
            "async function f(){const obj={}}",
            "insert_member",
            "b: await {x:1}",
            "async function f(){const obj={b: await {x:1}}}",
        ),
        (
            "function* f(){const obj={}}",
            "insert_member",
            "b: yield {x:1}",
            "function* f(){const obj={b: yield {x:1}}}",
        ),
    ] {
        assert_eq!(apply(source, property(op, "obj", fragment)), expected);
    }
    let f = Fixture::new(&[("app.ts", "interface Shape { a: string }")]);
    let refused = prepare(
        &f,
        json!([
            property("replace_member", "Shape", "a: number"),
            property("insert_member", "Shape", "b: boolean")
        ]),
        1,
    );
    assert_eq!(refused["error"]["kind"], "Conflict");
}

#[test]
fn declaration_identity_includes_namespace_segments_and_module_kind() {
    for (source, owner, fragment) in [
        ("namespace A.B {}", "A.B", "namespace A.C {}"),
        ("namespace A.B {}", "A.B", "namespace A {}"),
        ("namespace A.B {}", "A.B", "declare module 'A.B' {}"),
        ("declare module 'foo' {}", "foo", "namespace foo {}"),
        ("declare global {}", "global", "namespace global {}"),
        ("declare global {}", "global", "declare module 'global' {}"),
    ] {
        let f = Fixture::new(&[("app.ts", source)]);
        let doc = prepare(
            &f,
            json!([property("replace_declaration", owner, fragment)]),
            1,
        );
        assert_eq!(doc["error"]["kind"], "Boundary", "{doc}");
    }
    let replacement = "namespace A.B { export const n=1; }";
    assert_eq!(
        apply(
            "namespace A.B {}",
            property("replace_declaration", "A.B", replacement)
        ),
        replacement
    );
}

#[test]
fn case_clauses_end_on_the_replaced_statement_before_trailing_comments() {
    for clause in ["case 1", "default"] {
        let source = format!("switch(k) {{\n  {clause}:\n    const x=1;\n}}");
        let replacement = "const x=2; // done";
        assert_eq!(
            apply(&source, property("replace_declaration", "x", replacement)),
            source.replace("const x=1;", replacement)
        );
    }
}

#[test]
fn moves_cannot_change_script_scope_or_leave_writes_to_imports() {
    for (from, source, to, destination) in [
        ("old.ts", "export let run=0; run++;", "new.ts", "export {};"),
        ("old.ts", "export var run=0;", "new.ts", "export {};"),
        (
            "old.ts",
            "export function run(){}",
            "new.ts",
            "const globalHelper=42;",
        ),
        (
            "old.ts",
            "export function run(){}",
            "new.ts",
            "const x=42; export = x;",
        ),
        (
            "old.ts",
            "export function run(){}",
            "new.d.ts",
            "export {};",
        ),
        (
            "old.d.ts",
            "export function run():void;",
            "new.ts",
            "export {};",
        ),
    ] {
        let svc = support::service::Service::new(&[(from, source), (to, destination)]);
        project_preview(
            &svc,
            json!({"operation":"move_declaration","file":from,"name":"run","to":to}),
            1,
        );
    }
    let svc = support::service::Service::new(&[
        ("old.ts", "export type run=number;\nexport const run=1;"),
        ("new.ts", "export {};"),
    ]);
    project_preview(
        &svc,
        json!({"operation":"move_declaration","file":"old.ts","at":"2:14","to":"new.ts"}),
        1,
    );
}
#[test]
fn a_move_verifies_the_top_level_export_even_with_inner_names() {
    for destination in [
        "export function f(run:number){return run;}",
        "export {}; if (true) { const run = 42; void run; }",
        "export {}; console.log({run: 1});",
        "// @ts-check\n",
    ] {
        let svc = support::service::Service::new(&[
            ("old.ts", "export function run(){}"),
            ("new.ts", destination),
        ]);
        project_preview(
            &svc,
            json!({"operation":"move_declaration","file":"old.ts","name":"run","to":"new.ts"}),
            0,
        );
        run(&svc.fixture, &["--apply", "plan.json"], 0);
        let result = std::fs::read_to_string(svc.fixture.path("new.ts")).unwrap();
        assert!(result.starts_with(destination), "{result}");
    }
}

#[test]
fn rename_never_breaks_other_bindings_or_member_access() {
    let edit = json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"});
    let svc = support::service::Service::new(&[
        ("lib.ts", "export function run(){}"),
        ("other.ts", "export function launch(){}"),
        (
            "barrel.ts",
            "export * from './lib'; export * from './other';",
        ),
        ("app.ts", "import {launch} from './barrel'; launch();"),
    ]);
    let doc = project_preview(&svc, edit.clone(), 1);
    assert_eq!(doc["outcome"], "rejected", "{doc}");
    let svc = support::service::Service::new(&[(
        "lib.ts",
        "export function run(){} export function launch(){}",
    )]);
    let doc = project_preview(&svc, edit, 1);
    assert_eq!(doc["outcome"], "rejected", "{doc}");
    for name in ["eval", "arguments"] {
        project_preview(
            &svc,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":name}),
            1,
        );
    }
    let svc = support::service::Service::new(&[(
        "lib.ts",
        "export class C {constructor(public run:number){} read(){return this.run;} }",
    )]);
    project_preview(
        &svc,
        json!({"operation":"rename_symbol","file":"lib.ts","name":"C.run","to":"count"}),
        1,
    );
    let svc = support::service::Service::new(&[
        ("lib.ts", "export const Foo=1; export type Foo=number;"),
        ("app.ts", "import {Foo} from './lib'; const v:Foo=Foo;"),
    ]);
    project_preview(
        &svc,
        json!({"operation":"rename_symbol","file":"lib.ts","at":"1:14","to":"Bar"}),
        1,
    );
}

#[test]
fn a_same_spelled_default_or_explicit_alias_is_independent() {
    for (source, alias, expected) in [
        (
            "export default function run(){}",
            "import run from './lib';",
            "import run from './lib';",
        ),
        (
            "export function run(){}",
            "import {api as run} from './mid';",
            "import {api as run} from './mid';",
        ),
        (
            "export function run(){}",
            "import {run as run} from './lib';",
            "import {launch as run} from './lib';",
        ),
    ] {
        let mid = if source.contains("default") {
            "export {};"
        } else {
            "export {run as api} from './lib';"
        };
        let svc = support::service::Service::new(&[
            ("lib.ts", source),
            ("mid.ts", mid),
            ("app.ts", &format!("{alias} run(); export {{run}};")),
            ("barrel.ts", "export * from './app';"),
            ("client.ts", "import {run} from './barrel'; run();"),
        ]);
        project_preview(
            &svc,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
            0,
        );
        run(&svc.fixture, &["--apply", "plan.json"], 0);
        assert_eq!(
            std::fs::read_to_string(svc.fixture.path("app.ts")).unwrap(),
            format!("{expected} run(); export {{run}};")
        );
        assert_eq!(
            std::fs::read_to_string(svc.fixture.path("client.ts")).unwrap(),
            "import {run} from './barrel'; run();"
        );
    }
}

/// A name in quotes is a use of the export (`fixtures/symbol-uses.json`). A
/// rename edits none, so it is refused where one would no longer resolve.
#[test]
fn a_rename_never_breaks_an_export_that_is_named_in_quotes() {
    let edit = json!({"operation":"rename_symbol","file":"lib.ts","at":"1:17","to":"launch"});
    for other in [
        "export { \"run\" } from './lib';",
        "export { \"run\" as other } from './lib';",
        "import { \"run\" as run } from './lib'; run();",
    ] {
        let svc = support::service::Service::new(&[
            ("lib.ts", "export function run() {}"),
            ("other.ts", other),
        ]);
        let refused = project_preview(&svc, edit.clone(), 1);
        assert!(refused.to_string().contains("lose references"), "{refused}");
    }
    // The export keeps its own name, which the others import.
    let svc = support::service::Service::new(&[
        ("lib.ts", "function run() {} export { run as \"run\" };"),
        ("other.ts", "import { \"run\" as run } from './lib'; run();"),
    ]);
    let edit = json!({"operation":"rename_symbol","file":"lib.ts","at":"1:10","to":"launch"});
    project_preview(&svc, edit, 0);
    run(&svc.fixture, &["--apply", "plan.json"], 0);
    assert_eq!(
        std::fs::read_to_string(svc.fixture.path("lib.ts")).unwrap(),
        "function launch() {} export { launch as \"run\" };"
    );
}

#[test]
fn rename_distinguishes_array_and_rest_bindings_from_property_shorthand() {
    for source in [
        "export const [run]=[1];",
        "export const {...run}={x:1};",
        "export const {x:run}={x:1};",
    ] {
        let svc = support::service::Service::new(&[("lib.ts", source)]);
        project_preview(
            &svc,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
            0,
        );
        run(&svc.fixture, &["--apply", "plan.json"], 0);
        assert_eq!(
            std::fs::read_to_string(svc.fixture.path("lib.ts")).unwrap(),
            source.replace("run", "launch")
        );
    }
    let svc = support::service::Service::new(&[("lib.ts", "export const {run}=input;")]);
    project_preview(
        &svc,
        json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
        1,
    );
}

#[test]
fn mixed_structural_edits_share_one_project_preview_and_replay() {
    let source = concat!(
        "import { drop } from './lib';\r\n",
        "export const obj = { a: 1, b: 2 };\r\n",
        "export interface Shape { a: number; }\r\n",
        "export function get() { return drop; }\r\n",
    );
    let service = support::service::Service::new(&[
        ("app.ts", source),
        ("lib.ts", "export const drop=0;"),
        ("new.ts", "export const keep=1;"),
    ]);
    let edits = json!({"edits":[
        import("add_import","import { keep } from './new';"),
        property("insert_member","Shape","b: boolean"),
        property("replace_member","obj","a: keep"),
        property("delete_member","obj","b"),
        property("replace_declaration","get","export function get(): number { return keep; }"),
        import("remove_import","import { drop } from './lib';")
    ]});
    let f = &service.fixture;
    std::fs::write(f.path("edits.json"), edits.to_string()).unwrap();
    let preview = service.both(&["--edit-batch", "edits.json", "--json"]);
    assert!(preview.status.success(), "{preview:?}");
    let plan = service.run(&["--edit-batch", "edits.json", "--plan", "plan.json"]);
    assert!(plan.status.success(), "{plan:?}");
    let mut doc: Value =
        serde_json::from_slice(&std::fs::read(f.path("plan.json")).unwrap()).unwrap();
    doc["files"][0]["proposed"] = json!("export {};");
    std::fs::write(f.path("tampered.json"), doc.to_string()).unwrap();
    let refused = run(f, &["--apply", "tampered.json"], 1);
    assert!(refused.to_string().contains("Replay"), "{refused}");
    assert_eq!(std::fs::read_to_string(f.path("app.ts")).unwrap(), source);
    run(f, &["--apply", "plan.json"], 0);
    let after = std::fs::read_to_string(f.path("app.ts")).unwrap();
    assert_eq!(
        after.trim_start(),
        concat!(
            "import { keep } from './new';\r\n",
            "export const obj = { a: keep };\r\n",
            "export interface Shape { a: number; b: boolean }\r\n",
            "export function get(): number { return keep; }\r\n",
        )
    );
}

#[test]
fn a_refactoring_cannot_break_a_barrel_even_before_its_first_consumer() {
    for (source, other) in [
        ("export function run(){}", "export function launch(){}"),
        ("export type run=number;", "export type launch=string;"),
    ] {
        let service = support::service::Service::new(&[
            ("lib.ts", source),
            ("other.ts", other),
            (
                "barrel.ts",
                "export * from './lib'; export * from './other';",
            ),
        ]);
        let doc = project_preview(
            &service,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
            1,
        );
        assert_eq!(doc["outcome"], "rejected", "{doc}");
        assert!(
            doc["error"]["message"]
                .as_str()
                .unwrap()
                .contains("exports of `launch`"),
            "{doc}"
        );
    }
    for (destination, code) in [
        ("export * from './other';", 1),
        ("export * from './lib';", 0),
    ] {
        let service = support::service::Service::new(&[
            ("lib.ts", "export function run(){}"),
            ("other.ts", "export function run(){}"),
            ("barrel.ts", destination),
        ]);
        project_preview(
            &service,
            json!({"operation":"move_declaration","file":"lib.ts","name":"run","to":"barrel.ts"}),
            code,
        );
    }
}

#[test]
fn verification_includes_other_consumers_of_indirect_exports() {
    for (module, path, source) in [
        (
            "./other",
            "other.ts",
            "function x(){} export {x as 'launch'};",
        ),
        (
            "pkg",
            "node_modules/pkg/index.d.ts",
            "export declare function launch(): number;",
        ),
    ] {
        let barrel = format!("export * from './lib'; export * from '{module}';");
        let service = support::service::Service::new(&[
            ("lib.ts", "export function run(){}"),
            (path, source),
            ("barrel.ts", &barrel),
            ("app.ts", "import {launch as go} from './barrel'; go();"),
        ]);
        let doc = project_preview(
            &service,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
            1,
        );
        assert_eq!(doc["outcome"], "rejected", "{doc}");
    }
    let service = support::service::Service::new(&[
        ("lib.ts", "export function run(){}"),
        ("new.ts", "export {};"),
        ("other.ts", "export function run(){}"),
        (
            "barrel.ts",
            "export * from './new'; export * from './other';",
        ),
        ("app.ts", "import {run} from './barrel'; run();"),
    ]);
    let doc = project_preview(
        &service,
        json!({"operation":"move_declaration","file":"lib.ts","name":"run","to":"new.ts"}),
        1,
    );
    assert_eq!(doc["outcome"], "rejected", "{doc}");
}

#[test]
fn a_moved_value_must_not_pick_up_a_reexported_type() {
    for destination in [
        "export {run} from './other';",
        "export {X as run} from './other';",
    ] {
        let service = support::service::Service::new(&[
            ("old.ts", "export const run=1;"),
            ("new.ts", destination),
            ("other.ts", "export type run=number; export type X=string;"),
        ]);
        let doc = project_preview(
            &service,
            json!({"operation":"move_declaration","file":"old.ts","name":"run","to":"new.ts"}),
            1,
        );
        assert_eq!(doc["outcome"], "rejected", "{doc}");
    }
}

#[test]
fn explicit_aliases_and_qualified_uses_follow_their_own_spelling() {
    for (source, app, expected) in [
        (
            "function run(){} export = run;",
            "import * as run from './lib'; run(); export {run};",
            "import * as run from './lib'; run(); export {run};",
        ),
        (
            "export function run(){} export default run;",
            "import run, * as ns from './lib'; run(); ns.run(); export {run};",
            "import run, * as ns from './lib'; run(); ns.launch(); export {run};",
        ),
        (
            "export namespace N {export function run(){}}",
            "import {N} from './lib'; export import run = N.run; run();",
            "import {N} from './lib'; export import run = N.launch; run();",
        ),
        (
            "export namespace N {export function run(){}}",
            "import {N} from './lib'; import run = N.run; run(); export {run};",
            "import {N} from './lib'; import run = N.launch; run(); export {run};",
        ),
        (
            "export function run(){}",
            "import {run as api} from './lib'; export import run = api; run();",
            "import {launch as api} from './lib'; export import run = api; run();",
        ),
    ] {
        let client = "import {run} from './app'; run(); import * as all from './app'; all.run();";
        let service = support::service::Service::new(&[
            ("lib.ts", source),
            ("app.ts", app),
            ("client.ts", client),
        ]);
        project_preview(
            &service,
            json!({"operation":"rename_symbol","file":"lib.ts","name":"run","to":"launch"}),
            0,
        );
        run(&service.fixture, &["--apply", "plan.json"], 0);
        for (file, text) in [("app.ts", expected), ("client.ts", client)] {
            assert_eq!(
                std::fs::read_to_string(service.fixture.path(file)).unwrap(),
                text,
                "{source} / {app}"
            );
        }
    }
}

#[test]
fn export_assignment_expressions_keep_their_local_origin() {
    let service = support::service::Service::new(&[
        (
            "lib.ts",
            "function run(){} export {run as run}; export default run;",
        ),
        ("app.ts", "import {run} from './lib'; run();"),
    ]);
    project_preview(
        &service,
        json!({"operation":"rename_symbol","file":"lib.ts","at":"1:10","to":"launch"}),
        0,
    );
    run(&service.fixture, &["--apply", "plan.json"], 0);
    assert_eq!(
        std::fs::read_to_string(service.fixture.path("lib.ts")).unwrap(),
        "function launch(){} export {launch as run}; export default launch;"
    );
    assert_eq!(
        std::fs::read_to_string(service.fixture.path("app.ts")).unwrap(),
        "import {run} from './lib'; run();"
    );
}

#[test]
fn a_move_uses_the_destination_line_breaks_outside_literals() {
    for dest in ["// Header\r\n", "export {};\r\n"] {
        let service = support::service::Service::new(&[
            (
                "old.ts",
                "export function run() {\n  return new.target ? `one\ntwo` : '';\n}\n",
            ),
            ("new.ts", dest),
        ]);
        project_preview(
            &service,
            json!({"operation":"move_declaration","file":"old.ts","name":"run","to":"new.ts"}),
            0,
        );
        run(&service.fixture, &["--apply", "plan.json"], 0);
        assert_eq!(
            std::fs::read_to_string(service.fixture.path("new.ts")).unwrap(),
            format!(
                "{dest}export function run() {{\r\n  return new.target ? `one\ntwo` : '';\r\n}}\r\n"
            )
        );
    }
}

#[test]
fn editing_a_named_list_wraps_after_eighty_columns() {
    for width in [79, 80, 81] {
        let name = "x".repeat(width - "import { , b } from './m';".len());
        let expected = if width <= 80 {
            format!("import {{ {name}, b }} from './m';")
        } else {
            format!("import {{\n  {name},\n  b,\n}} from './m';")
        };
        let added = apply(
            &format!("import {{ {name} }} from './m';"),
            import("add_import", "import { b } from './m';"),
        );
        let removed = apply(
            &format!("import {{\n  {name},\n  b,\n  c,\n}} from './m';"),
            import("remove_import", "import { c } from './m';"),
        );
        assert_eq!(added, expected);
        assert_eq!(removed, expected);
    }
}
