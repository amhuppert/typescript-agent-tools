//! `--references --summary` (`docs/agent-reading-design.md`, "4. Who uses
//! these"): one row for each symbol, with its uses counted by the class of
//! their file. `tests/file_classes.rs` owns the classes and
//! `tests/references_input.rs` what the lines of a search select; every case
//! here asserts what the command prints, which is the same through the service
//! and loaded directly.
//!
//! What is a use follows from the text of a fixture by the rules of that
//! section: a name in an import or in an `export { … }` is none. The places
//! themselves are those of the search without `--summary`
//! (`the_counts_are_the_occurrences_of_the_search`).
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::io::Write as _;
use std::process::{Command, Output, Stdio};
use std::slice;
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{ "compilerOptions": { "strict": true, "lib": ["es2020"], "types": [], "resolveJsonModule": true, "jsx": "preserve" } }"#;

const ROWS: &str = "\
export function toRow(line: string) { return line; }
export function parseRow(line: string) { return toRow(line); }
export function own() { return 1; }
export const result = own() + own();
export interface Shape { a: number }
export interface Shape { b: number }
export function over(a: string): void;
export function over(a: number): void;
export function over(_a: unknown) {}
const hidden = 1;
export { hidden as shown };
export enum Kind { One, Two }
export class Table { read() { return 1; } idle() {} }
export type Props = { id: number; label?: string };
export function launch() {}
export default function start() {}
export const lazy = 1;
export const idle = 2;
";
const USE: &str = "\
import start, { toRow, parseRow, shown as visible } from \"./rows\";
import type { Shape } from \"./rows\";
import * as rows from \"./rows\";
import { Kind, Table, over, launch, type Props } from \"./rows\";
toRow(\"a\");
rows.toRow(\"b\");
start(); visible;
export const shape = (s: Shape): number => s.a;
over(1); Kind.One; new Table().read();
export const props: Props = { id: 1, label: \"x\" };
export const api = () => ({ launch });
props.id;
export async function late() { const { lazy } = await import(\"./rows\"); return lazy; }
";
const BARREL: &str = "\
export { toRow, hidden as again } from \"./more\";
export { default as begin, shown } from \"./rows\";
export * from \"./rows\";
export type { Shape } from \"./rows\";
export const local = 1;
";

const FILES: &[(&str, &str)] = &[
    ("tsconfig.json", CONFIG),
    ("src/rows.ts", ROWS),
    ("src/use.ts", USE),
    (
        "src/more.ts",
        "import { toRow } from \"./rows\";\nexport { toRow };\nexport const hidden = 2;\n",
    ),
    ("src/index.ts", BARREL),
    (
        "src/rows.test.ts",
        "import { toRow, own, parseRow } from \"./rows\";\ntoRow(\"t\"); own();\nexport const only = 1;\nonly;\n",
    ),
    (
        "src/rows.stories.ts",
        "import { toRow } from \"./rows\";\ntoRow(\"s\"); toRow(\"s\");\n",
    ),
    (
        "scripts/run.ts",
        "import { toRow } from \"../src/rows\";\ntoRow(\"r\");\n",
    ),
];

/// `--references --summary --project tsconfig.json ARGS` with `input`, the
/// same through the service and loaded directly.
fn ask(service: &Service, args: &[&str], input: &str) -> Output {
    let run = |entry: &[&str]| {
        let mut command = service.command();
        command
            .args(["--references", "--summary", "--project", "tsconfig.json"])
            .args(args)
            .args(entry);
        fed(&mut command, input)
    };
    let direct = run(&["--direct"]);
    let served = run(&[]);
    // A command that is printed repeats the flags of its request.
    let text = |bytes: &[u8]| text(bytes).replace(" --direct", "");
    assert_eq!(
        served.status.code(),
        direct.status.code(),
        "{served:?} {direct:?}"
    );
    assert_eq!(text(&served.stdout), text(&direct.stdout));
    assert_eq!(text(&served.stderr), text(&direct.stderr));
    served
}

fn fed(command: &mut Command, input: &str) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that refuses its input may leave it unread.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The first line, the lines below it, and stderr of an answer that exits with
/// `code`.
fn answer(
    service: &Service,
    args: &[&str],
    input: &str,
    code: i32,
) -> (String, Vec<String>, String) {
    let output = ask(service, args, input);
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    let stdout = text(&output.stdout);
    let mut lines = stdout.lines().map(str::to_owned);
    let first = lines.next().unwrap_or_default();
    (first, lines.collect(), text(&output.stderr))
}

/// The rows of a complete answer without failures or notices.
fn rows(service: &Service, args: &[&str]) -> Vec<String> {
    let (_, rows, stderr) = answer(service, args, "", 0);
    assert_eq!(stderr, "", "{args:?}");
    rows
}

/// The rows of `--jsonl`.
fn documents(service: &Service, args: &[&str], input: &str, code: i32) -> (Vec<Value>, String) {
    let output = ask(service, &[&["--jsonl"], args].concat(), input);
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    let rows = text(&output.stdout);
    let rows = rows.lines().map(|line| serde_json::from_str(line).unwrap());
    (rows.collect(), text(&output.stderr))
}

fn service() -> Service {
    Service::of(Fixture::new(FILES))
}

#[test]
fn a_row_counts_the_uses_of_a_symbol_by_the_class_of_their_file() {
    let service = service();
    let selectors = [
        "src/rows.ts:toRow",
        "src/rows.ts:parseRow",
        "src/rows.ts:own",
        "src/rows.ts:Shape",
        "src/rows.ts:over",
        "src/rows.ts:hidden",
        "src/rows.ts:Kind.One",
        "src/rows.ts:Kind.Two",
        "src/rows.ts:Table.read",
        "src/rows.ts:Table.idle",
        "src/rows.ts:Props.id",
        "src/rows.ts:launch",
        "src/rows.ts:start",
        "src/rows.ts:lazy",
        "src/rows.ts:idle",
        "src/rows.test.ts:only",
    ];
    let (first, rows, stderr) = answer(&service, &selectors, "", 0);
    assert_eq!(
        first,
        "tsconfig.json: 16 symbols: 4 without uses; coverage lexical and member, complete"
    );
    assert_eq!(
        rows,
        [
            "src/rows.ts:1:17 toRow  7 uses: 1 own, 2 production, 1 tests, 2 stories, 1 scripts; 5 imports, 2 re-exports",
            "src/rows.ts:2:17 parseRow  no uses; 2 imports",
            "src/rows.ts:3:17 own  3 uses: 2 own, 1 tests; 1 import",
            "src/rows.ts:5:18 Shape  1 use: 1 production; 1 import, 1 re-export",
            "src/rows.ts:7:17 over  1 use: 1 production; 1 import",
            "src/rows.ts:10:7 hidden  1 use: 1 production; 2 imports, 3 re-exports",
            "src/rows.ts:12:20 Kind.One  1 use: 1 production",
            "src/rows.ts:12:25 Kind.Two  no uses",
            "src/rows.ts:13:22 Table.read  1 use: 1 production",
            "src/rows.ts:13:43 Table.idle  no uses",
            "src/rows.ts:14:23 Props.id  1 use: 1 production; 1 literal",
            "src/rows.ts:15:17 launch  1 use: 1 production; 1 import",
            "src/rows.ts:16:25 start  1 use: 1 production; 1 import, 2 re-exports",
            "src/rows.ts:17:14 lazy  1 use: 1 production",
            "src/rows.ts:18:14 idle  no uses; 1 member named idle not searched: src/rows.ts:Table.idle",
            "src/rows.test.ts:3:14 only  1 use: 1 own",
        ]
    );
    assert_eq!(stderr, "");
    // The project is loaded once for all of them.
    assert_eq!(service.generation(), 1);
}

/// Every place that the search without `--summary` lists is counted once, but
/// for the declarations of the symbol.
#[test]
fn the_counts_are_the_occurrences_of_the_search() {
    let service = service();
    let outline = service
        .command()
        .args([
            "--outline",
            "--all",
            "--jsonl",
            "src/rows.ts",
            "src/use.ts",
            "src/index.ts",
        ])
        .output()
        .unwrap();
    let selectors: Vec<String> = text(&outline.stdout)
        .lines()
        .map(|row| {
            serde_json::from_str::<Value>(row).unwrap()["selector"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert!(selectors.len() > 40, "{selectors:?}");
    for flags in [
        &[][..],
        &["--no-tests"],
        &["--calls"],
        &["--file", "src/use.ts"],
    ] {
        for selector in &selectors {
            let args = [&[selector.as_str()], flags].concat();
            let (rows, _) = documents(&service, &args, "", 0);
            let plain =
                service.run(&[&["--references", "--json", "--limit", "all"], &args[..]].concat());
            let plain: Value = serde_json::from_slice(&plain.stdout).unwrap();
            let groups = plain["groups"].as_array().unwrap();
            let mut occurrences = 0;
            for group in groups {
                let declared = |occurrence: &&Value| {
                    let declarations = group["declarations"].as_array().unwrap();
                    declarations
                        .iter()
                        .any(|one| one["location"] == occurrence["location"])
                };
                let all = group["occurrences"].as_array().unwrap();
                occurrences += all.len() - all.iter().filter(declared).count();
            }
            let counted: u64 = rows
                .iter()
                .flat_map(|row| COUNTS.map(|count| row[count].as_u64().unwrap_or(0)))
                .sum();
            assert_eq!(counted, occurrences as u64, "{args:?}: {rows:?} {plain}");
        }
    }
}

const COUNTS: [&str; 8] = [
    "own",
    "production",
    "tests",
    "stories",
    "scripts",
    "imports",
    "reExports",
    "literals",
];

/// A symbol that has no use, one of which some place could not be judged, and
/// one that was not searched everywhere are three statements.
#[test]
fn the_three_kinds_of_no_use_differ() {
    let service = service();
    let first = |args: &[&str]| answer(&service, args, "", 0).0;
    let parse = "src/rows.ts:parseRow";
    assert_eq!(
        rows(&service, &[parse]),
        ["src/rows.ts:2:17 parseRow  no uses; 2 imports"]
    );
    assert_eq!(
        rows(&service, &[parse, "--no-tests"]),
        ["src/rows.ts:2:17 parseRow  no uses; 1 import; tests, stories not searched"]
    );
    assert_eq!(
        first(&[parse, "--no-tests"]),
        "tsconfig.json: 1 symbol: 1 without uses; filtered by --no-tests (tests and stories); coverage lexical, complete"
    );
    assert_eq!(
        rows(&service, &[parse, "--file", "src/use.ts"]),
        ["src/rows.ts:2:17 parseRow  no uses; 1 import; only src/use.ts searched"]
    );
    // Uses that were found say what was not searched too.
    assert_eq!(
        rows(&service, &["src/rows.ts:own", "--no-tests"]),
        ["src/rows.ts:3:17 own  2 uses: 2 own; tests, stories not searched"]
    );
    // A search for calls counts nothing else.
    assert_eq!(
        rows(
            &service,
            &["src/rows.ts:launch", "src/rows.ts:own", "--calls"]
        ),
        [
            "src/rows.ts:15:17 launch  no calls",
            "src/rows.ts:3:17 own  3 calls: 2 own, 1 tests",
        ]
    );
    assert_eq!(
        first(&["src/rows.ts:launch", "--calls"]),
        "tsconfig.json: 1 symbol: 1 without calls; filtered by --calls; coverage lexical, complete"
    );
    let broken = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/a.ts",
            "export * from \"./gone\";\nexport const one = 1;\n",
        ),
        (
            "src/b.ts",
            "import { one } from \"./a\";\nexport const two = 2;\ntwo;\n",
        ),
    ]));
    let (head, lines, stderr) = answer(&broken, &["src/a.ts:one", "src/b.ts:two"], "", 1);
    assert_eq!(
        (&*head, &lines[..], &*stderr),
        (
            "tsconfig.json: 2 symbols: 1 with no uses found; coverage lexical, partial",
            &[
                "gap: cannot resolve \"src/gone\" (src/a.ts:1:15)".to_owned(),
                "src/a.ts:2:14 one  no uses found, partial; 1 import".to_owned(),
                "src/b.ts:2:14 two  1 use: 1 own".to_owned(),
            ][..],
            ""
        )
    );
    // In JSON the outcome differs, and a class that was not searched has no
    // number.
    let outcome = |service: &Service, args: &[&str], code: i32| {
        let row = documents(service, args, "", code).0.remove(0);
        [
            &row["outcome"],
            &row["coverage"],
            &row["tests"],
            &row["imports"],
        ]
        .map(Value::clone)
    };
    assert_eq!(
        outcome(&service, &["src/rows.ts:own"], 0),
        [json!("used"), json!("complete"), json!(1), json!(1)]
    );
    assert_eq!(
        outcome(&service, &[parse], 0),
        [json!("no_uses"), json!("complete"), json!(0), json!(2)]
    );
    assert_eq!(
        outcome(&service, &[parse, "--no-tests"], 0),
        [
            json!("no_uses_in_scope"),
            json!("complete"),
            Value::Null,
            json!(1)
        ]
    );
    assert_eq!(
        outcome(&service, &[parse, "--calls"], 0),
        [json!("no_calls"), json!("complete"), json!(0), Value::Null]
    );
    assert_eq!(
        outcome(&broken, &["src/a.ts:one"], 1),
        [json!("no_uses_found"), json!("partial"), json!(0), json!(1)]
    );
}

/// A file stands for the names that it exports, in the order of the text.
#[test]
fn a_file_stands_for_its_exports() {
    let service = service();
    let (first, rows, stderr) = answer(&service, &["src/index.ts"], "", 0);
    assert_eq!(
        first,
        "tsconfig.json: 6 symbols: 2 without uses; coverage lexical, complete"
    );
    assert_eq!(
        rows,
        [
            "src/index.ts:1:10 toRow  7 uses: 1 own, 2 production, 1 tests, 2 stories, 1 scripts; 5 imports, 2 re-exports; re-exports src/rows.ts:1:17",
            "src/index.ts:1:27 again  no uses; 2 re-exports; re-exports src/more.ts:3:14",
            "src/index.ts:2:21 begin  1 use: 1 production; 1 import, 2 re-exports; re-exports src/rows.ts:16:25",
            "src/index.ts:2:28 shown  1 use: 1 production; 2 imports, 3 re-exports; re-exports src/rows.ts:10:7",
            "src/index.ts:4:15 Shape  1 use: 1 production; 1 import, 1 re-export; re-exports src/rows.ts:5:18",
            "src/index.ts:5:14 local  no uses",
        ]
    );
    assert_eq!(
        stderr,
        "tsconfig.json: 1 export * has no row, since it names nothing: 1 in src/index.ts\n"
    );
    // A name that is imported and exported again, and declarations: overloads
    // and merged interfaces are one symbol, and `export { a as b }` is `a`.
    let (_, rows, _) = answer(&service, &["src/more.ts", "src/rows.ts"], "", 0);
    let names: Vec<&str> = rows
        .iter()
        .map(|row| row.split("  ").next().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "src/more.ts:2:10 toRow",
            "src/more.ts:3:14 hidden",
            "src/rows.ts:2:17 parseRow",
            "src/rows.ts:3:17 own",
            "src/rows.ts:4:14 result",
            "src/rows.ts:5:18 Shape",
            "src/rows.ts:7:17 over",
            "src/rows.ts:10:7 hidden",
            "src/rows.ts:12:13 Kind",
            "src/rows.ts:13:14 Table",
            "src/rows.ts:14:13 Props",
            "src/rows.ts:15:17 launch",
            "src/rows.ts:16:25 start",
            "src/rows.ts:17:14 lazy",
            "src/rows.ts:18:14 idle",
        ]
    );
    // The list of a search names files too.
    let (_, listed, _) = answer(&service, &["-"], "src/more.ts\nsrc/rows.ts\n", 0);
    assert_eq!(listed, rows);
}

/// Each form of an export has the row of what it exports. TypeScript's
/// `getExportsOfModule` names `one`, `two`, `inner`, `T` and `default` in the
/// first file, and the others have an `export=`.
#[test]
fn every_form_of_an_export_has_a_row() {
    let service = Service::of(Fixture::new(&[
        (
            "tsconfig.json",
            r#"{ "compilerOptions": { "lib": ["es2020"], "types": [], "allowJs": true, "module": "nodenext" } }"#,
        ),
        (
            "src/forms.ts",
            "\
export const { one, b: { c: two } } = { one: 1, b: { c: 2 } };
namespace N { export const deep = 1; }
export import inner = N.deep;
export type T = number;
export const T = 1;
const last = 2;
export { last as default };
declare module \"./plain.js\" { export const outside: number; }
",
        ),
        ("src/plain.ts", "export const plain = 1;\n"),
        ("src/equals.cts", "function made() {}\nexport = made;\n"),
        (
            "src/common.cjs",
            "const thing = 1;\nmodule.exports = thing;\n",
        ),
        (
            "src/use.cts",
            "import made = require(\"./equals.cjs\");\nmade();\n",
        ),
    ]));
    let (_, rows, stderr) = answer(
        &service,
        &[
            "src/forms.ts",
            "src/equals.cts",
            "src/common.cjs",
            "src/forms.ts:default",
        ],
        "",
        0,
    );
    assert_eq!(
        rows,
        [
            "src/forms.ts:1:16 one  no uses; 1 member named one not searched: src/forms.ts:1:41",
            "src/forms.ts:1:29 two  no uses",
            "src/forms.ts:2:28 N.deep  1 use: 1 own; 1 import",
            "src/forms.ts:4:13 T  no uses",
            "src/forms.ts:5:14 T  no uses",
            "src/forms.ts:6:7 last  no uses; 2 re-exports",
            "src/equals.cts:1:10 made  1 use: 1 production; 1 import, 1 re-export",
            "src/common.cjs:1:7 thing  1 use: 1 own",
        ]
    );
    assert_eq!(
        stderr,
        "tsconfig.json: 1 selection names the symbol of another row: src/forms.ts:default\n"
    );
}

#[test]
fn a_file_without_exports_fails() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        ("src/none.ts", "import \"./a\";\nconst local = 1;\nlocal;\n"),
        ("src/a.ts", "export default () => 1;\n"),
        ("src/all.ts", "export * from \"./a\";\n"),
    ]));
    let (first, rows, stderr) = answer(&service, &["src/none.ts", "src/a.ts", "src/all.ts"], "", 1);
    assert_eq!(
        first,
        "tsconfig.json: 3 symbols: 1 without uses, 2 not found; coverage lexical, complete"
    );
    assert_eq!(
        rows,
        [
            "src/none.ts  not found: the file exports nothing",
            "src/a.ts:1:8 default  no uses",
            "src/all.ts  not found: the file exports nothing by name",
        ]
    );
    assert_eq!(
        stderr,
        "tsconfig.json: 1 export * has no row, since it names nothing: 1 in src/all.ts\n"
    );
    // Without `--summary` a file is no selection.
    let output = service.run(&["--references", "src/a.ts"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
}

#[test]
fn a_selection_that_fails_says_why_in_its_row() {
    let service = service();
    let args = [
        "src/rows.ts:parseRow",
        "src/rows.ts:gone",
        "src/rows.ts:1:1",
        "src/away.ts:1:1",
        "src/rows.ts:own",
    ];
    let (first, rows, stderr) = answer(&service, &args, "", 2);
    assert_eq!(
        first,
        "tsconfig.json: 5 symbols: 1 without uses, 2 not found, 1 failed; coverage lexical, complete"
    );
    assert_eq!(rows.len(), 5, "{rows:?}");
    assert_eq!(rows[0], "src/rows.ts:2:17 parseRow  no uses; 2 imports");
    assert_eq!(
        rows[1],
        "src/rows.ts:gone  not found: no declaration, import, or export matches `gone`; candidates narrowed to src/rows.ts, and no name in the searched files is spelled so"
    );
    assert!(
        rows[2].starts_with("src/rows.ts:1:1  not found: no name is at src/rows.ts:1:1"),
        "{rows:?}"
    );
    assert!(rows[3].starts_with("src/away.ts:1:1  failed: "), "{rows:?}");
    assert!(
        rows[4].starts_with("src/rows.ts:3:17 own  3 uses"),
        "{rows:?}"
    );
    assert_eq!(stderr, "");
    // As JSON the rows are only what was found.
    let (found, stderr) = documents(&service, &args, "", 2);
    let names: Vec<&Value> = found.iter().map(|row| &row["name"]).collect();
    assert_eq!(names, ["parseRow", "own"]);
    assert_eq!(stderr.lines().collect::<Vec<_>>(), rows[1..4]);
}

/// `--at` and `--name` select as they do without `--summary`, and a row that
/// fails is called by the operand that selects the same.
#[test]
fn the_flags_that_select_have_rows_too() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/a.ts",
            "export class A { run() {} }\nexport class B { run() {} }\nexport type Two = 1;\nexport const Two = 1;\nnew A().run();\n",
        ),
    ]));
    assert_eq!(
        rows(&service, &["--at", "src/a.ts:1:18"]),
        ["src/a.ts:1:18 A.run  1 use: 1 own"]
    );
    assert_eq!(
        rows(&service, &["--name", "Two"]),
        ["src/a.ts:3:13 Two  no uses", "src/a.ts:4:14 Two  no uses"]
    );
    let (first, failed, _) = answer(&service, &["--name", "run", "src/a.ts"], "", 1);
    assert_eq!(first, "tsconfig.json: 1 symbol: 1 failed");
    assert_eq!(
        failed,
        [
            "src/a.ts:run  failed: `run` matches 2 symbols; candidates narrowed to src/a.ts; select one with --at FILE:LINE:COLUMN: src/a.ts:1:18 A.run, src/a.ts:2:18 B.run"
        ]
    );
}

