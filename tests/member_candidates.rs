//! Every token spelled like the searched member is a candidate, whatever it
//! names. A candidate whose syntax TypeScript gives no symbol is skipped, and
//! one it gives another symbol is excluded by that symbol; neither may end the
//! search. Expected answers are the pinned 7.0.2 language server's
//! `textDocument/references` at the same positions.
mod support;
use support::Fixture;
use typescript_parser::analysis::{AnalysisError, QueryErrorKind, SemanticFailureReason};
use typescript_parser::project::Project;
use typescript_parser::references::{
    ReferenceAnswer, ReferenceFilters, ReferenceOutcome, ReferenceQuery, ReferenceRequest,
};
use typescript_parser::source::SourcePosition;

fn ask(fixture: &Fixture, project: &Project, at: &str) -> Result<ReferenceAnswer, AnalysisError> {
    let mut parts = at.rsplitn(3, ':');
    let mut number = || parts.next().unwrap().parse().unwrap();
    let (column, line) = (number(), number());
    project.references(ReferenceRequest {
        query: ReferenceQuery::At {
            file: fixture.path(parts.next().unwrap()),
            position: SourcePosition { line, column },
        },
        filters: ReferenceFilters::default(),
    })
}

/// The member search at `at` is complete and lists exactly `expected`, each
/// occurrence's `FILE:LINE:COLUMN`, in file and source order.
fn assert_occurrences(fixture: &Fixture, project: &Project, at: &str, expected: &[&str]) {
    let answer = ask(fixture, project, at);
    let Ok(ReferenceAnswer::Selected(result)) = answer else {
        panic!("{at}: {answer:?}");
    };
    assert_eq!(
        result.outcome,
        ReferenceOutcome::Complete,
        "{at}: {result:?}"
    );
    let mut occurrences: Vec<_> = result
        .groups
        .iter()
        .flat_map(|group| &group.occurrences)
        .map(|occurrence| {
            let location = &occurrence.location;
            (
                location.file.as_str(),
                location.start.line,
                location.start.column,
            )
        })
        .collect();
    occurrences.sort_unstable();
    let occurrences: Vec<_> = occurrences
        .iter()
        .map(|(file, line, column)| format!("{file}:{line}:{column}"))
        .collect();
    assert_eq!(occurrences, expected, "{at}: {result:?}");
}

fn config(options: &str, files: &str) -> String {
    format!(
        r#"{{"compilerOptions":{{"strict":true,"module":"esnext","moduleResolution":"bundler","types":[]{options}}},"files":[{files}]}}"#
    )
}

/// `getSymbolOfDeclaration` of a `NamedTupleMember` is nil: the binder gives a
/// tuple label no symbol, whatever kind of member the search selected.
#[test]
fn a_tuple_label_is_no_reference_of_any_kind_of_member() {
    let source = "\
export interface Shape { summary: string }
export class Model { summary = 1; }
export type Literal = { summary: string };
export enum Level { summary }
export class Owner { constructor(public summary: string) {} }
export type Labels = [summary: string, rest?: number];
export type More = readonly [first: string, ...summary: number[]];
export type Optional = [summary?: string];
export const read = (shape: Shape, model: Model, literal: Literal, owner: Owner, ...[summary]: Labels) =>
  [shape.summary, model.summary, literal.summary, Level.summary, owner.summary, summary];
";
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config("", r#""cases.ts""#)),
        ("cases.ts", source),
    ]);
    let project = fixture.load();
    for (at, declaration, usage) in [
        ("cases.ts:1:26", "cases.ts:1:26", "cases.ts:10:10"),
        ("cases.ts:2:22", "cases.ts:2:22", "cases.ts:10:25"),
        ("cases.ts:3:25", "cases.ts:3:25", "cases.ts:10:42"),
        ("cases.ts:4:21", "cases.ts:4:21", "cases.ts:10:57"),
        // A parameter property's modifier selects the property.
        ("cases.ts:5:34", "cases.ts:5:41", "cases.ts:10:72"),
    ] {
        for at in [at, usage] {
            assert_occurrences(&fixture, &project, at, &[declaration, usage]);
        }
    }
}

