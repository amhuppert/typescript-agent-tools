//! `--outline --jsonl` (`docs/agent-reading-design.md`, "Queries" and "3.
//! Rows"): the rows of an outline as flat JSON for `jq`. Every case asserts
//! what the command prints, and that `--show` takes back the selectors.
mod support;

use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::Fixture;
use support::service::Service;

fn tsparse(directory: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(args)
        .current_dir(directory)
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

/// The JSON of each line of `text`.
fn parsed(text: &str) -> Vec<Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).expect(line))
        .collect()
}

/// The rows of a command that succeeds and says nothing on stderr.
fn rows(output: &Output) -> Vec<Value> {
    let (rows, said) = written(output, 0);
    assert_eq!(said, "", "{output:?}");
    parsed(&rows)
}

/// The rows of `source`, a file `a.ts`, at every level.
fn all(source: &str) -> Vec<Value> {
    let fixture = Fixture::new(&[("a.ts", source)]);
    rows(&tsparse(
        &fixture.root,
        &["--outline", "--all", "--jsonl", "a.ts"],
    ))
}

/// `field` of each row.
fn each(rows: &[Value], field: &str) -> Vec<Value> {
    rows.iter().map(|row| row[field].clone()).collect()
}

/// The entries of a document and of all their children, in source order.
fn flat(entries: &Value) -> Vec<Value> {
    let mut all = Vec::new();
    for entry in entries.as_array().into_iter().flatten() {
        all.push(entry.clone());
        all.extend(flat(&entry["children"]));
    }
    all
}

/// The names of the rows that say they are exported.
fn exported(source: &str) -> Vec<String> {
    all(source)
        .iter()
        .filter(|row| row["exported"].as_bool().unwrap())
        .map(|row| match &row["name"] {
            Value::String(name) => name.clone(),
            unnamed => format!("{unnamed} {}", row["signature"]),
        })
        .collect()
}

/// One object to a line, with every field in one order, and null where one
/// does not apply.
#[test]
fn a_row_is_one_flat_object_with_every_field() {
    let source = concat!(
        "import def, { x as y } from \"./mod\";\n",
        "export { c as d } from './re';\n",
        "export class Store {\n",
        "  constructor(private path: string) {}\n",
        "  read(): string {\n",
        "    return this.path;\n",
        "  }\n",
        "}\n",
        "const { one } = require(\"x\");\n",
        "items.map((item) => item);\n",
    );
    let fixture = Fixture::new(&[("src/a.ts", source)]);
    let output = tsparse(&fixture.root, &["--outline", "--all", "--jsonl", "src"]);
    let expected = concat!(
        r#"{"file":"src/a.ts","rev":null,"line":1,"column":8,"end":1,"kind":"import","name":"def","exported":false,"signature":null,"module":"./mod","selector":"src/a.ts:1:8"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":1,"column":20,"end":1,"kind":"import","name":"y","exported":false,"signature":null,"module":"./mod","selector":"src/a.ts:y"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":2,"column":15,"end":2,"kind":"export","name":"d","exported":true,"signature":null,"module":"./re","selector":"src/a.ts:d"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":3,"column":14,"end":8,"kind":"class","name":"Store","exported":true,"signature":"export class Store","module":null,"selector":"src/a.ts:Store"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":4,"column":3,"end":4,"kind":"constructor","name":null,"exported":false,"signature":"constructor(private path: string) in Store","module":null,"selector":"src/a.ts:4:3"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":4,"column":15,"end":4,"kind":"property","name":"Store.path","exported":false,"signature":"private Store.path: string","module":null,"selector":"src/a.ts:Store.path"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":5,"column":3,"end":7,"kind":"method","name":"Store.read","exported":false,"signature":"Store.read(): string","module":null,"selector":"src/a.ts:Store.read"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":9,"column":9,"end":9,"kind":"variable","name":"one","exported":false,"signature":null,"module":null,"selector":"src/a.ts:one"}"#,
        "\n",
        r#"{"file":"src/a.ts","rev":null,"line":10,"column":11,"end":10,"kind":"function","name":null,"exported":false,"signature":"items.map() callback","module":null,"selector":"src/a.ts:10:11"}"#,
        "\n",
    );
    assert_eq!(written(&output, 0), (expected.to_owned(), String::new()));
    // One file is no different, and neither is naming what it does already.
    for args in [
        &["src/a.ts", "--all"][..],
        &["src/a.ts", "--all", "-H"],
        &["src/a.ts", "--depth", "all", "--limit", "all"],
    ] {
        let output = tsparse(&fixture.root, &[&["--outline", "--jsonl"], args].concat());
        assert_eq!(written(&output, 0).0, expected, "{args:?}");
    }
    // A file without rows prints none.
    let empty = Fixture::new(&[("a.ts", "1 + 1;\n")]);
    let output = tsparse(&empty.root, &["--outline", "--jsonl", "a.ts"]);
    assert_eq!(
        written(&output, 0),
        (
            String::new(),
            "a.ts: no rows; export * and imports for side effects have none\n".to_owned()
        )
    );
}

