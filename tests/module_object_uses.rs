//! Who uses an export that is read from a module object: `(await
//! import("./a")).run`, `const { run } = await import("./a")`, a parameter of
//! type `typeof import("./a")`, a namespace that a variable holds. The binder
//! gives such a name no symbol, so the search asks the checker for it.
//!
//! Expected occurrences are those of the pinned 7.0.2 language server's
//! `textDocument/references` at the same declarations, without the uses of a
//! local variable that a pattern declares, which are another symbol's. Where a
//! namespace is held in a variable that a third file reads, the language server
//! follows no import to that file, and this search finds the use.
#![cfg(unix)]
mod support;

use support::module_fixture;
use support::service::Service;

const RUN: &str = "\
export function run(n: number) { return n; }
export const unused = 1;
const inner = 2;
export { inner as outer };
export default class Table {}
export function calls() {}
";

/// A project with the standard library, which has the type of a promise.
fn project(files: &[(&str, &str)]) -> Service {
    let config = r#"{ "compilerOptions": { "lib": ["es2020"], "types": [] } }"#;
    Service::of(module_fixture(
        &[&[("tsconfig.json", config)], files].concat(),
    ))
}

/// The rows below the headings of `--references ARGS`, its first line, and the
/// lines of its gaps.
fn ask(service: &Service, args: &[&str], code: i32) -> (Vec<String>, String, Vec<String>) {
    let output = service.both(&[&["--references"], args].concat());
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    let stdout = text(&output.stdout);
    let first = stdout.lines().next().unwrap_or_default().to_owned();
    assert_eq!(text(&output.stderr), "", "{args:?}");
    let rows = stdout.lines().skip(1);
    let rows = rows.filter(|line| !line.starts_with("group ") && !line.starts_with("  "));
    let (gaps, rows) = rows
        .map(str::to_owned)
        .partition(|line| line.starts_with("gap: "));
    (rows, first, gaps)
}

/// The uses of a symbol, all of which the search has.
fn uses(service: &Service, selector: &str) -> Vec<String> {
    let (rows, first, gaps) = ask(service, &[selector], 0);
    assert!(first.ends_with("coverage lexical, complete"), "{first}");
    assert_eq!(gaps, [""; 0]);
    let declares = |row: &String| !row.contains(" declaration, export ");
    rows.into_iter().filter(declares).collect()
}

#[test]
fn a_dynamic_import_uses_what_is_read_from_it() {
    // Each use is at the `^`.
    let cases = [
        "(await import(\"./a\")).^run(1);",
        "(await import(\"./a\"))[\"^run\"](1);",
        "const { ^run } = await import(\"./a\"); run(1);",
        "const { ^run: go } = await import(\"./a\"); go(1);",
        "const { \"^run\": go } = await import(\"./a\"); go(1);",
        "const { [\"^run\"]: go } = await import(\"./a\"); go(1);",
        "const m = await import(\"./a\"); m.^run(1);",
        "import(\"./a\").then((m) => m.^run(1));",
        "import(\"./a\").then(({ ^run }) => run(1));",
        "let run; ({ ^run } = await import(\"./a\"));",
        "let m: typeof import(\"./a\"); m!.^run(1);",
        "import * as ns from \"./a\"; const m = ns; m.^run(1);",
        "import * as ns from \"./a\"; const { ^run } = ns; run(1);",
        "import { all } from \"./star\"; const m = { all }; m.all.^run(1);",
        "(await import(\"./star\")).^run(1);",
        "(await import(\"./star\")).all.^run(1);",
        "(await import(\"./named\")).^go(1);",
        "const m: Partial<typeof import(\"./a\")> = {}; m.^run?.(1);",
    ];
    for case in cases {
        let at = case.find('^').unwrap() + 1;
        let source = case.replace('^', "");
        let service = project(&[
            ("src/a.ts", RUN),
            (
                "src/star.ts",
                "export * from \"./a\";\nexport * as all from \"./a\";\n",
            ),
            ("src/named.ts", "export { run as go } from \"./a\";\n"),
            ("src/use.ts", &format!("{source}\nexport {{}};\n")),
        ]);
        // An object that is put in another is passed on, and so is a type that
        // another is made of.
        let is_passed_on = source.contains("{ all };") || source.contains("Partial<");
        let rows = match is_passed_on {
            true => ask(&service, &["src/a.ts:run"], 1).0,
            false => uses(&service, "src/a.ts:run"),
        };
        let found = format!("src/use.ts:1:{at} ");
        assert!(
            rows.iter().any(|row| row.starts_with(&found)),
            "{source}: {rows:#?}"
        );
        let in_use = rows.iter().filter(|row| row.starts_with("src/use.ts:"));
        assert_eq!(in_use.count(), 1, "{source}: {rows:#?}");
        if !is_passed_on {
            assert_eq!(uses(&service, "src/a.ts:unused"), [""; 0], "{source}");
        }
    }
}

