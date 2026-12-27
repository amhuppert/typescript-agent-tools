//! `--check --project`: whether names still resolve after an edit
//! (`docs/navigation.md`, "Checking names"). Every expected place and code is
//! what TypeScript 7.0.2 reports for the same sources.
#![cfg(unix)]
mod support;

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{"compilerOptions":{"target":"es2022","lib":["es2022"],
"module":"esnext","moduleResolution":"bundler","strict":true,"noEmit":true,
"noUnusedLocals":true,"types":[],"jsx":"react-jsx","isolatedModules":true,
"skipLibCheck":true},"include":["src"]}"#;

/// `CONFIG` with `from` replaced.
fn config(from: &str, to: &str) -> String {
    let changed = CONFIG.replace(from, to);
    assert_ne!(changed, CONFIG);
    changed
}

const RETRY: &str = "export const retryPolicy = { times: 3 };
export interface RetryOptions { times: number }
export class Runner { static make() { return new Runner(); } }
const hidden = 1;
export { hidden as shown };
const secret = 2;
export const useSecret = secret;
";

fn project(files: &[(&str, &str)]) -> Fixture {
    let mut all = vec![("tsconfig.json", CONFIG), ("src/lib/retry.ts", RETRY)];
    all.extend(files);
    Fixture::new(&all)
}