#[test]
fn a_row_of_json_has_every_field() {
    let service = service();
    let (rows, stderr) = documents(
        &service,
        &[
            "src/rows.ts:Props.id",
            "src/index.ts:2:21",
            "src/use.ts:shape",
            "--no-tests",
        ],
        "",
        0,
    );
    assert_eq!(stderr, "");
    assert_eq!(
        rows,
        [
            json!({
                "file": "src/rows.ts", "line": 14, "column": 23, "name": "Props.id",
                "selector": "src/rows.ts:Props.id", "outcome": "used", "coverage": "complete",
                "own": 0, "production": 1, "tests": null, "stories": null, "scripts": 0,
                "imports": 0, "reExports": 0, "literals": 1, "reExportOf": null,
                "declaredAt": null, "unsearchedMembers": 0, "unsearchedMember": null,
            }),
            json!({
                "file": "src/index.ts", "line": 2, "column": 21, "name": "begin",
                "selector": "src/index.ts:begin", "outcome": "used", "coverage": "complete",
                "own": 0, "production": 1, "tests": null, "stories": null, "scripts": 0,
                "imports": 1, "reExports": 2, "literals": 0, "reExportOf": "src/rows.ts:16:25",
                "declaredAt": null, "unsearchedMembers": 0, "unsearchedMember": null,
            }),
            json!({
                "file": "src/use.ts", "line": 8, "column": 14, "name": "shape",
                "selector": "src/use.ts:shape", "outcome": "no_uses_in_scope", "coverage": "complete",
                "own": 0, "production": 0, "tests": null, "stories": null, "scripts": 0,
                "imports": 0, "reExports": 0, "literals": 0, "reExportOf": null,
                "declaredAt": null, "unsearchedMembers": 0, "unsearchedMember": null,
            }),
        ]
    );
}

