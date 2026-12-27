//! `--type` in a project where an import leads nowhere, as in a checkout
//! without its generated files. A type that needs nothing of the missing
//! module is what TypeScript 7.0.2 prints for it, with and without the module.
//! One that does is a failure at the import that names the module, where
//! TypeScript goes on with its error type, which prints as `any`, or with a
//! list that lacks what the module has. The service and a direct load must
//! agree byte for byte.
#![cfg(unix)]
mod support;

use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{"compilerOptions":{"strict":true,"target":"es2022","module":"esnext","moduleResolution":"bundler","lib":["es2022"],"types":[]},"include":["src"]}"#;

/// `src/gone.ts` of a checkout that has it.
const GONE: &str = r#"export interface Gone { x: string }
export interface GoneBase { based: number }
export type HiddenType = { h: 1 };
export class Base { inherited = 1 }
export const value = { member: { deep: 1 } };
export const hidden = { secret: true };
export function make(): { made: string } { return { made: "" }; }
export default value;
"#;

const FILES: &[(&str, &str)] = &[
    ("tsconfig.json", CONFIG),
    (
        "src/env.d.ts",
        r#"declare module "ambient" { export interface Provided { given: string } export const provided: Provided; }
declare module "*.css" { const url: string; export default url; }
"#,
    ),
    (
        "src/here.ts",
        r#"export const here = { a: 1 };
"#,
    ),
    (
        "src/barrel.ts",
        r#"export * from "./gone";
export * from "./here";
export const own = 1;
"#,
    ),
    (
        "src/renamed.ts",
        r#"export { value as again } from "./gone";
"#,
    ),
    (
        "src/partly.ts",
        r#"export { value as again } from "./gone";
export const known = 1;
"#,
    ),
    (
        "src/partly-default.ts",
        r#"export { value as again } from "./gone";
export const known = 2;
export default "text";
"#,
    ),
    (
        "src/needless.ts",
        r#"import { Base, make, value, type GoneBase, type Gone } from "./gone";
import { provided, type Provided } from "ambient";
import url from "./x.css";
import * as bar from "./barrel";
import { here, own } from "./barrel";
export interface Fine { a: number; b: string }
export const fine: Fine = { a: 1, b: "" };
export const { a: part } = fine;
export const given = provided;
export const given2: Provided = provided;
export const css = url;
export const viaOwn = own;
export const viaHere = here;
export const starOwn = bar.own;
export const starHere = bar.here;
export type StarType = typeof import("./barrel").own;
export class Derived extends Base { mine = 1; run() { return this.mine; } }
export const derived: Derived = null!;
export const ownMine = derived.mine;
export const ran = derived.run();
export interface Ext extends GoneBase { extra: number }
export const ext: Ext = null!;
export const ownExtra = ext.extra;
export interface Row { a: number; g: Gone; c: string; f(x: Gone): void; list: Gone[] }
export const row: Row = null!;
export const rowPart = row.a;
export const cast = value as unknown as string;
export const over: { a: number } = value as never;
export const unused = () => { make(); return 1; };
import * as partly from "./partly";
import * as copied from "./partly-default";
export const partKnown = partly.known;
export type PartKnown = typeof partly.known;
export const { known: partTaken } = partly;
export const copiedKnown = copied.known;
export const copiedDefault = copied.default;
export const keys = {
  all: ["k"] as const,
  lists: () => [...keys.all, "list"] as const,
  sorted: (sort: Gone) => [...keys.lists(), { sort }] as const,
  one: (id: string) => [...keys.lists(), id] as const,
  value,
} as const;
export const keyAll = keys.all;
export const keyLists = keys.lists;
export const keyOne = keys.one("a");
"#,
    ),
    (
        "src/needs.ts",
        r#"import { Base, make, value, type GoneBase, type Gone } from "./gone";
import * as ns from "./gone";
import def from "./gone";
import * as bar from "./barrel";
import { hidden } from "./barrel";
import { again } from "./renamed";
class Derived extends Base { mine = 1 }
interface Ext extends GoneBase { extra: number }
interface Row { a: number; g: Gone }
declare const derived: Derived, ext: Ext, row: Row;
export const annotated: Gone = null!;
export const inferred = make();
export const deep = value.member.deep;
export type Inter = Gone & { x: number };
export type Uni = Gone | { x: number };
export type Mapped = { [K in keyof Gone]: 1 };
export type Cond = Gone extends string ? 1 : 2;
export const fn = (x: Gone) => 1;
export const spread = { ...value, z: 1 };
export const viaNs = ns.value;
export const viaDefault = def;
export const viaRenamed = again;
export const awaited = await import("./gone");
export const { value: taken } = await import("./gone");
export type Imp = import("./gone").Gone;
export const text = `${value.member.deep}`;
export const either = Math.random() > 1 ? 1 : value;
export const inherited = derived.inherited;
export const based = ext.based;
export type Keys = keyof Derived;
export const rowGone = row.g;
export const viaHidden = hidden;
export const starHidden = bar.hidden;
export const { hidden: starTaken } = bar;
export type StarHidden = import("./barrel").HiddenType;
export const starKeys = null! as keyof typeof bar;
export const starSpread = { ...bar };
export type StarMapped = { [K in keyof typeof bar]: 1 };
import * as partly from "./partly";
import * as copied from "./partly-default";
export const partAgain = partly.again;
export const copiedAgain = copied.again;
export const partKeys = null! as keyof typeof partly;
export const copiedSpread = { ...copied };
const keys = { all: 1, sorted: (sort: Gone) => [sort] as const, value };
export const keySorted = keys.sorted;
export const keyValue = keys.value;
"#,
    ),
    (
        "src/tables.ts",
        r#"import { Base, value, type GoneBase, type Gone } from "./gone";
import * as bar from "./barrel";
export interface Row { a: number; g: Gone; c: string; f(x: Gone): void; list: Gone[] }
export class Derived extends Base { mine = 1 }
export interface Ext extends GoneBase { extra: number }
export type Inter = Gone & { x: number };
export type Uni = Gone | { x: number };
export type ByImport = { a: 1 } & import("./gone").Gone;
export const mixed = { ok: 1, bad: value };
export const whole = bar;
export type Fine = { a: number; b: string };
export type Alone = Gone;
interface Good { good: string }
export type Kept = Good & Partial<Gone>;
export type Keyed = { [K in keyof Gone]: 1 };
export type Part = Partial<Gone>;
import * as again from "./renamed";
export class Symbols { [Symbol.iterator]() { return 1; } get [Symbol.toStringTag]() { return ""; } }
export const set = new Set<Fine>();
"#,
    ),
];