/// No limit shortens a literal or the names of an import, and what a line
/// cannot hold is escaped as JSON escapes it. A signature ends where that of
/// its text row does with `--all`, at a token after 160 characters.
#[test]
fn nothing_in_a_row_is_shortened() {
    let long = "x".repeat(5000);
    let names: Vec<String> = (0..30).map(|index| format!("name{index}")).collect();
    let source = format!(
        "import {{ {} }} from \"m\";\nconst s = \"{long}\";\nconst o = {{ key: \"{long}\" }};\nconst t = \"a\u{85}\u{202e}\u{1b}\tb\\tc\";\n",
        names.join(", "),
    );
    let fixture = Fixture::new(&[("a.ts", &source)]);
    for args in [&[][..], &["--all"], &["--match", "name|const|key"]] {
        let shown = rows(&tsparse(
            &fixture.root,
            &[&["--outline", "--jsonl", "a.ts"], args].concat(),
        ));
        assert_eq!(shown.len(), names.len() + 4, "{args:?}");
        for (row, name) in shown.iter().zip(&names) {
            assert_eq!((&row["name"], &row["module"]), (&json!(name), &json!("m")));
        }
        assert_eq!(
            each(&shown[names.len()..], "signature"),
            [
                json!(format!("const s = \"{long}\"…")),
                json!(format!("const o = {{ key: \"{long}\"…")),
                json!(format!("o.key: \"{long}\"…")),
                json!("const t = \"a\u{85}\u{202e}\u{1b}\tb\\tc\""),
            ],
            "{args:?}"
        );
    }
}

