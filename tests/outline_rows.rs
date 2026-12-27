//! Outline rows (`docs/agent-reading-design.md`, "Output that survives a
//! pipe" and "3. Rows"): one complete line for each declaration, of one or
//! several files, which `--match` searches whole and a limit cuts with a
//! notice on stderr; and `--all` and `--match` of `--show`, which share
//! their meaning. Every case asserts what the command prints.
mod support;

use serde_json::Value;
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// What a command that exits with `code` writes: stdout and stderr.
fn written(output: &Output, code: i32) -> (String, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    (text(&output.stdout), text(&output.stderr))
}

/// The stdout of a command that succeeds and says nothing on stderr.
fn rows(output: &Output) -> String {
    let (rows, notice) = written(output, 0);
    assert_eq!(notice, "", "{output:?}");
    rows
}

/// The stderr of a command that exits with `code` and prints no result.
fn message(output: &Output, code: i32) -> String {
    let (rows, message) = written(output, code);
    assert_eq!(rows, "", "{output:?}");
    message
}

/// `--outline a.ts` of `source`, with `args`.
fn outline(source: &str, args: &[&str]) -> Output {
    let fixture = Fixture::new(&[("a.ts", source)]);
    tsparse(&fixture.root, &[&["--outline", "a.ts"], args].concat())
}

/// `count` functions `f0`, `f1`, …, one per line.
fn functions(count: usize) -> String {
    (0..count)
        .map(|index| format!("function f{index}() {{}}\n"))
        .collect()
}

/// `import { NAMES } from "./m";` of the names `n0`, `n1`, ….
fn import(count: usize) -> String {
    let names: Vec<String> = (0..count).map(|index| format!("n{index}")).collect();
    format!("import {{ {} }} from \"./m\";\n", names.join(", "))
}

/// Every form a declared name has in its signature, and every form a site
/// without a name has.
const NAMES: &str = r#"import def, { a as b, c } from "./m";
import * as ns from './n"s';
import Req = require("./other");
import Alias = ns.Inner;
import "side";
export { x, y as z } from "./r";
export { local };
export * from "./star";
export default function () {}
@dec({name: 1}) export abstract class Name<T extends Name<any>> {
  constructor(private readonly Name: string, public other = 1) {}
  static async *name(name: string): AsyncGenerator<string> {}
  get value() { return 1; }
  #priv = "a";
  "display-name" = 1;
  "my key" = 1;
  "a.b" = 1;
  [Symbol.iterator]() {}
  ["lit"]() {}
  16 = 3;
  static run() {}
  run() {}
}
namespace A.B.C { export const a = 1, n = a + 1; }
const { p, q: [r] } = obj;
const o = { "display-name": 1, m() {}, get g() { return 1; } };
declare module "react" { interface X { (a: string): void; new (): X; [k: string]: number; m(): void } }
declare module "./foo.js" { interface Props { a: string } }
declare global { var gg: number }
describe("x", () => { const y = 1; it("z", () => { function deep() {} }); });
module.exports = function () {};
function outer() { each(() => { const within = 1; each(() => {}); }); }
class Computed { [key]() { const held = 1; each(() => {}); } }
"#;

const NAMED_ROWS: &str = r#"1:8 import def, b, c from "./m"
2:13 import ns from "./n\"s"
3:8 import import Req = require("./other") from "./other"
4:8 import import Alias = ns.Inner
6:10 export x from "./r"
6:18 export z from "./r"
7:10 export local
9:1 function export default function ()
10:39 class @dec({name: 1}) export abstract class Name<T extends Name<any>>  14 lines
11:3 constructor constructor(private readonly Name: string, public other = 1) in Name
11:15 property private readonly Name.Name: string
11:46 property public Name.other = 1
12:17 method static async *Name.name(name: string): AsyncGenerator<string>
13:7 accessor get Name.value()
14:3 property Name.#priv = "a"
15:3 property Name.display-name = 1
16:3 property Name."my key" = 1
17:3 property Name."a.b" = 1
18:3 method Name.[Symbol.iterator]()
19:3 method Name.["lit"]()
20:3 property Name.16 = 3
21:10 method static Name.run()
22:3 method Name.run()
24:15 namespace namespace A.B.C
24:32 variable export const A.B.C.a = 1
24:39 variable export const A.B.C.n = a + 1
25:9 variable p
25:16 variable r
26:7 variable const o = { "display-name": 1, m() { … }, get g() { … } }
26:13 property o.display-name: 1
26:32 method o.m()
26:44 accessor get o.g()
27:16 module declare module "react"
27:36 interface interface react.X
27:40 signature (a: string): void in react.X
27:59 signature new (): X in react.X
27:70 signature [k: string]: number in react.X
27:91 method react.X.m(): void
28:16 module declare module "./foo.js"
28:39 interface interface "./foo.js".Props
28:47 property "./foo.js".Props.a: string
29:9 module declare global
29:22 variable var global.gg: number
30:15 function describe("x") callback
30:29 variable const y = 1
30:44 function it("z") callback in describe("x")
30:61 function function deep()
31:18 function exports
32:10 function function outer()
32:25 function each() callback in outer
32:39 variable const outer.within = 1
32:56 function each() callback in outer
33:7 class class Computed
33:18 method Computed.[key]()
33:34 variable const Computed.held = 1
33:49 function each() callback in Computed.[key]
"#;

/// The declared name stands qualified in its own signature, nothing else in
/// the signature changes, and an entry without a name says what it is in.
#[test]
fn a_row_is_its_place_its_kind_and_its_signature_with_the_qualified_name() {
    let output = outline(NAMES, &["--depth", "all"]);
    let shown = rows(&output);
    for (row, expected) in shown.lines().zip(NAMED_ROWS.lines()) {
        assert_eq!(row, expected);
    }
    assert_eq!(shown, NAMED_ROWS);
}

/// The entries of an outline document, in the order of the rows.
fn entries(document: &Value) -> Vec<Value> {
    let mut found = Vec::new();
    let mut open: Vec<Value> = vec![document["entries"].clone()];
    while let Some(level) = open.pop() {
        let Value::Array(level) = level else {
            unreachable!("{level}")
        };
        let mut level = level.into_iter();
        if let Some(mut entry) = level.next() {
            open.push(level.collect());
            open.push(entry["children"].take());
            entry.as_object_mut().unwrap().remove("children");
            found.push(entry);
        }
    }
    found
}