/// The project with `src/gone.ts`, or without it.
fn project(is_whole: bool) -> Service {
    let mut files = FILES.to_vec();
    if is_whole {
        files.push(("src/gone.ts", GONE));
    }
    Service::of(Fixture::new(&files))
}

struct Answer {
    code: i32,
    text: String,
    notes: String,
}

fn ask(service: &Service, args: &[&str]) -> Answer {
    let output = service.both(args);
    let text = |bytes| String::from_utf8(bytes).unwrap();
    Answer {
        code: output.status.code().unwrap(),
        text: text(output.stdout),
        notes: text(output.stderr),
    }
}

/// Each name of `src/needless.ts` with its type.
const NEEDLESS: [(&str, &str); 32] = [
    ("Fine", "Fine"),
    ("fine", "Fine"),
    ("part", "number"),
    ("given", "Provided"),
    ("given2", "Provided"),
    ("css", "string"),
    ("viaOwn", "1"),
    ("viaHere", "{ a: number; }"),
    ("starOwn", "1"),
    ("starHere", "{ a: number; }"),
    ("StarType", "1"),
    ("Derived", "Derived"),
    ("derived", "Derived"),
    ("ownMine", "number"),
    ("ran", "number"),
    ("Ext", "Ext"),
    ("ext", "Ext"),
    ("ownExtra", "number"),
    ("Row", "Row"),
    ("row", "Row"),
    ("rowPart", "number"),
    ("cast", "string"),
    ("over", "{ a: number; }"),
    ("unused", "() => number"),
    // One export of a module that leads nowhere is not another.
    ("partKnown", "1"),
    ("PartKnown", "1"),
    ("partTaken", "1"),
    ("copiedKnown", "2"),
    ("copiedDefault", "\"text\""),
    // Nor is one member of an object literal.
    ("keyAll", "readonly [\"k\"]"),
    ("keyLists", "() => readonly [\"k\", \"list\"]"),
    ("keyOne", "readonly [\"k\", \"list\", string]"),
];