/// A file exports what its own syntax says: a modifier, or a name that its
/// `export { … }`, `export default` or `export =` lists.
#[test]
fn exported_is_what_the_file_s_own_exports_list() {
    for (source, expected) in [
        ("export const a = 1;\nconst b = 2;\n", &["a"][..]),
        ("export const { a, b: [c], ...d } = o;\n", &["a", "c", "d"]),
        (
            "export function f() {}\nexport class C { m() {} p = 1 }\n",
            &["f", "C"],
        ),
        (
            "export interface I { p: string }\nexport type T = { q: string };\n",
            &["I", "T"],
        ),
        (
            "export enum E { A }\nexport declare const x: number;\n",
            &["E", "x"],
        ),
        // The declaration, and the row of the name it is given.
        ("const a = 1, z = 2;\nexport { a as b };\n", &["a", "b"]),
        ("export { a as b };\nconst a = 1;\n", &["b", "a"]),
        ("interface A {}\nexport type { A };\n", &["A", "A"]),
        (
            "const a = 1;\nexport { a as default };\n",
            &["a", "default"],
        ),
        ("const a = 1;\nexport default a;\n", &["a"]),
        ("const a = 1;\nexport default (a);\n", &[]),
        ("const a = 1;\nexport default a + 1;\n", &[]),
        ("class A {}\nexport = A;\n", &["A", "null \"export = A\""]),
        ("export default function f() {}\n", &["f"]),
        (
            "export default class {}\n",
            &["null \"export default class\""],
        ),
        // Every declaration of the name, an import too.
        (
            "function f(a: 1): void;\nfunction f(a: any) {}\nexport { f };\n",
            &["f", "f", "f"],
        ),
        (
            "interface A {}\nconst A = 1;\nexport { A };\n",
            &["A", "A", "A"],
        ),
        ("import { a, b } from \"m\";\nexport { a };\n", &["a", "a"]),
        (
            "import * as n from \"m\";\nimport d, { x as y } from \"m\";\nimport q = require(\"m\");\nexport { n, d, y, q as r };\n",
            &["n", "d", "y", "q", "n", "d", "y", "r"],
        ),
        // A re-export names what another file declares, not what this does.
        ("const a = 1;\nexport { a } from \"m\";\n", &["a"]),
        (
            "const a = 1;\nexport { x as a } from \"m\";\nexport * as n from \"m\";\n",
            &["a"],
        ),
        // Only names of the scope that the export is in.
        (
            "const a = 1;\nfunction f() { const a = 2; }\nexport { a };\n",
            &["a", "a"],
        ),
        (
            "function f() { var a = 2; }\n{ var a = 1; }\nexport { a };\n",
            &["a", "a"],
        ),
        (
            "namespace N { export const a = 1; const b = 2; }\nconst b = 3;\n",
            &["N.a"],
        ),
        (
            "declare module \"m\" { const a: 1; const b: 2; export { a }; }\n",
            &["m.a", "m.a"],
        ),
        // Neither is an export of the language.
        ("exports.a = 1;\nmodule.exports = { b: 1 };\n", &[]),
    ] {
        assert_eq!(exported(source), expected, "{source}");
    }
}

/// `module` is the exact name, which distinct modules never share.
#[test]
fn a_module_is_named_exactly() {
    let shown = all(concat!(
        "import { a } from 'it\\'s \"q\"';\n",
        "import { b } from \"tab\\tline\\u2028\";\n",
        "import { c } from \"half\\ud800\";\n",
        "import { d } from '\"half\\\\uD800\"';\n",
        "import { e } from \"back\\\\slash\";\n",
        "import f = require(\"r\");\n",
        "import g = N.x;\n",
        "export { h } from \"\\u{1F600}\";\n",
        "export { a };\n",
    ));
    assert_eq!(
        each(&shown, "module"),
        [
            json!("it's \"q\""),
            json!("tab\tline\u{2028}"),
            // Text cannot hold it, so its literal stands for it, as one
            // stands for the module of that very name.
            json!("\"half\\uD800\""),
            json!("\"\\\"half\\\\uD800\\\"\""),
            json!("back\\slash"),
            json!("r"),
            Value::Null,
            json!("😀"),
            Value::Null,
        ]
    );
}