/// `getParentOfSymbol` merges the parent it reads: a member two files declare
/// is the merged interface's one member, not the first file's own.
#[test]
fn a_member_that_several_files_declare_is_searched_as_one() {
    let scripts = r#""first.d.ts","second.d.ts","cases.tsx""#;
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(r#","jsx":"preserve""#, scripts)),
        (
            "first.d.ts",
            "\
declare namespace JSX { interface Element {} interface IntrinsicElements { widget: {} } }
interface Shape { widget: number; call(value: string): void }
declare class Model { widget: number; static widget: number }
",
        ),
        (
            "second.d.ts",
            "\
declare namespace JSX { interface IntrinsicElements { widget: {} } }
interface Shape { widget: number; call(value: number): void }
interface Model { widget: number }
",
        ),
        (
            "cases.tsx",
            "\
export const tag = <widget></widget>;
export const read = (shape: Shape) => [shape.widget, shape.call];
export const literal: Shape = { widget: 1, call() {} };
export const model = [new Model().widget, Model.widget];
",
        ),
        ("module.json", &config("", r#""module.ts","augmenting.ts""#)),
        ("module.ts", "export interface Shape { widget: number }\n"),
        (
            "augmenting.ts",
            "\
import type { Shape } from \"./module\";
declare module \"./module\" { interface Shape { widget: number } }
export const read = (shape: Shape) => shape.widget;
",
        ),
    ]);
    let cases: [(&str, &[&[&str]]); 2] = [
        (
            "tsconfig.json",
            &[
                &[
                    "cases.tsx:1:21",
                    "cases.tsx:1:30",
                    "first.d.ts:1:76",
                    "second.d.ts:1:55",
                ],
                &[
                    "cases.tsx:2:46",
                    "cases.tsx:3:33",
                    "first.d.ts:2:19",
                    "second.d.ts:2:19",
                ],
                &[
                    "cases.tsx:2:60",
                    "cases.tsx:3:44",
                    "first.d.ts:2:35",
                    "second.d.ts:2:35",
                ],
                &["cases.tsx:4:35", "first.d.ts:3:23", "second.d.ts:3:19"],
                &["cases.tsx:4:49", "first.d.ts:3:46"],
            ],
        ),
        (
            "module.json",
            &[&["augmenting.ts:2:47", "augmenting.ts:3:45", "module.ts:1:26"]],
        ),
    ];
    for (config, members) in cases {
        let project = fixture.load_config(config);
        for &member in members {
            for at in member {
                // A tag selects nothing itself.
                if !at.starts_with("cases.tsx:1:") {
                    assert_occurrences(&fixture, &project, at, member);
                }
            }
        }
    }
}

/// `getSymbolAtLocation` of a computed name's literal is the symbol of the
/// element it names, and a binding element whose name is a pattern has none. So
/// the language server lists no use there. The name reads the member, and the
/// compiler has an error there without it.
#[test]
fn a_computed_name_of_a_nested_pattern_reads_the_member() {
    let sources = [
        ("object.ts", "{ x: number }", "{x}"),
        ("array.ts", "[number]", "[x]"),
    ]
    .map(|(file, member, pattern)| {
        let source = format!(
            "\
interface Rec {{ field: {member} }}
declare const record: Rec;
const {{ [\"field\"]: {pattern} }} = record;
export const a = record.field;
"
        );
        (file, source)
    });
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config("", r#""object.ts","array.ts""#)),
        (sources[0].0, &sources[0].1),
        (sources[1].0, &sources[1].1),
    ]);
    let project = fixture.load();
    for (file, _) in &sources {
        let [declaration, key, usage] = ["1:17", "3:11", "4:25"].map(|at| format!("{file}:{at}"));
        for at in [&declaration, &key, &usage] {
            assert_occurrences(&fixture, &project, at, &[&declaration, &key, &usage]);
        }
    }
}

/// `getWriteTypeOfSymbol` of an alias is `getTypeOfSymbol`: the members of a
/// union or intersection of module namespaces that re-export the same names
/// are aliases, neither properties nor accessors.
#[test]
fn members_of_combined_module_namespaces_keep_their_aliases_types() {
    let reexport = "export { name, run, Box, Space, Level } from \"./values\";\n";
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config("", r#""cases.ts""#)),
        (
            "values.ts",
            "\
export const name = \"a\";
export function run(): number { return 1; }
export class Box { name = 1; }
export namespace Space { export const name = 1; }
export enum Level { name }
",
        ),
        ("first.ts", reexport),
        ("second.ts", &format!("{reexport}export const extra = 1;\n")),
        (
            "cases.ts",
            "\
export interface Row { name: string; run: string; Box: string; Space: string; Level: string; }
declare const either: typeof import(\"./first\") | typeof import(\"./second\");
declare const both: typeof import(\"./first\") & typeof import(\"./second\");
export const read = (row: Row) => [row.name, row.run, row.Box, row.Space, row.Level];
export const direct = [either.name, either.run, either.Box, either.Space, either.Level];
export const joined = [both.name, both.run, both.Box, both.Space, both.Level];
",
        ),
    ]);
    let project = fixture.load();
    for (at, usage) in [
        ("cases.ts:1:24", "cases.ts:4:40"),
        ("cases.ts:1:38", "cases.ts:4:50"),
        ("cases.ts:1:51", "cases.ts:4:59"),
        ("cases.ts:1:64", "cases.ts:4:68"),
        ("cases.ts:1:79", "cases.ts:4:79"),
    ] {
        assert_occurrences(&fixture, &project, at, &[at, usage]);
    }
    // Their types are its hover's.
    for (line, expected) in [
        (
            5,
            "(string | (() => number) | typeof Box | typeof Space | typeof Level)[]",
        ),
        (
            6,
            "(\"a\" | (() => number) | typeof Box | typeof Space | typeof Level)[]",
        ),
    ] {
        let summary = fixture.summary_at(&project, "cases.ts", line, 14);
        assert_eq!(summary, expected, "cases.ts:{line}:14");
    }
}

/// `GetExportSpecifierLocalTargetSymbol` asks `getExternalModuleMember` with
/// `dontResolveAlias` false: a search that reaches a combined module's member
/// by one re-export continues at the declaration behind the whole chain.
#[test]
fn a_combined_modules_reexported_member_is_searched_to_its_declaration() {
    const FOO: (&str, &str) = ("v.ts", "export const foo = 1;\n");
    const LINK: (&str, &str) = ("a.ts", "export {foo as field} from \"./v\";\n");
    const CHAIN: (&str, &str) = ("b.ts", "export {field} from \"./a\";\n");
    const USE: &str = "import {foo} from \"./v\";\nexport const use = foo;\n";
    const USE_DEFAULT: &str = "import foo from \"./v\";\nexport const use = foo;\n";
    for (files, tail, expected) in [
        (
            &[FOO, LINK, CHAIN][..],
            USE,
            &[
                "a.ts:1:9",
                "a.ts:1:16",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:9",
                "u.ts:6:20",
                "v.ts:1:14",
            ][..],
        ),
        // Two links behind the member, each under its own name.
        (
            &[
                FOO,
                ("m.ts", "export {foo as mid} from \"./v\";\n"),
                ("a.ts", "export {mid as field} from \"./m\";\n"),
                CHAIN,
            ],
            "import {foo} from \"./v\";\nimport {mid} from \"./m\";\nexport const use = foo + mid;\n",
            &[
                "a.ts:1:9",
                "a.ts:1:16",
                "b.ts:1:9",
                "m.ts:1:9",
                "m.ts:1:16",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:9",
                "u.ts:6:9",
                "u.ts:7:20",
                "u.ts:7:26",
                "v.ts:1:14",
            ],
        ),
        // The chain passes through `export *`.
        (
            &[
                FOO,
                ("m.ts", "export {foo as field} from \"./v\";\n"),
                ("a.ts", "export * from \"./m\";\n"),
                CHAIN,
            ],
            USE,
            &[
                "b.ts:1:9",
                "m.ts:1:9",
                "m.ts:1:16",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:9",
                "u.ts:6:20",
                "v.ts:1:14",
            ],
        ),
        // The chain passes through an import and its local export.
        (
            &[
                FOO,
                (
                    "a.ts",
                    "import {foo as field} from \"./v\";\nexport {field};\n",
                ),
                CHAIN,
            ],
            USE,
            &[
                "a.ts:1:9",
                "a.ts:1:16",
                "a.ts:2:9",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:9",
                "u.ts:6:20",
                "v.ts:1:14",
            ],
        ),
        // Type-only links lead from the declaration to their own importers.
        (
            &[
                FOO,
                LINK,
                CHAIN,
                (
                    "t.ts",
                    "\
export type {foo as typed} from \"./v\";
export {type foo as inlined} from \"./v\";
",
                ),
            ],
            "\
import {typed, inlined} from \"./t\";
export type A = typeof typed | typeof inlined;
",
            &[
                "a.ts:1:9",
                "a.ts:1:16",
                "b.ts:1:9",
                "t.ts:1:14",
                "t.ts:1:21",
                "t.ts:2:14",
                "t.ts:2:21",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:9",
                "u.ts:5:16",
                "u.ts:6:24",
                "u.ts:6:39",
                "v.ts:1:14",
            ],
        ),
        // `default` is asked of getExternalModuleMember too, and an exported
        // name resolves to the variable it names.
        (
            &[
                (
                    "v.ts",
                    "const foo = 1;\nexport default foo;\nexport const local = foo;\n",
                ),
                ("a.ts", "export {default as field} from \"./v\";\n"),
                CHAIN,
            ],
            USE_DEFAULT,
            &[
                "a.ts:1:9",
                "a.ts:1:20",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:20",
                "v.ts:1:7",
                "v.ts:2:16",
                "v.ts:3:22",
            ],
        ),
        (
            &[
                ("v.ts", "export default function foo() {}\nfoo();\n"),
                ("a.ts", "export {default as field} from \"./v\";\n"),
                CHAIN,
            ],
            USE_DEFAULT,
            &[
                "a.ts:1:9",
                "a.ts:1:20",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:20",
                "v.ts:1:25",
                "v.ts:2:1",
            ],
        ),
        // The target is a member of the namespace an `export =` names.
        (
            &[
                (
                    "v.d.ts",
                    "declare namespace N { export const foo: number; }\nexport = N;\n",
                ),
                LINK,
                CHAIN,
            ],
            USE,
            &[
                "a.ts:1:9",
                "a.ts:1:16",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:9",
                "u.ts:6:20",
                "v.d.ts:1:36",
            ],
        ),
        // A namespace export is the module, as each import of all of it is.
        (
            &[FOO, ("a.ts", "export * as field from \"./v\";\n"), CHAIN],
            "import * as v from \"./v\";\nexport const use = v.foo;\n",
            &[
                "a.ts:1:13",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:13",
                "u.ts:6:20",
            ],
        ),
    ] {
        assert_combined_member("field", files, tail, expected);
    }
}

/// A chain that ends at nothing gives no member to search. TypeScript lists
/// the links it can name; the tool refuses, at the member whose type is an
/// error or at the request that names no module, and never answers `complete`.
#[test]
fn a_combined_modules_reexport_of_nothing_is_a_located_failure() {
    const CHAIN: (&str, &str) = ("b.ts", "export {field} from \"./a\";\n");
    for (link, end, failure) in [
        ("export {field} from \"./b\";\n", "", None),
        (
            "export {foo as field} from \"./v\";\n",
            "export const other = 1;\n",
            None,
        ),
        (
            "// @ts-nocheck\nexport {foo as field} from \"./gone\";\n",
            "",
            Some("a.ts:2:28"),
        ),
    ] {
        let fixture = combined_member("field", &[("v.ts", end), ("a.ts", link), CHAIN], "");
        let project = fixture.load();
        for at in ["u.ts:3:22", "u.ts:4:22"] {
            let answer = ask(&fixture, &project, at);
            let Err(AnalysisError::Semantic(error)) = answer else {
                panic!("{at}: {answer:?}");
            };
            let (path, position) = (error.path.clone().unwrap(), error.position.unwrap());
            let file = path.file_name().unwrap().to_string_lossy();
            assert_eq!(
                format!("{file}:{}:{}", position.line, position.column),
                failure.unwrap_or(at),
                "{error:?}"
            );
        }
    }
}

/// A default export that has a local name is searched by that name
/// (`GetLocalSymbolForExportDefault`), so a use of it as a member of two
/// modules has the answer that the pinned language server gives at the
/// declaration, with the uses of that member. Where the modules export two
/// symbols, it has both. The keyword is no name.
#[test]
fn a_combined_modules_default_export_is_searched_by_its_local_name() {
    const IMPORT_A: &str = "import a from \"./a\";\nexport const use = a;\n";
    const IMPORT_BOTH: &str =
        "import a from \"./a\";\nimport b from \"./b\";\nexport const use = [a, b];\n";
    for (files, tail, expected) in [
        // Neither a `default:` clause nor another object's key is the export.
        (
            &[
                (
                    "a.ts",
                    "\
const foo = 1;
export default foo;
switch (foo as number) { default: }
export const o = {default: 1}; o.default;
",
                ),
                ("b.ts", "export {default} from \"./a\";\n"),
            ],
            IMPORT_A,
            &[
                "a.ts:1:7",
                "a.ts:2:16",
                "a.ts:3:9",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:20",
            ][..],
        ),
        // Each module exports the next one's default as its own.
        (
            &[
                (
                    "a.ts",
                    "const foo = 1;\nexport default foo;\nexport const o = {default: 1};\n",
                ),
                (
                    "b.ts",
                    "import {default as d} from \"./a\";\nexport default d;\n",
                ),
            ],
            IMPORT_BOTH,
            &[
                "a.ts:1:7",
                "a.ts:2:16",
                "b.ts:1:9",
                "b.ts:1:20",
                "b.ts:2:16",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:8",
                "u.ts:7:21",
                "u.ts:7:24",
            ],
        ),
        (
            &[
                ("a.ts", "export default class Foo { static b = Foo }\n"),
                ("b.ts", "const bar = 1;\nexport default bar;\n"),
            ],
            IMPORT_BOTH,
            &[
                "a.ts:1:22",
                "a.ts:1:39",
                "b.ts:1:7",
                "b.ts:2:16",
                "u.ts:3:22",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:8",
                "u.ts:7:21",
                "u.ts:7:24",
            ],
        ),
    ] {
        assert_combined_member("default", files, tail, expected);
    }
}

/// A default export without a name is found whatever it exports: as the combined
/// member itself and behind a chain of links. No occurrence has its keyword,
/// where its group says that it is declared.
#[test]
fn a_combined_modules_nameless_default_export_is_searched_by_its_uses() {
    for export in [
        "export default 42;",
        "export default {a: 1};",
        "export default () => 1;",
        "export default function () {}",
        "export default class { a = 1 }",
    ] {
        let member = format!("{export}\nexport {{default as other}} from \"./b\";\n");
        assert_combined_member(
            "default",
            &[
                ("a.ts", &member),
                ("b.ts", "export {default} from \"./a\";\n"),
            ],
            "import a from \"./a\";\nexport const use = a;\n",
            &[
                "a.ts:2:9",
                "a.ts:2:20",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:20",
            ],
        );
        assert_combined_member(
            "field",
            &[
                ("v.ts", &format!("{export}\n")),
                ("a.ts", "export {default as field} from \"./v\";\n"),
                ("b.ts", "export {field} from \"./a\";\n"),
            ],
            "import v from \"./v\";\nexport const use = v;\n",
            &[
                "a.ts:1:9",
                "a.ts:1:20",
                "b.ts:1:9",
                "u.ts:3:22",
                "u.ts:4:22",
                "u.ts:5:8",
                "u.ts:6:20",
            ],
        );
    }
}

/// Member searches from both uses of `combined_member`.
fn assert_combined_member(name: &str, files: &[(&str, &str)], tail: &str, expected: &[&str]) {
    let fixture = combined_member(name, files, tail);
    let project = fixture.load();
    for at in ["u.ts:3:22", "u.ts:4:22"] {
        assert_occurrences(&fixture, &project, at, expected);
    }
}

/// `files` and `u.ts`, which reads the member `name` of a union and of an
/// intersection of the modules `a.ts` and `b.ts` and ends in `tail`.
fn combined_member(name: &str, files: &[(&str, &str)], tail: &str) -> Fixture {
    let usage = format!(
        "\
declare const one: typeof import(\"./a\") | typeof import(\"./b\");
declare const two: typeof import(\"./a\") & typeof import(\"./b\");
export const x = one.{name};
export const y = two.{name};
{tail}"
    );
    let names: Vec<_> = files
        .iter()
        .map(|(name, _)| format!("\"{name}\""))
        .chain(["\"u.ts\"".into()])
        .collect();
    let config = config("", &names.join(","));
    let mut files = files.to_vec();
    files.extend([("tsconfig.json", config.as_str()), ("u.ts", &usage)]);
    Fixture::new(&files)
}

/// One project's JSX tags: `getSymbolOfNameOrPropertyAccessExpression` of an
/// intrinsic tag's name is `getIntrinsicTagSymbol`, the member of the
/// `JSX.IntrinsicElements` its file selects, and nil for a tag it lacks.
const NAMESPACE: &str = "interface Element {} interface IntrinsicElements { summary: {} }";

const ROW: &str = "\
export interface Row { summary: string }
declare const row: Row;
export const text = row.summary;
";

#[test]
fn an_intrinsic_tag_is_a_reference_of_its_intrinsic_elements_member() {
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            &config(
                r#","jsx":"preserve""#,
                r#""jsx.d.ts","cases.tsx","other.tsx""#,
            ),
        ),
        (
            "jsx.d.ts",
            "\
declare namespace JSX {
  interface Element {}
  interface IntrinsicElements { summary: { id?: string }; \"svg:path\": {}; \"data-x\": {} }
}
",
        ),
        (
            "cases.tsx",
            "\
export interface Row { summary: string; path: string }
declare const row: Row;
export const text = row.summary + row.path;
export const tag = <summary><summary /></summary>;
export const spaced = <svg:path />;
export const dashed = <data-x></data-x>;
export const unknown = <path />;
",
        ),
        ("other.tsx", "export const tag = <summary />;\n"),
    ]);
    let project = fixture.load();
    assert_occurrences(
        &fixture,
        &project,
        "cases.tsx:1:24",
        &["cases.tsx:1:24", "cases.tsx:3:25"],
    );
    // The project has no `path` element, and `svg:path` is another name.
    assert_occurrences(
        &fixture,
        &project,
        "cases.tsx:1:41",
        &["cases.tsx:1:41", "cases.tsx:3:39"],
    );
    assert_occurrences(
        &fixture,
        &project,
        "jsx.d.ts:3:33",
        &[
            "cases.tsx:4:21",
            "cases.tsx:4:30",
            "cases.tsx:4:42",
            "jsx.d.ts:3:33",
            "other.tsx:1:21",
        ],
    );
    // `svg:path` is two identifiers, neither spelled as the member is.
    assert_occurrences(&fixture, &project, "jsx.d.ts:3:60", &["jsx.d.ts:3:60"]);
    assert_occurrences(
        &fixture,
        &project,
        "jsx.d.ts:3:76",
        &["cases.tsx:6:24", "cases.tsx:6:33", "jsx.d.ts:3:76"],
    );
}

/// `getJsxNamespaceAt`: the `JSX` exported by the name the file's factory
/// starts with, read where the tag is, else the global `JSX`.
#[test]
fn the_classic_runtimes_jsx_namespace_is_read_at_the_tag() {
    let global = format!("declare namespace JSX {{ {NAMESPACE} }}\n");
    let react = format!(
        "export declare namespace JSX {{ {NAMESPACE} }}\nexport declare function createElement(...args: any): any;\n"
    );
    let cases =
        format!("import * as React from \"./react\";\n{ROW}export const tag = <summary />;\n");
    let kit = format!(
        "\
export declare namespace dom {{ function h(...args: any): any; namespace JSX {{ {NAMESPACE} }} }}
export declare namespace other {{ function h(...args: any): any; namespace JSX {{ {NAMESPACE} }} }}
"
    );
    let nested = format!(
        "\
namespace Outer {{
  export declare namespace React {{ namespace JSX {{ {NAMESPACE} }} }}
  export const inner = <summary></summary>;
}}
export const outer = <summary />;
"
    );
    let files = [
        ("global.d.ts", global.as_str()),
        ("react.ts", react.as_str()),
        ("cases.tsx", cases.as_str()),
        (
            "alias.tsx",
            "\
import { JSX as Own } from \"./react\";
namespace React { export import JSX = Own; export declare function createElement(...args: any): any; }
export const tag = <summary></summary>;
",
        ),
        ("bare.tsx", "export const tag = <summary />;\n"),
        ("nested.tsx", nested.as_str()),
        ("kit.ts", kit.as_str()),
        (
            "option.tsx",
            "import { dom } from \"./kit\";\nexport const tag = <summary />;\n",
        ),
        (
            "pragma.tsx",
            "/** @jsx other.h */\nimport { other, dom } from \"./kit\";\nexport const tag = <summary />;\n",
        ),
    ];
    let all = r#""global.d.ts","react.ts","cases.tsx","alias.tsx","bare.tsx","nested.tsx","kit.ts","option.tsx","pragma.tsx""#;
    let global_member = "global.d.ts:1:76";
    let react_member = "react.ts:1:83";
    for jsx in ["preserve", "react"] {
        let react = config(&format!(r#","jsx":"{jsx}""#), all);
        let factory = config(&format!(r#","jsx":"{jsx}","jsxFactory":"dom.h""#), all);
        let namespace = config(&format!(r#","jsx":"{jsx}","reactNamespace":"dom""#), all);
        let fixture = Fixture::new(
            &[
                files.as_slice(),
                &[
                    ("tsconfig.json", react.as_str()),
                    ("factory.json", factory.as_str()),
                    ("namespace.json", namespace.as_str()),
                ],
            ]
            .concat(),
        );
        let project = fixture.load();
        assert_occurrences(
            &fixture,
            &project,
            "cases.tsx:2:24",
            &["cases.tsx:2:24", "cases.tsx:4:25"],
        );
        assert_occurrences(
            &fixture,
            &project,
            react_member,
            &[
                "alias.tsx:3:21",
                "alias.tsx:3:31",
                "cases.tsx:5:21",
                react_member,
            ],
        );
        assert_occurrences(
            &fixture,
            &project,
            global_member,
            &[
                "bare.tsx:1:21",
                global_member,
                "nested.tsx:5:23",
                "option.tsx:2:21",
            ],
        );
        assert_occurrences(
            &fixture,
            &project,
            "nested.tsx:2:103",
            &["nested.tsx:2:103", "nested.tsx:3:25", "nested.tsx:3:35"],
        );
        assert_occurrences(
            &fixture,
            &project,
            "kit.ts:2:132",
            &["kit.ts:2:132", "pragma.tsx:3:21"],
        );
        for selected in ["factory.json", "namespace.json"] {
            let project = fixture.load_config(selected);
            assert_occurrences(
                &fixture,
                &project,
                "kit.ts:1:130",
                &["kit.ts:1:130", "option.tsx:2:21"],
            );
            assert_occurrences(
                &fixture,
                &project,
                "kit.ts:2:132",
                &["kit.ts:2:132", "pragma.tsx:3:21"],
            );
            assert_occurrences(
                &fixture,
                &project,
                global_member,
                &[
                    "alias.tsx:3:21",
                    "alias.tsx:3:31",
                    "bare.tsx:1:21",
                    "cases.tsx:5:21",
                    global_member,
                    "nested.tsx:3:25",
                    "nested.tsx:3:35",
                    "nested.tsx:5:23",
                ],
            );
        }
    }
}

/// `getJsxNamespaceContainerForImplicitImport`: the runtime module's `JSX`
/// comes before any name in scope, by option or by pragma.
#[test]
fn the_automatic_runtimes_jsx_namespace_is_its_modules() {
    let global = format!("declare namespace JSX {{ {NAMESPACE} }}\n");
    let cases = format!("{ROW}export const tag = <summary></summary>;\n");
    let runtime = "\
import { JSX as Shared } from \"./index\";
export { Shared as JSX };
export function jsx(...args: any): any;
";
    let files = r#""global.d.ts","cases.tsx","classic.tsx","pragma.tsx""#;
    let option = r#","jsx":"react-jsx","jsxImportSource":"kit""#;
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(option, files)),
        ("preserve.json", &config(r#","jsx":"preserve""#, files)),
        ("global.d.ts", &global),
        ("cases.tsx", &cases),
        (
            "classic.tsx",
            "/** @jsxRuntime classic */\nexport const tag = <summary />;\n",
        ),
        (
            "pragma.tsx",
            "/** @jsxImportSource own */\nexport const tag = <summary />;\n",
        ),
        ("node_modules/kit/package.json", r#"{"name":"kit"}"#),
        (
            "node_modules/kit/index.d.ts",
            "export namespace JSX { interface Element {} interface IntrinsicElements extends Base {} interface Base { summary: {} } }\n",
        ),
        ("node_modules/kit/jsx-runtime.d.ts", runtime),
        ("node_modules/own/package.json", r#"{"name":"own"}"#),
        (
            "node_modules/own/jsx-runtime.d.ts",
            &format!("export namespace JSX {{ {NAMESPACE} }}\n"),
        ),
    ]);
    let global_member = "global.d.ts:1:76";
    let project = fixture.load();
    assert_occurrences(
        &fixture,
        &project,
        "cases.tsx:1:24",
        &["cases.tsx:1:24", "cases.tsx:3:25"],
    );
    assert_occurrences(
        &fixture,
        &project,
        global_member,
        &["classic.tsx:2:21", global_member],
    );
    let project = fixture.load_config("preserve.json");
    assert_occurrences(
        &fixture,
        &project,
        global_member,
        &[
            "cases.tsx:4:21",
            "cases.tsx:4:31",
            "classic.tsx:2:21",
            global_member,
        ],
    );
}

/// The automatic runtime's own `JSX.IntrinsicElements` member receives both
/// tags of an element, whether an option or a pragma names the runtime.
#[test]
fn an_automatic_runtimes_own_member_receives_its_tags() {
    let fixture = Fixture::new(&[
        (
            "option.json",
            &config(
                r#","jsx":"react-jsx","jsxImportSource":"./rt""#,
                r#""global.d.ts","option.tsx""#,
            ),
        ),
        (
            "pragma.json",
            &config(r#","jsx":"react-jsx""#, r#""global.d.ts","pragma.tsx""#),
        ),
        (
            "global.d.ts",
            "declare namespace JSX { interface IntrinsicElements { widget: {} } }\n",
        ),
        ("option.tsx", "export const tag = <widget></widget>;\n"),
        (
            "pragma.tsx",
            "/** @jsxImportSource ./rt */\nexport const tag = <widget></widget>;\n",
        ),
        (
            "rt/jsx-runtime.d.ts",
            "\
export namespace JSX { interface Element {} interface IntrinsicElements { widget: {} } }
export function jsx(...args: any): any;
export function jsxs(...args: any): any;
",
        ),
    ]);
    let member = "rt/jsx-runtime.d.ts:1:75";
    for (config, tags) in [
        ("option.json", ["option.tsx:1:21", "option.tsx:1:30"]),
        ("pragma.json", ["pragma.tsx:2:21", "pragma.tsx:2:30"]),
    ] {
        let project = fixture.load_config(config);
        assert_occurrences(&fixture, &project, member, &[tags[0], tags[1], member]);
        assert_occurrences(
            &fixture,
            &project,
            "global.d.ts:1:55",
            &["global.d.ts:1:55"],
        );
    }
}

/// `getIntrinsicTagSymbol` of a tag only an index signature admits is that
/// signature's symbol, and is unknown where no `JSX.IntrinsicElements` exists.
#[test]
fn a_tag_without_an_intrinsic_member_is_no_reference_of_a_member() {
    let cases = format!("{ROW}export const tag = <summary />;\nexport const known = <path />;\n");
    let row = ["cases.tsx:1:24", "cases.tsx:3:25"];
    let jsx = r#","jsx":"preserve""#;
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(jsx, r#""jsx.d.ts","cases.tsx""#)),
        ("none.json", &config(jsx, r#""cases.tsx""#)),
        (
            "jsx.d.ts",
            "declare namespace JSX { interface Element {} interface IntrinsicElements { path: {}; [name: string]: {} } }\n",
        ),
        ("cases.tsx", &cases),
    ]);
    let project = fixture.load();
    assert_occurrences(&fixture, &project, row[0], &row);
    assert_occurrences(
        &fixture,
        &project,
        "jsx.d.ts:1:76",
        &["cases.tsx:5:23", "jsx.d.ts:1:76"],
    );
    let project = fixture.load_config("none.json");
    assert_occurrences(&fixture, &project, row[0], &row);
}

/// `getJsxNamespaceContainerForImplicitImport` reports a runtime it cannot
/// find, which stops a load except in a `@ts-nocheck` file. The tags it would
/// type are then gaps at their names, and the rest of the answer stands.
#[test]
fn a_tag_whose_runtime_the_program_lacks_is_a_located_gap() {
    let cases = format!("// @ts-nocheck\n{ROW}export const tag = <summary></summary>;\n");
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            &config(r#","jsx":"react-jsx""#, r#""cases.tsx""#),
        ),
        ("cases.tsx", &cases),
    ]);
    let project = fixture.load();
    let answer = ask(&fixture, &project, "cases.tsx:2:24");
    let Ok(ReferenceAnswer::Selected(result)) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(result.outcome, ReferenceOutcome::Partial, "{result:?}");
    let occurrences: Vec<_> = result
        .groups
        .iter()
        .flat_map(|group| &group.occurrences)
        .map(|occurrence| support::describe(&occurrence.location))
        .collect();
    assert_eq!(occurrences, ["cases.tsx:2:24-2:31", "cases.tsx:4:25-4:32"]);
    let gaps: Vec<_> = result
        .coverage
        .gaps
        .iter()
        .map(|gap| (gap.reason, support::describe(&gap.location)))
        .collect();
    let unresolved = SemanticFailureReason::UnresolvedSymbol;
    assert_eq!(
        gaps,
        [
            (unresolved, "cases.tsx:5:21-5:28".to_owned()),
            (unresolved, "cases.tsx:5:31-5:38".to_owned()),
        ],
        "{result:?}"
    );
}

/// The touching node of a namespaced attribute is one of its two identifiers,
/// which `getSymbolAtLocation` gives no symbol. The member itself is found.
#[test]
fn a_namespaced_attribute_has_no_reference_symbol() {
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            &config(r#","jsx":"preserve""#, r#""cases.tsx""#),
        ),
        (
            "cases.tsx",
            "\
declare namespace JSX { interface Element {} }
interface Props { \"xlink:href\": string }
declare function Item(props: Props): JSX.Element;
export const item = <Item xlink:href=\"x\" />;
declare const props: Props;
export const read = props[\"xlink:href\"];
",
        ),
    ]);
    let project = fixture.load();
    let member = ["cases.tsx:2:20", "cases.tsx:6:28"];
    assert_occurrences(&fixture, &project, member[0], &member);
    for at in ["cases.tsx:4:27", "cases.tsx:4:32", "cases.tsx:4:33"] {
        let error = support::query_error(ask(&fixture, &project, at));
        assert_eq!(
            error.kind,
            QueryErrorKind::UnresolvedTarget,
            "{at}: {error:?}"
        );
        assert_eq!(
            error.message, "`xlink:href` has no reference symbol at this site",
            "{at}"
        );
    }
}