/// A parameter property declares two symbols at one name. The row of each
/// says which it counts, and that of the parameter that the property has uses
/// of its own, as the search for its references does.
#[test]
fn a_parameter_and_its_property_have_a_row_each() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/a.ts",
            "export class Box { constructor(public id: number) {} }\n",
        ),
        ("src/b.ts", "import { Box } from \"./a\";\nnew Box(1).id;\n"),
    ]));
    let printed = rows(&service, &["src/a.ts:id", "src/a.ts:Box.id"]);
    assert_eq!(
        printed,
        [
            "src/a.ts:1:39 id  no uses; 1 member named id not searched: src/a.ts:Box.id",
            "src/a.ts:1:39 Box.id  1 use: 1 production",
        ]
    );
    let plain = service
        .command()
        .args(["--references", "--project", "tsconfig.json", "src/a.ts:id"])
        .output()
        .unwrap();
    assert!(text(&plain.stdout).contains("1 member named id not searched"));
    // One of each: an exact position, a row, and a selector.
    let input = printed.join("\n");
    assert_eq!(answer(&service, &["-"], &input, 0).1, printed);
    assert_eq!(rows(&service, &["src/a.ts:1:39"]), printed[..1]);
    assert_eq!(rows(&service, &["src/a.ts:1:32"]), printed[1..]);
    let (documents, _) = documents(&service, &["-"], &input, 0);
    let fields = |of: &str| [documents[0][of].clone(), documents[1][of].clone()];
    assert_eq!(fields("name"), [json!("id"), json!("Box.id")]);
    assert_eq!(
        fields("selector"),
        [json!("src/a.ts:id"), json!("src/a.ts:Box.id")]
    );
    assert_eq!(fields("unsearchedMembers"), [json!(1), json!(0)]);
    assert_eq!(
        fields("unsearchedMember"),
        [json!("src/a.ts:Box.id"), Value::Null]
    );
    let shown = fed(service.command().args(["--show", "-"]), &input);
    // One declaration is what both are declared by.
    assert!(
        text(&shown.stdout).contains("src/a.ts:1:39 property id (Box.id)"),
        "{shown:?}"
    );
}