/// Each position selects its own row's declaration, in FILE and with `-H`.
/// The document keeps the anchor of every declaration, which is its name.
#[test]
fn every_row_begins_with_a_position_of_its_declaration() {
    let fixture = Fixture::new(&[("src/a.ts", NAMES)]);
    let run = |args: &[&str]| rows(&tsparse(&fixture.root, args));
    let shown = run(&["--outline", "src/a.ts", "-H", "--all"]);
    assert_eq!(shown.lines().count(), NAMED_ROWS.lines().count());
    let document = run(&["--outline", "src/a.ts", "--all", "--json"]);
    // An import declaration's names are entries of the document, one row.
    let mut entries: Vec<Value> = entries(&serde_json::from_str(&document).unwrap());
    entries.retain(|entry| !["b", "c"].contains(&entry["label"].as_str().unwrap()));
    assert_eq!(entries.len(), shown.lines().count());
    let mut moved = Vec::new();
    for ((row, bare), entry) in shown.lines().zip(NAMED_ROWS.lines()).zip(entries) {
        assert_eq!(row, format!("src/a.ts:{bare}"));
        let (place, _) = row.split_once(' ').unwrap();
        let found: Value = serde_json::from_str(&run(&["--show", place, "--json"])).unwrap();
        assert_eq!(found["declaration"], entry, "{row}");
        let anchor = &entry["anchor"];
        let anchor = format!("src/a.ts:{}:{}", anchor["line"], anchor["column"]);
        if place != anchor {
            moved.push(format!("{} {anchor}", entry["label"].as_str().unwrap()));
        }
    }
    assert_eq!(
        moved,
        [
            "Name src/a.ts:11:32",
            "other src/a.ts:11:53",
            "A.B.C src/a.ts:24:11"
        ]
    );
}

/// Declarations of every kind, each on lines of its own, and uses that tell
/// apart the symbols a position could find.
const PLACES: &str = r#"import { outside as inside } from "./b";
declare function dec(first?: unknown): any;
export class Box<T> {
  #secret = 1;
  "my key" = 2;
  16 = 3;
  ["lit"] = 4;
  constructor(
    public readonly id: number,
    private name?: string,
    plain = 1,
    @dec() protected readonly size = 2,
    readonly fixed: string = "",
  ) {
    id; name; plain; size; fixed;
  }
  static run() { return 1; }
  run() {
    this.id;
    this.name;
    this.size;
    this.fixed;
    this.#secret;
  }
  get area() { return 1; }
}
class Small extends Box<number> {
  constructor(
    override readonly id: number,
  ) {
    super(id);
  }
}
namespace Foo.Bar.Baz {
  export const x = 1;
}
namespace Foo.Other {
  export const y = 1;
}
namespace One {
  export const z = 1;
}
declare module "./b" {
  export const jsx: number;
}
enum Color {
  Red,
  "dark blue",
}
interface Shape {
  side: number;
  grow(by: number): void;
  (call: string): void;
}
type Alias = Shape;
const {
  p,
  q: { r },
} = { p: 1, q: { r: 2 } };
dec(() => {
  const held = 1;
  held;
});
declare const box: Box<string>;
box.id;
box.run();
Box.run();
box["my key"];
box.lit;
Foo.Bar.Baz.x;
Foo.Other.y;
export { inside as again };
"#;

/// A row's position finds in every operation what the row names. The
/// operations that ask about a line search what its declaration is named
/// (`docs/navigation.md`, "A line"), so the two answers are one.
#[test]
fn every_position_finds_what_its_row_names_in_a_project() {
    let service = Service::new(&[
        ("src/a.ts", PLACES),
        ("src/b.ts", "export const outside = 1;\n"),
    ]);
    let run = |args: &[&str]| {
        let output = service.run(args);
        (
            output.status.code().unwrap(),
            text(&output.stdout),
            text(&output.stderr),
        )
    };
    let shown = rows(&service.both(&["--outline", "-H", "src/a.ts", "--all"]));
    let (_, document, _) = run(&["--outline", "src/a.ts", "--all", "--json"]);
    let entries = entries(&serde_json::from_str(&document).unwrap());
    assert_eq!(shown.lines().count(), entries.len());
    // The lines on which the groups of a position's answer have a name.
    let lines = |document: &str| -> Vec<String> {
        let document: Value = serde_json::from_str(document).unwrap();
        let source: Vec<&str> = PLACES.lines().collect();
        let groups = document["groups"].as_array().unwrap().iter();
        let mut found: Vec<usize> = groups
            .flat_map(|group| group["occurrences"].as_array().unwrap())
            .filter(|occurrence| occurrence["location"]["file"] == "src/a.ts")
            .map(|found| found["location"]["start"]["line"].as_u64().unwrap() as usize)
            .collect();
        found.sort();
        found.dedup();
        let text = |line: usize| source[line - 1].trim().to_owned();
        found.into_iter().map(text).collect()
    };
    let mut uses = std::collections::BTreeMap::new();
    for (row, entry) in shown.lines().zip(entries) {
        let (place, rest) = row.split_once(' ').unwrap();
        let line = place.rsplit_once(':').unwrap().0;
        let (_, found, _) = run(&["--show", place, "--json"]);
        let found: Value = serde_json::from_str(&found).unwrap();
        assert_eq!(found["declaration"], entry, "{row}");
        let references = |selector: &str| run(&["--references", selector, "--json"]);
        let groups =
            |document: &str| serde_json::from_str::<Value>(document).unwrap()["groups"].take();
        let (code, at, _) = references(place);
        // A callback is skipped for the declaration around it on a line, and
        // no name can be asked about for one, a constructor, or a module that
        // a string names.
        let nameless = [" in ", " callback", "declare module \""];
        let named = !nameless.iter().any(|part| rest.contains(part));
        assert_eq!(code, i32::from(!named), "{row}: {at}");
        if !named {
            let miss: Value = serde_json::from_str(&at).unwrap();
            assert_eq!(miss["outcome"], "not_found", "{row}");
            continue;
        }
        let (code, by_line, _) = references(line);
        assert_eq!(code, 0, "{row}: {by_line}");
        assert_eq!(groups(&at), groups(&by_line), "{row}");
        uses.insert(
            rest.split_once("  ").map_or(rest, |(row, _)| row),
            lines(&at),
        );
        let types = |selector: &str| run(&["--type", selector]);
        let (code, by_line, said) = types(line);
        let anchor = &entry["anchor"];
        let anchor = format!("{}:{}", anchor["line"], anchor["column"]);
        if code == 0 {
            // The answer names the declaration.
            assert!(
                by_line.contains(&format!("src/a.ts:{anchor}\n")),
                "{by_line}"
            );
            assert_eq!(types(place), (code, by_line, said), "{row}");
            // Another operation that asks what a position selects.
            let named = format!("src/a.ts:{anchor}");
            if entry["kind"] == "property" && place != named {
                let sources = |at: &str| run(&["--value-flow", "--sources", "--at", at]);
                let (code, found, _) = sources(place);
                assert!(
                    found.starts_with("value-flow sources of "),
                    "{row}: {found}"
                );
                let (named_code, named, _) = sources(&named);
                assert_eq!((code, found), (named_code, named), "{row}");
            }
        } else {
            // A namespace has no type, wherever it is asked about.
            assert!(
                rest.starts_with("namespace") || rest.starts_with("module"),
                "{row}: {said}"
            );
            assert_eq!(types(place).0, code, "{row}");
        }
    }
    let parameters = "id; name; plain; size; fixed;";
    for (row, expected) in [
        (
            "property private Box.name?: string",
            &["private name?: string,", parameters, "this.name;"][..],
        ),
        (
            "property @dec() protected readonly Box.size = 2",
            &[
                "@dec() protected readonly size = 2,",
                parameters,
                "this.size;",
            ],
        ),
        (
            "property readonly Box.fixed: string = \"\"",
            &["readonly fixed: string = \"\",", parameters, "this.fixed;"],
        ),
        (
            "namespace namespace Foo.Bar.Baz",
            &["namespace Foo.Bar.Baz {", "Foo.Bar.Baz.x;"],
        ),
        (
            "namespace namespace Foo.Other",
            &["namespace Foo.Other {", "Foo.Other.y;"],
        ),
        // Its position is the bracket.
        (
            "property Box.[\"lit\"] = 4",
            &["[\"lit\"] = 4;", "box.lit;"],
        ),
        (
            "method static Box.run()",
            &["static run() { return 1; }", "Box.run();"],
        ),
        ("method Box.run()", &["run() {", "box.run();"]),
    ] {
        assert_eq!(uses[row], expected, "{row}");
    }
    // Both members that a use of either may mean.
    for row in [
        "property public readonly Box.id: number",
        "property override readonly Small.id: number",
    ] {
        for line in ["this.id;", "box.id;"] {
            assert!(uses[row].iter().any(|found| found == line), "{row}");
        }
    }
}