/// `export { inner as outer }` and `export default` are read by the name that
/// the module gives them.
#[test]
fn an_export_is_read_by_the_name_that_its_module_gives_it() {
    let service = project(&[
        ("src/a.ts", RUN),
        (
            "src/use.ts",
            "const m = await import(\"./a\");\nm.outer;\nnew m.default();\nconst { default: T } = m;\nexport {};\n",
        ),
        (
            "src/bag.ts",
            "import * as whole from \"./a\";\nexport const bag = { whole };\n",
        ),
        (
            "src/third.ts",
            "import { bag } from \"./bag\";\nbag.whole.outer;\n",
        ),
    ]);
    let (rows, _, gaps) = ask(&service, &["src/a.ts:inner"], 1);
    assert_eq!(gaps, [gap("src/bag.ts:2:22")]);
    assert_eq!(
        rows,
        [
            "src/a.ts:3:7 declaration inner",
            "src/a.ts:4:10 export inner",
            "src/a.ts:4:19 export (outer) inner",
            "src/third.ts:2:11 use (outer) inner",
            "src/use.ts:2:3 use (outer) inner",
        ]
    );
    let (rows, _, gaps) = ask(&service, &["src/a.ts:Table"], 1);
    assert_eq!(gaps, [gap("src/bag.ts:2:22")]);
    assert_eq!(
        rows[1..],
        [
            "src/use.ts:3:7 use (default) Table",
            "src/use.ts:4:9 use (default) Table",
        ]
    );
}

/// A property that is given an export is another symbol: its uses are not the
/// export's, whatever its name.
#[test]
fn a_property_that_holds_an_export_is_no_export() {
    let service = project(&[
        ("src/a.ts", RUN),
        (
            "src/use.ts",
            "import { run } from \"./a\";\nexport const api = { run };\nconst m = await import(\"./a\");\nm.run(1);\n",
        ),
        (
            "src/other.ts",
            "import { api } from \"./use\";\napi.run(1);\nconst { run } = api;\nrun(2);\nclass Runner { run() {} }\nnew Runner().run();\n",
        ),
    ]);
    assert_eq!(
        uses(&service, "src/a.ts:run"),
        [
            "src/use.ts:1:10 import run",
            "src/use.ts:2:22 use run",
            "src/use.ts:4:3 use run",
        ]
    );
}

/// The filters apply to these uses as to any other.
#[test]
fn the_filters_of_a_search_apply_to_module_objects() {
    let source = "const m = await import(\"./a\");\nm.run(1);\nm.run;\nexport {};\n";
    let service = project(&[
        ("src/a.ts", RUN),
        ("src/use.ts", source),
        ("src/use.test.ts", source),
    ]);
    let rows = |flags: &[&str]| ask(&service, &[flags, &["src/a.ts:run"]].concat(), 0).0;
    assert_eq!(
        rows(&["--calls"]),
        ["src/use.test.ts:2:3 use run", "src/use.ts:2:3 use run"]
    );
    assert_eq!(
        rows(&["--no-tests"]),
        [
            "src/a.ts:1:17 declaration, export run",
            "src/use.ts:2:3 use run",
            "src/use.ts:3:3 use run"
        ]
    );
    assert_eq!(
        rows(&["--file", "src/use.test.ts"]),
        ["src/use.test.ts:2:3 use run", "src/use.test.ts:3:3 use run"]
    );
}