/// The parameter and the member have the same position. The name before
/// the count, including a count of writes, distinguishes their rows.
#[test]
fn rows_counting_writes_still_select_the_property_and_the_parameter() {
    let service = Service::new(&[(
        "box.ts",
        "class Box { constructor(public id: number) {} reset() { this.id = 0; } }",
    )]);
    let printed = rows(&service, &["--writes", "box.ts:id", "box.ts:Box.id"]);
    assert_eq!(
        printed,
        [
            "box.ts:1:32 id  no writes; 1 member named id not searched: box.ts:Box.id",
            "box.ts:1:32 Box.id  1 write: 1 own",
        ]
    );
    let input = printed.join("\n");
    assert_eq!(answer(&service, &["--writes", "-"], &input, 0).1, printed);
}

/// What a row says of the members with its name that were not searched: how many
/// there are, and what selects one of them.
#[test]
fn a_row_says_which_members_have_its_name() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/a.ts",
            "\
export function run() {}
export class Jobs { run() {} static run() {} }
export const lone = 1;
export class One { lone = 2; }
export const held = 1;
export const api = { held };
export const kept = 1;
export default [{ kept }];
export const free = 1;
",
        ),
        ("src/b.ts", "export const other = { free: 1 };\n"),
    ]));
    assert_eq!(
        rows(&service, &["src/a.ts:run,lone,held,kept,free"]),
        [
            // Two members have the name `Jobs.run`.
            "src/a.ts:1:17 run  no uses; 2 members named run not searched: src/a.ts:2:21, …",
            "src/a.ts:3:14 lone  no uses; 1 member named lone not searched: src/a.ts:One.lone",
            "src/a.ts:5:14 held  1 use: 1 own; 1 member named held not searched: src/a.ts:api.held",
            "src/a.ts:7:14 kept  1 use: 1 own; 1 member named kept not searched: a shorthand property at src/a.ts:8:19",
            // A name in one file asks for none in another.
            "src/a.ts:9:14 free  no uses",
        ]
    );
    assert_eq!(
        rows(&service, &["free"]),
        ["src/a.ts:9:14 free  no uses; 1 member named free not searched: src/b.ts:other.free"]
    );
    // Each export of a file has the row that its own selector has.
    let of_file = rows(&service, &["src/a.ts"]);
    let selected: Vec<String> = of_file
        .iter()
        .map(|row| answer(&service, &["-"], row, 0).1.join("\n"))
        .collect();
    assert_eq!(of_file, selected);
    assert!(of_file[0].contains("; 2 members named run not searched: "));
}