/// No answer says a word of the module that it does not need, alone or in a
/// list.
#[test]
fn a_type_that_needs_nothing_of_a_missing_module_is_complete() {
    let (whole, missing) = (project(true), project(false));
    for (name, ty) in NEEDLESS {
        let selector = format!("src/needless.ts:{name}");
        for service in [&whole, &missing] {
            let answer = ask(service, &["--type", &selector]);
            assert_eq!(answer.text.lines().nth(2), Some(ty), "{name}");
            assert_eq!((answer.code, answer.notes.as_str()), (0, ""), "{name}");
        }
    }
    let selectors = NEEDLESS.map(|(name, _)| format!("src/needless.ts:{name}"));
    let mut args = vec!["--type"];
    args.extend(selectors.iter().map(String::as_str));
    let answer = ask(&missing, &args);
    assert_eq!((answer.code, answer.notes.as_str()), (0, ""));
    assert_eq!(answer.text, ask(&whole, &args).text);
}

/// What each name of `src/needs.ts` depends on: the place of the import that
/// leads nowhere, which is another file's where a barrel has it.
const NEEDS: [(&str, &str); 34] = [
    ("annotated", "src/needs.ts:1:61"),
    ("inferred", "src/needs.ts:1:61"),
    ("deep", "src/needs.ts:1:61"),
    ("Inter", "src/needs.ts:1:61"),
    ("Uni", "src/needs.ts:1:61"),
    ("Mapped", "src/needs.ts:1:61"),
    ("Cond", "src/needs.ts:1:61"),
    ("fn", "src/needs.ts:1:61"),
    ("spread", "src/needs.ts:1:61"),
    ("viaNs", "src/needs.ts:2:21"),
    ("viaDefault", "src/needs.ts:3:17"),
    ("viaRenamed", "src/renamed.ts:1:32"),
    ("awaited", "src/needs.ts:23:37"),
    ("taken", "src/needs.ts:24:46"),
    ("Imp", "src/needs.ts:25:26"),
    ("text", "src/needs.ts:1:61"),
    ("either", "src/needs.ts:1:61"),
    ("inherited", "src/needs.ts:1:61"),
    ("based", "src/needs.ts:1:61"),
    ("Keys", "src/needs.ts:1:61"),
    ("rowGone", "src/needs.ts:1:61"),
    // Behind `export *` may be any name that the barrel has nowhere else, and
    // so may others be in a list of its names.
    ("viaHidden", "src/barrel.ts:1:15"),
    ("starHidden", "src/barrel.ts:1:15"),
    ("starTaken", "src/barrel.ts:1:15"),
    ("StarHidden", "src/barrel.ts:1:15"),
    ("starKeys", "src/barrel.ts:1:15"),
    ("starSpread", "src/barrel.ts:1:15"),
    ("StarMapped", "src/barrel.ts:1:15"),
    ("partAgain", "src/partly.ts:1:32"),
    ("copiedAgain", "src/partly-default.ts:1:32"),
    // Whether it is a value, and so among the names, is not known.
    ("partKeys", "src/partly.ts:1:32"),
    ("copiedSpread", "src/partly-default.ts:1:32"),
    ("keySorted", "src/needs.ts:1:61"),
    ("keyValue", "src/needs.ts:1:61"),
];