/// Names that no other declaration shares, that several do, that no operand
/// can spell, and files whose names look like one.
const NAMES: &str = r#"import def, { x as y, type Z, "a string" as named } from "./mod";
import * as ns from "zod";
import req = require("r");
export { x as b, c } from "./re";
const a = 1, q = 2;
export { a as b2, a as "ex port", q };
export class K { m() {} private f = 1; constructor(private readonly path: string) {} }
class E { run() {} get v() { return 1 } set v(x) {} "odd name" = 1; "a.b" = 2; #priv = 3 }
class Other { run() {} static { const inside = 1; } [Symbol.iterator]() {} 12 = 3 }
function over(a: string): void;
function over(a: any) {}
namespace N.M { export const inner = 1; }
namespace N { const inner = 2; }
declare module "ambient" { const d: 1; }
declare global { interface Window { w: 1 } }
items.map((x) => { const deep = 1; });
enum L { "1:2", ok, "a,b" }
const o = { "x-y": () => 1, ["comp"]: 2, "": 3, nested: { run: 1 }, 7: 1 };
const { one, two: [three] } = o;
const \u0061bc = 1, 𠮷 = 2, constructor = 3;
type T = { member: { below: string } };
it("does", () => { const local = 1; });
export default () => {};
"#;

/// Each selector selects the declaration of its row and nothing else, and is
/// the name where that does.
#[test]
fn a_selector_selects_the_declaration_of_its_row() {
    let files = [
        "a.ts",
        "with:colon.ts",
        "a.ts:3.ts",
        "-dash.ts",
        "sp ace 'q' \"d\".ts",
        "é.tsx",
        "types.d.ts",
    ];
    let one = "export const one = 1;\nfunction two(): void;\nfunction two(a?: 1) {}\n";
    let contents: Vec<(&str, &str)> = files
        .iter()
        .map(|&file| (file, if file == "a.ts" { NAMES } else { one }))
        .collect();
    let fixture = Fixture::new(&contents);
    let shown = rows(&tsparse(
        &fixture.root,
        &["--outline", "--all", "--jsonl", "."],
    ));
    let mut by_name = 0;
    for file in files {
        let of_file = |row: &&Value| {
            let named = row["file"].as_str().unwrap();
            named.strip_prefix("./").unwrap_or(named) == file
        };
        let of_file: Vec<&Value> = shown.iter().filter(of_file).collect();
        let selectors: Vec<&str> = of_file
            .iter()
            .map(|row| row["selector"].as_str().unwrap())
            .collect();
        let path = format!("./{file}");
        let document = tsparse(&fixture.root, &["--outline", "--all", "--json", &path]);
        let document: Value = serde_json::from_str(&written(&document, 0).0).unwrap();
        let entries = flat(&document["entries"]);
        assert_eq!(entries.len(), of_file.len(), "{file}");
        let answers = tsparse(
            &fixture.root,
            &[&["--show", "--json"], &selectors[..]].concat(),
        );
        let answers: Value = serde_json::from_str(&written(&answers, 0).0).unwrap();
        for (index, (row, entry)) in of_file.iter().zip(entries).enumerate() {
            let answer = &answers["results"][index];
            assert_eq!(answer["outcome"], "found", "{row}");
            for field in ["kind", "anchor", "range", "label"] {
                assert_eq!(answer["declaration"][field], entry[field], "{row}");
            }
            assert_eq!(row["end"], entry["range"]["end"]["line"], "{row}");
            let position = format!(
                "{}:{}:{}",
                row["file"].as_str().unwrap(),
                row["line"],
                row["column"]
            );
            if selectors[index] != position {
                by_name += 1;
                continue;
            }
            // A position is given only where the name is no selector.
            let Some(name) = entry["selector"].as_str() else {
                continue;
            };
            let named = format!("{}:{name}", row["file"].as_str().unwrap());
            let output = tsparse(&fixture.root, &["--show", "--json", &named]);
            let alone = serde_json::from_slice::<Value>(&output.stdout)
                .is_ok_and(|answer| answer["outcome"] == "found");
            assert!(!alone, "{named} selects it: {row}");
        }
    }
    assert!(by_name > 30, "{by_name}");
}

/// `--match` reads the text of a row, so that both forms print the same
/// declarations; an import that matches has all its names.
#[test]
fn a_match_keeps_the_rows_that_the_text_form_keeps() {
    let fixture = Fixture::new(&[(
        "a.ts",
        "import { one, two } from \"zod\";\nconst a = \"needle\";\nclass K { zodiac() {} }\n",
    )]);
    let run = |needle: &str| {
        let output = tsparse(
            &fixture.root,
            &["--outline", "--jsonl", "a.ts", "--match", needle],
        );
        each(&rows(&output), "name")
    };
    assert_eq!(run("ZOD"), [json!("one"), json!("two"), json!("K.zodiac")]);
    assert_eq!(run("two"), [json!("one"), json!("two")]);
    assert_eq!(run("needle|k.z"), [json!("a"), json!("K.zodiac")]);
    // The fields of JSON are not its text.
    for needle in ["selector", "exported", "\"kind\""] {
        let args = ["--outline", "--jsonl", "a.ts", "--match", needle];
        let (shown, said) = written(&tsparse(&fixture.root, &args), 1);
        assert_eq!(shown, "");
        assert!(said.starts_with("a.ts: no row contains "), "{said}");
    }
}

/// `--limit` counts the rows printed, the names of an import each, and the
/// notice is on stderr, with a command that prints them all. Rows of JSON
/// cannot say how many are hidden in them, so the notice says that too.
#[test]
fn a_cut_is_announced_as_for_text() {
    let fixture = Fixture::new(&[
        ("src/a.ts", "import { a, b, c } from \"m\";\nconst d = 1;\n"),
        ("src/b.ts", "class K { m() { const inner = 1; } }\n"),
    ]);
    let run = |args: &[&str]| {
        let args = [&["--outline", "--jsonl"], args].concat();
        let (shown, said) = written(&tsparse(&fixture.root, &args), 0);
        let names = each(&parsed(&shown), "name");
        let names: Vec<String> = names
            .iter()
            .map(|name| name.as_str().unwrap().to_owned())
            .collect();
        (names.join(" "), said)
    };
    assert_eq!(
        run(&["src/a.ts", "--limit", "2"]),
        (
            "a b".to_owned(),
            "src/a.ts: 4 rows, the first 2 shown; see all with: tsparse --outline --jsonl src/a.ts --limit all\n".to_owned()
        )
    );
    assert_eq!(
        run(&["src"]),
        (
            "a b c d K K.m".to_owned(),
            "src: 6 rows, not the 1 that --depth 2 hides; see all with: tsparse --outline --jsonl src --depth all\n".to_owned()
        )
    );
    assert_eq!(
        run(&["src", "--limit", "5"]),
        (
            "a b c d K".to_owned(),
            "src: 6 rows, the first 5 shown, not the 1 that --depth 2 hides; see all with: tsparse --outline --jsonl src --limit all --depth all\n".to_owned()
        )
    );
    // The levels that a request names are no surprise.
    assert_eq!(
        run(&["src", "--depth", "2"]),
        ("a b c d K K.m".to_owned(), String::new())
    );
    assert_eq!(
        run(&["src", "--all"]),
        ("a b c d K K.m K.m.inner".to_owned(), String::new())
    );
}

/// The command that shows the hidden levels lifts the limit too where all
/// levels together exceed it, and keeps one that they do not.
#[test]
fn the_command_for_every_level_shows_every_level() {
    // `shown` rows, and `inner` that the default depth hides.
    let source = |shown: usize, inner: usize| {
        let inner: String = (0..inner).map(|n| format!("const i{n} = 1;")).collect();
        let more: String = (1..shown - 1).map(|n| format!("const c{n} = 1;")).collect();
        format!("class K {{ m() {{ {inner} }} }}\n{more}")
    };
    for (limit, given) in [(200, None), (6, Some("6"))] {
        for (shown, hidden) in [
            (4, limit - 5),
            (4, limit - 4),
            (4, limit - 3),
            (limit - 1, 1),
            (limit, 1),
            (limit + 1, 1),
        ] {
            let fixture = Fixture::new(&[("a.ts", &source(shown, hidden))]);
            let run = |args: &[&str]| {
                let output = tsparse(&fixture.root, args);
                let (rows, said) = written(&output, 0);
                (parsed(&rows), said)
            };
            let mut args = vec!["--outline", "--jsonl", "a.ts"];
            args.extend(given.iter().flat_map(|limit| ["--limit", limit]));
            let (first, said) = run(&args);
            assert_eq!(first.len(), shown.min(limit));
            let lifted = shown + hidden > limit;
            let limit_of_command = match (given, lifted) {
                (_, true) => " --limit all",
                (Some(_), false) => " --limit 6",
                (None, false) => "",
            };
            let cut = match shown > limit {
                true => format!(", the first {limit} shown"),
                false => String::new(),
            };
            assert_eq!(
                said,
                format!(
                    "a.ts: {shown} rows{cut}, not the {hidden} that --depth 2 hides; see all with: tsparse --outline --jsonl a.ts{limit_of_command} --depth all\n"
                )
            );
            let (_, command) = said.trim_end().split_once("tsparse ").unwrap();
            let (again, said) = run(&command.split(' ').collect::<Vec<_>>());
            assert_eq!(said, "");
            assert_eq!(again.len(), shown + hidden);
            assert!(first.iter().all(|row| again.contains(row)));
        }
    }
}

/// A project names its files as its text does, and its service and this
/// process give the same rows.
#[test]
fn a_project_gives_the_same_rows() {
    let service = Service::modules(&[
        ("src/a.ts", "export const a = \"\\u2028\";\n"),
        (
            "src/b.ts",
            "import { a as c } from \"./a\";\nexport { c };\n",
        ),
        ("other.ts", "export const o = 1;\n"),
    ]);
    let args = ["--outline", "--all", "--jsonl", "src"];
    let of_project = rows(&service.both(&args));
    assert_eq!(of_project, rows(&tsparse(&service.fixture.root, &args)));
    assert_eq!(
        each(&of_project, "selector"),
        [
            json!("src/a.ts:a"),
            json!("src/b.ts:c"),
            json!("src/b.ts:2:10")
        ]
    );
    let below = service
        .command()
        .current_dir(service.fixture.path("src"))
        .args(["--outline", "--jsonl", ".", "../other.ts"])
        // This spelling has a service of its own, which nothing would stop.
        .args(["--project", "../tsconfig.json", "--direct"])
        .output()
        .unwrap();
    assert_eq!(
        each(&rows(&below), "file"),
        [
            json!("a.ts"),
            json!("b.ts"),
            json!("b.ts"),
            // What is outside the working directory has no relative name.
            json!(service.fixture.path("other.ts")),
        ]
    );
}

/// The rows are one form of an outline: no other operation has it, and what
/// would contradict it is refused.
#[test]
fn what_contradicts_the_rows_is_refused() {
    let fixture = Fixture::new(&[("a.ts", "const a = 1;\n")]);
    for (args, expected) in [
        (
            &["--outline", "--jsonl", "a.ts", "--literal-limit", "9"][..],
            "usage.flag_scope: --literal-limit applies to --outline only without --jsonl, whose rows are never shortened\n",
        ),
        (
            &["--outline", "--jsonl", "a.ts", "--pretty"],
            "usage.flag_scope: --pretty applies to --outline only with --json\n",
        ),
        (
            &["--show", "--jsonl", "a.ts"],
            "usage.flag_scope: --jsonl applies to: --outline, --references, --check\n",
        ),
        (
            &["--outline", "--jsonl"],
            "usage.operands: --outline requires a FILE or DIR\n",
        ),
    ] {
        let output = tsparse(&fixture.root, args);
        assert_eq!(written(&output, 2), (String::new(), expected.to_owned()));
    }
    // A request for a document has its failures as documents.
    let output = tsparse(&fixture.root, &["--outline", "--json", "--jsonl", "a.ts"]);
    let document: Value = serde_json::from_str(&written(&output, 2).0).unwrap();
    assert_eq!(document["error"]["code"], "usage.flag_scope");
    assert_eq!(
        document["error"]["message"],
        "--jsonl prints one row of JSON for each declaration, and --json one document of a FILE: give one of them"
    );
    // A failure of a request for rows is text, since stdout holds only rows.
    let output = tsparse(&fixture.root, &["--outline", "--jsonl", "gone.ts", "a.ts"]);
    let (shown, said) = written(&output, 2);
    assert_eq!(each(&parsed(&shown), "name"), [json!("a")]);
    assert!(said.starts_with("gone.ts: No such file"), "{said}");
}