/// A row names the member that it counts where the position of the declaration
/// denotes something else, and is read by that name.
#[test]
fn a_row_of_a_member_is_read_as_that_member() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/s.ts",
            "function run() {}\nexport const api = { run };\napi.run();\nrun();\n",
        ),
        (
            "src/type.ts",
            "export type Config = {\n  key: string;\n  deep: { inner: number };\n};\nexport const inner = (config: Config) => config.deep.inner;\n",
        ),
        (
            "src/two.ts",
            "export namespace A { export class Box { constructor(readonly id: number) {} } }\nexport class Box { constructor(readonly id: number) {} }\n",
        ),
    ]));
    let selectors = [
        "src/s.ts:api.run",
        "src/s.ts:run",
        "src/type.ts:Config.key",
        "src/type.ts:3:11",
        // The name has two, and a position on the modifier selects one.
        "src/two.ts:2:32",
        "src/two.ts:A.Box.id",
    ];
    let printed = rows(&service, &selectors);
    assert_eq!(
        printed,
        [
            "src/s.ts:2:22 api.run  1 use: 1 own",
            "src/s.ts:1:10 run  2 uses: 2 own; 1 member named run not searched: src/s.ts:api.run",
            "src/type.ts:2:3 Config.key  no uses",
            // No name through `Config` selects it.
            "src/type.ts:3:11 inner  1 use: 1 own",
            "src/two.ts:2:41 Box.id  no uses",
            "src/two.ts:1:62 A.Box.id  no uses",
        ]
    );
    let (documents, _) = documents(&service, &selectors, "", 0);
    for (row, document) in printed.iter().zip(&documents) {
        assert_eq!(answer(&service, &["-"], row, 0).1, slice::from_ref(row));
        let selector = document["selector"].as_str().unwrap();
        assert_eq!(
            rows(&service, &[selector]),
            slice::from_ref(row),
            "{selector}"
        );
    }
    assert_eq!(documents[4]["selector"], "src/two.ts:2:32");
    let shown = |project: &[&str], row: &str| {
        let output = fed(
            service
                .command()
                .arg("--show")
                .args(project)
                .args(["--limit", "all", "-"]),
            row,
        );
        assert_eq!(output.status.code(), Some(0), "{row}: {output:?}");
        text(&output.stdout)
    };
    for project in [&[][..], &["--project", "tsconfig.json"]] {
        assert!(shown(project, &printed[0]).contains("2 | export const api = { run };"));
        for row in &printed[2..4] {
            let shown = shown(project, row);
            assert!(shown.contains("2 |   key: string;"), "{shown}");
        }
    }
}

/// The files of a package are never searched, so a symbol that one declares may
/// have uses there, whatever this project does with it.
#[test]
fn a_declaration_that_is_not_searched_is_said() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "node_modules/pkg/package.json",
            r#"{ "name": "pkg", "version": "1.0.0", "types": "index.d.ts" }"#,
        ),
        (
            "node_modules/pkg/index.d.ts",
            "export declare const a: number;\nexport declare const b: typeof a;\n",
        ),
        ("src/index.ts", "export { a, b } from \"pkg\";\n"),
        ("src/use.ts", "import { b } from \"./index\";\nb;\n"),
    ]));
    let (first, rows, _) = answer(&service, &["src/index.ts"], "", 0);
    assert_eq!(
        first,
        "tsconfig.json: 2 symbols: 1 without uses; coverage lexical, complete"
    );
    assert_eq!(
        rows,
        [
            "src/index.ts:1:10 a  no uses; 1 re-export; own file not searched; re-exports node_modules/pkg/index.d.ts:1:22",
            "src/index.ts:1:13 b  1 use: 1 production; 1 import, 1 re-export; own file not searched; re-exports node_modules/pkg/index.d.ts:2:22",
        ]
    );
    let (rows, _) = documents(&service, &["src/index.ts"], "", 0);
    assert_eq!(rows[0]["own"], Value::Null);
    assert_eq!(rows[0]["outcome"], "no_uses_in_scope");
    assert_eq!(rows[1]["outcome"], "used");
}