#[test]
fn a_type_that_needs_a_missing_module_fails_at_its_import_and_names_it() {
    let service = project(false);
    for (name, place) in NEEDS {
        let failure = format!("{place}: cannot resolve \"src/gone\"\n");
        let selector = format!("src/needs.ts:{name}");
        let answer = ask(&service, &["--type", &selector]);
        assert_eq!(answer.notes, failure, "{name}: {}", answer.text);
        assert_eq!((answer.code, answer.text.as_str()), (1, ""), "{name}");
        // Its table fails too, or has the members that are known.
        let answer = ask(&service, &["--type", "--expand", &selector]);
        assert_eq!(answer.code, 1, "{name}");
        assert!(answer.notes.ends_with(&failure), "{name}: {}", answer.notes);
        assert!(!answer.text.contains("any"), "{name}: {}", answer.text);
        assert!(!answer.text.contains("[x: "), "{name}: {}", answer.text);
    }
    // In a list the others are answered.
    let args = [
        "src/needless.ts:ownMine",
        "src/needs.ts:deep",
        "src/needless.ts:ownExtra",
    ];
    let answer = ask(&service, &[&["--type"][..], &args].concat());
    assert_eq!(answer.code, 1);
    assert_eq!(
        answer.text,
        "\
2 of 3 selections found; failed: src/needs.ts:deep

[src/needless.ts:ownMine] found
TYPE
src/needless.ts:19:14
number

[src/needs.ts:deep] failed
src/needs.ts:1:61: cannot resolve \"src/gone\"

[src/needless.ts:ownExtra] found
TYPE
src/needless.ts:23:14
number
"
    );
}

/// The rows of a table, and what is said beside them, where a part of the type
/// needs the missing module. The others are what they are with the module.
const TABLES: [(&str, &str, &str); 12] = [
    (
        "mixed",
        "9:14: 1 of 2 rows without an established type",
        "\
src/tables.ts:9:14 variable mixed: not established: cannot resolve \"src/gone\" (src/tables.ts:1:55)
src/tables.ts:9:24 property ok: number
src/tables.ts:9:31 property bad: not established: cannot resolve \"src/gone\" (src/tables.ts:1:55)
",
    ),
    (
        "Row",
        "3:18: 3 of 5 rows without an established type",
        "\
src/tables.ts:3:18 interface Row: Row
src/tables.ts:3:24 property a: number
src/tables.ts:3:35 property g: not established: cannot resolve \"src/gone\" (src/tables.ts:1:55)
src/tables.ts:3:44 property c: string
src/tables.ts:3:55 method f: not established: cannot resolve \"src/gone\" (src/tables.ts:1:55)
src/tables.ts:3:73 property list: not established: cannot resolve \"src/gone\" (src/tables.ts:1:55)
",
    ),
    (
        "Derived",
        "4:14: src/tables.ts:1:55: cannot resolve \"src/gone\"",
        "\
src/tables.ts:4:14 class Derived: Derived — members may be missing: cannot resolve \"src/gone\" (src/tables.ts:1:55)
src/tables.ts:4:37 property mine: number
",
    ),
    (
        "Ext",
        "5:18: src/tables.ts:1:55: cannot resolve \"src/gone\"",
        "\
src/tables.ts:5:18 interface Ext: Ext — members may be missing: cannot resolve \"src/gone\" (src/tables.ts:1:55)
src/tables.ts:5:41 property extra: number
",
    ),
    (
        "whole",
        "10:14: src/barrel.ts:1:15: cannot resolve \"src/gone\"",
        "\
src/tables.ts:10:14 variable whole: typeof import(\"PROJECT/src/barrel\") — members may be missing: cannot resolve \"src/gone\" (src/barrel.ts:1:15)
src/here.ts:1:14 variable readonly here: { a: number; }
src/barrel.ts:3:14 variable readonly own: 1
",
    ),
    ("Inter", "1:55: cannot resolve \"src/gone\"", ""),
    ("Uni", "1:55: cannot resolve \"src/gone\"", ""),
    ("ByImport", "8:42: cannot resolve \"src/gone\"", ""),
    ("Alone", "1:55: cannot resolve \"src/gone\"", ""),
    // TypeScript goes on with the index signature of `any` in a mapped type,
    // and writes the first as `Good & Partial<any>`.
    (
        "Kept",
        "14:13: src/tables.ts:1:55: cannot resolve \"src/gone\"",
        "\
src/tables.ts:14:13 type Kept: not established: cannot resolve \"src/gone\" (src/tables.ts:1:55) — members may be missing
src/tables.ts:13:18 property good: string
",
    ),
    ("Keyed", "1:55: cannot resolve \"src/gone\"", ""),
    ("Part", "1:55: cannot resolve \"src/gone\"", ""),
];