/// A row says how many lines its declaration spans and how many rows the
/// depth hides in it, an import declaration being one.
#[test]
fn a_row_counts_its_lines_and_what_the_depth_hides_in_it() {
    let source = "\
export class Store {
  read() {
    const first = 1;
    each(() => {
      const second = 2;
    });
  }
  size = 0;
}
declare module \"m\" {
  import { a, b } from \"n\";
  const c: number;
}
const one = () => { const inner = 1; };
import {
  long,
} from \"./long\";
";
    for (args, expected) in [
        (
            &[][..],
            "\
1:14 class export class Store  9 lines
2:3 method Store.read()  6 lines, 3 more inside
8:3 property Store.size = 0
10:16 module declare module \"m\"  4 lines
11:12 import m.a, m.b from \"n\"
12:9 variable const m.c: number
14:7 variable const one = () => { … }
14:27 variable const one.inner = 1
16:3 import long from \"./long\"
",
        ),
        (
            &["--depth", "1"],
            "\
1:14 class export class Store  9 lines, 5 more inside
10:16 module declare module \"m\"  4 lines, 2 more inside
14:7 variable const one = () => { … }  1 more inside
16:3 import long from \"./long\"
",
        ),
    ] {
        assert_eq!(rows(&outline(source, args)), expected, "{args:?}");
    }
}

/// Text that would break a row, wherever it may stand, leaves it one line.
#[test]
fn a_row_is_one_line() {
    let source = "const tab = 'a\tb', feed = 'a\u{c}\u{1b}b\u{85}c';\nclass K { [`a\nb`]() {} [/* c */ 'x'\n  + 'y']() {} }\ndescribe(`a\n\u{c}b`, () => {});\n";
    let shown = rows(&outline(source, &["--all"]));
    assert_eq!(
        shown,
        "\
1:7 variable const tab = 'a\tb'
1:20 variable const feed = 'a\\u000C\\u001Bb\\u0085c'
2:7 class class K  3 lines
2:11 method K.[…]()  2 lines
3:10 method K.[ 'x' + 'y']()  2 lines
6:6 function describe(`a\\u000Cb`) callback
"
    );
    assert_eq!(shown.lines().count(), shown.matches('\n').count());
}

/// Several files are answered in the order given, each row under its file.
/// One that fails hides no other, and the exit code is the highest.
#[test]
fn several_files_are_answered_in_order_whatever_becomes_of_each() {
    let files = [
        ("src/a.ts", "export const a = 1;\n"),
        ("src/b.ts", "export const b = 1;\n"),
        ("src/broken.ts", "const = 1;\n"),
    ];
    let fixture = Fixture::new(&files);
    let run = |files: &[&str]| tsparse(&fixture.root, &[&["--outline"], files].concat());
    let (a, b) = (
        "src/a.ts:1:14 variable export const a = 1\n",
        "src/b.ts:1:14 variable export const b = 1\n",
    );
    assert_eq!(rows(&run(&["src/b.ts", "src/a.ts"])), format!("{b}{a}"));
    assert_eq!(rows(&run(&["src/a.ts", "src/a.ts"])), format!("{a}{a}"));
    let broken = message(&run(&["src/broken.ts"]), 1);
    assert!(broken.starts_with("src/broken.ts:1:7: "), "{broken}");
    let gone = message(&run(&["src/gone.ts"]), 2);
    assert!(gone.starts_with("src/gone.ts: "), "{gone}");
    for (files, code, shown, said) in [
        (
            &["src/broken.ts", "src/b.ts", "src/a.ts"][..],
            1,
            format!("{b}{a}"),
            broken.clone(),
        ),
        (
            &["src/a.ts", "src/gone.ts", "src/broken.ts", "src/b.ts"],
            2,
            format!("{a}{b}"),
            format!("{gone}{broken}"),
        ),
        (
            &["src/gone.ts", "src/broken.ts"],
            2,
            String::new(),
            format!("{gone}{broken}"),
        ),
    ] {
        assert_eq!(written(&run(files), code), (shown, said), "{files:?}");
    }
    // Without a row to write, the file that -o names is left as it is.
    std::fs::write(fixture.path("out.txt"), "kept").unwrap();
    let output = run(&["src/gone.ts", "src/broken.ts", "-o", "out.txt"]);
    assert_eq!(message(&output, 2), format!("{gone}{broken}"));
    let read = || std::fs::read_to_string(fixture.path("out.txt")).unwrap();
    assert_eq!(read(), "kept");
    let output = run(&["src/gone.ts", "src/b.ts", "-o", "out.txt"]);
    assert_eq!(message(&output, 2), gone);
    assert_eq!(read(), b);
}

/// A project answers all its files from one state, through its service as
/// directly, and one it does not have hides no other.
#[test]
fn a_project_answers_several_files_at_once() {
    let service = Service::new(&[
        ("src/a.ts", "export const a = 1;\n"),
        ("src/b.ts", "export class B {\n  run() {}\n}\n"),
    ]);
    let output = service.both(&["--outline", "src/b.ts", "src/a.ts", "--depth", "1"]);
    let b = "src/b.ts:1:14 class export class B  3 lines, 1 more inside\n";
    let a = "src/a.ts:1:14 variable export const a = 1\n";
    assert_eq!(rows(&output), format!("{b}{a}"));
    assert_eq!(rows(&service.both(&["--outline", "-H", "src/a.ts"])), a);
    let output = service.both(&["--outline", "src/gone.ts", "src/a.ts"]);
    let (shown, said) = written(&output, 2);
    assert_eq!(shown, a);
    assert!(said.contains("src/gone.ts"), "{said}");
    // A project that does not load answers no file, and says so once.
    std::fs::write(service.fixture.path("src/b.ts"), "const = 1;\n").unwrap();
    let said = message(&service.both(&["--outline", "src/a.ts", "src/b.ts"]), 1);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.starts_with("src/b.ts:1:7: "), "{said}");
}