fn tsparse(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--check", "--project", "tsconfig.json"])
        .args(args)
        .current_dir(directory)
        .env("TSPARSE_SERVICE", "0")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

/// What a command that exits with `code` writes: stdout and stderr.
fn written(output: &Output, code: i32) -> (String, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    (text(&output.stdout), text(&output.stderr))
}

/// The text of a check of `files` that exits with `code` and says nothing on
/// stderr.
fn checked(fixture: &Fixture, files: &[&str], code: i32) -> String {
    let mut args = vec!["--direct"];
    args.extend(files);
    let (rows, said) = written(&tsparse(&fixture.root, &args), code);
    assert_eq!(said, "");
    rows
}

/// Each row of a check of `files` as `LINE:COLUMN KIND CODE NAME SUGGESTION`.
fn codes(fixture: &Fixture, files: &[&str]) -> Vec<String> {
    let mut args = vec!["--direct", "--jsonl"];
    args.extend(files);
    let output = tsparse(&fixture.root, &args);
    let text = String::from_utf8(output.stdout).unwrap();
    text.lines()
        .map(|line| {
            let row: Value = serde_json::from_str(line).unwrap();
            let text = |key: &str| row[key].as_str().unwrap_or("-").to_owned();
            format!(
                "{}:{} {} {} {} {}",
                row["line"],
                row["column"],
                text("kind"),
                row["code"],
                text("name"),
                text("suggestion")
            )
        })
        .collect()
}

fn git(directory: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
        .args(args)
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

/// `fixture` as the first commit of a repository.
fn committed(fixture: Fixture) -> Fixture {
    git(&fixture.root, &["init", "-q", "-b", "main"]);
    git(&fixture.root, &["add", "."]);
    git(&fixture.root, &["commit", "-qm", "one"]);
    fixture
}

#[test]
fn a_name_that_does_not_resolve_has_the_compilers_place_and_code() {
    let fixture = project(&[(
        "src/names.ts",
        r#"import type { Runner } from "./lib/retry";
import { type RetryOptions } from "./lib/retry";
import { useSecret } from "./lib/retry";
import * as retry from "./lib/retry";
export const a = retryPolicy.times;
export const b: RetryOption = { times: 1 };
export const c = RetryOptions;
export const d: useSecret = 1;
export const e = new Runner();
export const f = { missingShort };
export let g: Missing.Name;
export const h = process.env;
export const i = document.title;
describe("x", () => {});
export let j: retry;
export let k: RetryOptions.times;
export let l: strin;
export { nowhere };
export const m = useSecrets;
export const n = Promises;
class Box { size = 1; static of() { return 1; } read() { return size + of(); } }
export const o = Box;
class Bad extends RetryOptions {}
export const p = Bad;
export let q: retry.RetryOption;
export let r: retry.Nothing;
export let s: import("./lib/retry").Nope;
export let t: retry.useSecret;
export let u: Buffer;
export const v = number;
export const w = $("x");
export const x = Bun.version;
export let y: NodeJS.Timeout;
"#,
    )]);
    assert_eq!(
        codes(&fixture, &["src/names.ts"]),
        [
            "3:10 unused_import 6133 useSecret -",
            "5:18 unresolved_name 2304 retryPolicy -",
            "6:17 unresolved_name 2552 RetryOption RetryOptions",
            "7:18 unresolved_name 2693 RetryOptions -",
            "8:17 unresolved_name 2749 useSecret -",
            "9:22 unresolved_name 1361 Runner -",
            "10:20 unresolved_name 18004 missingShort -",
            "11:15 unresolved_name 2503 Missing -",
            "12:18 unresolved_name 2591 process -",
            "13:18 unresolved_name 2584 document -",
            "14:1 unresolved_name 2593 describe -",
            "15:15 unresolved_name 2709 retry -",
            "16:15 unresolved_name 2713 RetryOptions -",
            "17:15 unresolved_name 2552 strin string",
            "18:10 unresolved_name 2304 nowhere -",
            "19:18 unresolved_name 2552 useSecrets useSecret",
            "20:18 unresolved_name 2552 Promises Promise",
            "21:65 unresolved_name 2663 size this.size",
            "21:72 unresolved_name 2662 of Box.of",
            "23:19 unresolved_name 2689 RetryOptions -",
            "25:21 not_exported 2724 RetryOption RetryOptions",
            "26:21 not_exported 2694 Nothing -",
            "27:37 not_exported 2694 Nope -",
            "28:15 unresolved_name 2749 retry.useSecret -",
            "29:15 unresolved_name 2591 Buffer -",
            "30:18 unresolved_name 2693 number -",
            "31:18 unresolved_name 2592 $ -",
            "32:18 unresolved_name 2868 Bun -",
            "33:15 unresolved_name 2503 NodeJS -",
        ]
    );
}

/// The codes that depend on the libraries, on `types` with `*`, or on what a
/// module exports the name as.
#[test]
fn a_name_of_another_meaning_or_library_has_the_compilers_code() {
    let config = config(r#""lib":["es2022"]"#, r#""lib":["es5"]"#);
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            &config.replace("\"types\":[]", "\"types\":[\"*\"]"),
        ),
        (
            "src/lib/kinds.ts",
            "class Hidden {}
export type { Hidden };
export namespace Shapes { export interface Round { r: 1 } }
export interface Plain { x: 1 }
",
        ),
        (
            "src/kinds.ts",
            r#"import { Hidden, Shapes, type Plain } from "./lib/kinds";
export const a = new Hidden();
export let b: Shape.Round;
export let c: Plain.Nope;
export const d = Shapes;
export const e = new Map();
export const f = Promise;
export const g = [process, Bun, $, it];
import * as os from "node:os";
export { os };
"#,
        ),
    ]);
    assert_eq!(
        codes(&fixture, &["src/kinds.ts"]),
        [
            "1:18 unused_import 6133 Shapes -",
            "2:22 unresolved_name 1362 Hidden -",
            "3:15 unresolved_name 2833 Shape Shapes",
            "4:15 unresolved_name 2702 Plain -",
            "5:18 unresolved_name 2708 Shapes -",
            "6:22 unresolved_name 2583 Map -",
            "7:18 unresolved_name 2585 Promise -",
            "8:19 unresolved_name 2580 process -",
            "8:28 unresolved_name 2867 Bun -",
            "8:33 unresolved_name 2581 $ -",
            "8:36 unresolved_name 2582 it -",
            "9:21 missing_module 2580 - -",
        ]
    );
}

const IMPORTS: &str = r#"import { retryPolicies } from "./lib/retry";
import { absent } from "./lib/retry";
import { secret } from "./lib/retry";
import { hidden } from "./lib/retry";
import noDefault from "./lib/retry";
import useSecret from "./lib/retry";
import type Runner from "./lib/retry";
import { something } from "./lib/defaulted";
import { gone } from "./gone";
import whole from "./gone";
import * as all from "./gone";
import "./gone-effect";
import { globalCounter as counter } from "./lib/script";
import * as fs from "node:fs";
export { vanished } from "./lib/retry";
export * from "./also-gone";
export * as ns from "./gone";
export const lazy = import("./gone-lazy");
export let typed: import("./gone-type").T;
export { retryPolicies, absent, secret, hidden, noDefault, useSecret, something, gone, whole, all, counter, fs };
export type { Runner };
"#;