/// The gap of a module object that is used as a whole at `at`.
fn gap(at: &str) -> String {
    format!(
        "gap: module_object: a module is used here as a whole, and with it perhaps each of its exports ({at})"
    )
}

/// The modules of the tables below, whose third line says what is asked: `./a`
/// has the exports, and the others have `./a`.
const MODULES: [(&str, &str); 5] = [
    (
        "src/a.ts",
        "export function live() { return 1; }\nexport const dead = 1;\nexport default () => 2;\n",
    ),
    ("src/barrel.ts", "export * as ns from \"./a\";\n"),
    ("src/star.ts", "export * from \"./a\";\n"),
    (
        "src/holder.ts",
        "import * as ns from \"./a\";\nexport const m = ns;\n",
    ),
    ("src/typed.ts", "export type M = typeof import(\"./a\");\n"),
];

/// `source`, with the module object `ns` and with `lazy`, `use` and `key`, and
/// where its mark `^` stands.
fn with_object(source: &str) -> (Service, String) {
    let line = source.find('^').map(|at| at + 1);
    let head = "import * as ns from \"./a\";\ndeclare function use(value: unknown): void;\ndeclare function lazy(load: () => Promise<unknown>): void;\ndeclare const key: \"live\" | \"dead\";\ninterface Live { live(): number }\n";
    let text = format!(
        "{head}{}\nns.live; key; use; lazy;\nexport {{ Live }};\n",
        source.replace('^', "")
    );
    let files = [&MODULES[..], &[("src/use.ts", &text)]].concat();
    let at = line.map(|column| format!("src/use.ts:6:{column}"));
    (project(&files), at.unwrap_or_default())
}