/// What a package or a library declares has a row that begins with a place in a
/// searched file, which selects it: an import, or else a use.
#[test]
fn a_symbol_of_a_package_has_a_place_in_a_searched_file() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "node_modules/pkg/package.json",
            r#"{ "name": "pkg", "version": "1.0.0", "types": "index.d.ts" }"#,
        ),
        (
            "node_modules/pkg/index.d.ts",
            "export declare function start(): Made;\nexport interface Made { size: number; idle: number }\n",
        ),
        (
            "src/use.ts",
            "import { start as begin } from \"pkg\";\nexport const made = begin();\nmade.size;\n",
        ),
        (
            "src/more.ts",
            "import { start } from \"pkg\";\nexport const late: Promise<number> = Promise.resolve(start().size);\n",
        ),
        (
            "src/play.test.ts",
            "import { start } from \"pkg\";\nstart();\n",
        ),
    ]));
    let selectors = [
        "src/use.ts:begin",
        "src/more.ts:2:55",
        "src/use.ts:made.size",
        "src/use.ts:made.idle",
    ];
    let (_, printed, _) = answer(&service, &selectors, "", 0);
    let start = "3 uses: 2 production, 1 tests; 4 imports; own file not searched; declared at node_modules/pkg/index.d.ts:1:25";
    assert_eq!(
        printed,
        [
            &*format!("src/use.ts:1:19 begin  {start}"),
            "src/use.ts:3:6 size  2 uses: 2 production; own file not searched; declared at node_modules/pkg/index.d.ts:2:25",
            // No searched file has a place of it.
            "- made.idle  no uses; own file not searched; declared at node_modules/pkg/index.d.ts:2:39",
        ]
    );
    // The first import of the file that was asked about, wherever in it.
    let of_more = format!("src/more.ts:1:10 start  {start}");
    assert_eq!(
        rows(&service, &["src/more.ts:2:55"]),
        slice::from_ref(&of_more)
    );
    // A filter does not hide the place.
    let filtered = rows(
        &service,
        &["src/use.ts:made.size", "--file", "src/play.test.ts"],
    );
    assert!(
        filtered[0].starts_with("src/use.ts:3:6 size  no uses; only src/play.test.ts searched"),
        "{filtered:?}"
    );
    let library = rows(&service, &["src/more.ts:2:20", "src/more.ts:2:38"]);
    assert!(
        library.iter().all(|row| row.starts_with("src/more.ts:2:")
            && row.contains("; declared at ")
            && row.contains("/lib.es2015.")),
        "{library:?}"
    );
    for row in [&printed[0], &printed[1], &of_more]
        .into_iter()
        .chain(&library)
    {
        assert_eq!(answer(&service, &["-"], row, 0).1, slice::from_ref(row));
    }
    let (documents, _) = documents(&service, &selectors, "", 0);
    assert_eq!(
        documents[0],
        json!({
            "file": "src/use.ts", "line": 1, "column": 19, "name": "begin",
            "selector": "src/use.ts:begin", "outcome": "used", "coverage": "complete",
            "own": null, "production": 2, "tests": 1, "stories": 0, "scripts": 0,
            "imports": 4, "reExports": 0, "literals": 0, "reExportOf": null,
            "declaredAt": "node_modules/pkg/index.d.ts:1:25",
            "unsearchedMembers": 0, "unsearchedMember": null,
        })
    );
    assert_eq!(documents[1]["selector"], "src/use.ts:3:6");
    for (field, value) in [
        ("file", Value::Null),
        ("line", Value::Null),
        ("column", Value::Null),
        ("name", json!("made.idle")),
        ("selector", json!("src/use.ts:made.idle")),
        ("declaredAt", json!("node_modules/pkg/index.d.ts:2:39")),
    ] {
        assert_eq!(documents[2][field], value, "{field}");
    }
    // The declaration is shown from its file, which is none of the project's.
    let shown = fed(service.command().args(["--show", "-"]), &printed[0]);
    assert!(
        text(&shown.stdout).contains("1 | export declare function start(): Made;"),
        "{shown:?}"
    );
    let shown = fed(
        service
            .command()
            .args(["--show", "--project", "tsconfig.json", "-"]),
        &printed[0],
    );
    let said = text(&shown.stdout) + &text(&shown.stderr);
    assert!(
        said.contains("node_modules/pkg/index.d.ts: not one of the project's searched files"),
        "{said}"
    );
}

/// Two filters may leave no file. Then nothing was searched, and nothing is
/// without uses.
#[test]
fn a_row_says_that_two_filters_leave_no_file() {
    let service = service();
    let only = |file| ["src/rows.ts:toRow", "--no-tests", "--file", file];
    for file in ["src/rows.stories.ts", "src/rows.test.ts"] {
        let (first, rows, _) = answer(&service, &only(file), "", 0);
        assert!(
            first.starts_with("tsconfig.json: 1 symbol: 1 not searched; filtered by "),
            "{first}"
        );
        let row = format!("src/rows.ts:1:17 toRow  no file searched: --no-tests leaves out {file}");
        assert_eq!(rows, slice::from_ref(&row));
        // It is a row all the same.
        let (_, again, _) = answer(&service, &["-"], &row, 0);
        assert!(
            again[0].starts_with("src/rows.ts:1:17 toRow  7 uses: "),
            "{again:?}"
        );
        let (documents, _) = documents(&service, &only(file), "", 0);
        assert_eq!(documents[0]["outcome"], "not_searched");
        let counts = [
            "own",
            "production",
            "tests",
            "stories",
            "scripts",
            "imports",
            "reExports",
            "literals",
        ];
        for count in counts {
            assert_eq!(documents[0][count], Value::Null, "{count}");
        }
    }
    let kept = rows(&service, &only("src/more.ts"));
    assert_eq!(
        kept,
        ["src/rows.ts:1:17 toRow  no uses; 1 import, 1 re-export; only src/more.ts searched"]
    );
}

/// A name in quotes is an export as any other, also one that no operand can
/// hold.
#[test]
fn an_export_with_a_name_in_quotes_has_a_row() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        ("src/live.ts", "export const live = 1;\n"),
        (
            "src/words.ts",
            "import { live } from \"./live\";\nconst own = 1;\nexport { live as \"can run\", own as \"plain\", own as \"a.b\" };\n",
        ),
        (
            "src/use.ts",
            "import { \"can run\" as go, plain } from \"./words\";\ngo; plain;\n",
        ),
    ]));
    let (_, printed, stderr) = answer(&service, &["src/words.ts"], "", 0);
    assert_eq!(
        stderr,
        "tsconfig.json: 1 selection names the symbol of another row: src/words.ts:3:52\n"
    );
    assert_eq!(
        printed,
        [
            "src/words.ts:3:19 can run  1 use: 1 production; 3 imports, 2 re-exports; re-exports src/live.ts:1:14",
            "src/words.ts:2:7 own  1 use: 1 production; 1 import, 4 re-exports",
        ]
    );
    let (documents, _) = documents(&service, &["src/words.ts"], "", 0);
    assert_eq!(documents[0]["name"], "can run");
    assert_eq!(documents[0]["selector"], "src/words.ts:3:19");
    for row in &printed {
        assert_eq!(answer(&service, &["-"], row, 0).1, slice::from_ref(row));
    }
    let again = rows(&service, &["src/words.ts:3:19"]);
    assert_eq!(again, printed[..1]);
    assert_eq!(
        rows(&service, &["--name", "can run", "src/words.ts"]),
        printed[..1]
    );
}