#[test]
fn an_import_that_does_not_resolve_has_the_compilers_place_and_code() {
    let fixture = project(&[
        ("src/imports.ts", IMPORTS),
        (
            "src/lib/defaulted.ts",
            "export default function widget() {}\nexport const other = 1;\n",
        ),
        ("src/lib/script.ts", "var globalCounter = 1;\n"),
    ]);
    assert_eq!(
        codes(&fixture, &["src/imports.ts"]),
        [
            "1:10 not_exported 2724 retryPolicies retryPolicy",
            "2:10 not_exported 2305 absent -",
            "3:10 not_exported 2459 secret -",
            "4:10 not_exported 2460 hidden shown",
            "5:8 not_exported 1192 default -",
            "6:8 not_exported 2613 default { useSecret }",
            "7:8 not_exported 2613 default { Runner }",
            "8:10 not_exported 2614 something -",
            "9:22 missing_module 2307 - -",
            "10:19 missing_module 2307 - -",
            "11:22 missing_module 2307 - -",
            "12:8 missing_module 2882 - -",
            "13:42 missing_module 2306 - -",
            "14:21 missing_module 2591 - -",
            "15:10 not_exported 2305 vanished -",
            "16:15 missing_module 2307 - -",
            "17:21 missing_module 2307 - -",
            "18:28 missing_module 2307 - -",
            "19:26 missing_module 2307 - -",
        ]
    );
}

const UNUSED: &str = r#"import { retryPolicy } from "./lib/retry";
import { useSecret, Runner } from "./lib/retry";
import type { RetryOptions } from "./lib/retry";
import { type RetryOptions as Options, shown } from "./lib/retry";
import widget, { other } from "./lib/defaulted";
import * as retry from "./lib/retry";
import { _hidden } from "./lib/under";
import { linked } from "./lib/under";
import { shadowed } from "./lib/under";
import { onlyType } from "./lib/under";
/** See {@link linked}. */
export const a = (shadowed: number) => shadowed + shown;
export type B = typeof onlyType;
"#;

fn unused(config: &str) -> Fixture {
    Fixture::new(&[
        ("tsconfig.json", config),
        ("src/lib/retry.ts", RETRY),
        ("src/unused.ts", UNUSED),
        (
            "src/lib/defaulted.ts",
            "export default function widget() {}\nexport const other = 1;\n",
        ),
        (
            "src/lib/under.ts",
            "export const _hidden = 1, linked = 2, shadowed = 3, onlyType = 4;\n",
        ),
    ])
}

/// A name that begins with `_` is left out, as is one that only a comment
/// links to; a statement none of whose names is used is one row.
#[test]
fn an_import_that_nothing_uses_has_the_compilers_place_and_code() {
    assert_eq!(
        checked(&unused(CONFIG), &["src/unused.ts"], 1),
        r#"src/unused.ts:1:10 unused_import retryPolicy from "./lib/retry"
src/unused.ts:2:1 unused_import useSecret, Runner from "./lib/retry"
src/unused.ts:3:15 unused_import RetryOptions from "./lib/retry"
src/unused.ts:4:31 unused_import Options from "./lib/retry"
src/unused.ts:5:1 unused_import widget, other from "./lib/defaulted"
src/unused.ts:6:13 unused_import retry from "./lib/retry"
src/unused.ts:9:10 unused_import shadowed from "./lib/under"
checked 1 file and 0 importers: 7 problems
"#
    );
    assert_eq!(
        codes(&unused(CONFIG), &["src/unused.ts"])
            .iter()
            .map(|row| row.split(' ').nth(2).unwrap().to_owned())
            .collect::<Vec<_>>(),
        ["6133", "6192", "6196", "6133", "6192", "6133", "6133"]
    );
}