/// A module object is followed where the text says what is read of it. Every
/// other use of one, here at the `^`, may read each export of the module, and
/// is a gap of each, whatever other uses it has.
#[test]
fn a_module_object_that_is_passed_on_is_a_gap_of_each_export() {
    let passed_on = [
        "use(^ns);",
        "use(^import(\"./a\"));",
        "use(await ^import(\"./a\"));",
        "lazy(() => ^import(\"./a\"));",
        "lazy(() => ^import(\"./star\"));",
        "const api: Live = ^ns; api.live();",
        "const api: Live = await ^import(\"./a\"); api.live();",
        "let api: Live; ^api = ns; api.live();",
        "^import(\"./a\").then((m: Live) => m.live());",
        "^import(\"./a\").then(use);",
        "^import(\"./a\").catch(() => null);",
        "import(\"./a\").then((m) => ^m);",
        "const { live }: Live = ^ns; live();",
        "const { live, ...^rest } = ns; use(rest);",
        "const { [key]: ^one } = ns;",
        "export function give() { return ^ns; }",
        "export function give(): Live { return ^ns; }",
        "export const give = () => ^ns;",
        "export const all = { ...^ns };",
        "export const all = { ^ns };",
        "export const all = { a: ^ns };",
        "export const all = [^ns];",
        "export class Holder { m = ^ns; }",
        "export function f(m = ^ns) { m.live(); }",
        "export default ^ns;",
        "^ns[key];",
        "Object.keys(^ns);",
        "(^ns as Live).live();",
        "(<Live>^ns).live();",
        "^ns satisfies Live;",
        "(^ns satisfies Live).live();",
        "const m = ^ns satisfies Live; m.live();",
        "export const m = key ? ^ns : null;",
        "export const m = ^ns || null;",
        "`${^ns}`;",
        "for (const name in ^ns) use(name);",
        "\"live\" in ^ns;",
        "if (^ns) use(1);",
        "const m = ns; use(^m);",
        "const m = ns; const n = m; use(^n);",
        "const p = import(\"./a\"); use(^p);",
        "export const p = import(\"./a\"); (await p).live(); use(await ^p);",
        "export const p = import(\"./a\"); ^(await import(\"./use\")).p;",
        "import * as b from \"./barrel\"; use(^b);",
        "import * as b from \"./barrel\"; use(^b.ns);",
        "import * as b from \"./barrel\"; use(^b[\"ns\"]);",
        "import * as b from \"./barrel\"; const m = b.ns; use(^m);",
        "import * as b from \"./barrel\"; const { ns: m } = b; use(^m);",
        "import * as b from \"./barrel\"; const { ns: { live, ...^rest } } = b; use(rest);",
        "import { ns as m } from \"./barrel\"; use(^m);",
        "import(\"./barrel\").then(({ ns: m }) => use(^m));",
        "use(^(await import(\"./barrel\")).ns);",
        "import { m } from \"./holder\"; use(^m);",
        "use(^(await import(\"./holder\")).m);",
        // A value that only its type says is the module.
        "declare const m: typeof import(\"./a\"); use(^m);",
        "declare const m: typeof ns | null; use(^m);",
        "declare const m: typeof ns & { extra: 1 }; use(^m);",
        "export function f(m: typeof import(\"./a\")) { use(^m); }",
        "export const f = ({ live, ...^rest }: typeof ns) => use(rest);",
        "use(^key as unknown as typeof import(\"./a\"));",
        "const m = key as unknown as typeof import(\"./a\"); use(^m);",
        "const m = <typeof ns>(key as unknown); use(^m);",
        "const p = key as unknown as Promise<typeof import(\"./a\")>; use(await ^p);",
        "type M = typeof import(\"./a\"); declare const m: M; use(^m);",
        "type M = typeof ns; type N = (M); declare const m: N; use(^m);",
        "import type { M } from \"./typed\"; declare const m: M; use(^m);",
        "import type * as t from \"./typed\"; declare const m: t.M; use(^m);",
        "declare const m: import(\"./typed\").M; use(^m);",
        "declare const b: typeof import(\"./barrel\"); use(^b);",
        "declare const b: typeof import(\"./barrel\"); use(^b.ns);",
        "declare const m: typeof import(\"./barrel\").ns; use(^m);",
        "declare const m: typeof import(\"./barrel\")[\"ns\"]; use(^m);",
        "export interface Deps { m: ^typeof import(\"./a\") }",
        "export class Deps { constructor(private m: ^typeof ns) {} }",
        "export function load(): ^typeof ns { throw 1; }",
        "export declare function load(m: ^typeof ns): void;",
        "export type F = (m: ^typeof ns) => void;",
        "export type K = keyof ^typeof ns;",
        "export type K = (^typeof ns)[typeof key];",
        "export type P = Pick<^typeof import(\"./a\"), \"live\">;",
        "type M = typeof ns; export type P = Pick<^M, \"live\">;",
        "export type M<T> = T | ^typeof ns;",
        "use(({} as { get<T>(): T }).get<^typeof import(\"./a\")>());",
    ];
    for source in passed_on {
        let (service, at) = with_object(source);
        for export in ["dead", "live", "default"] {
            let is_reached = export != "default" || !source.contains("./star");
            let (_, first, gaps) = ask(
                &service,
                &[&format!("src/a.ts:{export}")],
                u8::from(is_reached).into(),
            );
            match is_reached {
                true => assert_eq!(gaps, [gap(&at)], "{export}: {source}: {first}"),
                false => assert_eq!(gaps, [""; 0], "{export}: {source}: {first}"),
            }
        }
        // The calls of an export may be there too.
        ask(&service, &["--calls", "src/a.ts:live"], 1);
        ask(
            &service,
            &["--calls", "--file", "src/star.ts", "src/a.ts:live"],
            0,
        );
    }
}