/// A cut leaves stdout to the rows, whichever limit makes it, and says on
/// stderr how many there are and what prints all of them.
#[test]
fn a_cut_is_announced_on_stderr() {
    for (count, limit, cut) in [
        (4, "5", false),
        (5, "5", false),
        (6, "5", true),
        (199, "", false),
        (200, "", false),
        (201, "", true),
        (201, "all", false),
    ] {
        let fixture = Fixture::new(&[("a.ts", &functions(count))]);
        let run = |args: &[&str]| tsparse(&fixture.root, &[&["--outline", "a.ts"], args].concat());
        let all = rows(&run(&["--all"]));
        assert_eq!(all.lines().count(), count);
        let args = match limit {
            "" => vec![],
            limit => vec!["--limit", limit],
        };
        let output = run(&args);
        if !cut {
            assert_eq!(rows(&output), all, "{count} {limit}");
            continue;
        }
        let kept = if limit.is_empty() { 200 } else { 5 };
        let first: String = all.split_inclusive('\n').take(kept).collect();
        let command = "tsparse --outline a.ts --limit all";
        let notice =
            format!("a.ts: {count} rows, the first {kept} shown; see all with: {command}\n");
        assert_eq!(written(&output, 0), (first, notice));
        let args: Vec<&str> = command.split(' ').skip(1).collect();
        assert_eq!(rows(&tsparse(&fixture.root, &args)), all);
    }
}

/// With `-o` the file holds the rows alone. It lifts the default limit, and
/// a cut that the request asks for is announced as without it.
#[test]
fn a_file_of_rows_holds_no_notice() {
    let fixture = Fixture::new(&[("a.ts", &functions(201))]);
    let run = |args: &[&str]| {
        let output = tsparse(
            &fixture.root,
            &[&["--outline", "a.ts", "-o", "out.txt"], args].concat(),
        );
        let (shown, notice) = written(&output, 0);
        assert_eq!(shown, "");
        let kept = std::fs::read_to_string(fixture.path("out.txt")).unwrap();
        (kept.lines().count(), notice)
    };
    assert_eq!(run(&[]), (201, String::new()));
    let notice = "a.ts: 201 rows, the first 2 shown; see all with: tsparse --outline a.ts -o out.txt --limit all\n";
    assert_eq!(run(&["--limit", "2"]), (2, notice.to_owned()));
}

/// `--limit` counts each file's rows, and each cut has its command.
#[test]
fn each_file_has_its_own_limit() {
    let fixture = Fixture::new(&[
        ("a.ts", &functions(3)),
        ("b.ts", &functions(1)),
        ("c.ts", &functions(4)),
    ]);
    let args = ["--outline", "a.ts", "b.ts", "c.ts", "--limit", "2"];
    let (shown, notice) = written(&tsparse(&fixture.root, &args), 0);
    assert_eq!(
        shown,
        "\
a.ts:1:10 function function f0()
a.ts:2:10 function function f1()
b.ts:1:10 function function f0()
c.ts:1:10 function function f0()
c.ts:2:10 function function f1()
"
    );
    assert_eq!(
        notice,
        "\
a.ts: 3 rows, the first 2 shown; see all with: tsparse --outline a.ts --limit all -H
c.ts: 4 rows, the first 2 shown; see all with: tsparse --outline c.ts --limit all -H
"
    );
}

/// What a command prints that a shell runs as printed, from `directory`:
/// its stdout, or the file that its `-o` names, and its stderr.
fn follow(directory: &Path, command: &str) -> (String, String) {
    followed_by(Command::new("sh"), directory, command)
}

/// `follow` through `shell`, whose environment the command has.
fn followed_by(mut shell: Command, directory: &Path, command: &str) -> (String, String) {
    let bin = Path::new(env!("CARGO_BIN_EXE_tsparse")).parent().unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let _ = std::fs::remove_file(directory.join("out.txt"));
    let output = shell
        .args(["-c", command])
        .env("PATH", path)
        .current_dir(directory)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let (shown, notice) = written(&output, 0);
    match command.contains("-o out.txt") {
        true => {
            assert_eq!(shown, "", "{command}");
            let shown = std::fs::read_to_string(directory.join("out.txt")).unwrap();
            (shown, notice)
        }
        false => (shown, notice),
    }
}

/// The command of a notice shows what the notice says is missing, and loses
/// nothing the answer had: not a row, nor a part of one that the request's
/// `-o` or `--all` showed whole.
#[test]
fn the_command_of_a_notice_loses_nothing() {
    let long = "y".repeat(130);
    let many: String = (0..200)
        .map(|index| format!("const c{index} = {index};\n"))
        .collect();
    let files = [
        // Rows past the default, the last with a literal.
        ("many.ts", many + "const note = 'longer';\n"),
        // Every reason to cut, in levels of their own too.
        (
            "all.ts",
            format!(
                "{}const first = '{long}', next = 'longer';\nclass A {{\n  b = '{long}';\n  c = 1;\n}}\n",
                import(9)
            ),
        ),
        ("one.ts", "const one = 1;\n".to_owned()),
        ("a b.ts", import(10) + "const x = 'longer';\n"),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(name, text)| (*name, &**text)).collect();
    let fixture = Fixture::new(&files);
    let root = &fixture.root;
    let requests = [
        // Rows, literals and names, alone and together.
        "--outline many.ts",
        "--outline many.ts --limit 3",
        "--outline many.ts --literal-limit 2",
        "--outline all.ts",
        "--outline all.ts --limit 1",
        "--outline all.ts --limit 2",
        "--outline all.ts --limit 4 --literal-limit 3",
        "--outline all.ts --depth 1 --limit 2",
        "--outline all.ts --match 'n8|first' --limit 1",
        "--outline all.ts --match longer --literal-limit 2 -H",
        // What `--all` shows whole beside a narrower flag.
        "--outline all.ts --all --limit 1",
        "--outline all.ts --all --literal-limit 4",
        "--outline all.ts --depth 1 --all --limit 2 --literal-limit 4",
        // Of several files, each with its own command.
        "--outline many.ts one.ts",
        "--outline many.ts one.ts --literal-limit 2",
        "--outline all.ts 'a b.ts' many.ts",
        "--outline all.ts 'a b.ts' many.ts --limit 2",
        "--outline all.ts 'a b.ts' many.ts --limit 2 --all",
        "--outline all.ts 'a b.ts' --match 'N8|longer' --limit 1 --literal-limit 3",
        // A whole file, alone and among others.
        "--show many.ts",
        "--show many.ts --limit 3",
        "--show all.ts",
        "--show all.ts --limit 1",
        "--show all.ts --limit 2",
        "--show --all all.ts --limit 1",
        "--show --all all.ts --limit 2",
        "--show many.ts all.ts one.ts:one",
        "--show all.ts 'a b.ts' one.ts:one --limit 1",
        "--show --all all.ts 'a b.ts' --limit 1",
    ];
    // The rows of `file` in what a command prints, by their positions, and
    // whether they name it.
    let rows_of = |shown: &str, file: &str| -> (bool, Vec<(String, String)>) {
        let prefix = format!("{file}:");
        let several = shown.lines().any(|line| line.starts_with(&prefix));
        let prefix = if several { &*prefix } else { "" };
        let found = shown.lines().filter_map(|line| {
            let (place, _) = line.strip_prefix(prefix)?.split_once(' ')?;
            let (at, column) = place.split_once(':')?;
            (at.parse::<usize>().is_ok() && column.parse::<usize>().is_ok())
                .then(|| (place.to_owned(), line.to_owned()))
        });
        (several, found.collect())
    };
    let mut followed = 0;
    for request in requests {
        for output in ["", " -o out.txt"] {
            let command = format!("tsparse {request}{output}");
            let (shown, said) = follow(root, &command);
            // Among several selections a notice is in its file's section.
            for notice in said.lines().chain(shown.lines()) {
                let Some((file, rest)) = notice.split_once(".ts: ") else {
                    continue;
                };
                let file = format!("{file}.ts");
                let (_, retry) = rest.split_once(" with: ").unwrap();
                followed += 1;
                let context = format!("{command}\n{notice}");
                let (_, before) = rows_of(&shown, &file);
                let (named, again) = rows_of(&follow(root, retry).0, &file);
                // The rows as nothing shortens them, of the same request.
                let depth = match request.contains("--depth 1") || request.contains("--show") {
                    true => "1",
                    false if request.contains("--match") => "all",
                    false => "2",
                };
                let prefix = if named { "-H" } else { "" };
                let whole = format!("tsparse --outline '{file}' --all --depth {depth} {prefix}");
                let (_, whole) = rows_of(&follow(root, &whole).0, &file);
                // Each row of the answer is there, and whole.
                assert!(!before.is_empty(), "{context}");
                for (place, _) in &before {
                    let find = |rows: &[(String, String)]| {
                        rows.iter().find(|row| row.0 == *place).cloned()
                    };
                    assert_ne!(find(&whole), None, "{context}");
                    assert_eq!(find(&again), find(&whole), "{context}");
                }
                // And as many rows as the notice says there are.
                let (count, more) = rest.split_once(" row").unwrap();
                let counted = match more.contains(", the first ") {
                    true => count.parse().unwrap(),
                    false => before.len(),
                };
                assert_eq!(again.len(), counted, "{context}\n{again:#?}");
            }
        }
    }
    assert!(followed > 60, "{followed}");
}