/// Without `noUnusedLocals` the compiler reports none, so none is a problem.
#[test]
fn an_unused_import_is_a_problem_where_the_project_says_so() {
    let quiet = unused(&config(r#""noUnusedLocals":true,"#, ""));
    let text = checked(&quiet, &["src/unused.ts"], 0);
    assert!(
        text.ends_with("\nchecked 1 file and 0 importers: no problems, 7 unused imports\n"),
        "{text}"
    );
}

/// `React` of the classic runtime is used by every element, and by none of the
/// automatic one.
#[test]
fn an_element_uses_the_factory_of_the_classic_runtime() {
    let files = |config: &str| {
        Fixture::new(&[
            ("tsconfig.json", config),
            (
                "src/jsx.d.ts",
                "declare namespace JSX { interface IntrinsicElements { a: {} } }
declare module \"react\" { const React: { createElement(): void }; export default React; }
declare module \"react/jsx-runtime\" { export const jsx: 1; }
",
            ),
            (
                "src/a.tsx",
                "import React from \"react\";\nexport const a = <a />;\n",
            ),
        ])
    };
    let classic = files(&config("react-jsx", "react"));
    assert_eq!(
        checked(&classic, &["src/a.tsx"], 0),
        "checked 1 file and 0 importers: no problems\n"
    );
    assert_eq!(
        codes(&files(CONFIG), &["src/a.tsx"]),
        ["1:8 unused_import 6133 React -"]
    );
}

/// What a comment, an option or a declaration makes no error of.
#[test]
fn what_the_compiler_does_not_report_is_no_problem() {
    let fixture = project(&[
        (
            "src/ignored.ts",
            r#"// @ts-ignore
import { absent } from "./lib/retry";
// @ts-expect-error
import { useSecret, gone } from "./gone";
// @ts-expect-error
export const a = nowhere;
export const b = [absent, gone, useSecret];
"#,
        ),
        (
            "src/unchecked.ts",
            "// @ts-nocheck\nimport { absent } from \"./lib/retry\";\nexport const a = nowhere;\n",
        ),
        (
            "src/ambient.d.ts",
            "import { absent } from \"./lib/retry\";\nexport let a: Nowhere;\n",
        ),
        (
            "src/global.ts",
            "export {};\ndeclare global { var fromGlobal: number; interface Window { x: 1 } }\n",
        ),
        (
            "src/uses.ts",
            "export const a = fromGlobal;\nexport let b: Window;\nexport { arguments_ };
function arguments_() { return [arguments, undefined, globalThis.fromGlobal]; }\n",
        ),
    ]);
    assert_eq!(
        checked(
            &fixture,
            &[
                "src/ignored.ts",
                "src/unchecked.ts",
                "src/ambient.d.ts",
                "src/uses.ts"
            ],
            0
        ),
        "checked 4 files and 0 importers: no problems\n"
    );
    let libraries = Fixture::new(&[
        (
            "tsconfig.json",
            &config(r#""skipLibCheck":true"#, r#""skipLibCheck":false"#),
        ),
        ("src/ambient.d.ts", "export let a: Nowhere;\n"),
    ]);
    assert_eq!(
        codes(&libraries, &["src/ambient.d.ts"]),
        ["1:15 unresolved_name 2304 Nowhere -"]
    );
}

/// The exporter in the nearest directory is first, a third at most is named,
/// and one that exports another meaning of the name is not.
#[test]
fn an_unresolved_name_says_which_files_export_it() {
    let fixture = project(&[
        ("src/deep/near.ts", "export function wanted() {}\n"),
        ("src/a.ts", "export const wanted = 1;\n"),
        ("src/b.ts", "export type wanted = 1;\n"),
        ("src/lib/c.ts", "const wanted = 1;\nexport { wanted };\n"),
        ("src/other/d.ts", "export const wanted = 1;\n"),
        ("src/deep/use.ts", "export const a = wanted();\n"),
    ]);
    assert_eq!(
        checked(&fixture, &["src/deep/use.ts"], 1),
        "src/deep/use.ts:1:18 unresolved_name wanted; exported by src/deep/near.ts:1:17, \
         src/a.ts:1:14, src/lib/c.ts:1:7
checked 1 file and 0 importers: 1 problem
"
    );
}

fn barrels() -> Fixture {
    project(&[
        (
            "src/index.ts",
            "export * from \"./lib/retry\";\nexport { other } from \"./other\";\n",
        ),
        (
            "src/other.ts",
            "export const other = 1;\nexport const more = 2;\n",
        ),
        (
            "src/direct.ts",
            "import { useSecret } from \"./lib/retry\";\nexport const a = useSecret;\n",
        ),
        (
            "src/star.ts",
            "import { retryPolicy } from \"./index\";\nexport const a = retryPolicy;\n",
        ),
        (
            "src/through.ts",
            "import { other } from \"./index\";\nexport const a = other;\n",
        ),
        (
            "src/whole.ts",
            "import * as all from \"./index\";\nexport const a = all;\n",
        ),
        ("src/apart.ts", "export const a = 1;\n"),
    ])
}

/// An importer is one that imports a name from the file, directly or through
/// barrels: one that takes another name from the barrel is none.
#[test]
fn the_files_that_import_from_a_changed_file_are_checked() {
    let fixture = barrels();
    fs::write(
        fixture.path("src/lib/retry.ts"),
        RETRY
            .replace("retryPolicy", "policy")
            .replace("export const useSecret", "export const used"),
    )
    .unwrap();
    assert_eq!(
        checked(&fixture, &["src/lib/retry.ts"], 1),
        r#"src/direct.ts:1:10 not_exported useSecret from "./lib/retry"
src/star.ts:1:10 not_exported retryPolicy from "./index"
checked 1 file and 4 importers: 2 problems
"#
    );
    fs::write(fixture.path("src/lib/retry.ts"), RETRY).unwrap();
    fs::write(fixture.path("src/other.ts"), "export const more = 2;\n").unwrap();
    assert_eq!(
        checked(&fixture, &["src/other.ts"], 1),
        r#"src/index.ts:2:10 not_exported other from "./other"
checked 1 file and 3 importers: 1 problem
"#
    );
}

/// Without a FILE, those that git reports: staged, unstaged and untracked,
/// under names it has to quote as well.
#[test]
fn the_changed_files_are_those_of_git() {
    let fixture = committed(barrels());
    assert_eq!(
        checked(&fixture, &[], 0),
        "checked 0 changed files and 0 importers: no problems\n"
    );
    fs::write(fixture.path("src/apart.ts"), "export const a = nowhere;\n").unwrap();
    git(&fixture.root, &["add", "src/apart.ts"]);
    fs::write(fixture.path("src/star.ts"), "export const a = nowhere;\n").unwrap();
    fs::write(
        fixture.path("src/new file ü.ts"),
        "export const a = nowhere;\n",
    )
    .unwrap();
    fs::write(fixture.path("notes.md"), "words\n").unwrap();
    fs::write(fixture.path("outside.ts"), "export {};\n").unwrap();
    let expected = "src/apart.ts:1:18 unresolved_name nowhere
src/new file ü.ts:1:18 unresolved_name nowhere
src/star.ts:1:18 unresolved_name nowhere
checked 3 changed files and 0 importers: 3 problems, 1 changed file not in the project
";
    assert_eq!(checked(&fixture, &[], 1), expected);
    // The repository is that of the configuration, wherever the command runs.
    let elsewhere = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--check", "--direct", "--project"])
        .arg(fixture.path("tsconfig.json"))
        .current_dir(fixture.path("src"))
        .output()
        .unwrap();
    let (rows, _) = written(&elsewhere, 1);
    assert!(rows.starts_with("apart.ts:1:18 "), "{rows}");
    assert_eq!(rows.lines().last(), expected.lines().last());
}

/// A file that is gone has no importers left to follow, so every import that
/// does not resolve is a problem.
#[test]
fn after_a_deletion_every_unresolved_import_is_checked() {
    let fixture = committed(barrels());
    git(
        &fixture.root,
        &["mv", "src/lib/retry.ts", "src/lib/again.ts"],
    );
    assert_eq!(
        checked(&fixture, &[], 1),
        r#"src/direct.ts:1:27 missing_module "./lib/retry"
src/index.ts:1:15 missing_module "./lib/retry"
checked 1 changed file and 2 importers: 2 problems, 1 name not judged (missing module "./lib/retry")
"#
    );
    fs::remove_file(fixture.path("src/lib/again.ts")).unwrap();
    let (rows, _) = written(&tsparse(&fixture.root, &["--direct"]), 1);
    assert!(
        rows.starts_with("src/direct.ts:1:27 missing_module"),
        "{rows}"
    );
}

/// What a script or `declare global` declares, every file may use.
#[test]
fn a_changed_global_declaration_checks_every_file() {
    let fixture = project(&[
        ("src/global.d.ts", "declare const renamed: 1;\n"),
        ("src/uses.ts", "export const a = original;\n"),
    ]);
    assert_eq!(
        checked(&fixture, &["src/global.d.ts"], 1),
        "src/uses.ts:1:18 unresolved_name original
checked 1 file and 2 importers: 1 problem
"
    );
}

/// The names behind a missing module are neither problems nor fine, and what
/// else is wrong in the project is counted alone.
#[test]
fn what_is_not_judged_and_what_is_elsewhere_is_counted() {
    let fixture = project(&[
        (
            "src/a.ts",
            "import { one, two } from \"./missing\";
import { three } from \"./barrel\";
import { known } from \"./barrel\";
export const a = [one, two.x, three, known];
",
        ),
        (
            "src/barrel.ts",
            "export * from \"./gone\";\nexport const known = 1;\n",
        ),
        ("src/elsewhere.ts", "export const a = [nowhere, nothing];\n"),
    ]);
    assert_eq!(
        checked(&fixture, &["src/a.ts"], 1),
        r#"src/a.ts:1:26 missing_module "./missing"
checked 1 file and 0 importers: 1 problem, 3 names not judged (missing modules "./gone", "./missing"), 3 problems elsewhere
"#
    );
    // A name that is not judged is an answer that is not whole.
    fs::write(
        fixture.path("src/a.ts"),
        "import { three } from \"./barrel\";\nexport const a = three;\n",
    )
    .unwrap();
    assert_eq!(
        checked(&fixture, &["src/a.ts"], 1),
        r#"checked 1 file and 0 importers: no problems, 1 name not judged (missing module "./gone"), 3 problems elsewhere
"#
    );
}

#[test]
fn a_file_that_does_not_parse_is_reported_as_the_syntax_check_does() {
    let fixture = project(&[
        ("src/a.ts", "export const a = ;\n"),
        ("src/b.ts", "export const b = nowhere;\n"),
    ]);
    let (rows, said) = written(
        &tsparse(&fixture.root, &["--direct", "src/b.ts", "src/a.ts"]),
        1,
    );
    let alone = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--check", "src/a.ts"])
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    let (_, alone) = written(&alone, 1);
    assert_eq!(rows, "");
    assert!(said.starts_with(&alone), "{said}\n{alone}");
    assert!(said.contains("names were not checked"), "{said}");
}

#[test]
fn a_named_file_that_is_not_in_the_project_fails_the_check() {
    let fixture = project(&[("src/b.ts", "export const b = nowhere;\n")]);
    fs::write(fixture.path("outside.ts"), "export {};\n").unwrap();
    let (rows, said) = written(
        &tsparse(
            &fixture.root,
            &["--direct", "outside.ts", "src/none.ts", "src/lib/retry.ts"],
        ),
        1,
    );
    assert_eq!(
        rows,
        "checked 1 file and 0 importers: no problems, 1 problem elsewhere\n"
    );
    assert!(said.contains("outside.ts"), "{said}");
    assert!(said.contains("src/none.ts"), "{said}");
}

#[test]
fn a_cut_says_how_to_have_every_row_and_counts_them_all() {
    let fixture = project(&[("src/a.ts", "export const a = [none, nowhere, nothing];\n")]);
    let (rows, said) = written(
        &tsparse(&fixture.root, &["--direct", "--limit", "1", "src/a.ts"]),
        1,
    );
    assert_eq!(
        rows,
        "src/a.ts:1:19 unresolved_name none\nchecked 1 file and 0 importers: 3 problems\n"
    );
    assert_eq!(
        said,
        "tsconfig.json: 3 rows, the first 1 shown; see all with: \
         tsparse --check --project tsconfig.json --limit all src/a.ts\n"
    );
}

/// The places of one file with the same kind, name and module are one row of
/// text, which is what the last line and `--limit` count. As JSON each place is
/// one, as the compiler reports them.
#[test]
fn the_places_of_one_name_in_a_file_are_one_row() {
    let fixture = project(&[
        (
            "src/a.ts",
            "export const a = (one: RetryOptions, two: RetryOptions) => {
  nowhere(one, two as RetryOptions);
  nowhere();
};
",
        ),
        ("src/b.ts", "export const b = [nowhere, nowhere];\n"),
    ]);
    let row =
        "src/a.ts:1:24 unresolved_name RetryOptions; exported by src/lib/retry.ts:2:18; 3 places
";
    assert_eq!(
        checked(&fixture, &["src/a.ts"], 1),
        format!(
            "{row}src/a.ts:2:3 unresolved_name nowhere; 2 places
checked 1 file and 0 importers: 2 problems, 1 problem elsewhere
"
        )
    );
    let args = ["--direct", "--limit", "1", "src/a.ts"];
    let (rows, said) = written(&tsparse(&fixture.root, &args), 1);
    assert!(rows.starts_with(row), "{rows}");
    assert!(said.contains(": 2 rows, the first 1 shown; "), "{said}");
    assert_eq!(
        codes(&fixture, &["src/a.ts"]),
        [
            "1:24 unresolved_name 2304 RetryOptions -",
            "1:43 unresolved_name 2304 RetryOptions -",
            "2:3 unresolved_name 2304 nowhere -",
            "2:23 unresolved_name 2304 RetryOptions -",
            "3:3 unresolved_name 2304 nowhere -",
        ]
    );
    let output = tsparse(&fixture.root, &["--direct", "--json", "src/a.ts"]);
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["problems"], 5);
    assert_eq!(document["problemsElsewhere"], 2);
    assert_eq!(document["rows"].as_array().unwrap().len(), 5);
}

#[test]
fn a_json_document_has_the_rows_and_the_counts() {
    let fixture = project(&[(
        "src/a.ts",
        "import { gone } from \"./gone\";\nexport const a = [gone, retryPolicy];\n",
    )]);
    let output = tsparse(&fixture.root, &["--direct", "--json", "src/a.ts"]);
    let (text, _) = written(&output, 1);
    let document: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document["checkedFiles"], 1);
    assert_eq!(document["importers"], 0);
    assert_eq!(document["problems"], 2);
    assert_eq!(document["problemsElsewhere"], 0);
    assert_eq!(document["notJudged"]["names"], 1);
    assert_eq!(document["notJudged"]["modules"][0], "./gone");
    let rows = document["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["kind"], "missing_module");
    assert_eq!(rows[0]["module"], "./gone");
    assert_eq!(rows[1]["kind"], "unresolved_name");
    assert_eq!(rows[1]["file"], "src/a.ts");
    assert_eq!(rows[1]["line"], 2);
    assert_eq!(rows[1]["column"], 25);
    assert_eq!(rows[1]["name"], "retryPolicy");
    assert_eq!(rows[1]["code"], 2304);
    assert_eq!(rows[1]["exportedBy"][0]["file"], "src/lib/retry.ts");
    assert_eq!(rows[1]["exportedBy"][0]["line"], 1);
    // A line of `--jsonl` is one of those rows, and the counts are said beside.
    let (lines, said) = written(
        &tsparse(&fixture.root, &["--direct", "--jsonl", "src/a.ts"]),
        1,
    );
    let lines: Vec<Value> = lines
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(&lines, rows);
    assert_eq!(
        said,
        "checked 1 file and 0 importers: 2 problems, 1 name not judged (missing module \"./gone\")\n"
    );
}

#[test]
fn the_service_and_a_fresh_process_answer_alike() {
    let service = Service::of(project(&[("src/imports.ts", IMPORTS)]));
    for args in [
        &["--check", "src/imports.ts"][..],
        &["--check", "src/imports.ts", "--json"],
        &["--check", "src/lib/retry.ts", "--jsonl"],
    ] {
        let output = service.both(args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
    }
}

/// Outside a repository nothing says what changed.
#[test]
fn outside_a_repository_a_file_is_asked_for() {
    let fixture = project(&[]);
    let output = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--check", "--project", "tsconfig.json"])
        .current_dir(&fixture.root)
        .env("GIT_CEILING_DIRECTORIES", fixture.root.parent().unwrap())
        .output()
        .unwrap();
    assert_eq!(output.stdout, b"");
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(
        said.contains("--check --project tsconfig.json FILE"),
        "{said}"
    );
}

/// A row is input for `--show -`: it stands on what it names.
#[test]
fn the_rows_are_read_back() {
    let fixture = project(&[
        ("src/imports.ts", IMPORTS),
        ("src/unused.ts", UNUSED),
        ("src/names.ts", "export const a = [nowhere, { times }];\n"),
        (
            "src/lib/defaulted.ts",
            "export default function widget() {}\nexport const other = 1;\n",
        ),
        ("src/lib/script.ts", "var globalCounter = 1;\n"),
    ]);
    let files = ["src/imports.ts", "src/unused.ts", "src/names.ts"];
    let rows = checked(&fixture, &files, 1);
    let mut show = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--show", "-", "--all"])
        .current_dir(&fixture.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut show.stdin.take().unwrap(), rows.as_bytes()).unwrap();
    let (_, said) = written(&show.wait_with_output().unwrap(), 0);
    // The last line, with the counts.
    assert_eq!(
        said,
        "-: 1 of 24 lines names nothing in a TypeScript or JavaScript file and was skipped\n"
    );
}
