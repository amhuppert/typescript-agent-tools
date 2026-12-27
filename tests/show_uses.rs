//! `--show --uses`: below the source, one outline row for each declaration
//! outside it that its text uses directly. What a name denotes is what
//! TypeScript's `getSymbolAtLocation` gives for it, asked of TypeScript 5.9 for
//! every declaration of this fixture; which of those make a row, and in which
//! form, is this tool's own (`docs/agent-reading-design.md`, "What a
//! declaration uses").
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::io::Write as _;
use std::process::{Output, Stdio};
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{"compilerOptions":{"strict":true,"target":"es2022","module":"preserve","moduleResolution":"bundler","lib":["es2022","dom"],"types":[],"jsx":"preserve","allowJs":true,"experimentalDecorators":true},"include":["src"]}"#;

const FILES: &[(&str, &str)] = &[
    ("tsconfig.json", CONFIG),
    (
        "node_modules/pack/package.json",
        r#"{"name":"pack","version":"1.0.0","types":"index.d.ts"}"#,
    ),
    (
        "node_modules/pack/index.d.ts",
        "export interface Packed { p: string }\nexport declare function pack(value: unknown): Packed;\n",
    ),
    (
        "src/a.ts",
        "import { readFile } from \"node:fs\";
import { type Row } from \"./types\";
import { again as retry, missing } from \"./barrel\";
import * as shapes from \"./types\";
import { pack } from \"pack\";
import fallback, { twice } from \"./defaults\";

export const LIMIT = 10;

export function parseRow(line: string): Row {
  const cells = line.split(\",\", LIMIT);
  return toRow(cells);
}

function toRow(cells: string[]): Row {
  return cells.length > LIMIT ? toRow(cells.slice(1)) : { cells };
}

export function far(shape: shapes.Shape): Array<shapes.Shape> {
  fetch(String(retry), pack(shape));
  readFile(missing, fallback, twice);
  return ambientList(MyGlobal, shapes.unit);
}

export function alone(value: number) {
  return value;
}
",
    ),
    (
        "src/types.ts",
        "export interface Row {\n  cells: string[];\n}\nexport type Shape = { side: number };\nexport const unit = { side: 1 };\n",
    ),
    ("src/barrel.ts", "export * from \"./deep\";\n"),
    (
        "src/deep.ts",
        "function attempt() {}\nexport { attempt as again };\n",
    ),
    (
        "src/defaults.ts",
        "export default function () {\n  return 1;\n}\nexport function twice(a: string): string;\nexport function twice(a: number): number;\nexport function twice(a: any) {\n  return a;\n}\n",
    ),
    (
        "src/env.d.ts",
        "declare function ambientList(...all: unknown[]): any[];\n",
    ),
    (
        "src/cases.tsx",
        "import type { Row } from \"./types\";
import legacy = require(\"./types\");
export const first = 1, second = first;
export const { left, right: [middle] } = make(late);
function make(from: number): any { return from; }
export var late = 2;
export type Both = Row;
export const Both = 3;
export function shadow(first: number) { { const second = first; return second; } }
export function hoisted() { return later; var later = first; }
export function uses(first2: Both) { return Both + first; }
export enum Level { Low = 1, High = Low * 2, Top = other }
const other = 5;
export namespace Space { export const inside = 1; export function read() { return inside + first; } const quiet = first; }
export function labels() { first: for (;;) { break first; } return arguments.length; }
export const object = { first: 2, second, Both: { late: 1 }.late, [middle]: 1 };
export class Store<T extends Row> {
  first = second;
  read(first: T) { return this.other(first, Store); }
  other(...all: unknown[]) { return all; }
}
export function outer<P>(param: P, { deep, as: alias } = other as any) {
  const local = 1;
  function inner(value: P) { return [local, param, deep, alias, value, inner]; }
  return inner;
}
export default class extends Store<Row> {}
export const named = class Self { static again = () => Self; };
export interface Merged { a: Row }
export interface Merged { b: Merged; c: Level.High; d: typeof other }
export function merged(m: Merged): m is Merged { return true; }
export { first as one, other };
export function Panel({ title }: { title: string }) { return <><Widget.Inner late={title} /><Panel title=\"\" /><div /></>; }
const Widget = { Inner: Panel };
function mark(target: unknown, key?: string) {}
export class Marked { @mark run() {} }
export function over(a: string): string;
export function over(a: number): number;
export function over(a: any) { return a; }
export const called = over(1) + legacy.unit.side;
export type Picked = { [K in keyof Row]: Row[K] } & (Level extends infer U ? U : never);
",
    ),
    (
        "src/plain.js",
        "const base = 1;\nfunction helper(x = base) { return x; }\nexport function run() { return helper(base); }\n",
    ),
    (
        "node_modules/pathy/package.json",
        r#"{"name":"pathy","version":"1.0.0","types":"index.d.ts"}"#,
    ),
    (
        "node_modules/pathy/index.d.ts",
        "declare namespace pathy { interface Path { join(...parts: string[]): string } }\ndeclare const pathy: pathy.Path;\nexport = pathy;\n",
    ),
    (
        "src/paths.ts",
        "import pathy from \"pathy\";\nexport function joined(kind: pathy.Path) { return pathy.join(\"a\"); }\nexport const value = () => pathy.join(\"a\");\n",
    ),
    ("src/sum.ts", "export default 1 + 1;\n"),
    ("src/data.json", "{\"a\":1}\n"),
    (
        "src/b.ts",
        "import sum from \"./sum\";\nimport data from \"./data.json\";\nexport const both = [sum, data];\n",
    ),
    (
        "src/global.d.ts",
        "export {}; declare global { type Added = 1; interface Window2 { y: Added } }\n",
    ),
    ("scripts/broken.ts", "function open( {\n"),
    (
        "scripts/twice.ts",
        "const twice = 1;\nconst twice = 2;\nfunction read() { return twice; }\n",
    ),
    (
        "scripts/old.cjs",
        "const { join } = require(\"node:path\");\nfunction local() { return join(__dirname, exports.name); }\nexports.run = function run() { return local(module); };\n",
    ),
    (
        "scripts/typed.js",
        "/** @typedef {{ a: number }} Row */
const base = 1;
function plain() { return fetch(base); }
/** @template T */
function same(value) {
  /** @type {T} */
  const copy = value;
  return copy;
}
function known() {
  /** @type {Typed} */
  const typed = new Typed();
  return typed;
}
class Typed {
  /** @param {Row} row */
  read(row) { return base; }
}
",
    ),
    (
        "scripts/aliased.js",
        "/** @import { far } from \"./typed.js\" */
function taken() {
  /** @type {typeof far} */
  const copy = fetch;
  return copy;
}
",
    ),
];

fn service() -> Service {
    let service = Service::of(Fixture::new(FILES));
    let names = |count: usize| -> String { (0..count).map(|at| format!("n{at}, ")).collect() };
    let constants: String = (0..51).map(|at| format!("const n{at} = {at};\n")).collect();
    let many = format!(
        "{constants}const some = [{}];\nconst many = [{}];\n",
        names(50),
        names(51)
    );
    let long = format!(
        "const before = 1;\nfunction long() {{\n{}  return before;\n}}\n",
        "  long;\n".repeat(600)
    );
    for (file, text) in [("many.ts", many), ("long.ts", long)] {
        std::fs::write(service.fixture.root.join("scripts").join(file), text).unwrap();
    }
    service
}

/// Exit code, stdout and stderr of `args`, which name no project, with `input`
/// on stdin.
fn fed(service: &Service, args: &[&str], input: &str) -> (i32, String, String) {
    let mut child = service
        .command()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that refuses its arguments reads no input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    read(child.wait_with_output().unwrap())
}

fn read(output: Output) -> (i32, String, String) {
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (
        output.status.code().unwrap(),
        text(output.stdout),
        text(output.stderr),
    )
}

/// What follows the source of `selector` in the file alone, and in the project,
/// where the service and a direct load agree.
fn uses(service: &Service, selector: &str) -> [String; 2] {
    let args = ["--show", "--uses", selector];
    let project = read(service.both(&args));
    [fed(service, &args, ""), project].map(|(code, text, notice)| {
        assert_eq!((code, &*notice), (0, ""), "{selector}: {text}");
        let (_, list) = text.split_once("\nuses:").expect(&text);
        format!("uses:{list}").trim_end().to_owned()
    })
}

/// Fail unless `selector` uses `expected`, in the file alone and in the project.
#[track_caller]
fn both(service: &Service, selector: &str, expected: &[&str]) {
    let expected = match expected {
        [] => "uses: nothing outside itself".to_owned(),
        rows => format!("uses:\n{}", rows.join("\n")),
    };
    let [file, project] = uses(service, selector);
    assert_eq!(file, expected, "{selector} in its file");
    assert_eq!(project, expected, "{selector} in the project");
}

#[test]
fn a_declaration_is_followed_by_a_row_for_each_that_it_uses() {
    let service = service();
    let (code, text, notice) = fed(&service, &["--show", "--uses", "src/a.ts:parseRow"], "");
    assert_eq!((code, &*notice), (0, ""));
    assert_eq!(
        text,
        "src/a.ts:10:17 function parseRow
10 | export function parseRow(line: string): Row {
11 |   const cells = line.split(\",\", LIMIT);
12 |   return toRow(cells);
13 | }
uses:
src/a.ts:2:15 import Row from \"./types\"
src/a.ts:8:14 variable export const LIMIT = 10
src/a.ts:15:10 function function toRow(cells: string[]): Row  3 lines
"
    );
    // Its own name is none, and with a project an import is what it names.
    assert_eq!(
        uses(&service, "src/a.ts:toRow"),
        [
            "uses:
src/a.ts:2:15 import Row from \"./types\"
src/a.ts:8:14 variable export const LIMIT = 10",
            "uses:
src/types.ts:1:18 interface export interface Row  3 lines
src/a.ts:8:14 variable export const LIMIT = 10",
        ]
    );
    both(&service, "src/a.ts:alone", &[]);
}

#[test]
fn an_import_is_followed_only_in_a_project() {
    let service = service();
    assert_eq!(
        uses(&service, "src/a.ts:far"),
        [
            "uses:
src/a.ts:4:13 import shapes from \"./types\"
src/a.ts:3:19 import retry from \"./barrel\"
src/a.ts:5:10 import pack from \"pack\"
src/a.ts:1:10 import readFile from \"node:fs\"
src/a.ts:3:26 import missing from \"./barrel\"
src/a.ts:6:8 import fallback from \"./defaults\"
src/a.ts:6:20 import twice from \"./defaults\"
not declared in this file: Array, fetch, String, ambientList, MyGlobal",
            // `export { attempt as again }` behind `export *`; a module object
            // and a package are their imports; an overloaded function is its
            // first declaration; a global of the project has a row, and one of
            // the library none.
            "uses:
src/a.ts:4:13 import shapes from \"./types\"
src/deep.ts:1:10 function function attempt()
src/a.ts:5:10 import pack from \"pack\"
src/a.ts:1:10 import readFile from \"node:fs\"  unresolved
src/a.ts:3:26 import missing from \"./barrel\"  unresolved
src/defaults.ts:1:1 function export default function ()  3 lines
src/defaults.ts:4:17 function export function twice(a: string): string
src/env.d.ts:1:18 function declare function ambientList(...all: unknown[]): any[]
unresolved: MyGlobal",
        ]
    );
    // `export = pathy` is a value and a namespace, of which each use is one.
    for name in ["joined", "value"] {
        both(
            &service,
            &format!("src/paths.ts:{name}"),
            &["src/paths.ts:1:8 import pathy from \"pathy\""],
        );
    }
    // The value of `export default 1 + 1` has no row of its own, and nor has a
    // JSON module.
    assert_eq!(
        uses(&service, "src/b.ts:both"),
        ["uses:
src/b.ts:1:8 import sum from \"./sum\"
src/b.ts:2:8 import data from \"./data.json\""; 2]
    );
}

/// `src/cases.tsx`: the same rows from the file alone and from the project,
/// for whatever the file declares.
#[test]
fn names_are_resolved_by_their_scopes() {
    let service = service();
    let cases = |at: &str| format!("src/cases.tsx:{at}");
    let row = "src/types.ts:1:18 interface export interface Row  3 lines";
    let first = "src/cases.tsx:3:14 variable export const first = 1";
    let second = "src/cases.tsx:3:25 variable export const second = first";
    let other = "src/cases.tsx:13:7 variable const other = 5";
    let both_value = "src/cases.tsx:8:14 variable export const Both = 3";
    let level = "src/cases.tsx:12:13 enum export enum Level";
    let store = "src/cases.tsx:17:14 class export class Store<T extends Row>  5 lines";
    let outer = "src/cases.tsx:22:17 function export function outer<P>(param: P, { deep, as: alias } = other as any)  5 lines";
    let panel = "src/cases.tsx:33:17 function export function Panel({ title }: { title: string })";
    for (at, expected) in [
        // One statement is one text, which declares both of its names.
        ("3:25", &[][..]),
        // One name of a pattern is selected; what the pattern reads is used.
        (
            "middle",
            &[
                "src/cases.tsx:5:10 function function make(from: number): any",
                "src/cases.tsx:6:12 variable export var late = 2",
            ],
        ),
        ("8:14", &[]),
        // Shadowed by a parameter, and by a `var` that is declared below.
        ("shadow", &[]),
        ("hoisted", &[first]),
        // A type and a value of one name.
        (
            "uses",
            &[
                "src/cases.tsx:7:13 type export type Both = Row",
                both_value,
                first,
            ],
        ),
        // A member is no name outside its enum, and one inside it.
        ("Level", &[other]),
        (
            "Level.High",
            &["src/cases.tsx:12:21 enum_member Level.Low = 1"],
        ),
        ("Level.Top", &[other]),
        ("14:18", &[first]),
        (
            "Space.read",
            &[
                "src/cases.tsx:14:39 variable export const Space.inside = 1",
                first,
            ],
        ),
        // A label, `arguments`, the keys of an object, and members are none.
        ("labels", &[]),
        ("16:14", &[second, "src/cases.tsx:4:30 variable middle"]),
        ("Store.first", &[second]),
        // `this.other` needs types.
        ("Store.read", &[store]),
        // A parameter is in the row of the function around it.
        (
            "outer.inner",
            &[outer, "src/cases.tsx:23:9 variable const outer.local = 1"],
        ),
        // The name of a class expression is its own.
        ("28:14", &[]),
        (
            "28:42",
            &["src/cases.tsx:28:14 variable export const named = class Self { … }"],
        ),
        // `Merged` is itself; a type asks for the enum, not its member.
        ("30:18", &[level, other]),
        (
            "merged",
            &["src/cases.tsx:29:18 interface export interface Merged"],
        ),
        ("32:19", &[first, other]),
        (
            "Panel",
            &["src/cases.tsx:34:7 variable const Widget = { Inner: Panel }"],
        ),
        ("34:7", &[panel]),
        // A decorator, and an overloaded function.
        (
            "Marked",
            &["src/cases.tsx:35:10 function function mark(target: unknown, key?: string)"],
        ),
        ("37:17", &[]),
    ] {
        both(&service, &cases(at), expected);
    }
    // Two rows of imports, in the project those of the declarations.
    let with_import = |at: &str, before: &[&str], after: &[&str]| {
        let list = |import: &str| {
            let rows = [before, &[import], after].concat();
            format!("uses:\n{}", rows.join("\n"))
        };
        let expected = [
            list("src/cases.tsx:1:15 import Row from \"./types\""),
            list(row),
        ];
        assert_eq!(uses(&service, &cases(at)), expected, "{at}");
    };
    with_import("7:13", &[], &[]);
    with_import("Store", &[], &[second]);
    with_import("27:1", &[store], &[]);
    with_import("Picked", &[], &[level]);
    // `import x = require("./types")` is the module, and `.unit` a member of it.
    both(
        &service,
        &cases("called"),
        &[
            "src/cases.tsx:37:17 function export function over(a: string): string",
            "src/cases.tsx:2:8 import import legacy = require(\"./types\") from \"./types\"",
        ],
    );
}

#[test]
fn every_kind_of_file_is_read() {
    let service = service();
    both(
        &service,
        "src/plain.js:run",
        &[
            "src/plain.js:2:10 function function helper(x = base)",
            "src/plain.js:1:7 variable const base = 1",
        ],
    );
    assert_eq!(
        uses(&service, "src/global.d.ts:Window2"),
        ["uses:\nsrc/global.d.ts:1:34 type type global.Added = 1"; 2]
    );
    // What a project refuses is read where nothing is loaded.
    let (code, text, _) = fed(
        &service,
        &["--show", "--uses", "scripts/old.cjs:local,3:1"],
        "",
    );
    assert_eq!(code, 0);
    assert_eq!(
        text,
        "2 of 2 selections found

[scripts/old.cjs:local] found
scripts/old.cjs:2:10 function local
2 | function local() { return join(__dirname, exports.name); }
uses:
scripts/old.cjs:1:9 variable join
not declared in this file: __dirname, exports

[scripts/old.cjs:3:1] found
scripts/old.cjs:3:1 statement exports.run = function run() { … }
3 | exports.run = function run() { return local(module); };
uses:
scripts/old.cjs:2:10 function function local()
not declared in this file: exports, module
"
    );
    // A file with a syntax error has the failure that it has without --uses.
    let failed = |args: &[&str]| fed(&service, args, "");
    let plain = failed(&["--show", "scripts/broken.ts:open"]);
    assert_eq!(plain.0, 1, "{plain:?}");
    assert_eq!(
        failed(&["--show", "--uses", "scripts/broken.ts:open"]),
        plain
    );
    // Declarations that TypeScript refuses beside each other are read as they are.
    let (code, text, _) = failed(&["--show", "--uses", "scripts/twice.ts:read"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.ends_with("uses:\nscripts/twice.ts:1:7 variable const twice = 1\n"),
        "{text}"
    );
}

/// In JavaScript a JSDoc comment declares and uses names, of which the binder
/// reads the `@type` of a variable alone. A project refuses the others, and a
/// list of names that may lack one, or say that nothing declares it, is refused
/// with the same words.
#[test]
fn a_name_of_jsdoc_that_is_not_read_is_no_answer() {
    let service = service();
    let (code, text, _) = fed(
        &service,
        &[
            "--show",
            "--uses",
            "scripts/typed.js:plain,same,known,Typed,Typed.read",
            "scripts/aliased.js:taken",
        ],
        "",
    );
    assert_eq!(code, 1, "{text}");
    let after = |selector: &str| {
        let heading = format!("[{selector}] ");
        let (_, answer) = text.split_once(&heading).expect(&text);
        let answer = answer.split("\n\n[").next().unwrap();
        let from = answer.find("uses:").or(answer.find("scripts/"));
        answer[from.expect(answer)..].trim_end().to_owned()
    };
    let refused = |place: &str, tag: &str| {
        format!(
            "{place}: unsupported JavaScript: JSDoc @{tag} tag (tsparse reads JavaScript as plain ES modules or one CommonJS module.exports, and JSDoc only as a variable's @type)"
        )
    };
    let base = "scripts/typed.js:2:7 variable const base = 1";
    assert_eq!(
        after("scripts/typed.js:plain"),
        format!("uses:\n{base}\nnot declared in this file: fetch")
    );
    assert_eq!(
        after("scripts/typed.js:same"),
        refused("scripts/typed.js:1:5", "typedef")
    );
    assert_eq!(
        after("scripts/typed.js:known"),
        "uses:\nscripts/typed.js:15:7 class class Typed  4 lines"
    );
    assert_eq!(
        after("scripts/typed.js:Typed"),
        refused("scripts/typed.js:16:7", "param")
    );
    assert_eq!(
        after("scripts/typed.js:Typed.read"),
        format!("uses:\n{base}")
    );
    assert_eq!(
        after("scripts/aliased.js:taken"),
        refused("scripts/aliased.js:1:5", "import")
    );
}

#[test]
fn the_list_is_of_the_lines_that_are_asked_for() {
    let service = service();
    let list = |args: &[&str]| {
        let (code, text, _) = fed(&service, args, "");
        assert_eq!(code, 0, "{text}");
        text.split_once("\nuses:").expect(&text).1.to_owned()
    };
    let far = "src/a.ts:far";
    let last = "
src/a.ts:4:13 import shapes from \"./types\"
not declared in this file: ambientList, MyGlobal
";
    assert_eq!(list(&["--show", "--uses", "--lines", "22", far]), last);
    assert_eq!(
        list(&["--show", "--uses", "--match", "ambientlist", far]),
        last
    );
    assert_eq!(
        list(&[
            "--show",
            "--uses",
            "--compact",
            "--match",
            "ambientlist",
            far
        ]),
        last
    );
    assert_eq!(
        list(&["--show", "--uses", "--lines", "20,22", far]),
        "
src/a.ts:3:19 import retry from \"./barrel\"
src/a.ts:5:10 import pack from \"pack\"
src/a.ts:4:13 import shapes from \"./types\"
not declared in this file: fetch, String, ambientList, MyGlobal
"
    );
    // A local that another line declares is still its own.
    assert_eq!(
        list(&["--show", "--uses", "--lines", "12", "src/a.ts:parseRow"]),
        "\nsrc/a.ts:15:10 function function toRow(cells: string[]): Row  3 lines\n"
    );
    // A line of a declaration that is too long to be printed whole asks for it.
    let whole = list(&["--show", "--uses", "scripts/long.ts:300"]);
    assert_eq!(whole, "\nscripts/long.ts:1:7 variable const before = 1\n");
}

#[test]
fn several_selections_have_a_list_each_and_so_has_each_candidate() {
    let service = service();
    let args = [
        "--show",
        "--uses",
        "src/a.ts:toRow,alone",
        "src/a.ts:nothing",
    ];
    let (code, text, notice) = fed(&service, &args, "");
    assert_eq!((code, &*notice), (1, ""));
    assert_eq!(
        text,
        "2 of 3 selections found; failed: src/a.ts:nothing

[src/a.ts:toRow] found
src/a.ts:15:10 function toRow
15 | function toRow(cells: string[]): Row {
16 |   return cells.length > LIMIT ? toRow(cells.slice(1)) : { cells };
17 | }
uses:
src/a.ts:2:15 import Row from \"./types\"
src/a.ts:8:14 variable export const LIMIT = 10

[src/a.ts:alone] found
src/a.ts:25:17 function alone
25 | export function alone(value: number) {
26 |   return value;
27 | }
uses: nothing outside itself

[src/a.ts:nothing] failed
src/a.ts: no declaration matches `nothing`
search the nearest project for it with: tsparse --show --project tsconfig.json --name nothing
"
    );
    // A project finds the name in several files.
    let (code, text, _) = read(service.both(&["--show", "--uses", "first"]));
    assert_eq!(code, 1);
    assert_eq!(
        text,
        "tsconfig.json: `first` matches 3 declarations; the source of each follows

src/cases.tsx:3:14 variable first (first)
3 | export const first = 1, second = first;
uses: nothing outside itself

src/cases.tsx:16:25 property first (object.first)
16 | first: 2
uses: nothing outside itself

src/cases.tsx:18:3 property first (Store.first)
18 | first = second;
uses:
src/cases.tsx:3:25 variable export const second = first
"
    );
    // The declaration around a position that selects none.
    let (code, text, _) = fed(&service, &["--show", "--uses", "src/cases.tsx:18:11"], "");
    assert_eq!(code, 1);
    assert!(
        text.ends_with(
            "contains 18:11
18 | first = second;
uses:
src/cases.tsx:3:25 variable export const second = first
"
        ),
        "{text}"
    );
}

#[test]
fn the_rows_are_read_back() {
    let service = service();
    let far = "src/a.ts:far";
    let project = read(service.both(&["--show", "--uses", far])).1;
    let file = fed(&service, &["--show", "--uses", far], "").1;
    let headings = |text: &str| -> Vec<String> {
        let lines = text.lines().filter(|line| line.starts_with('['));
        lines.map(str::to_owned).collect()
    };
    let (code, text, _) = fed(&service, &["--show", "-"], &project);
    assert_eq!(code, 0, "{text}");
    assert_eq!(
        headings(&text),
        [
            "[src/a.ts:19:17] found",
            "[src/a.ts:4] found",
            "[src/deep.ts:1:10] found",
            "[src/a.ts:5] found",
            "[src/a.ts:1] found",
            "[src/a.ts:3] found",
            "[src/defaults.ts:1:1] found",
            "[src/defaults.ts:4:17] found",
            "[src/env.d.ts:1:18] found",
        ]
    );
    let (code, text, _) = fed(&service, &["--show", "-"], &file);
    assert_eq!(code, 0, "{text}");
    let hits = headings(&text).len();
    assert_eq!(hits, 6, "far and five import declarations: {text}");
    // Of the symbols that the rows name, each has its own answer.
    let references = [
        "--references",
        "--summary",
        "--project",
        "tsconfig.json",
        "-",
    ];
    let list = read(service.both(&["--show", "--uses", "src/a.ts:toRow"])).1;
    let (code, text, _) = fed(&service, &references, &list);
    assert_eq!(code, 1, "one import of the project leads nowhere: {text}");
    let rows: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("src/"))
        .collect();
    assert!(rows[0].starts_with("src/a.ts:15:10 toRow  "), "{text}");
    assert!(rows[1].starts_with("src/types.ts:1:18 Row  "), "{text}");
    assert!(rows[2].starts_with("src/a.ts:8:14 LIMIT  "), "{text}");
    assert_eq!(rows.len(), 3, "{text}");
    // The hits of a search have lists too.
    let (code, text, _) = fed(
        &service,
        &["--show", "--uses", "-"],
        "src/a.ts:16:  return cells.length\n",
    );
    assert_eq!(code, 0);
    assert!(
        text.ends_with(
            "uses:
src/a.ts:2:15 import Row from \"./types\"
src/a.ts:8:14 variable export const LIMIT = 10
"
        ),
        "{text}"
    );
}

#[test]
fn a_long_list_is_cut_and_says_how_to_see_it_all() {
    let service = service();
    let many = "scripts/many.ts:many";
    let rows = |text: &str| {
        let (_, list) = text.split_once("\nuses:\n").expect(text);
        list.lines().count()
    };
    for (selector, count) in [("scripts/many.ts:some", 50), (many, 51)] {
        let (code, text, notice) = fed(&service, &["--show", "--uses", selector], "");
        assert_eq!((code, rows(&text)), (0, 50));
        let cut = "scripts/many.ts:many: 51 used declarations, the first 50 shown; see all with: tsparse --show --uses scripts/many.ts:many --limit all\n";
        assert_eq!(notice, if count > 50 { cut } else { "" });
    }
    let (_, text, notice) = fed(&service, &["--show", "--uses", "--limit", "all", many], "");
    assert_eq!((rows(&text), &*notice), (51, ""));
    let (_, text, notice) = fed(&service, &["--show", "--uses", "--limit", "2", many], "");
    assert_eq!(rows(&text), 2);
    assert!(notice.contains(": 51 used declarations, the first 2 shown;"));
    // A long declaration is shortened as it is without the list.
    let (_, text, _) = fed(&service, &["--show", "--uses", "--json", many], "");
    let document: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document["uses"].as_array().unwrap().len(), 50);
    assert_eq!(
        document["display"],
        json!({
            "truncated": true,
            "next": {"argv": ["tsparse", "--show", "--uses", "--json", many, "--limit", "all"]},
            "uses": {"total": 51, "returned": 50},
        })
    );
}

#[test]
fn json_has_the_rows_of_an_outline() {
    let service = service();
    let (code, text, _) = read(service.both(&["--show", "--uses", "--json", "src/a.ts:far"]));
    assert_eq!(code, 0);
    let document: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document["undeclared"], json!(["MyGlobal"]));
    let uses = document["uses"].as_array().unwrap();
    assert_eq!(uses.len(), 8);
    // Those that `--outline --jsonl` has, and an import that leads nowhere
    // says so.
    let (_, outline, _) = fed(
        &service,
        &["--outline", "--jsonl", "src/a.ts", "src/deep.ts"],
        "",
    );
    let outline: Vec<Value> = outline
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(outline.contains(&uses[0]), "{}", uses[0]);
    assert!(outline.contains(&uses[1]), "{}", uses[1]);
    let mut import = uses[3].clone();
    let unresolved = import.as_object_mut().unwrap().remove("unresolved");
    assert_eq!(unresolved, Some(json!(true)));
    assert!(outline.contains(&import), "{import}");
    let (_, text, _) = fed(
        &service,
        &["--show", "--uses", "--json", "src/a.ts:alone"],
        "",
    );
    let document: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document["uses"], json!([]));
    assert_eq!(document["undeclared"], json!([]));
    // Without the flag there is neither.
    let (_, text, _) = fed(&service, &["--show", "--json", "src/a.ts:alone"], "");
    let document: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(document.get("uses"), None);
    assert_eq!(document.get("undeclared"), None);
}

#[test]
fn a_form_that_cannot_carry_the_list_is_refused_by_name() {
    let service = service();
    for (args, input, why) in [
        (
            &["--show", "--uses", "src/a.ts"][..],
            "",
            "usage.flag_scope: --uses lists what the source of a declaration uses, and src/a.ts names a file; write src/a.ts:NAME, src/a.ts:LINE or src/a.ts:LINE:COLUMN\n",
        ),
        (
            &["--show", "--uses", "-"],
            "src/a.ts\n",
            "usage.flag_scope: --uses lists what the source of a declaration uses, and src/a.ts names a file; write src/a.ts:NAME, src/a.ts:LINE or src/a.ts:LINE:COLUMN\n",
        ),
        (
            &["--show", "--uses", "--project", "tsconfig.json", "-"],
            "src/a.ts:16:  return\n",
            "usage.flag_scope: --show --uses - takes no --project: it reads the files of the hits alone, where an import is its own row; to follow imports, give the selections as operands\n",
        ),
    ] {
        assert_eq!(
            fed(&service, args, input),
            (2, String::new(), why.to_owned()),
            "{args:?}"
        );
    }
}