/// A row whose coverage is not that of the most rows says what it has. A module
/// that is passed on is a gap of each export, used elsewhere or not.
#[test]
fn a_row_says_that_its_coverage_differs() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/a.ts",
            "export const one = 1;\nexport const two = 2;\none;\n",
        ),
        ("src/b.ts", "export const three = 3;\n"),
        (
            "src/c.ts",
            "export const four = 4;\nexport const five = 5;\n",
        ),
        (
            "src/late.ts",
            "declare function keep(value: unknown): void;\nexport async function late() { keep(await import(\"./a\")); }\nlate();\n",
        ),
    ]));
    let selectors = [
        "src/a.ts:one",
        "src/a.ts:two",
        "src/b.ts:three",
        "src/c.ts:four",
        "src/c.ts:five",
    ];
    let (first, rows, _) = answer(&service, &selectors, "", 1);
    assert_eq!(
        first,
        "tsconfig.json: 5 symbols: 3 without uses, 1 with no uses found; coverage lexical, complete, except 2 rows"
    );
    assert_eq!(
        rows,
        [
            "src/a.ts:1:14 one  1 use: 1 own; partial by 1 gap at src/late.ts:2:43",
            "src/a.ts:2:14 two  no uses found, partial; 1 gap at src/late.ts:2:43",
            "src/b.ts:1:14 three  no uses",
            "src/c.ts:1:14 four  no uses",
            "src/c.ts:2:14 five  no uses",
        ]
    );
}

/// Two selections of one symbol have one row, wherever each of them is.
#[test]
fn a_symbol_has_one_row() {
    let service = service();
    let (first, rows, stderr) = answer(
        &service,
        &[
            "src/rows.ts:toRow",
            "src/use.ts:5:1",
            "src/index.ts:toRow",
            "src/rows.ts:own",
        ],
        "",
        0,
    );
    assert_eq!(
        first,
        "tsconfig.json: 2 symbols; coverage lexical, complete"
    );
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(
        stderr,
        "tsconfig.json: 2 selections name the symbol of another row: src/use.ts:5:1, src/index.ts:toRow\n"
    );
}

/// What a selection stands for is one question, whichever way it is asked: a
/// bare name that only a member has is that member, a name of a type and a
/// value is both, and a use through a variable that holds a module is its
/// export. The first that names a symbol has it.
#[test]
fn a_symbol_has_one_row_whatever_selects_it() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/members.ts",
            "export interface Example {\n  used: number;\n}\ndeclare const e: Example;\ne.used;\n",
        ),
        (
            "src/dup.ts",
            "export type X = string;\nexport const X = 1;\n",
        ),
        ("src/a.ts", "export function live() {}\n"),
        (
            "src/b.ts",
            "import * as ns from \"./a\"; const m = ns; m.live();\nexport {};\n",
        ),
    ]));
    let used = "src/members.ts:2:3 Example.used  1 use: 1 own";
    let (kind, value) = ("src/dup.ts:1:13 X  no uses", "src/dup.ts:2:14 X  no uses");
    let live = "src/a.ts:1:17 live  1 use: 1 production";
    let cases: [(&[&str], &[&str], &[&str]); 8] = [
        (
            &[
                "src/members.ts:used",
                "src/members.ts:Example.used",
                "src/members.ts:2:3",
                "src/members.ts:5:3",
            ],
            &[used],
            &[
                "src/members.ts:Example.used",
                "src/members.ts:2:3",
                "src/members.ts:5:3",
            ],
        ),
        (
            &["src/members.ts:5:3", "src/members.ts:used"],
            &[used],
            &["src/members.ts:used"],
        ),
        (
            &["src/dup.ts", "src/dup.ts:X"],
            &[kind, value],
            &["src/dup.ts:X"],
        ),
        // The name has what no earlier selection does.
        (
            &["src/dup.ts:2:14", "src/dup.ts:X"],
            &[value, kind],
            &["src/dup.ts:X"],
        ),
        (
            &["src/dup.ts:X", "src/dup.ts:2:14", "src/dup.ts:1:13"],
            &[kind, value],
            &["src/dup.ts:2:14", "src/dup.ts:1:13"],
        ),
        (
            &["src/a.ts:live", "src/b.ts:1:44"],
            &[live],
            &["src/b.ts:1:44"],
        ),
        (&["src/b.ts:1:44", "src/a.ts"], &[live], &["src/a.ts:1:17"]),
        // One that fails between them changes nothing.
        (
            &["src/members.ts:used", "src/b.ts:9:9", "src/members.ts:5:3"],
            &[used],
            &["src/members.ts:5:3"],
        ),
    ];
    for (selectors, expected, merged) in cases {
        let output = ask(&service, selectors, "");
        let (printed, stderr) = (text(&output.stdout), text(&output.stderr));
        let rows: Vec<&str> = printed
            .lines()
            .skip(1)
            .filter(|row| !row.contains("  failed: "))
            .collect();
        assert_eq!(rows, expected, "{selectors:?}: {printed}{stderr}");
        let (selections, names) = match merged {
            [_] => ("1 selection", "names"),
            _ => ("several", "name"),
        };
        let notice = match selections {
            "several" => format!("{} selections {names}", merged.len()),
            one => format!("{one} {names}"),
        };
        let notice = format!(
            "tsconfig.json: {notice} the symbol of another row: {}\n",
            merged.join(", ")
        );
        assert!(stderr.contains(&notice), "{selectors:?}: {stderr}");
        // As many answers as rows, for those that have one.
        let output = fed(
            service
                .command()
                .args(["--references", "--project", "tsconfig.json", "--json", "-"]),
            &(selectors.join("\n") + "\n"),
        );
        let answers: Value = serde_json::from_slice(&output.stdout).unwrap();
        let groups = answers["results"].as_array().unwrap().iter();
        let groups = groups.flat_map(|answer| answer["groups"].as_array().cloned());
        let is_file = selectors.contains(&"src/dup.ts") || selectors.contains(&"src/a.ts");
        assert!(
            is_file || groups.flatten().count() == expected.len(),
            "{selectors:?}: {answers}"
        );
    }
}