/// Every command that a notice prints runs, and prints every row that the
/// answer had and all that the notice counts, whatever the request combined.
#[test]
fn every_command_of_a_notice_runs_and_shows_all_it_counts() {
    let long = "y".repeat(130);
    let a = format!(
        "{}const text = '{long}';\nclass K {{\n  m() {{\n    const inner = 1;\n    const other = 2;\n  }}\n}}\n",
        import(9)
    );
    let exports: String = (0..9)
        .map(|index| format!("export const n{index} = {index};\n"))
        .collect();
    // A printed command leaves `--direct` out, so it starts a service.
    let service = Service::of(Fixture::new(&[
        ("src/a.ts", &*a),
        (
            "src/b.ts",
            "class L { p = { q() { const deep = 'n8'; } }; }\n",
        ),
        ("src/m.ts", &*exports),
        ("src/n8.ts", "const n8 = 1;\nconst b = 2;\nconst c = 3;\n"),
        (
            "tsconfig.json",
            r#"{"compilerOptions": {"noLib": true}, "include": ["src"]}"#,
        ),
    ]));
    let follow = |command: &str| {
        let mut shell = Command::new("sh");
        shell.env("TSPARSE_SERVICE_DIR", &service.runtime);
        followed_by(shell, &service.fixture.root, command)
    };
    let mut requests = vec!["tsparse --outline".to_owned()];
    for choices in [
        &["", " --jsonl"][..],
        &[" src/a.ts", " src/a.ts src/b.ts", " src", " src src/n8.ts"],
        &["", " -H"],
        &[
            "",
            " --limit 2",
            " --limit 2 --depth all",
            " --limit 4 --depth 1",
            " --limit 3 --all",
            " --limit 1 --match 'n8|k'",
            " --literal-limit 3",
        ],
        &["", " -o out.txt"],
        &["", " --project tsconfig.json --direct"],
    ] {
        requests = requests
            .iter()
            .flat_map(|request| {
                choices
                    .iter()
                    .map(move |choice| format!("{request}{choice}"))
            })
            .filter(|request| !(request.contains("--jsonl") && request.contains("--literal-limit")))
            .collect();
    }
    // What tells a row from the others: its whole JSON, or its position.
    let row = |line: &str| line.split(' ').next().unwrap().to_owned();
    let json = |line: &str| serde_json::from_str::<Value>(line).unwrap();
    let mut followed = 0;
    for request in requests {
        let jsonl = request.contains("--jsonl");
        let (shown, said) = follow(&request);
        for notice in said.lines() {
            let context = format!("{request}\n{notice}");
            let (name, rest) = notice.split_once(": ").unwrap();
            let (what, command) = rest.split_once(" with: ").expect(&context);
            let (again, _) = follow(command);
            followed += 1;
            // Among the rows of several operands, those of the one it names.
            let named = |line: &&str| {
                let file = match jsonl {
                    true => json(line)["file"].as_str().unwrap().to_owned(),
                    false => match line.split_once(".ts:") {
                        Some((file, _)) if file.starts_with("src/") => format!("{file}.ts"),
                        // A single file, whose rows do not name it.
                        _ => return true,
                    },
                };
                file == name || file.starts_with(&format!("{name}/"))
            };
            let key = |line: &str| match jsonl {
                true => json(line).to_string(),
                false => row(line),
            };
            let before: Vec<String> = shown.lines().filter(named).map(key).collect();
            let again: Vec<String> = again.lines().map(key).collect();
            assert!(!before.is_empty(), "{context}");
            for row in &before {
                assert!(again.contains(row), "{context}\n{row}");
            }
            // `N rows, the first K shown, not the M that …` promises N + M.
            let number = |text: &str| text.split(' ').next().unwrap().parse::<usize>().unwrap();
            let hidden = what
                .split_once("not the ")
                .map_or(0, |(_, hidden)| number(hidden));
            if what.contains(" shown") || hidden > 0 {
                assert_eq!(again.len(), number(what) + hidden, "{context}");
            }
        }
    }
    assert!(followed > 250, "{followed}");
}

/// The command of a cut document keeps what its answer had in the same way.
#[test]
fn the_command_of_a_cut_document_loses_nothing() {
    let long = "y".repeat(130);
    let source = format!("const a = '{long}';\nconst b = 1;\nconst c = '{long}';\n");
    let fixture = Fixture::new(&[("a.ts", &source), ("b.ts", "const d = 1;\n")]);
    let signature = format!("const a = '{long}'");
    for args in [
        &["--outline", "a.ts", "--all", "--limit", "1"][..],
        &["--outline", "a.ts", "--limit", "1", "-o", "out.txt"],
        &["--show", "a.ts", "--all", "--limit", "1"],
        &["--show", "a.ts", "--limit", "1", "-o", "out.txt"],
        &["--show", "a.ts", "b.ts", "--all", "--limit", "1"],
        &["--show", "a.ts", "b.ts", "--limit", "1", "-o", "out.txt"],
    ] {
        let read = |args: &[&str]| -> Value {
            let shown = rows(&tsparse(&fixture.root, args));
            let shown = match args.contains(&"-o") {
                true => std::fs::read_to_string(fixture.path("out.txt")).unwrap(),
                false => shown,
            };
            let document: Value = serde_json::from_str(&shown).unwrap();
            match document.get("results") {
                Some(results) => results[0].clone(),
                None => document,
            }
        };
        let first = read(&[args, &["--json"]].concat());
        assert_eq!(first["entries"][0]["signature"], signature, "{args:?}");
        let next = first["display"]["next"]["argv"].as_array().unwrap();
        let next: Vec<&str> = next
            .iter()
            .skip(1)
            .map(|arg| arg.as_str().unwrap())
            .collect();
        let again = read(&next);
        assert_eq!(again["entries"].as_array().unwrap().len(), 3, "{next:?}");
        assert_eq!(again["entries"][0], first["entries"][0], "{next:?}");
    }
}