/// Each of these says what it reads, or reads nothing, so an export that none
/// of them names is unused.
#[test]
fn a_module_object_that_is_read_by_name_leaves_no_gap() {
    let followed = [
        "ns.live();",
        "ns?.live();",
        "ns[\"live\"]();",
        "(ns)!.live();",
        "(await import(\"./a\")).live();",
        "import(\"./a\");",
        "void import(\"./a\");",
        "await import(\"./a\");",
        "export type T = typeof ns;",
        "type M = typeof ns; declare const m: M; m.live();",
        "declare const m: typeof import(\"./a\"); m.live();",
        "export function f(m: typeof import(\"./a\")) { m.live(); }",
        "declare const m: typeof ns & { extra: 1 }; m.live();",
        "declare const m: typeof import(\"./a\") & typeof import(\"./barrel\"); m.live();",
        "export const f = ({ live }: typeof ns) => live();",
        "(key as unknown as typeof import(\"./a\")).live();",
        "(key as unknown as Promise<typeof ns>).then((m) => m.live());",
        "export type F = typeof ns.live;",
        "export type F = ReturnType<typeof import(\"./a\").live>;",
        "export type F = (typeof import(\"./a\"))[\"live\"];",
        "export type F = typeof import(\"./barrel\").ns.live;",
        "use(typeof ns);",
        "const { live = null } = ns; use(live);",
        "const { [\"live\"]: one } = ns; use(one);",
        "let live; ({ live } = ns); use(live);",
        "let one; ({ \"live\": one } = ns); use(one);",
        "const m = ns; const n = m; n.live();",
        "const p = import(\"./a\"); (await p).live(); p.then(({ live }) => live());",
        "import(\"./a\").then((m) => m.live());",
        "import(\"./a\").then(function (m) { return m.live(); });",
        "import(\"./a\").then(() => 1);",
        "lazy(() => import(\"./a\").then((m) => ({ default: m.live })));",
        "export { ns };",
        "export const held = ns; import { held as own } from \"./use\"; own.live();",
        "import * as b from \"./barrel\"; b.ns.live(); const { ns: { live } } = b; live();",
        "import * as h from \"./holder\"; const m = h.m; m.live();",
        "import a = require(\"./a\"); a.live();",
        "import a = ns; a.live();",
    ];
    for source in followed {
        let (service, _) = with_object(source);
        assert_eq!(uses(&service, "src/a.ts:dead"), [""; 0], "{source}");
        let rows = uses(&service, "src/a.ts:live");
        assert!(!rows.is_empty(), "{source}");
    }
}

/// The global name that a declaration file gives its module is one for the
/// object, and `export as namespace` is no use of it.
#[test]
fn the_global_name_of_a_module_is_its_object() {
    for (source, gaps) in [
        ("Lib.live();\n", vec![]),
        ("const m = Lib;\nm.live();\n", vec![]),
        ("Lib.live();\nuse(Lib);\n", vec![gap("src/use.ts:2:5")]),
    ] {
        let service = project(&[
            (
                "src/lib.d.ts",
                "export as namespace Lib;\nexport function live(): void;\nexport function dead(): void;\n",
            ),
            (
                "src/globals.d.ts",
                "declare function use(value: unknown): void;\n",
            ),
            ("src/use.ts", source),
        ]);
        for (export, uses) in [("live", 1), ("dead", 0)] {
            let selector = format!("src/lib.d.ts:{export}");
            let (rows, first, found) = ask(&service, &[&selector], (!gaps.is_empty()).into());
            assert_eq!(found, gaps, "{source}: {first}");
            let used = rows.iter().filter(|row| row.contains(" use "));
            assert_eq!(used.count(), uses, "{source}: {rows:#?}");
        }
    }
}