#[test]
fn a_table_keeps_the_rows_that_do_not_need_the_missing_module() {
    let service = project(false);
    let root = service.fixture.root.canonicalize().unwrap();
    for (name, note, table) in TABLES {
        let selector = format!("src/tables.ts:{name}");
        let answer = ask(
            &service,
            &["--type", "--expand", &selector, "--limit", "all"],
        );
        let partial = match table.is_empty() {
            true => "",
            false => "tsconfig.json: partial: ",
        };
        assert_eq!(answer.notes, format!("{partial}src/tables.ts:{note}\n"));
        assert_eq!(
            answer.text,
            table.replace("PROJECT", root.to_str().unwrap())
        );
        assert_eq!(answer.code, 1, "{name}");
    }
}

/// The table of a type that needs nothing of the module is what it is with it.
/// A name in brackets is one that TypeScript looks for in every import in
/// scope, where one that leads nowhere is no such name (`resolveAlias`).
#[test]
fn a_table_that_needs_nothing_of_a_missing_module_is_complete() {
    let (whole, missing) = (project(true), project(false));
    for name in ["Fine", "Symbols", "set"] {
        let args = ["--type", "--expand", &format!("src/tables.ts:{name}")];
        let answer = ask(&missing, &args);
        assert_eq!((answer.code, answer.notes.as_str()), (0, ""), "{name}");
        assert_eq!(answer.text, ask(&whole, &args).text);
        let symbols = answer.text.matches("[Symbol.").count();
        assert_eq!(symbols, if name == "Fine" { 0 } else { 2 }, "{name}");
    }
}

/// The search for a name in brackets asks for the modules of `import * as` and
/// for the types of the variables in scope too (`getContainersOfSymbol`). One
/// of them that needs the missing module is not the name looked for.
#[test]
fn a_name_in_brackets_does_not_depend_on_what_else_is_in_scope() {
    let class = "export class It { [Symbol.iterator]() { return 1; } }\n";
    for scope in [
        "import { value } from \"./gone\";\nexport const near = value;\n",
        "import * as partly from \"./partly\";\nexport const far = partly.again;\n",
        "import * as copied from \"./copied\";\nexport const far = copied.again;\n",
        // Read as CommonJS, the module gets a default export of its own.
        "import * as common from \"common\";\nexport const far = common.again;\n",
    ] {
        let service = Service::of(Fixture::new(&[
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"strict":true,"module":"nodenext","target":"es2022","types":[]},"include":["src"]}"#,
            ),
            ("package.json", r#"{"type":"module"}"#),
            (
                "src/partly.ts",
                "export { value as again } from \"./gone\";\n",
            ),
            (
                "src/copied.ts",
                "export { value as again } from \"./gone\";\nexport default 1;\n",
            ),
            (
                "node_modules/common/package.json",
                r#"{"name":"common","version":"1.0.0","types":"index.d.ts"}"#,
            ),
            (
                "node_modules/common/index.d.ts",
                "export { value as again } from \"nowhere\";\n",
            ),
            ("src/it.ts", &format!("{scope}{class}")),
        ]));
        let answer = ask(&service, &["--type", "--expand", "src/it.ts:It"]);
        assert_eq!((answer.code, answer.notes.as_str()), (0, ""), "{scope}");
        assert_eq!(
            answer.text,
            "src/it.ts:3:14 class It: It\nsrc/it.ts:3:19 method [Symbol.iterator]: () => number\n"
        );
    }
}

