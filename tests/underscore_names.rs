//! A name that begins with two underscores is searched, compared and printed
//! as the source writes it. The syntax API's `escapedText` writes such an
//! identifier with one more underscore, which is no part of the name.
//! Expected answers are the pinned 7.0.2 language server's
//! `textDocument/references` and hovers at the same places.
mod support;
use serde_json::Value;
use std::process::Output;
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{"compilerOptions":{"strict":true,"target":"esnext","module":"esnext","moduleResolution":"bundler","types":[]},"include":["*.ts"]}"#;

/// `__member` and `___member` in the same type, each in every spelling.
const SOURCE: &str = "\
export interface Shape { __member: number; ___member: string; \"__quoted\": boolean }
export const obj = { __member: 1, \"___member\": \"x\", [\"__computed\"]: true };
declare const shape: Shape;
shape.__member; shape[\"__member\"]; shape.___member; shape[\"___member\"]; shape.__quoted;
obj.__member; obj[\"__member\"]; obj.___member; obj.__computed;
export enum Level { __low, \"__high\" } Level.__low; Level.__high; Level[\"__high\"];
export const literal: Shape = { __member: 1, ___member: \"\", __quoted: true };
class Model { #__secret = 2; static __make() { return new Model().#__secret; } } Model.__make();
";

fn text(output: &Output) -> &str {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::str::from_utf8(&output.stdout).unwrap()
}

/// The names and places of the occurrences a search from `at` prints.
fn occurrences(service: &Service, at: &str) -> Vec<String> {
    let output = service.run(&["--references", "--direct", "--json", at]);
    let answer: Value = serde_json::from_str(text(&output)).unwrap();
    assert_eq!(answer["outcome"], "complete", "{at}: {answer}");
    let mut occurrences: Vec<_> = answer["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["occurrences"].as_array().unwrap())
        .map(|occurrence| {
            let start = &occurrence["location"]["start"];
            format!(
                "{}:{}:{} {}",
                occurrence["location"]["file"].as_str().unwrap(),
                start["line"],
                start["column"],
                occurrence["name"].as_str().unwrap()
            )
        })
        .collect();
    occurrences.sort_unstable();
    occurrences
}

#[test]
fn a_member_is_one_name_in_every_spelling() {
    let service = Service::of(Fixture::new(&[("tsconfig.json", CONFIG), ("a.ts", SOURCE)]));
    for (name, places) in [
        ("__member", &["1:26", "4:24", "4:7", "7:33"][..]),
        ("___member", &["1:44", "4:42", "4:60", "7:46"]),
        ("__quoted", &["1:64", "4:79", "7:61"]),
        ("__member", &["2:22", "5:20", "5:5"]),
        ("___member", &["2:36", "5:36"]),
        ("__computed", &["2:55", "5:51"]),
        ("__low", &["6:21", "6:45"]),
        ("__high", &["6:29", "6:58", "6:73"]),
        ("#__secret", &["8:15", "8:67"]),
        ("__make", &["8:37", "8:88"]),
    ] {
        let mut expected: Vec<_> = places
            .iter()
            .map(|at| format!("a.ts:{at} {name}"))
            .collect();
        expected.sort_unstable();
        for at in places {
            assert_eq!(
                occurrences(&service, &format!("a.ts:{at}")),
                expected,
                "{at}"
            );
        }
    }
}

#[test]
fn a_type_a_selector_and_a_miss_name_the_source_s_name() {
    let service = Service::of(Fixture::new(&[("tsconfig.json", CONFIG), ("a.ts", SOURCE)]));
    let ty = service.run(&["--type", "--direct", "a.ts:2:14"]);
    assert!(
        text(&ty).contains("{ __member: number; ___member: string; __computed: boolean; }"),
        "{}",
        text(&ty)
    );
    let ty = service.run(&["--type", "--direct", "a.ts:4:7"]);
    assert!(text(&ty).contains("number"), "{}", text(&ty));
    for (name, at) in [("Shape.__member", "1:26"), ("Shape.___member", "1:44")] {
        let answer = service.run(&["--references", "--direct", "--name", name]);
        let member = name.rsplit('.').next().unwrap();
        assert!(
            text(&answer).contains(&format!("group 1: {member}, declared at a.ts:{at}\n")),
            "{}",
            text(&answer)
        );
    }
    let missed = service.run(&[
        "--constructs",
        "--direct",
        "--name",
        "Shape",
        "--missing",
        "__membr",
    ]);
    let missed = String::from_utf8(missed.stderr).unwrap();
    assert!(missed.contains("did you mean `__member`?"), "{missed}");
}

/// `one.field` and `two.field` combine a default export, which two modules
/// re-export, with itself.
fn default_export(name: &str, import: &str) -> Fixture {
    Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "v.ts",
            &format!("export default function {name}() {{}}\n{name}();\n"),
        ),
        ("a.ts", "export {default as field} from \"./v\";\n"),
        ("b.ts", "export {field} from \"./a\";\n"),
        (
            "u.ts",
            &format!(
                "declare const one: typeof import(\"./a\") | typeof import(\"./b\");\n\
                 declare const two: typeof import(\"./a\") & typeof import(\"./b\");\n\
                 export const x = one.field;\nexport const y = two.field;\n\
                 import {import} from \"./v\";\n{import}();\n"
            ),
        ),
    ])
}

fn assert_default_export(name: &str, import: &str) {
    let service = Service::of(default_export(name, import));
    let expected = [
        "a.ts:1:20 field".to_owned(),
        "a.ts:1:9 default".to_owned(),
        "b.ts:1:9 field".to_owned(),
        "u.ts:3:22 field".to_owned(),
        "u.ts:4:22 field".to_owned(),
        format!("u.ts:5:8 {import}"),
        format!("u.ts:6:1 {import}"),
        format!("v.ts:1:25 {name}"),
        format!("v.ts:2:1 {name}"),
    ];
    for at in ["u.ts:3:22", "u.ts:4:22"] {
        assert_eq!(occurrences(&service, at), expected, "{at}");
    }
}

/// `GetLocalSymbolForExportDefault`'s name is the text the search looks for.
#[test]
fn a_default_export_s_own_name_is_searched() {
    assert_default_export("__foo", "go");
    assert_default_export("___foo", "go");
}

/// `AddImport` searches the alias that imports a default export.
#[test]
fn an_import_s_own_name_is_searched() {
    assert_default_export("foo", "__go");
    assert_default_export("_foo", "___go");
}