/// What rows leave out is read before them where stdout and stderr are one
/// stream, as an agent's tool gives them.
#[test]
fn a_notice_comes_before_the_rows_in_one_stream() {
    let fixture = Fixture::new(&[
        ("a.ts", &functions(3)),
        ("b.ts", &functions(2)),
        ("broken.ts", "const = 1;\n"),
    ]);
    for (args, said) in [
        (&["--outline", "a.ts", "--limit", "1"][..], 1),
        (&["--outline", "a.ts", "--match", "f", "--limit", "1"], 1),
        (&["--outline", "a.ts", "b.ts", "--limit", "1"], 2),
        (&["--outline", "a.ts", "broken.ts", "gone.ts", "b.ts"], 2),
        (&["--outline", "b.ts", "a.ts", "--match", "f2"], 1),
        (&["--show", "a.ts", "--limit", "1"], 2),
    ] {
        let output = Command::new("sh")
            .args(["-c", "exec \"$0\" \"$@\" 2>&1"])
            .arg(env!("CARGO_BIN_EXE_tsparse"))
            .args(args)
            .current_dir(&fixture.root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let shown = text(&output.stdout);
        let row = |line: &&str| line.contains(" function function f");
        assert_eq!(
            shown.lines().take_while(|line| !row(line)).count(),
            said,
            "{shown}"
        );
        let rows = shown.lines().skip(said);
        assert!(rows.clone().count() > 0, "{shown}");
        assert!(rows.clone().all(|line| row(&line)), "{shown}");
    }
}

/// A signature ends after 160 characters, with `--all` too, and nothing
/// after its end is in the row or searched.
#[test]
fn a_match_reads_a_signature_to_its_end() {
    // `| Before` ends at the given character of the signature.
    let run = |end: usize, after: &str, args: &[&str]| {
        let filler = "x".repeat(end - "type A =  | Before".len());
        let source = format!("type A = {filler} | Before{after};\n");
        outline(&source, &[args, &["--all"]].concat())
    };
    for (end, after, before) in [
        (160, "", true),
        (160, " | After", true),
        (159, " | After", true),
        (161, "", false),
        (161, " | After", false),
    ] {
        let whole = rows(&run(end, after, &[]));
        assert_eq!(whole.contains("Before"), before, "{whole}");
        assert_eq!(
            whole.ends_with("…\n"),
            !before || !after.is_empty(),
            "{whole}"
        );
        let output = run(end, after, &["--match", "before"]);
        match before {
            true => assert_eq!(rows(&output), whole),
            false => assert_eq!(
                message(&output, 1),
                "a.ts: no row contains \"before\"; 1 row searched\n"
            ),
        }
        let output = run(end, after, &["--match", "After"]);
        assert_eq!(
            message(&output, 1),
            "a.ts: no row contains \"After\"; 1 row searched\n"
        );
    }
}

/// An import declaration is one row, of its first eight names and a count,
/// or of every name with `--all`. No limit of rows cuts inside it.
#[test]
fn an_import_declaration_is_one_row() {
    let names = |range: std::ops::Range<usize>| -> String {
        let names: Vec<String> = range.map(|index| format!("n{index}")).collect();
        names.join(", ")
    };
    for count in [1, 7, 8, 9, 30] {
        let fixture = Fixture::new(&[("a.ts", &(import(count) + "const x = 1;\n"))]);
        let run = |args: &[&str]| tsparse(&fixture.root, &[&["--outline", "a.ts"], args].concat());
        let whole = format!("1:10 import {} from \"./m\"\n", names(0..count));
        let x = "2:7 variable const x = 1\n";
        assert_eq!(rows(&run(&["--all"])), format!("{whole}{x}"));
        if count <= 8 {
            assert_eq!(rows(&run(&[])), format!("{whole}{x}"));
            continue;
        }
        let short = format!(
            "1:10 import {}, … {} more from \"./m\"\n",
            names(0..8),
            count - 8
        );
        let notice =
            "a.ts: 1 row shortened; see it whole with: tsparse --outline a.ts --depth 2 --all\n";
        assert_eq!(
            written(&run(&[]), 0),
            (format!("{short}{x}"), notice.into())
        );
        let notice = "a.ts: 2 rows, the first 1 shown, 1 of them shortened; see all with: tsparse --outline a.ts --limit all --depth 2 --all\n";
        assert_eq!(
            written(&run(&["--limit", "1"]), 0),
            (short.clone(), notice.into())
        );
        // Each name that matches is shown, and the others are counted.
        let last = count - 1;
        let notice = "a.ts: 1 row shortened; see it whole with: tsparse --outline a.ts --match 'N8|x' --all\n";
        let (shown, said) = written(&run(&["--match", "N8|x"]), 0);
        let rest = match count - 9 {
            0 => String::new(),
            more => format!(", … {more} more"),
        };
        assert_eq!(
            shown,
            format!("1:10 import {}{rest} from \"./m\"\n{x}", names(0..9))
        );
        assert_eq!(said, if count == 9 { "" } else { notice });
        // A match that reaches the module shows its text in one piece.
        let (shown, _) = written(&run(&["--match", &format!("n{last} FROM")]), 0);
        assert!(
            shown.ends_with(&format!("n{last} from \"./m\"\n")),
            "{shown}"
        );
        assert_eq!(shown.lines().count(), 1);
    }
}

/// `--match` reads the row that `--all` prints, in every level, and prints
/// the text that matched even where a limit would shorten it.
#[test]
fn a_match_reads_the_whole_row_and_shows_what_matched() {
    let long = "y".repeat(200);
    let source = format!(
        "class Store {{\n  read() {{\n    const Lease = '{long}NeedleA{long}';\n  }}\n}}\nconst other = '{long}needleb', more = 'needleb';\n"
    );
    let fixture = Fixture::new(&[("a.ts", &source)]);
    let run = |args: &[&str]| {
        tsparse(
            &fixture.root,
            &[&["--outline", "a.ts", "--literal-limit", "4"], args].concat(),
        )
    };
    // In a level the default hides, and across the dot of the name.
    let lease = "3:11 variable const Store.read.Lease = 'yyy…\n";
    let (shown, notice) = written(&run(&["--match", "READ.lease"]), 0);
    assert_eq!(shown, lease);
    assert_eq!(
        notice,
        "a.ts: 1 row shortened; see it whole with: tsparse --outline a.ts --literal-limit all --match READ.lease\n"
    );
    // Only in what a limit leaves out, of one literal or of several.
    let (shown, _) = written(&run(&["--match", "needlea|needleb"]), 0);
    assert_eq!(
        shown,
        "3:11 variable const Store.read.Lease = 'yyy…NeedleA…
6:7 variable const other = 'yyy…needleb…
6:226 variable const more = 'needleb…
"
    );
    // A level that `--depth` leaves out is not read.
    let output = run(&["--match", "lease", "--depth", "2"]);
    assert_eq!(
        message(&output, 1),
        "a.ts: no row contains \"lease\"; 4 rows searched, not the 1 that --depth 2 hides\n"
    );
    // The place, the kind and the count of lines are in the row.
    for (needle, count) in [("3:11 v", 1), ("METHOD", 1), ("  5 lines", 1), ("yy", 2)] {
        let (shown, _) = written(&run(&["--match", needle]), 0);
        assert_eq!(shown.lines().count(), count, "{needle}: {shown}");
    }
    // The file is not.
    assert_eq!(
        message(&run(&["--match", "a.ts", "-H"]), 1),
        "a.ts: no row contains \"a.ts\"; 5 rows searched\n"
    );
}

/// `|` stands between literals and `\|` for a bar, and nothing else is
/// special. An empty literal, which every row contains, is refused.
#[test]
fn a_match_is_one_or_more_literals() {
    let source = "\
const bar = 'a|b';
const slash = 'c\\\\';
const dots = '.*';
const kelvin = '\u{212a}elvin';
const sharp = '\u{1e9e}x';
const sigma = '\u{3c2}';
";
    let fixture = Fixture::new(&[("a.ts", source)]);
    let run = |needle: &str| tsparse(&fixture.root, &["--outline", "a.ts", "--match", needle]);
    for (needle, lines) in [
        (r"a\|b", &["1"][..]),
        (r"A\|B|\*", &["1"]),
        (r"A\|B|.*", &["1", "3"]),
        ("dots|slash", &["2", "3"]),
        // Every other backslash, the last one too, is itself.
        (r"c\", &["2"]),
        (r"c\\", &["2"]),
        (".*", &["3"]),
        // A letter of another length is the same letter in another case.
        ("KELVIN", &["4"]),
        ("'kelvin'", &["4"]),
        ("\u{212a}ELVIN'", &["4"]),
        ("\u{df}X'", &["5"]),
        ("\u{3a3}'", &["6"]),
    ] {
        let (shown, _) = written(&run(needle), 0);
        let found: Vec<&str> = shown
            .lines()
            .map(|row| row.split(':').next().unwrap())
            .collect();
        assert_eq!(found, lines, "{needle}");
    }
    for needle in ["", "|", "||", "a|", "|a", "a||b", "a\nb", "a|b\u{2028}"] {
        for args in [
            &["--outline", "a.ts", "--match", needle][..],
            &["--show", "a.ts:bar", "--match", needle],
        ] {
            assert_eq!(
                message(&tsparse(&fixture.root, args), 2),
                "usage.invalid_value: --match expects one or more nonempty single-line literals, separated by |; write \\| for a literal bar\n",
                "{args:?}"
            );
        }
    }
}

/// A row that a match keeps in a literal another limit left whole or cut
/// shows the matched text once, wherever the cut falls in it.
#[test]
fn a_cut_never_divides_what_matched() {
    let fixture = Fixture::new(&[("a.ts", "const a = 'abcdefgh';\n")]);
    for limit in 1..=12 {
        let limit = limit.to_string();
        for needle in ["a", "bcd", "DEFG", "h'", "= 'ab"] {
            let args = [
                "--outline",
                "a.ts",
                "--literal-limit",
                &limit,
                "--match",
                needle,
            ];
            let (shown, _) = written(&tsparse(&fixture.root, &args), 0);
            assert!(
                shown.to_lowercase().contains(&needle.to_lowercase()),
                "{limit} {needle}: {shown}"
            );
            assert!(!shown.contains("……"), "{limit} {needle}: {shown}");
        }
    }
}

/// Nothing that matches is said on stderr, with what was searched, and is
/// a failure of that file alone.
#[test]
fn a_match_without_rows_exits_1_and_says_so() {
    let fixture = Fixture::new(&[
        ("a.ts", &functions(300)),
        ("b.ts", "const lease = 1;\n"),
        ("empty.ts", ""),
    ]);
    let run = |args: &[&str]| tsparse(&fixture.root, &[&["--outline"], args].concat());
    assert_eq!(
        message(
            &run(&["a.ts", "--match", r#"Lease|"x\|y""#, "-o", "out.txt"]),
            1
        ),
        "a.ts: no row contains \"Lease\" or \"\\\"x|y\\\"\"; 300 rows searched\n"
    );
    assert!(!fixture.path("out.txt").exists());
    let (shown, said) = written(&run(&["a.ts", "b.ts", "empty.ts", "--match", "lease"]), 1);
    assert_eq!(shown, "b.ts:1:7 variable const lease = 1\n");
    assert_eq!(
        said,
        "a.ts: no row contains \"lease\"; 300 rows searched\nempty.ts: no row contains \"lease\"; 0 rows searched\n"
    );
    // The rows that match are counted, not those that were read.
    let (shown, said) = written(&run(&["a.ts", "--match", "f1", "--limit", "1"]), 0);
    assert_eq!(shown, "2:10 function function f1()\n");
    assert_eq!(
        said,
        "a.ts: 111 rows match, the first 1 shown; see all with: tsparse --outline a.ts --match f1 --limit all\n"
    );
}

/// A file without a row prints none, and says which declarations have none.
#[test]
fn a_file_without_rows_prints_nothing_on_stdout() {
    for source in ["", "export * from './a';\nimport './b';\n"] {
        assert_eq!(
            written(&outline(source, &[]), 0),
            (
                String::new(),
                "a.ts: no rows; export * and imports for side effects have none\n".into()
            )
        );
    }
}

/// `--all` is every level, row, literal and name, and a narrower flag wins
/// on whichever side of it it stands.
#[test]
fn all_is_everything_that_no_narrower_flag_bounds() {
    let long = "y".repeat(130);
    let source = format!(
        "{}class A {{\n  b() {{\n    const c = '{long}';\n  }}\n}}\n{}",
        import(9),
        functions(200)
    );
    let fixture = Fixture::new(&[("a.ts", &source)]);
    let run = |args: &[&str]| tsparse(&fixture.root, &[&["--outline", "a.ts"], args].concat());
    let all = rows(&run(&["--all"]));
    assert_eq!(all.lines().count(), 204);
    let mut lines = all.lines();
    let names = "n0, n1, n2, n3, n4, n5, n6, n7, n8";
    assert_eq!(
        lines.next(),
        Some(&*format!("1:10 import {names} from \"./m\""))
    );
    assert_eq!(lines.next(), Some("2:7 class class A  5 lines"));
    assert_eq!(lines.next(), Some("3:3 method A.b()  3 lines"));
    assert_eq!(
        lines.next(),
        Some(&*format!("4:11 variable const A.b.c = '{long}'"))
    );
    let either = |flag: &str, value: &str| {
        let after = run(&["--all", flag, value]);
        let (shown, said) = written(&after, 0);
        let before = written(&run(&[flag, value, "--all"]), 0);
        assert_eq!(shown, before.0);
        assert_eq!(said.is_empty(), before.1.is_empty());
        (shown, said)
    };
    let (shown, said) = either("--limit", "4");
    assert_eq!(shown.lines().collect::<Vec<_>>(), {
        all.lines().take(4).collect::<Vec<_>>()
    });
    assert_eq!(
        said,
        "a.ts: 204 rows, the first 4 shown; see all with: tsparse --outline a.ts --all --limit all\n"
    );
    let (shown, said) = either("--literal-limit", "3");
    assert_eq!(shown, all.replace(&format!("'{long}'"), "'yy…"));
    assert_eq!(
        said,
        "a.ts: 1 row shortened; see it whole with: tsparse --outline a.ts --all --literal-limit all\n"
    );
    let (shown, said) = either("--depth", "1");
    assert_eq!(said, "");
    assert_eq!(shown.lines().count(), 202);
    assert_eq!(
        shown.lines().nth(1),
        Some("2:7 class class A  5 lines, 2 more inside")
    );
    // The document takes it too.
    let whole: Value = serde_json::from_str(&rows(&run(&["--all", "--json"]))).unwrap();
    let flags = ["--depth", "all", "--limit", "all", "--literal-limit", "all"];
    let spelled = rows(&run(&[&flags[..], &["--json"]].concat()));
    assert_eq!(whole, serde_json::from_str::<Value>(&spelled).unwrap());
}

/// The document is of one file and holds every entry, so it takes neither
/// several nor a match.
#[test]
fn the_document_takes_one_file_and_no_match() {
    let fixture = Fixture::new(&[("a.ts", "const a = 1;\n"), ("b.ts", "")]);
    let run = |args: &[&str]| {
        let output = tsparse(&fixture.root, &[&["--outline", "--json"], args].concat());
        serde_json::from_str::<Value>(&rows_with(&output)).unwrap()
    };
    fn rows_with(output: &Output) -> String {
        assert_eq!(text(&output.stderr), "", "{output:?}");
        text(&output.stdout)
    }
    let refused = run(&["a.ts", "b.ts"]);
    assert_eq!(refused["error"]["code"], "usage.operands");
    assert_eq!(
        refused["error"]["message"],
        "--outline --json takes one FILE; --jsonl prints one row of JSON for each declaration of files and directories"
    );
    let refused = run(&["a.ts", "--match", "a"]);
    assert_eq!(refused["error"]["code"], "usage.flag_scope");
    assert_eq!(
        refused["error"]["message"],
        "--match applies to --outline only without --json; --jsonl takes it"
    );
    let document = run(&["a.ts"]);
    assert_eq!(document["entries"][0]["signature"], "const a = 1");
    assert_eq!(document["entries"][0]["selector"], "a");
}

/// `--show` prints a whole file as `--outline --depth 1` does, and among
/// several selections with its file before each row.
#[test]
fn show_prints_a_whole_file_as_outline_rows() {
    let source = "import { a } from \"./m\";\nexport class Store {\n  read() {}\n}\nconst x = 1;\n";
    let long = import(9);
    let fixture = Fixture::new(&[("a.ts", source), ("b.ts", &long)]);
    let run = |args: &[&str]| tsparse(&fixture.root, args);
    let bare = "\
1:10 import a from \"./m\"
2:14 class export class Store  3 lines, 1 more inside
5:7 variable const x = 1
";
    assert_eq!(
        rows(&run(&["--outline", "--depth", "1", "a.ts", "--all"])),
        bare
    );
    for args in [&["--show", "a.ts"][..], &["--show", "--all", "a.ts"]] {
        assert_eq!(
            written(&run(args), 0),
            (
                bare.into(),
                "read one with: tsparse --show a.ts:Store\n".into()
            )
        );
    }
    let shown = rows(&run(&["--show", "a.ts:x", "a.ts", "b.ts"]));
    assert_eq!(
        shown,
        "\
3 of 3 selections found; cut: b.ts

[a.ts:x] found
a.ts:5:7 variable x
5 | const x = 1;

[a.ts] found
a.ts:1:10 import a from \"./m\"
a.ts:2:14 class export class Store  3 lines, 1 more inside
a.ts:5:7 variable const x = 1
read one with: tsparse --show a.ts:Store

[b.ts] found
b.ts: 1 row shortened; see it whole with: tsparse --outline --depth 1 b.ts -H --all
b.ts:1:10 import n0, n1, n2, n3, n4, n5, n6, n7, … 1 more from \"./m\"
read one with: tsparse --show b.ts:1:10
"
    );
    // The flag for one file is the outline's.
    assert_eq!(
        message(&run(&["--show", "-H", "a.ts"]), 2),
        "usage.flag_scope: --with-filename applies to: --outline\n"
    );
}

/// `--show --match` has the literals and the case rule of `--outline`, and
/// `--all` prints every line unless a limit is beside it.
#[test]
fn show_matches_alike_and_prints_every_line_with_all() {
    let mut source = String::from("function f() {\n  // Lease a|b\n  expire();\n  \u{212a};\n");
    source.push_str(&"  skip();\n".repeat(500));
    source.push_str("}\n");
    let service = Service::new(&[("a.ts", &source)]);
    let show = |args: &[&str]| rows(&service.both(&[&["--show", "a.ts:f"], args].concat()));
    for (needle, lines) in [
        ("LEASE|expir", &["2", "3"][..]),
        (r"a\|b", &["2"]),
        ("k;", &["4"]),
    ] {
        let shown = show(&["--match", needle]);
        let found: Vec<&str> = shown
            .lines()
            .filter_map(|line| line.split_once(" | "))
            .map(|(line, _)| line.trim())
            .collect();
        assert_eq!(found, lines, "{needle}: {shown}");
    }
    let numbered = |shown: &str| shown.lines().filter(|line| line.contains(" |")).count();
    assert_eq!(numbered(&show(&[])), 400);
    assert_eq!(numbered(&show(&["--all"])), 505);
    for args in [["--all", "--limit", "3"], ["--limit", "3", "--all"]] {
        assert_eq!(numbered(&show(&args)), 3);
    }
}

/// Help says of each operation what the flags they share do there.
#[test]
fn help_says_what_a_shared_flag_does_in_each_operation() {
    let fixture = Fixture::new(&[]);
    let help = |operation: &str| rows(&tsparse(&fixture.root, &[operation, "--help"]));
    let line = |help: &str, flag: &str| -> String {
        help.lines()
            .find(|line| line.trim_start().starts_with(flag))
            .unwrap_or_else(|| panic!("{flag}: {help}"))
            .to_owned()
    };
    let (outline, show) = (help("--outline"), help("--show"));
    for (flag, of_rows, of_lines) in [
        ("--match", "row", "line"),
        ("--limit", "rows", "lines"),
        (
            "--all",
            "--depth all --limit all --literal-limit all",
            "line",
        ),
    ] {
        assert!(line(&outline, flag).contains(of_rows), "{outline}");
        assert!(line(&show, flag).contains(of_lines), "{show}");
        assert_ne!(line(&outline, flag), line(&show, flag));
    }
    assert!(line(&outline, "-H, --with-filename").contains("FILE:"));
    assert!(outline.contains("export *"), "{outline}");
    assert!(outline.contains("side effects"), "{outline}");
}