/// `export = N` makes the module what `N` is, and uses nothing of it. Each way
/// to import it leads to `N`, whose uses are judged where they stand.
#[test]
fn a_module_that_is_a_namespace_is_used_by_its_importers() {
    for source in [
        "import { live } from \"./lib\"; live();\n",
        "import lib = require(\"./lib\"); lib.live();\n",
        "import lib = require(\"./lib\"); lib.live(); use(^lib);\n",
        "import * as lib from \"./lib\"; lib.live();\n",
        "import * as lib from \"./lib\"; lib.live(); use(^lib);\n",
        "import lib from \"./lib\"; lib.live();\n",
        "import lib from \"./lib\"; lib.live(); use(^lib);\n",
        "(await import(\"./lib\")).live();\n",
        "import { live } from \"./lib\"; live(); use(await ^import(\"./lib\"));\n",
        "import { live } from \"./lib\"; live(); export type L = Partial<^typeof import(\"./lib\")>;\n",
    ] {
        let mark = source.find('^').map(|at| at + 1);
        let gaps = mark.map(|column| gap(&format!("src/use.ts:1:{column}")));
        let gaps: Vec<String> = gaps.into_iter().collect();
        let service = project(&[
            (
                "src/lib.d.ts",
                "declare namespace N {\n  export function live(): void;\n  export function dead(): void;\n}\nexport = N;\n",
            ),
            (
                "src/globals.d.ts",
                "declare function use(value: unknown): void;\n",
            ),
            ("src/use.ts", &source.replace('^', "")),
        ]);
        for (export, is_used) in [("live", true), ("dead", false)] {
            let selector = format!("src/lib.d.ts:N.{export}");
            let (rows, first, found) = ask(&service, &[&selector], (!gaps.is_empty()).into());
            assert_eq!(found, gaps, "{export}: {source}: {first}");
            let used = rows.iter().any(|row| row.contains(" use "));
            assert_eq!(used, is_used, "{export}: {source}: {rows:#?}");
        }
    }
}

/// After `export =`, only a name makes the module what it names, for each import
/// to lead there (`IsEntityNameExpression`). The value of any other expression
/// is passed on where it stands.
#[test]
fn a_module_that_is_an_expression_passes_its_object_on() {
    for (exported, is_name) in [
        ("import * as ns from \"./a\"; export = ^ns;", true),
        (
            "import * as ns from \"./a\"; const held = ns; export = ^held;",
            true,
        ),
        ("import * as b from \"./b\"; export = ^b.ns;", true),
        ("import * as ns from \"./a\"; export = (^ns);", false),
        ("import * as ns from \"./a\"; export = ^ns!;", false),
        (
            "import * as ns from \"./a\"; export = ^ns satisfies unknown;",
            false,
        ),
        ("import * as b from \"./b\"; export = (^b.ns);", false),
        ("import * as b from \"./b\"; export = ^b[\"ns\"];", false),
        ("export = (await ^import(\"./a\"));", false),
    ] {
        for importer in [
            "import x = require(\"./m\"); use(^x);",
            "async function f() { use(await ^import(\"./m\")); }",
        ] {
            let column = |text: &str| text.find('^').unwrap() + 1;
            let at = match is_name {
                true => format!("src/use.ts:1:{}", column(importer)),
                false => format!("src/m.ts:1:{}", column(exported)),
            };
            let service = project(&[
                ("src/a.ts", "export const dead = 1;\n"),
                ("src/b.ts", "export * as ns from \"./a\";\n"),
                ("src/m.ts", &exported.replace('^', "")),
                (
                    "src/globals.d.ts",
                    "declare function use(value: unknown): void;\n",
                ),
                ("src/use.ts", &importer.replace('^', "")),
            ]);
            let (_, first, gaps) = ask(&service, &["src/a.ts:dead"], 1);
            assert_eq!(gaps, [gap(&at)], "{exported} {importer}: {first}");
        }
    }
}

/// One symbol has one answer in a list, by its name, by the position of a use
/// that a variable reads from its module, and by both.
#[test]
fn an_export_is_one_symbol_wherever_a_use_of_it_stands() {
    let service = project(&[
        (
            "src/a.ts",
            "export function live() {}\nexport const other = 1;\n",
        ),
        (
            "src/b.ts",
            "import * as ns from \"./a\";\nconst held = ns;\nheld.live();\nheld[\"live\"]();\nconst { \"live\": one } = held;\none();\n",
        ),
        (
            "src/late.ts",
            "(await import(\"./a\")).live();\nexport {};\n",
        ),
    ]);
    let by_name = ask(&service, &["src/a.ts:live"], 0).0;
    assert_eq!(by_name.len(), 5, "{by_name:#?}");
    let places = [
        "src/b.ts:3:6",
        "src/b.ts:4:7",
        "src/b.ts:5:10",
        "src/late.ts:1:25",
    ];
    for place in places {
        let (rows, first, _) = ask(&service, &[place], 0);
        assert_eq!(rows, by_name, "{place}");
        assert!(first.ends_with("coverage lexical, complete"), "{first}");
    }
}