/// The rows select what they count, for `--show` and for the search itself.
#[test]
fn the_rows_are_input() {
    let service = service();
    let args = [
        "src/index.ts",
        "src/rows.ts",
        "src/rows.ts:Table.read",
        "src/rows.ts:gone",
    ];
    let output = ask(&service, &args, "");
    let printed = text(&output.stdout) + &text(&output.stderr);
    assert_eq!(output.status.code(), Some(1));
    let read = |args: &[&str]| fed(service.command().args(args), &printed);
    let (_, again, _) = answer(&service, &["-"], &printed, 0);
    let rows: Vec<&str> = printed
        .lines()
        .filter(|line| line.contains(" use") && line.starts_with("src/"))
        .collect();
    assert_eq!(rows.len(), 17, "{printed}");
    assert_eq!(again, rows);
    let output = read(&["--show", "-"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let shown = text(&output.stdout);
    // A re-export shows the declaration that it exports, and that of a class has
    // its member too.
    assert!(shown.starts_with("16 of 16 selections found\n"), "{shown}");
    assert!(
        shown.contains("src/more.ts:3:14 variable hidden"),
        "{shown}"
    );
    // What names nothing is the first line, the failure and the notices.
    assert!(
        text(&output.stderr).starts_with("-: 4 of 21 lines name nothing"),
        "{output:?}"
    );
    let output = read(&[
        "--references",
        "--project",
        "tsconfig.json",
        "--limit",
        "all",
        "-",
    ]);
    let found = text(&output.stdout);
    assert!(found.starts_with("17 of 17 selections found\n"), "{found}");
}

#[test]
fn a_limit_counts_rows() {
    let service = service();
    let (first, rows, stderr) = answer(&service, &["src/rows.ts", "--limit", "2"], "", 0);
    assert!(first.starts_with("tsconfig.json: 14 symbols: "), "{first}");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        stderr.replace(" --direct", ""),
        "tsconfig.json: 14 symbols, the first 2 shown; see all with: tsparse --references --summary --project tsconfig.json src/rows.ts --limit all\n"
    );
    let source: String = (0..250)
        .map(|index| format!("export const n{index} = {index};\n"))
        .collect();
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        ("src/n.ts", &source),
    ]));
    let (first, rows, _) = answer(&service, &["src/n.ts"], "", 0);
    assert!(
        first.starts_with("tsconfig.json: 250 symbols: 250 without uses;"),
        "{first}"
    );
    assert_eq!(rows.len(), 200);
    assert_eq!(
        documents(&service, &["src/n.ts", "--limit", "all"], "", 0)
            .0
            .len(),
        250
    );
}

#[test]
fn it_has_no_document() {
    let service = service();
    for (args, message) in [
        (
            &["--summary", "--json"][..],
            "--summary prints one row for each symbol; for JSON give --jsonl instead of --json",
        ),
        (
            &["--summary", "--pretty"],
            "--summary prints one row for each symbol; for JSON give --jsonl instead of --pretty",
        ),
        (
            &["--jsonl"],
            "--jsonl prints the rows of --summary, which this request lacks; --json prints the search as one document",
        ),
    ] {
        let output = service.run(&[&["--references", "src/rows.ts:own"], args].concat());
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let said = text(&output.stdout) + &text(&output.stderr);
        assert!(said.contains(message), "{output:?}");
    }
}

/// The recipe of `docs/references.md` on a report of `knip` 6.37.0 for this
/// fixture, whose positions are those that it prints.
#[test]
fn the_unused_exports_that_knip_reports_have_a_row_each() {
    let report = json!({ "issues": [
        { "file": "src/a.ts",
          "exports": [
            { "name": "own", "line": 2, "col": 17, "pos": 55 },
            { "name": "shown", "line": 4, "col": 20, "pos": 117 },
          ],
          "types": [{ "name": "Shape", "line": 5, "col": 13, "pos": 138 }] },
        { "file": "src/anon.ts", "exports": [{ "name": "default", "line": 1, "col": 16, "pos": 15 }], "types": [] },
        { "file": "src/wrapped.ts", "exports": [{ "name": "default", "line": 2, "col": 16, "pos": 54 }], "types": [] },
        { "file": "src/barrel.ts",
          "exports": [{ "name": "T", "line": 2, "col": 21, "pos": 47 }], "types": [] },
        { "file": "src/dyn.ts", "exports": [{ "name": "idle", "line": 2, "col": 14, "pos": 37 }], "types": [] },
    ] });
    let service = Service::of(Fixture::new(&[
        (
            "tsconfig.json",
            r#"{ "compilerOptions": { "module": "esnext", "target": "es2022", "lib": ["es2022"], "types": [] } }"#,
        ),
        (
            "src/a.ts",
            "export function used() { return own(); }\nexport function own() { return 1; }\nconst hidden = 1;\nexport { hidden as shown };\nexport type Shape = { a: number };\n",
        ),
        ("src/anon.ts", "export default () => 1;\n"),
        (
            "src/wrapped.ts",
            "function wrap(x: number) { return x; }\nexport default wrap(1);\n",
        ),
        ("src/named.ts", "export default function named() {}\n"),
        (
            "src/barrel.ts",
            "export { used } from \"./a\";\nexport { default as T } from \"./named\";\n",
        ),
        (
            "src/dyn.ts",
            "export const lazy = 1;\nexport const idle = 2;\n",
        ),
        (
            "src/main.ts",
            "import { used } from \"./barrel\";\nimport \"./anon\";\nimport \"./wrapped\";\nused();\nconst { lazy } = await import(\"./dyn\"); lazy;\nexport {};\n",
        ),
        ("knip.json", &report.to_string()),
    ]));
    // The first command of the page's section on `knip`.
    let page = include_str!("../docs/references.md");
    let (_, section) = page.split_once("`knip`\n").expect("a section on knip");
    let (_, block) = section.split_once("```sh\n").unwrap();
    let (recipe, _) = block.split_once("```").unwrap();
    assert!(recipe.contains("--references --summary"), "{recipe}");
    let bin = std::path::Path::new(env!("CARGO_BIN_EXE_tsparse"));
    let path = format!(
        "{}:{}",
        bin.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new("sh")
        .args(["-c", recipe])
        .current_dir(&service.fixture.root)
        .env("PATH", path)
        .env("TSPARSE_SERVICE_DIR", &service.runtime)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        text(&output.stdout),
        "\
tsconfig.json: 7 symbols: 6 without uses; coverage lexical, complete
src/a.ts:2:17 own  1 use: 1 own
src/a.ts:3:7 hidden  no uses; 2 re-exports
src/a.ts:5:13 Shape  no uses
src/anon.ts:1:8 default  no uses
src/wrapped.ts:2:8 default  no uses
src/barrel.ts:2:21 T  no uses; 2 re-exports; re-exports src/named.ts:1:25
src/dyn.ts:2:14 idle  no uses
"
    );
    assert_eq!(text(&output.stderr), "");
    // A default export without a name is one of the rows that are input.
    let (_, again, _) = answer(&service, &["-"], &text(&output.stdout), 0);
    let rows: Vec<String> = text(&output.stdout)
        .lines()
        .skip(1)
        .map(str::to_owned)
        .collect();
    assert_eq!(again, rows);
    let shown = fed(
        service.command().args(["--show", "-"]),
        &text(&output.stdout),
    );
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    assert!(
        text(&shown.stdout).starts_with("7 of 7 selections found\n"),
        "{shown:?}"
    );
}