/// A package without its types is named as `--references` names it, and a
/// qualified name of a barrel fails as a member of it does.
#[test]
fn a_package_and_a_qualified_name_are_named_too() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/barrel.ts",
            "export * from \"nowhere/sub\";\nexport interface Own { a: 1 }\n",
        ),
        (
            "src/a.ts",
            "import * as bar from \"./barrel\";\n\
             import type { Thing } from \"nowhere\";\n\
             export type Known = [bar.Own][0];\n\
             export type Unknown = [bar.Other][0];\n\
             export const thing: Thing = null!;\n",
        ),
    ]));
    let known = ask(&service, &["--type", "src/a.ts:Known"]);
    assert_eq!((known.code, known.notes.as_str()), (0, ""));
    assert_eq!(known.text, "TYPE\nsrc/a.ts:3:13\nOwn\n");
    for (name, failure) in [
        (
            "Unknown",
            "src/barrel.ts:1:15: cannot resolve package \"nowhere\"\n",
        ),
        (
            "thing",
            "src/a.ts:2:28: cannot resolve package \"nowhere\"\n",
        ),
    ] {
        let answer = ask(&service, &["--type", &format!("src/a.ts:{name}")]);
        assert_eq!((answer.code, answer.text.as_str()), (1, ""), "{name}");
        assert_eq!(answer.notes, failure);
    }
}

/// Which literals construct a type is a question about the whole project: what
/// can be answered is, and the missing module is a gap beside the literals
/// whose type needs it. With the module the fourth is a site too.
#[test]
fn constructs_answers_beside_the_missing_module() {
    const USES: &str = "\
import { type Gone, value } from \"./gone\";
export interface Row { a: number; b?: string }
export const one: Row = { a: 1 };
export const two: Gone = { a: 1 } as never;
export const three: Gone = { a: 1 };
export const four: Row = { a: 1, ...value };
";
    let files = [
        ("tsconfig.json", CONFIG),
        ("src/a.ts", USES),
        ("src/gone.ts", GONE),
    ];
    let args = ["--constructs", "--name", "Row", "src/a.ts"];
    let service = Service::of(Fixture::new(&files[..2]));
    let answer = ask(&service, &args);
    assert_eq!((answer.code, answer.notes.as_str()), (1, ""));
    assert_eq!(
        answer.text,
        "\
tsconfig.json: `Row` in src/a.ts 1 construction site in 1 file; 4 literals examined; coverage partial (3 gaps: 3 unresolved_symbol)
target Row, declared at src/a.ts:2:18
src/a.ts:3:25 lacks \"b\"?
gap: cannot resolve \"src/gone\" (src/a.ts:1:34)
gap: unresolved_symbol: cannot resolve \"src/gone\" (2 places: src/a.ts:5:28, src/a.ts:6:26)
"
    );
    let whole = ask(&Service::of(Fixture::new(&files)), &args);
    assert_eq!((whole.code, whole.notes.as_str()), (0, ""));
    assert!(
        whole.text.contains("2 construction sites in 1 file"),
        "{}",
        whole.text
    );
    assert!(
        whole.text.contains("\nsrc/a.ts:6:26 lacks \"b\"?\n"),
        "{}",
        whole.text
    );
}

/// What follows values through the project and what edits it need every
/// module: they refuse to start.
#[test]
fn value_flow_and_edits_still_need_every_module() {
    let service = project(false);
    let fragment = service.fixture.root.join("fragment.txt");
    std::fs::write(&fragment, "export const other = 1;\n").unwrap();
    for args in [
        &["--value-flow", "--at", "src/needless.ts:8:14", "--sources"][..],
        &[
            "--insert-after",
            "--at",
            "src/needless.ts:8:14",
            "--from",
            "fragment.txt",
        ],
    ] {
        let answer = ask(&service, args);
        assert_eq!((answer.code, answer.text.as_str()), (1, ""), "{args:?}");
        assert_eq!(
            answer.notes,
            "src/barrel.ts:1:15: cannot resolve module \"./gone\"\n"
        );
    }
}
