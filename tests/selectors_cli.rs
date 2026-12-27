//! Selector operands (`FILE:NAME`, `FILE:LINE`, `FILE:LINE:COLUMN`,
//! `FILE:ITEM,ITEM`, `FILE`, and `NAME`): what each selects, one and several
//! in a call, and how text names files. The operand grammar is
//! `src/cli/selector.rs`'s and the line rule `src/navigation/line.rs`'s;
//! every case here asserts what the command prints.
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

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The stdout of a command that exits with `code` and says nothing on
/// stderr.
fn result(output: &Output, code: i32) -> String {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert_eq!(text(&output.stderr), "", "{output:?}");
    text(&output.stdout)
}

/// The stderr of a command that exits with `code` and prints no result.
fn diagnostic(output: &Output, code: i32) -> String {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert_eq!(text(&output.stdout), "", "{output:?}");
    text(&output.stderr)
}

fn document(output: &Output, code: i32) -> Value {
    serde_json::from_str(&result(output, code)).unwrap()
}

const A: &str = "\
export function parseRow(line: string) {
  return line.split(',');
}
export const toRow = (cells: string[]) => cells.join(',');
";

const B: &str = "\
export function createStore() {
  return {
    read() {
      return 1;
    },
  };
}
class First {
  run() {}
}
class Second {
  run() {}
}
";

fn fixture() -> Fixture {
    Fixture::new(&[
        ("src/a.ts", A),
        ("src/b.ts", B),
        ("src/broken.ts", "const = 1;\n"),
    ])
}

/// Each form in one call, across files, in request order, each section
/// labelled with its selector as given.
#[test]
fn show_answers_every_form_across_files_in_request_order() {
    let fixture = fixture();
    let output = tsparse(
        &fixture.root,
        &[
            "--show",
            "src/b.ts:createStore.read",
            "src/a.ts:parseRow,toRow",
            "src/b.ts:4",
            "src/a.ts:1:17",
            "src/a.ts",
        ],
    );
    assert_eq!(
        result(&output, 0),
        "\
6 of 6 selections found

[src/b.ts:createStore.read] found
src/b.ts:3:5 method read (createStore.read)
3 | read() {
4 |       return 1;
5 |     }

[src/a.ts:parseRow] found
src/a.ts:1:17 function parseRow
1 | export function parseRow(line: string) {
2 |   return line.split(',');
3 | }

[src/a.ts:toRow] found
src/a.ts:4:14 variable toRow
4 | export const toRow = (cells: string[]) => cells.join(',');

[src/b.ts:4] found
src/b.ts:3:5 method read (createStore.read)
3 | read() {
4 |       return 1;
5 |     }

[src/a.ts:1:17] found
src/a.ts:1:17 function parseRow
1 | export function parseRow(line: string) {
2 |   return line.split(',');
3 | }

[src/a.ts] found
src/a.ts:1:17 function export function parseRow(line: string)  3 lines
src/a.ts:4:14 variable export const toRow = (cells: string[]) => cells.join(',')
read one with: tsparse --show src/a.ts:parseRow
"
    );
}

/// `src/a.ts:{x,y}` reaches the program as two operands.
#[test]
fn a_shell_expands_braces_into_two_operands() {
    let fixture = fixture();
    let output = Command::new("bash")
        .args(["-c", "\"$0\" --show src/a.ts:{parseRow,toRow}"])
        .arg(env!("CARGO_BIN_EXE_tsparse"))
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    let braces = result(&output, 0);
    let list = result(
        &tsparse(&fixture.root, &["--show", "src/a.ts:parseRow,toRow"]),
        0,
    );
    assert!(braces.starts_with("2 of 2 selections found\n"), "{braces}");
    assert_eq!(braces, list);
}

/// One selector gives the text, the document, the channel, and the exit
/// code of the `--name` or `--at` request it is short for.
#[test]
fn one_selector_answers_as_its_flag_does() {
    let fixture = fixture();
    let cases: &[(&str, &[&str])] = &[
        ("src/a.ts:parseRow", &["--name", "parseRow", "src/a.ts"]),
        (
            "src/b.ts:createStore.read",
            &["--name", "createStore.read", "src/b.ts"],
        ),
        ("src/b.ts:run", &["--name", "run", "src/b.ts"]),
        ("src/b.ts:absent", &["--name", "absent", "src/b.ts"]),
        ("src/a.ts:1:17", &["--at", "src/a.ts:1:17"]),
        ("src/a.ts:2:4", &["--at", "src/a.ts:2:4"]),
        ("src/a.ts:99:1", &["--at", "src/a.ts:99:1"]),
        ("src/a.ts:2", &["--at", "src/a.ts:1:17"]),
        ("src/absent.ts:x", &["--name", "x", "src/absent.ts"]),
        ("src/broken.ts:x", &["--name", "x", "src/broken.ts"]),
    ];
    for (operand, flags) in cases {
        for json in [&[][..], &["--json"], &["--json", "--pretty"]] {
            let selector = tsparse(&fixture.root, &[&["--show", operand], json].concat());
            let flag = tsparse(&fixture.root, &[&["--show"], *flags, json].concat());
            assert_eq!(selector.status.code(), flag.status.code(), "{operand}");
            assert_eq!(text(&selector.stdout), text(&flag.stdout), "{operand}");
            assert_eq!(text(&selector.stderr), text(&flag.stderr), "{operand}");
        }
    }
}

/// A failed selection hides no other: the first line counts and names it,
/// and the exit code is the highest individual one.
#[test]
fn a_failed_selection_is_named_first_and_hides_no_other() {
    let fixture = fixture();
    let output = tsparse(
        &fixture.root,
        &["--show", "src/a.ts:absent,parseRow", "src/b.ts:run"],
    );
    let shown = result(&output, 1);
    let mut lines = shown.lines();
    assert_eq!(
        lines.next(),
        Some("1 of 3 selections found; failed: src/a.ts:absent, src/b.ts:run")
    );
    assert!(
        shown.contains(
            "\n\n[src/a.ts:absent] failed\nsrc/a.ts: no declaration matches `absent`\nsearch a project for it with: tsparse --show --project TSCONFIG --name absent\n\n[src/a.ts:parseRow] found\nsrc/a.ts:1:17 function parseRow\n"
        ),
        "{shown}"
    );
    assert!(
        shown.contains("\n\n[src/b.ts:run] failed\nsrc/b.ts: `run` matches 2 declarations;"),
        "{shown}"
    );
    // An unreadable file exits 2, above the ambiguous name's 1.
    let output = tsparse(
        &fixture.root,
        &[
            "--show",
            "src/gone.ts:x",
            "src/b.ts:run",
            "src/a.ts:parseRow",
        ],
    );
    let shown = result(&output, 2);
    assert!(
        shown.starts_with("1 of 3 selections found; failed: src/gone.ts:x, src/b.ts:run\n"),
        "{shown}"
    );
    assert!(shown.contains("\n1 | export function parseRow("), "{shown}");
}

/// The first line names at most five failures and counts the rest.
#[test]
fn the_first_line_names_five_failures_and_counts_the_rest() {
    let fixture = fixture();
    for (names, expected) in [
        (
            "a,b,c,d,e",
            "0 of 5 selections found; failed: src/a.ts:a, src/a.ts:b, src/a.ts:c, src/a.ts:d, src/a.ts:e",
        ),
        (
            "a,b,c,d,e,f",
            "0 of 6 selections found; failed: src/a.ts:a, src/a.ts:b, src/a.ts:c, src/a.ts:d, src/a.ts:e and 1 more",
        ),
        (
            "a,b,c,d,parseRow,e,f,g",
            "1 of 8 selections found; failed: src/a.ts:a, src/a.ts:b, src/a.ts:c, src/a.ts:d, src/a.ts:e and 2 more",
        ),
    ] {
        let output = tsparse(&fixture.root, &["--show", &format!("src/a.ts:{names}")]);
        assert_eq!(result(&output, 1).lines().next(), Some(expected));
    }
}

/// Several selections are one document, whose results are the documents of
/// each selection alone, with its selector.
#[test]
fn several_selections_are_one_document() {
    let fixture = fixture();
    let operands = [
        "src/a.ts:parseRow",
        "src/b.ts:run",
        "src/gone.ts:x",
        "src/a.ts",
        "src/a.ts:2",
    ];
    for pretty in [&[][..], &["--pretty"]] {
        let output = tsparse(
            &fixture.root,
            &[&["--show", "--json"], &operands[..], pretty].concat(),
        );
        let combined = document(&output, 2);
        assert_eq!(combined["operation"], "show");
        assert_eq!(combined["outcome"], "partial");
        assert_eq!(combined["found"], 3);
        let results = combined["results"].as_array().unwrap();
        assert_eq!(results.len(), operands.len());
        for (operand, found) in operands.iter().zip(results) {
            let alone = tsparse(&fixture.root, &["--show", "--json", operand]);
            let mut expected: Value = serde_json::from_slice(&alone.stdout).unwrap();
            expected["selector"] = json!(operand);
            assert_eq!(found, &expected, "{operand}");
        }
    }
    let output = tsparse(
        &fixture.root,
        &["--show", "--json", "src/a.ts:parseRow,toRow"],
    );
    let combined = document(&output, 0);
    assert_eq!(combined["outcome"], "ok");
    assert_eq!(combined["found"], 2);
}

/// Where a cut withholds lines, it names a command for that selection
/// alone, which runs as printed.
#[test]
fn a_cut_section_names_a_command_for_that_selection_alone() {
    let fixture = fixture();
    let target = fixture.path("out.txt");
    let output = tsparse(
        &fixture.root,
        &[
            "--show",
            "--limit",
            "1",
            "--match",
            "r",
            "src/a.ts:toRow,parseRow",
            "-o",
            "out.txt",
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let shown = std::fs::read_to_string(&target).unwrap();
    let command = "tsparse --show --limit all --match r src/a.ts:parseRow";
    assert!(
        shown.contains(&format!("see all with: {command}")),
        "{shown}"
    );
    let args: Vec<&str> = command.split(' ').skip(1).collect();
    let all = result(&tsparse(&fixture.root, &args), 0);
    assert!(all.contains("2 |   return line.split(',');"), "{all}");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), shown);
}

/// Whatever a selection withholds, the first line names it, ahead of the text
/// that a reader may stop in; each cut and each partial one, however many.
#[test]
fn the_first_line_names_each_selection_that_was_cut() {
    let fixture = Fixture::new(&[
        ("a.ts", A),
        ("long.ts", &long(500)),
        ("other.ts", &long(401)),
    ]);
    let first = |args: &[&str]| {
        let output = tsparse(&fixture.root, &[&["--show"], args].concat());
        let shown = [text(&output.stdout), text(&output.stderr)].concat();
        shown.lines().next().unwrap().to_owned()
    };
    assert_eq!(
        first(&["long.ts:long", "a.ts:toRow"]),
        "2 of 2 selections found; cut: long.ts:long"
    );
    assert_eq!(
        first(&["long.ts:long,300,absent", "a.ts:toRow", "other.ts:long"]),
        "4 of 5 selections found; failed: long.ts:absent; cut: long.ts:long, long.ts:300, other.ts:long"
    );
    assert_eq!(
        first(&["--limit", "all", "long.ts:long", "other.ts:long"]),
        "2 of 2 selections found"
    );
    // A bound on failures is none on cuts.
    assert_eq!(
        first(&["--limit", "1", "long.ts:long,1,2,3,4,5"]),
        "6 of 6 selections found; cut: long.ts:long, long.ts:1, long.ts:2, long.ts:3, long.ts:4, long.ts:5"
    );
    // The outline of a file, and the candidates of an ambiguous name, too
    // many to print.
    std::fs::write(
        fixture.path("many.ts"),
        "function run() {}\n".repeat(101) + "const text = `" + &"x".repeat(200) + "`;\n",
    )
    .unwrap();
    assert_eq!(
        first(&["many.ts", "many.ts:run", "a.ts"]),
        "2 of 3 selections found; failed: many.ts:run; cut: many.ts, many.ts:run"
    );
}

const LINES: &str = "\
import single from \"./single\";
import { one, two as second } from \"./pair\";
import {
  first,
  other,
} from \"./list\";

/** What createHost does. */
// And more.
export function createHost(deps: Deps) {
  const ready = deps.ready;
  deps.on(\"start\", () => {
    ready();
    deps.log(\"started\");
  });

  return { ready, stop() { ready(); } };
}
const left = 1; const right = 2;
const both = 1, pair = 2;
export default () => {
  run();
};
const {
  alpha,
  beta,
} = source;
export { left, right };
export { left as renamed } from \"./other\";
class Shape {
  // The width.
  width = 1; height = 2;
  /* a block
     comment */
  area() { return 1; } // trailing

  static {
    run();
  }
}
run();
import \"./side.css\";
import {} from \"./empty\";
export * from \"./all\";
export * as all from \"./all\";
export {} from \"./empty\";
export default run;
";

/// What `src/x.ts:LINE` selects: the heading of the one declaration found,
/// or the first line of what says that it selects none or several, which is
/// a result when it goes on with source.
fn at_line(fixture: &Fixture, file: &str, line: usize) -> String {
    let output = tsparse(&fixture.root, &["--show", &format!("{file}:{line}")]);
    let shown = match output.status.code() {
        Some(0) => result(&output, 0),
        Some(1) if output.stderr.is_empty() => result(&output, 1),
        Some(code) => diagnostic(&output, code),
        None => panic!("{output:?}"),
    };
    shown
        .lines()
        .next()
        .unwrap()
        .strip_prefix(&format!("{file}:"))
        .unwrap_or_else(|| panic!("{shown}"))
        .to_owned()
}

/// `--show FILE:LINE` over every kind of line the rule tells apart.
const LINE_CASES: &[(usize, &str)] = &[
    // An import of one name, of several, and the lines of a long one.
    (1, "1:8 import single"),
    (
        2,
        "2:1 statement import { one, two as second } from \"./pair\"",
    ),
    (3, "3:1 statement import { first, other, } from \"./list\""),
    (4, "4:3 import first"),
    (5, "5:3 import other"),
    (6, "3:1 statement import { first, other, } from \"./list\""),
    // A blank line between declarations.
    (7, "7: no declaration, test or hook covers this line"),
    // Leading comments.
    (8, "10:17 function createHost"),
    (9, "10:17 function createHost"),
    // A first line, a local declaration of one line, a callback's lines, a
    // blank line inside, and the last line.
    (10, "10:17 function createHost"),
    (11, "10:17 function createHost"),
    (12, "10:17 function createHost"),
    (13, "10:17 function createHost"),
    (14, "10:17 function createHost"),
    (15, "10:17 function createHost"),
    (16, "10:17 function createHost"),
    (17, "10:17 function createHost"),
    (18, "10:17 function createHost"),
    // Several declarations on one line.
    (
        19,
        "19: 2 declarations match this line; the source of each follows",
    ),
    (
        20,
        "20: 2 declarations match this line; the source of each follows",
    ),
    // An unnamed default export.
    (21, "21:16 function default"),
    (22, "21:16 function default"),
    // A pattern: the line that names one, and the lines that name none.
    (24, "24:1 statement const { alpha, beta, } = source"),
    (25, "25:3 variable alpha"),
    (27, "24:1 statement const { alpha, beta, } = source"),
    // Re-exports.
    (28, "28:1 statement export { left, right }"),
    (29, "29:18 export renamed"),
    // A class: a comment above two members on one line, a block comment's
    // lines, a member of one line with a trailing comment, a blank line, and
    // a block that names nothing.
    (31, "30:7 class Shape"),
    (32, "30:7 class Shape"),
    (33, "30:7 class Shape"),
    (34, "30:7 class Shape"),
    (35, "30:7 class Shape"),
    (36, "30:7 class Shape"),
    (38, "30:7 class Shape"),
    // A statement that declares nothing.
    (41, "41: no declaration, test or hook covers this line"),
    // Imports and exports that bind no name here.
    (42, "42:1 statement import \"./side.css\""),
    (43, "43:1 statement import {} from \"./empty\""),
    (44, "44:1 statement export * from \"./all\""),
    (45, "45:1 statement export * as all from \"./all\""),
    (46, "46:1 statement export {} from \"./empty\""),
    (47, "47:1 statement export default run"),
    // The empty last line, and a line past the end.
    (48, "48: no declaration, test or hook covers this line"),
    (49, "49:1: line is outside the file"),
];

#[test]
fn a_line_shows_the_declaration_of_several_lines_around_it() {
    let fixture = Fixture::new(&[("x.ts", LINES)]);
    for &(line, expected) in LINE_CASES {
        assert_eq!(at_line(&fixture, "x.ts", line), expected, "line {line}");
    }
    // Lines are counted alike whatever ends them, and a byte order mark is
    // not text.
    for (name, source) in [
        ("crlf.ts", LINES.replace('\n', "\r\n")),
        ("cr.ts", LINES.replace('\n', "\r")),
        ("ls.ts", LINES.replace('\n', "\u{2028}")),
        ("ps.ts", LINES.replace('\n', "\u{2029}")),
        ("bom.ts", format!("\u{FEFF}{LINES}")),
        (
            "bom-crlf.ts",
            format!("\u{FEFF}{}", LINES.replace('\n', "\r\n")),
        ),
        ("tabs.ts", LINES.replace("  ", "\t\t")),
        ("nbsp.ts", LINES.replace("  ", "\u{A0}\u{A0}")),
    ] {
        std::fs::write(fixture.path(name), source).unwrap();
        for &(line, expected) in LINE_CASES {
            assert_eq!(at_line(&fixture, name, line), expected, "{name}:{line}");
        }
    }
}

const VIEW: &str = "\
export function View(props) {
  const query = `
select 1

from rows`;
  return (
    <ul>
      some text

      <li onClick={() => {
        props.pick(query);
      }}>row</li>
    </ul>
  );
}
";

/// A token over several lines, a template's or a JSX element's text, is on
/// each of them, its blank ones too, in JavaScript as in TypeScript.
#[test]
fn a_line_inside_a_token_selects_what_holds_the_token() {
    for name in ["view.jsx", "view.js", "view.tsx", "View.mjs"] {
        let fixture = Fixture::new(&[(name, VIEW)]);
        for (line, expected) in [
            (1, "1:17 function View"),
            (2, "2:9 variable query (View.query)"),
            (3, "2:9 variable query (View.query)"),
            (4, "2:9 variable query (View.query)"),
            (5, "2:9 variable query (View.query)"),
            (6, "1:17 function View"),
            (8, "1:17 function View"),
            (9, "1:17 function View"),
            (11, "1:17 function View"),
            (15, "1:17 function View"),
        ] {
            assert_eq!(at_line(&fixture, name, line), expected, "{name}:{line}");
        }
    }
}

const NESTED: &str = "\
interface Options {
  path: string;
  /** How deep. */
  depth?: number;
}
class Reader {
  open() { return 1; }
  close() { return 2; } peek() {}
}
const one = 1;
const two = 2; const three = 3;
function both() {
  const a = 1; const b = 2;
  const { c, d } = pick({
    a,
    b,
  });
  return a;
}
import \"./x.css\"; import \"./y.css\";
declare module \"m\" {
  export * from \"n\";
}
";

/// `--show` answers a line with something to read: the smallest declaration
/// of several lines around it, or without one the line's own declarations.
/// Every other operation asks about the line's own.
#[test]
fn show_reads_around_a_line_and_other_operations_ask_about_it() {
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        ("src/x.ts", NESTED),
        (
            "src/ambient.d.ts",
            "declare module \"*.css\";\ndeclare module \"m\" {}\ndeclare module \"n\" {}\n",
        ),
    ]));
    let several =
        |count: usize, line: usize| format!("{line}: {count} declarations match this line;");
    let shows = |line| several(2, line) + " the source of each follows";
    let options = "1:11 interface Options".to_owned();
    let reader = "6:7 class Reader".to_owned();
    let both = "12:10 function both".to_owned();
    let picked = "14:3 statement const { c, d } = pick({ a, b, }) in both".to_owned();
    for (line, shown, asked) in [
        (2, options.clone(), Ok("2:3")),
        (3, options.clone(), Ok("4:3")),
        (4, options.clone(), Ok("4:3")),
        (5, options, Ok("1:11")),
        (7, reader.clone(), Ok("7:3")),
        (8, reader, Err(2)),
        (10, "10:7 variable one".to_owned(), Ok("10:7")),
        (11, shows(11), Err(2)),
        (13, both.clone(), Err(2)),
        (14, picked.clone(), Err(2)),
        (15, picked, Err(2)),
        (18, both, Ok("12:10")),
        (20, shows(20), Err(0)),
        (22, "21:16 module \"m\"".to_owned(), Err(0)),
    ] {
        let operand = format!("src/x.ts:{line}");
        assert_eq!(at_line(&project.fixture, "src/x.ts", line), shown, "{line}");
        let served = project.both(&["--show", &operand]);
        let served = [text(&served.stdout), text(&served.stderr)].concat();
        assert!(
            served.starts_with(&format!("src/x.ts:{shown}\n")),
            "{served}"
        );
        for operation in ["--references", "--definition", "--type"] {
            let output = project.both(&[operation, &operand]);
            match asked {
                Ok(at) => {
                    let at = project.both(&[operation, "--at", &format!("src/x.ts:{at}")]);
                    assert_eq!(output, at, "{operation} {line}");
                }
                Err(0) => assert_eq!(
                    diagnostic(&output, 1),
                    format!(
                        "{operand}: no declaration covers this line; select a name in it with FILE:LINE:COLUMN\n"
                    )
                ),
                Err(count) => assert!(
                    diagnostic(&output, 1).starts_with(&format!(
                        "src/x.ts:{} select one with FILE:LINE:COLUMN\n",
                        several(count, line)
                    )),
                    "{operation} {line}: {output:?}"
                ),
            }
        }
    }
}

/// Several declarations on one line are printed, and their document gives
/// each with the command that selects it.
#[test]
fn declarations_sharing_a_line_are_listed_by_position() {
    let fixture = Fixture::new(&[("x.ts", LINES)]);
    let output = tsparse(&fixture.root, &["--show", "x.ts:19"]);
    assert_eq!(
        result(&output, 1),
        "\
x.ts:19: 2 declarations match this line; the source of each follows

x.ts:19:7 variable left (left)
19 | const left = 1;

x.ts:19:23 variable right (right)
19 | const right = 2;
"
    );
    let shown = document(&tsparse(&fixture.root, &["--show", "--json", "x.ts:19"]), 1);
    assert_eq!(shown["outcome"], "ambiguous");
    assert_eq!(shown["query"], json!({ "line": 19 }));
    let candidates = shown["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    let at = format!("{}:19:23", fixture.path("x.ts").display());
    assert_eq!(
        candidates[1]["next"]["argv"],
        json!(["tsparse", "--show", "--at", at])
    );
}

const TESTS: &str = "\
import { describe, it, beforeEach, expect } from \"vitest\";
describe(\"rows\", () => {
  const setup = () => {
    reset();
  };
  beforeEach(() => {
    reset();
  });
  reset();
  // Adds.
  it(\"adds\", async () => {
    const row = await parse();
    expect(row).toBe(1);
  });
  it.each([1, 2])(\"each %i\", (n) => {
    expect(n).toBe(n);
  });
  describe(\"inner\", () => { it(\"one\", () => {}); });
  it(\"x\", () => {}); it(\"y\", () => {});
});
";

/// In a test body a line selects the enclosing `it` or `test`, and in a hook
/// the hook. `describe` is a callback like any other, so a line that only it
/// contains selects nothing.
#[test]
fn a_line_in_a_test_body_selects_the_test() {
    let fixture = Fixture::new(&[
        ("rows.test.ts", TESTS),
        (
            "hooks.test.ts",
            "beforeAll(start);\nafterAll(async () => {\n  await stop();\n});\nafterEach(() => reset()); beforeEach(() => reset());\n",
        ),
    ]);
    let none = |line: usize| format!("{line}: no declaration, test or hook covers this line");
    for (line, expected) in [
        (2, none(2)),
        (3, "3:9 variable setup".into()),
        (4, "3:9 variable setup".into()),
        (6, "6:3 statement beforeEach(() => { … })".into()),
        (7, "6:3 statement beforeEach(() => { … })".into()),
        (9, none(9)),
        (10, "11:3 statement it(\"adds\", async () => { … })".into()),
        (11, "11:3 statement it(\"adds\", async () => { … })".into()),
        (12, "11:3 statement it(\"adds\", async () => { … })".into()),
        (13, "11:3 statement it(\"adds\", async () => { … })".into()),
        (14, "11:3 statement it(\"adds\", async () => { … })".into()),
        (
            16,
            "15:3 statement it.each([1, 2])(\"each %i\", (n) => { … })".into(),
        ),
        (18, none(18)),
        (
            19,
            "19: 2 declarations match this line; the source of each follows".into(),
        ),
        (20, none(20)),
    ] {
        assert_eq!(at_line(&fixture, "rows.test.ts", line), expected, "{line}");
    }
    for (line, expected) in [
        (1, "1:1 statement beforeAll(start)"),
        (3, "2:1 statement afterAll(async () => { … })"),
        (
            5,
            "5: 2 declarations match this line; the source of each follows",
        ),
    ] {
        assert_eq!(at_line(&fixture, "hooks.test.ts", line), expected, "{line}");
    }
    // A miss names the statement around the line and prints the callback it
    // is in.
    let output = tsparse(&fixture.root, &["--show", "rows.test.ts:9"]);
    let shown = result(&output, 1);
    assert!(
        shown.starts_with(
            "\
rows.test.ts:9: no declaration, test or hook covers this line
rows.test.ts:9:3 statement reset()  tsparse --show --at rows.test.ts:9:3

rows.test.ts:2:18 function describe(\"rows\") callback contains line 9
 2 | () => {
"
        ),
        "{shown}"
    );
    assert!(shown.ends_with("\n20 | }\n"), "{shown}");
}

/// A declaration of `lines` lines: `function long() {`, one statement per
/// line naming its own line, and `}`.
fn long(lines: usize) -> String {
    let mut source = "function long() {\n".to_owned();
    for line in 2..lines {
        source.push_str(&format!("  use({line});\n"));
    }
    source.push_str("}\n");
    source
}

/// Up to 100 lines a declaration is shown whole; over them, 100 lines around
/// LINE, whose numbers the omitted ranges bound.
#[test]
fn a_long_declaration_is_shown_around_the_line() {
    let entries: String = (2..600)
        .map(|key| format!("  key{key}: {key},\n"))
        .collect();
    let fixture = Fixture::new(&[
        ("under.ts", &long(99)),
        ("limit.ts", &long(100)),
        ("over.ts", &long(101)),
        ("long.ts", &long(1000)),
        ("table.ts", &format!("const table = {{\n{entries}}};\n")),
    ]);
    let show = |operand: &str| result(&tsparse(&fixture.root, &["--show", operand]), 0);
    for file in ["under.ts", "limit.ts"] {
        let shown = show(&format!("{file}:90"));
        assert!(shown.contains(" 1 | function long() {"), "{shown}");
        assert!(!shown.contains("omitted"), "{shown}");
        assert!(!shown.contains("more line"), "{shown}");
    }
    let shown = show("over.ts:90");
    assert!(
        shown.starts_with("over.ts:1:10 function long\n… lines 1-1 omitted\n  2 |   use(2);\n"),
        "{shown}"
    );
    assert!(
        shown.contains(
            "\n101 | }\n… 1 more line; see all with: tsparse --show over.ts:90 --limit all"
        ),
        "{shown}"
    );
    // In the middle, 100 lines with LINE among them; near either end, the
    // lines that end offers.
    let shown = show("long.ts:500");
    assert!(
        shown
            .starts_with("long.ts:1:10 function long\n… lines 1-449 omitted\n 450 |   use(450);\n"),
        "{shown}"
    );
    assert!(
        shown.contains("\n 549 |   use(549);\n… lines 550-1000 omitted\n… 900 more lines; see all"),
        "{shown}"
    );
    let shown = show("long.ts:999");
    assert!(
        shown.contains("\n… lines 1-900 omitted\n 901 | "),
        "{shown}"
    );
    assert!(shown.contains("\n1000 | }\n… 900 more lines"), "{shown}");
    // A one-line property of a long object is read in it.
    let shown = show("table.ts:300");
    assert!(
        shown.starts_with(
            "table.ts:1:7 variable table\n… lines 1-249 omitted\n250 |   key250: 250,\n"
        ),
        "{shown}"
    );
    // From its first line the start is shown, exactly as --at shows it.
    let start = show("long.ts:1");
    let at = result(
        &tsparse(
            &fixture.root,
            &["--show", "--at", "long.ts:1:10", "--limit", "100"],
        ),
        0,
    );
    assert_eq!(
        start.replace("--show long.ts:1 --limit all", ""),
        at.replace("--show --at long.ts:1:10 --limit all", "")
    );
    // Any other selection of it keeps the wider default, and `-o` has none.
    let named = show("long.ts:long");
    assert!(named.contains("\n… 600 more lines; see all"), "{named}");
    let output = tsparse(&fixture.root, &["--show", "long.ts:500", "-o", "out.txt"]);
    assert_eq!(result(&output, 0), "");
    let whole = std::fs::read_to_string(fixture.path("out.txt")).unwrap();
    assert_eq!(whole.lines().count(), 1001, "{whole}");
    // An explicit limit bounds the window too, and JSON says which lines it
    // holds.
    let shown = result(
        &tsparse(&fixture.root, &["--show", "--limit", "3", "long.ts:500"]),
        0,
    );
    assert_eq!(
        shown,
        "\
long.ts:1:10 function long
… lines 1-498 omitted
 499 |   use(499);
 500 |   use(500);
 501 |   use(501);
… lines 502-1000 omitted
… 997 more lines; see all with: tsparse --show --limit all long.ts:500, or write them to a file with -o FILE
"
    );
    let shown = document(
        &tsparse(
            &fixture.root,
            &["--show", "--json", "--limit", "3", "long.ts:500"],
        ),
        0,
    );
    assert_eq!(
        shown["spans"],
        json!([{ "start": 499, "end": 501, "source": "  use(499);\n  use(500);\n  use(501);" }])
    );
    assert_eq!(
        shown["omitted"],
        json!([{ "start": 1, "end": 498 }, { "start": 502, "end": 1000 }])
    );
    assert_eq!(shown["declaration"]["selector"], "long");
    assert_eq!(
        shown["display"]["lines"],
        json!({ "total": 1000, "returned": 3 })
    );
}

/// FILE ends at the first `:` whose remainder is a valid item list, after an
/// extension navigation reads.
#[test]
fn a_file_name_may_contain_colons() {
    let source = "export function pick() {}\n";
    let fixture = Fixture::new(&[
        ("src/a:b.ts", source),
        ("C:\\x.ts", source),
        ("src/a.ts:b c.ts", source),
        ("src/x.d.mts", source),
    ]);
    for operand in [
        "src/a:b.ts:pick",
        "src/a:b.ts:1",
        "src/a:b.ts:1:17",
        "C:\\x.ts:pick",
        "src/a.ts:b c.ts:pick",
        "src/x.d.mts:pick",
    ] {
        let file = operand.rsplit_once(".ts:").or(operand.rsplit_once(".mts:"));
        let file = &operand[..operand.len() - file.unwrap().1.len() - 1];
        let shown = result(&tsparse(&fixture.root, &["--show", operand]), 0);
        assert_eq!(
            shown,
            format!("{file}:1:17 function pick\n1 | export function pick() {{}}\n"),
            "{operand}"
        );
    }
    for file in ["src/a:b.ts", "C:\\x.ts", "src/a.ts:b c.ts"] {
        let output = tsparse(&fixture.root, &["--show", file]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(
            text(&output.stdout),
            "1:17 function export function pick()\n"
        );
        let hint = text(&output.stderr);
        assert!(hint.contains(&format!("{file}:pick")), "{hint}");
    }
}

/// An operand that is no selector is a usage error that says what to write,
/// and nothing is read.
#[test]
fn malformed_operands_are_usage_errors() {
    let fixture = fixture();
    let items = "write NAME, LINE or LINE:COLUMN after FILE:, several joined by ,";
    for (operands, code, expected) in [
        (&["src/a.ts:10-20"][..], "usage.invalid_value", items),
        (&["src/a.ts:"], "usage.invalid_value", items),
        (&["src/a.ts:{parseRow,toRow}"], "usage.invalid_value", items),
        (&["src/a.ts:parseRow,"], "usage.invalid_value", items),
        (&["src/a.ts:0"], "usage.invalid_value", items),
        (&["src/a.ts:1:0"], "usage.invalid_value", items),
        (&["src/a.ts:1:2:3"], "usage.invalid_value", items),
        (&["src/a.ts:a..b"], "usage.invalid_value", items),
        (&["src/a.ts:1:2-5"], "usage.invalid_value", items),
        (&["src/a.ts:2:1:34"], "usage.invalid_value", items),
        (&["src/a.ts:2:1,"], "usage.invalid_value", items),
        (&["12:3"], "usage.invalid_value", "names no file"),
        (&["12"], "usage.invalid_value", "names no file"),
        (&["parseRow,toRow"], "usage.invalid_value", "names no file"),
        (&["parseRow"], "usage.operands", "FILE:parseRow"),
        (
            &["src/a.ts:parseRow", "toRow"],
            "usage.operands",
            "FILE:toRow",
        ),
        (
            &["src/a.ts:parseRow", "-"],
            "usage.operands",
            "- is the only operand of its call",
        ),
        (&[""], "usage.invalid_value", "empty"),
    ] {
        let output = tsparse(&fixture.root, &[&["--show"], operands].concat());
        let message = diagnostic(&output, 2);
        assert!(message.starts_with(&format!("{code}: ")), "{message}");
        assert!(message.contains(expected), "{operands:?}: {message}");
    }
}

/// A selector operand beside a flag that selects is a usage error that says
/// what to write; one FILE there keeps its meaning.
#[test]
fn a_selector_beside_a_selecting_flag_is_a_usage_error() {
    let fixture = fixture();
    for (args, expected) in [
        (
            &["--show", "--name", "parseRow", "src/a.ts:toRow"][..],
            "src/a.ts:toRow is itself a selector; give it without --name, or give --name only the FILE src/a.ts",
        ),
        (
            &["--show", "--at", "1:17", "src/a.ts:toRow"],
            "src/a.ts:toRow is itself a selector; give it without --at, or give --at only the FILE src/a.ts",
        ),
        (
            &["--show", "--test-path", "[\"it\"]", "src/a.ts:4"],
            "src/a.ts:4 is itself a selector; give it without --test-path, or give --test-path only the FILE src/a.ts",
        ),
        (
            &["--show", "--name", "parseRow", "src/b.ts", "src/a.ts:toRow"],
            "src/a.ts:toRow is itself a selector; give it without --name",
        ),
        (
            &["--show-batch", "src/a.ts:toRow"],
            "src/a.ts:toRow is itself a selector; give it to --show",
        ),
        (
            &["--show-batch", "reads.json", "src/a.ts:toRow"],
            "src/a.ts:toRow is itself a selector; give it to --show",
        ),
        (
            &["--outline", "src/b.ts", "src/a.ts:toRow"],
            "src/a.ts:toRow is itself a selector; give it to --show, or give --outline only the FILE src/a.ts",
        ),
        (
            &["--test-outline", "src/a.ts:toRow", "src/b.ts"],
            "src/a.ts:toRow is itself a selector; give it to --show, or give --test-outline only the FILE src/a.ts",
        ),
        (
            &[
                "--constructs",
                "--project",
                "tsconfig.json",
                "--name",
                "x",
                "src/b.ts",
                "src/a.ts:toRow",
            ],
            "src/a.ts:toRow is itself a selector; give --name only the FILE src/a.ts",
        ),
        (
            &[
                "--references",
                "--project",
                "tsconfig.json",
                "--name",
                "x",
                "src/a.ts:toRow",
            ],
            "src/a.ts:toRow is itself a selector; give it without --name",
        ),
        (
            &[
                "--definition",
                "--project",
                "tsconfig.json",
                "--at",
                "1:1",
                "src/a.ts:toRow",
            ],
            "src/a.ts:toRow is itself a selector; give it without --at",
        ),
        (
            &[
                "--type",
                "--project",
                "tsconfig.json",
                "--name",
                "x",
                "src/a.ts:toRow",
            ],
            "src/a.ts:toRow is itself a selector; give it without --name",
        ),
        (
            &["--show", "--name", "parseRow", "src/a.ts", "src/b.ts"],
            "--name takes one FILE; to select in several, write FILE:NAME for each",
        ),
    ] {
        let output = tsparse(&fixture.root, args);
        let message = diagnostic(&output, 2);
        assert!(message.starts_with("usage."), "{message}");
        assert!(message.contains(expected), "{args:?}: {message}");
    }
    // Without a selector among them, several files are one too many.
    for operation in ["--show-batch", "--test-outline"] {
        let output = tsparse(&fixture.root, &[operation, "src/a.ts", "src/b.ts"]);
        assert_eq!(
            diagnostic(&output, 2),
            "usage.operands: Expected one input file\n",
            "{operation}"
        );
    }
    let shown = tsparse(&fixture.root, &["--show", "--name", "toRow", "src/a.ts"]);
    assert!(result(&shown, 0).starts_with("src/a.ts:4:14 variable toRow\n"));
}

const CONFIG: &str = r#"{ "compilerOptions": { "noLib": true }, "include": ["src"] }"#;

fn project() -> Service {
    Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/lib.ts",
            "export function parseRow(line: string) {\n  return line;\n}\nexport const a = 1; export const b = 2;\nexport class Store {\n  read() {\n    return parseRow(\"x\");\n  }\n}\nexport function pick() {\n  return a;\n}\n",
        ),
        (
            "src/use.ts",
            "import { parseRow, Store } from \"./lib\";\nexport function start() {\n  return new Store().read() + parseRow(\"y\");\n}\n",
        ),
        (
            "src/use.test.ts",
            "import { start } from \"./use\";\nit(\"starts\", () => {\n  start();\n});\ndeclare function it(name: string, run: () => void): void;\n",
        ),
        ("outside.ts", "export const outside = 1;\n"),
    ]))
}

/// Each project operation takes every form of selector, one as its flag and
/// several as labelled sections, alike through the service and `--direct`.
#[test]
fn project_operations_take_one_or_more_selectors() {
    let project = project();
    let root = project.fixture.root.clone();
    for operation in ["--references", "--definition", "--type"] {
        for (operand, flags) in [
            (
                "src/lib.ts:parseRow",
                &["--name", "parseRow", "src/lib.ts"][..],
            ),
            ("parseRow", &["--name", "parseRow"]),
            ("src/lib.ts:1:17", &["--at", "src/lib.ts:1:17"]),
            ("src/lib.ts:2", &["--at", "src/lib.ts:1:17"]),
            ("src/use.ts:3", &["--at", "src/use.ts:2:17"]),
            ("src/lib.ts:absent", &["--name", "absent", "src/lib.ts"]),
            ("outside.ts:1:14", &["--at", "outside.ts:1:14"]),
        ] {
            for json in [&[][..], &["--json"]] {
                let selector = project.both(&[&[operation, operand], json].concat());
                let flag = project.both(&[&[operation], flags, json].concat());
                assert_eq!(
                    selector.status.code(),
                    flag.status.code(),
                    "{operation} {operand}: {selector:?}"
                );
                assert_eq!(
                    text(&selector.stdout),
                    text(&flag.stdout),
                    "{operation} {operand}"
                );
                assert_eq!(
                    text(&selector.stderr),
                    text(&flag.stderr),
                    "{operation} {operand}"
                );
            }
        }
        let output = project.both(&[
            operation,
            "src/lib.ts:parseRow,absent",
            "start",
            "src/lib.ts:4",
            "outside.ts:1",
        ]);
        let shown = result(&output, 2);
        // A name that nothing declares is no failure of the request.
        let empty = operation == "--references";
        let failures = if empty {
            "failed: src/lib.ts:4, outside.ts:1; no match: src/lib.ts:absent"
        } else {
            "failed: src/lib.ts:absent, src/lib.ts:4, outside.ts:1"
        };
        assert!(
            shown.starts_with(&format!(
                "2 of 5 selections found; {failures}\n\n[src/lib.ts:parseRow] found\n"
            )),
            "{operation}: {shown}"
        );
        let heading = if empty { "no match" } else { "failed" };
        assert!(
            shown.contains(&format!("\n\n[src/lib.ts:absent] {heading}\n")),
            "{shown}"
        );
        assert!(shown.contains("\n\n[start] found\n"), "{shown}");
        assert!(
            shown.contains(
                "\n\n[src/lib.ts:4] failed\nsrc/lib.ts:4: 2 declarations match this line; select one with FILE:LINE:COLUMN\nsrc/lib.ts:4:14 variable a (a)\nsrc/lib.ts:4:34 variable b (b)\n"
            ),
            "{shown}"
        );
        let output = project.both(&[operation, "--json", "src/lib.ts:parseRow,absent"]);
        let combined = document(&output, 1);
        assert_eq!(combined["operation"], operation[2..]);
        assert_eq!(combined["outcome"], "partial");
        assert_eq!(combined["found"], 1);
        assert_eq!(combined["results"][0]["selector"], "src/lib.ts:parseRow");
        assert_eq!(combined["results"][0]["operation"], operation[2..]);
        assert_eq!(combined["results"][1]["outcome"], "not_found");
    }
    assert_eq!(project.generation(), 1, "one load for every selection");
    drop(root);
}

/// The version of `a.ts` before and after a call's inputs change, with what
/// the types of `value` and of the declaration on line 1 are in each.
const VERSIONS: [(&str, [&str; 2]); 2] = [
    ("export const value = 1;\n", ["1", "1"]),
    (
        "export const other = 0;\nexport const value = 2;\n",
        ["2", "0"],
    ),
];

/// One call is one request on one state of the project. The file changes
/// after each of many delays, so that some change falls at every point of a
/// call: every selection of an answer, by name and by line, is of the same
/// version, whichever that is.
#[test]
fn one_call_answers_from_one_state_of_the_project() {
    let project = Service::of(Fixture::new(&[(
        "tsconfig.json",
        r#"{ "compilerOptions": { "noLib": true }, "files": ["a.ts"] }"#,
    )]));
    let write = |text: &str| {
        // Whole versions only: a reader never finds a part of one.
        let next = project.fixture.path("next");
        std::fs::write(&next, text).unwrap();
        std::fs::rename(&next, project.fixture.path("a.ts")).unwrap();
    };
    let selectors = "a.ts:value,1".to_owned() + &",value,1".repeat(39);
    for direct in [&[][..], &["--direct"]] {
        for delay in 0..40 {
            write(VERSIONS[0].0);
            let call = project
                .command()
                .args(["--type", &selectors, "--json", "--project", "tsconfig.json"])
                .args(direct)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(delay * 3));
            write(VERSIONS[1].0);
            let output = call.wait_with_output().unwrap();
            let combined: Value = serde_json::from_slice(&output.stdout).unwrap();
            // A change while the project loads is the failure of the call.
            if combined["error"]["message"]
                == "Project inputs changed during indexing; retry when writes have completed"
            {
                continue;
            }
            let results = combined["results"].as_array().unwrap();
            assert_eq!(results.len(), 80);
            let types: Vec<&str> = results
                .iter()
                .map(|one| {
                    one["type"]["summary"]
                        .as_str()
                        .unwrap_or_else(|| panic!("{one}"))
                })
                .collect();
            assert!(
                VERSIONS
                    .iter()
                    .any(|(_, expected)| types.chunks(2).all(|pair| pair == expected)),
                "{direct:?} after {delay}: {types:?}"
            );
        }
    }
}

const DECLARED: &str = "\
export class Box {
  constructor(
    public id: number,
    private readonly mark = 1,
    readonly left: number, protected right = 2,
  ) {
    this.id = id;
  }
  read() { return this.id + this.mark + this.left + this.right; }
  field = 1;
}
export namespace Foo.Bar {
  export const a = 1;
  export namespace Mid.Low.End {
    export function run() { return a; }
  }
}
export namespace Plain {
  export const b = Foo.Bar.a;
}
export const used = Foo.Bar.Mid.Low.End.run() + Plain.b + new Box(1, 2, 3, 4).id;
";

/// A line searches the symbol that the declaration's own name does, which
/// for a parameter property and a dotted namespace is not the one at the
/// position the outline lists: the first is a parameter there, too, and the
/// second its outermost namespace.
#[test]
fn a_line_asks_about_what_the_declaration_s_name_does() {
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        ("src/x.ts", DECLARED),
    ]));
    let answer = |args: &[&str], fields: &[&str]| {
        let output = project.both(&[args, &["--json"]].concat());
        let document: Value = serde_json::from_slice(&output.stdout).unwrap();
        let fields: Vec<Value> = fields
            .iter()
            .map(|&field| document[field].clone())
            .collect();
        (output.status.code(), fields)
    };
    for (line, name, occurrences) in [
        (1, "Box", 2),
        (3, "Box.id", 4),
        (4, "Box.mark", 2),
        (9, "Box.read", 1),
        (10, "Box.field", 1),
        (12, "Foo.Bar", 3),
        (13, "Foo.Bar.a", 3),
        (14, "Foo.Bar.Mid.Low.End", 2),
        (15, "Foo.Bar.Mid.Low.End.run", 2),
        (18, "Plain", 2),
    ] {
        let operand = format!("src/x.ts:{line}");
        let operand = operand.as_str();
        let fields = ["outcome", "groups", "coverage"];
        let searched = answer(&["--references", operand], &fields);
        let named = answer(&["--references", "--name", name, "src/x.ts"], &fields);
        assert_eq!(searched.0, Some(0), "{line}: {searched:?}");
        assert_eq!(searched.1[..2], named.1[..2], "{line}");
        assert_eq!(
            searched.1[1][0]["occurrences"].as_array().unwrap().len(),
            occurrences,
            "{line}: {searched:?}"
        );
        // A definition is of one identifier, the last of a dotted name.
        let last = name.rsplit('.').next().unwrap();
        let fields = ["outcome", "groups"];
        let defined = answer(&["--definition", operand], &fields);
        if name.starts_with("Box.") && ![3, 4].contains(&line) {
            assert_eq!(defined.1[0], "member", "{line}: {defined:?}");
        } else {
            let named = answer(&["--definition", "--name", last, "src/x.ts"], &fields);
            assert_eq!(defined, named, "{line}");
            assert_eq!(defined.0, Some(0), "{line}: {defined:?}");
        }
        let fields = ["outcome", "target", "type", "error"];
        assert_eq!(
            answer(&["--type", operand], &fields),
            answer(&["--type", "--name", name, "src/x.ts"], &fields),
            "{line}"
        );
        // The callables, or the refusal of what is none. Their labels repeat
        // the name a request gives.
        let compared = |entry: &str, target: &str| {
            let args = ["--call-paths", entry, "--to", target];
            let (code, mut found) = answer(&args, &["outcome", "target", "entries", "error"]);
            let (target, entries) = found[1..3].split_at_mut(1);
            for callable in target
                .iter_mut()
                .chain(entries[0].as_array_mut().into_iter().flatten())
            {
                if let Some(callable) = callable.as_object_mut() {
                    callable.remove("name");
                }
            }
            (code, found)
        };
        let selector = format!("src/x.ts:{name}");
        assert_eq!(
            compared(operand, "src/x.ts:15"),
            compared(&selector, "src/x.ts:run"),
            "{line}"
        );
        assert_eq!(
            compared("src/x.ts:15", operand),
            compared("src/x.ts:run", &selector),
            "{line}"
        );
    }
    // Several on one line are listed where each is searched.
    let listed = diagnostic(&project.both(&["--references", "src/x.ts:5"]), 1);
    assert_eq!(
        listed,
        "\
src/x.ts:5: 2 declarations match this line; select one with FILE:LINE:COLUMN
src/x.ts:5:5 property left (Box.left)
src/x.ts:5:28 property right (Box.right)
"
    );
    for (at, name) in [("src/x.ts:5:5", "Box.left"), ("src/x.ts:5:28", "Box.right")] {
        let fields = ["outcome", "groups"];
        assert_eq!(
            answer(&["--references", at], &fields),
            answer(&["--references", "--name", name], &fields)
        );
    }
}

/// A declaration that no reference can name, such as a constructor or a
/// signature, is no complete search without a match.
#[test]
fn a_line_of_a_declaration_without_a_searchable_name_is_refused() {
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/x.ts",
            "export class A {\n  constructor() {}\n}\nexport interface B {\n  (): void;\n  [key: string]: unknown;\n}\n",
        ),
    ]));
    for (line, column) in [(2, 3), (5, 3), (6, 3)] {
        let operand = format!("src/x.ts:{line}");
        assert_eq!(
            diagnostic(&project.both(&["--references", &operand]), 1),
            format!(
                "src/x.ts:{line}:{column}: the selected declaration has no reference token role\n"
            )
        );
        assert_eq!(
            diagnostic(&project.both(&["--definition", &operand]), 1),
            format!(
                "src/x.ts:{line}:{column}: no identifier is at this position; --definition follows identifiers, not keywords or string literals\n"
            )
        );
    }
}

/// A line that several declarations share offers only positions that answer:
/// one that no reference can name is not among them, and the only other one is
/// what the line asks about.
#[test]
fn a_shared_line_offers_no_declaration_without_a_searchable_name() {
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/x.ts",
            "export interface One {\n  [key: string]: number; count: number;\n}\nexport interface Two {\n  (): void; a: number; b: number;\n}\nexport interface None {\n  (): void; [key: string]: unknown;\n}\n",
        ),
    ]));
    let only = result(&project.both(&["--references", "src/x.ts:2"]), 0);
    assert!(only.contains("at src/x.ts:2:26: 1 group"), "{only}");
    let only = diagnostic(&project.both(&["--definition", "src/x.ts:2"]), 1);
    assert!(
        only.starts_with("src/x.ts:2:26: `count` is a member"),
        "{only}"
    );
    for operation in ["--references", "--definition"] {
        assert_eq!(
            diagnostic(&project.both(&[operation, "src/x.ts:5"]), 1),
            "src/x.ts:5: 2 declarations match this line; select one with FILE:LINE:COLUMN\nsrc/x.ts:5:13 property a (Two.a)\nsrc/x.ts:5:24 property b (Two.b)\n"
        );
    }
    assert_eq!(
        diagnostic(&project.both(&["--references", "src/x.ts:8"]), 1),
        "src/x.ts:8:3: the selected declaration has no reference token role\n"
    );
    assert_eq!(
        diagnostic(&project.both(&["--definition", "src/x.ts:8"]), 1),
        "src/x.ts:8:3: no identifier is at this position; --definition follows identifiers, not keywords or string literals\n"
    );
}

/// A failure of the whole call is reported once, as for one selection: no
/// section repeats it, and a selection refused before anything ran waits
/// until the call can run.
#[test]
fn a_failure_of_the_whole_call_is_reported_once() {
    let service = |config: &str, source: &str| {
        Service::of(Fixture::new(&[
            ("tsconfig.json", config),
            ("src/a.ts", source),
        ]))
    };
    let broken = service(CONFIG, "export const = 1;\n");
    let unreadable = service("{ \"include\": 1 }", "export const a = 1;\n");
    // Syntax and configuration errors stop every operation. A missing import
    // stops none that takes selections (`tests/type_missing_imports.rs`).
    for (project, operations) in [
        (
            &broken,
            &["--show", "--type", "--references", "--definition"][..],
        ),
        (
            &unreadable,
            &["--show", "--type", "--references", "--definition"],
        ),
    ] {
        for operation in operations {
            for json in [&[][..], &["--json"], &["--json", "--pretty"]] {
                let run =
                    |operands: &[&str]| project.both(&[&[*operation], operands, json].concat());
                let one = run(&["src/a.ts:a"]);
                assert_ne!(one.status.code(), Some(0), "{operation}: {one:?}");
                assert_eq!(run(&["src/a.ts:a,3", "src/other.ts:1"]), one, "{operation}");
                if *operation == "--definition" {
                    // Refused beforehand, by itself with exit 2.
                    assert_eq!(run(&["src/a.ts:x.y,a"]), one);
                    let refused = run(&["src/a.ts:x.y,x.z"]);
                    assert_eq!(refused.status.code(), Some(2), "{refused:?}");
                    assert!(text(&refused.stdout).contains("x.y"), "{refused:?}");
                }
            }
        }
    }
    // A service that cannot start, for want of a directory of its own.
    let run = |operands: &[&str]| {
        broken
            .command()
            .args(["--definition", "--project", "tsconfig.json"])
            .args(operands)
            .env("TSPARSE_SERVICE_DIR", broken.fixture.path("tsconfig.json"))
            .output()
            .unwrap()
    };
    let one = run(&["src/a.ts:a"]);
    assert!(diagnostic(&one, 2).starts_with("transport."), "{one:?}");
    assert_eq!(run(&["src/a.ts:a,3"]), one);
    assert_eq!(run(&["src/a.ts:x.y,a"]), one);
    let one = run(&["src/a.ts:a", "--json"]);
    assert_eq!(run(&["src/a.ts:x.y,a", "--json"]), one);
}

/// A type whose own text or graph leaves something out is cut, as a list
/// that a limit bounds is.
#[test]
fn a_type_that_omits_details_is_named_as_cut() {
    let wide: String = (0..120).map(|i| format!("key{i}: {i}, ")).collect();
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/t.ts",
            &format!(
                "export const short = 2;\nexport const nested = {{ a: {{ b: {{ c: {{ d: {{ e: 12 }} }} }} }} }};\nexport const wide = {{ {wide}}};\n"
            ),
        ),
    ]));
    let first = |args: &[&str]| {
        let output = project.both(&[&["--type", "src/t.ts:short,nested,wide"], args].concat());
        result(&output, 0).lines().next().unwrap().to_owned()
    };
    let cut = |labels: &str| format!("3 of 3 selections found; cut: {labels}");
    assert_eq!(first(&[]), cut("src/t.ts:wide"));
    let deep = "src/t.ts:nested, src/t.ts:wide";
    assert_eq!(first(&["--expand", "--depth", "3"]), cut(deep));
    assert_eq!(first(&["--expand", "--depth", "4"]), cut(deep));
    assert_eq!(first(&["--expand", "--depth", "5"]), cut("src/t.ts:wide"));
    // Rows of members say on stderr what they leave out.
    let output = project.both(&["--type", "--expand", "src/t.ts:short,nested,wide"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let first = text(&output.stdout).lines().next().unwrap().to_owned();
    assert_eq!(first, cut("src/t.ts:wide"));
    let notice = "src/t.ts:wide: 120 members, the first 200 characters of each shown; \
         see all with: tsparse --type --expand src/t.ts:wide --project tsconfig.json --limit all\n";
    assert_eq!(text(&output.stderr), notice);
    let output = project.both(&["--type", "--expand", "--depth", "1", "src/t.ts:short,2"]);
    assert!(
        result(&output, 0).starts_with("2 of 2 selections found; cut: src/t.ts:2\n"),
        "{output:?}"
    );
}

/// A line of a project's file follows the project's rules for files, as a
/// name and a position do: one outside it is refused, whatever is on the
/// line, and a file is found by any spelling the project finds it by.
#[test]
fn a_line_names_its_file_as_the_project_does() {
    let project = Service::of(Fixture::new(&[
        (
            "suite/tsconfig.json",
            r#"{ "compilerOptions": { "noLib": true }, "files": ["lib.ts"] }"#,
        ),
        (
            "suite/lib.ts",
            "export function goal() {}\n\nexport function caller() {\n  // Calls it.\n  goal();\n}\n",
        ),
        ("outside.ts", "export const a = 1; export const b = 2;\n"),
    ]));
    let run = |args: &[&str]| {
        let command = |direct: &[&str]| {
            project
                .command()
                .args(args)
                .args(["--project", "suite/tsconfig.json"])
                .args(direct)
                .output()
                .unwrap()
        };
        let direct = command(&["--direct"]);
        assert_eq!(command(&[]), direct, "{args:?}");
        direct
    };
    for operation in ["--show", "--references", "--definition", "--type"] {
        let position = run(&[operation, "outside.ts:1:14"]);
        assert!(
            diagnostic(&position, 2)
                .contains("outside.ts: not one of the project's searched files"),
            "{position:?}"
        );
        for line in ["outside.ts:1", "./outside.ts:1", "outside.ts:9"] {
            let expected = text(&position.stderr).replace(
                "outside.ts:",
                &format!("{}:", line.rsplit_once(':').unwrap().0),
            );
            assert_eq!(
                diagnostic(&run(&[operation, line]), 2),
                expected,
                "{operation}"
            );
        }
        // Two spellings of one file, each repeated in its own failure.
        let both = result(&run(&[operation, "outside.ts:1", "./outside.ts:1"]), 2);
        for spelled in ["outside.ts", "./outside.ts"] {
            assert!(
                both.contains(&format!("\n\n[{spelled}:1] failed\n{spelled}: not one of")),
                "{both}"
            );
        }
        let shown = result(&run(&[operation, "suite\\lib.ts:caller,5,3:17"]), 0);
        let mut sections = shown.split("\n\n[").skip(1).map(|section| {
            let (label, body) = section.split_once("] ").unwrap();
            (label.to_owned(), body.trim_end().to_owned())
        });
        let (name, line, at) = (
            sections.next().unwrap(),
            sections.next().unwrap(),
            sections.next().unwrap(),
        );
        assert_eq!(line.0, "suite\\lib.ts:5");
        assert_eq!(line.1, at.1, "{operation}");
        assert!(name.1.starts_with("found\n"), "{shown}");
        // What a line does not select names its file as text does.
        let output = run(&[operation, "suite\\lib.ts:2"]);
        assert!(
            diagnostic(&output, 1).starts_with("suite/lib.ts:2: no declaration"),
            "{output:?}"
        );
    }
    // The document of a line that selects none is the project's, too.
    let shown = document(&run(&["--show", "--json", "suite/lib.ts:2"]), 1);
    assert_eq!(shown["file"], "lib.ts");
    assert_eq!(shown["query"], json!({ "line": 2 }));
    let config = std::fs::canonicalize(project.fixture.path("suite/tsconfig.json")).unwrap();
    assert_eq!(shown["project"], config.to_str().unwrap());
}

/// A name that nothing declares is no search, whatever the project misses, and
/// one that is found is partial for what its search could not reach.
#[test]
fn a_search_with_gaps_is_announced_as_partial() {
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        (
            "src/a.ts",
            "import { x } from \"./missing\";\nexport const flag = x;\n",
        ),
    ]));
    let output = project.both(&["--references", "absent", "missingName", "flag"]);
    let shown = result(&output, 1);
    assert!(
        shown.starts_with(
            "1 of 3 selections found; no match: absent, missingName; partial: flag\n\n[absent] no match\n"
        ),
        "{shown}"
    );
    let combined = document(
        &project.both(&["--references", "--json", "absent", "flag"]),
        1,
    );
    assert_eq!(combined["found"], 1);
    assert_eq!(combined["outcome"], "partial");
}

/// A cut names a command that runs as printed and lists the rest; an
/// operation without `--limit` cuts nothing.
#[test]
fn every_candidate_of_a_line_can_be_listed() {
    let names = |count: usize| -> Vec<String> { (0..count).map(|n| format!("n{n}")).collect() };
    let barrel = |count| {
        format!(
            "export {{ {} }} from \"./names\";\n",
            names(count).join(", ")
        )
    };
    let declared: String = names(51)
        .iter()
        .map(|name| format!("export const {name} = 1;\n"))
        .collect();
    let project = Service::of(Fixture::new(&[
        ("tsconfig.json", CONFIG),
        ("src/names.ts", &declared),
        ("src/barrel50.ts", &barrel(50)),
        ("src/barrel51.ts", &barrel(51)),
    ]));
    for operation in ["--definition", "--references", "--type"] {
        for count in [50, 51] {
            let operand = format!("src/barrel{count}.ts:1");
            let listed = |shown: &str| {
                shown
                    .lines()
                    .filter(|row| row.contains(" export n"))
                    .count()
            };
            let mut shown = diagnostic(&project.both(&[operation, &operand]), 1);
            let mut combined = document(&project.both(&[operation, "--json", &operand]), 1);
            if count == 51 && operation != "--definition" {
                assert_eq!(listed(&shown), 50, "{shown}");
                let command = shown.split_once("see all with: tsparse ").unwrap().1;
                let args: Vec<&str> = command.split_whitespace().collect();
                shown = diagnostic(&project.command().args(args).output().unwrap(), 1);
                let argv: Vec<String> =
                    serde_json::from_value(combined["display"]["next"]["argv"].clone()).unwrap();
                combined = document(&project.command().args(&argv[1..]).output().unwrap(), 1);
            }
            assert_eq!(listed(&shown), count, "{operation}: {shown}");
            assert!(!shown.contains("more candidate"), "{shown}");
            assert_eq!(combined["candidates"].as_array().unwrap().len(), count);
            assert_eq!(combined["display"], Value::Null);
        }
    }
}

/// A line that selects a test, a whole import, or nothing names no
/// declaration to search for; the names an import line declares are listed.
#[test]
fn a_line_without_one_declaration_is_no_project_selection() {
    let project = project();
    for (operand, expected) in [
        (
            "src/use.test.ts:3",
            "src/use.test.ts:3: no declaration covers this line; select a name in it with FILE:LINE:COLUMN\n",
        ),
        (
            "src/use.ts:1",
            "src/use.ts:1: 2 declarations match this line; select one with FILE:LINE:COLUMN\nsrc/use.ts:1:10 import parseRow\nsrc/use.ts:1:20 import Store\n",
        ),
    ] {
        for operation in ["--references", "--definition", "--type"] {
            let output = project.both(&[operation, operand]);
            assert_eq!(diagnostic(&output, 1), expected, "{operation}");
        }
    }
    let shown = document(
        &project.both(&["--references", "--json", "src/use.ts:1"]),
        1,
    );
    assert_eq!(shown["operation"], "references");
    assert_eq!(shown["outcome"], "ambiguous");
    assert_eq!(shown["candidates"][1]["label"], "Store");
}

/// The filters of a search apply to each of its selections. Each cut is
/// announced on stderr, where no filter of the rows removes it, before the
/// text, under its selection's own name and with a command for it alone.
#[test]
fn filters_and_cuts_apply_to_each_selection() {
    let project = project();
    let search = [
        "--references",
        "src/use.ts:start",
        "parseRow",
        "src/lib.ts:Store.read",
        "--no-tests",
        "--limit",
        "1",
    ];
    let notices = "\
parseRow: 4 occurrences, the first 1 shown; see all with: tsparse --references parseRow --no-tests --limit all --project tsconfig.json
src/lib.ts:Store.read: 2 occurrences, the first 1 shown; see all with: tsparse --references src/lib.ts:Store.read --no-tests --limit all --project tsconfig.json
";
    let output = project.both(&search);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(text(&output.stderr), notices);
    let shown = text(&output.stdout);
    assert!(!shown.contains("use.test.ts"), "{shown}");
    assert!(!shown.contains("see all with"), "{shown}");
    assert!(
        shown.starts_with("3 of 3 selections found; cut: parseRow, src/lib.ts:Store.read\n\n"),
        "{shown}"
    );
    let (_, second) = shown.split_once("\n\n[parseRow] found\n").unwrap();
    let (second, _) = second.split_once("\n\n").unwrap();
    let lines: Vec<&str> = second.lines().collect();
    assert!(
        lines[0].starts_with("tsconfig.json: `parseRow` 1 group, 4 occurrences "),
        "{shown}"
    );
    assert!(
        lines[1].starts_with("group 1: parseRow, declared at "),
        "{shown}"
    );
    assert!(lines[2].ends_with(" parseRow"), "{shown}");
    assert_eq!(lines.len(), 3, "{shown}");
    // The file has the text alone, and the commands do not replace it.
    let output = project.both(&[&search[..], &["-o", "out.txt"]].concat());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(text(&output.stderr), notices);
    let file = std::fs::read_to_string(project.fixture.path("out.txt")).unwrap();
    assert_eq!(file, shown);
    // One selection is named by its project, as its header is.
    let output = project.both(&["--references", "parseRow", "--limit", "1"]);
    assert!(
        text(&output.stderr).starts_with("tsconfig.json: "),
        "{output:?}"
    );
}

/// Show with a project takes the same operands: a bare name in any searched
/// file, a file's outline, and a line of a searched file.
#[test]
fn show_takes_selectors_in_a_project() {
    let project = project();
    let output = project.both(&[
        "--show",
        "Store.read",
        "src/lib.ts:7",
        "src/use.ts",
        "outside.ts:1",
    ]);
    let shown = result(&output, 2);
    assert!(
        shown.starts_with(
            "3 of 4 selections found; failed: outside.ts:1\n\n[Store.read] found\nsrc/lib.ts:6:3 method read (Store.read)\n"
        ),
        "{shown}"
    );
    assert!(
        shown.contains("\n\n[src/lib.ts:7] found\nsrc/lib.ts:6:3 method read (Store.read)\n"),
        "{shown}"
    );
    assert!(
        shown
            .contains("\nread one with: tsparse --show --project tsconfig.json src/use.ts:start\n"),
        "{shown}"
    );
}

/// `--call-paths` and `--to` take the same selectors.
#[test]
fn call_paths_take_selectors_for_entries_and_target() {
    let project = project();
    let named = project.both(&["--call-paths", "start", "--to", "parseRow"]);
    // Partial, as the project's test calls a function it only declares.
    let expected = result(&named, 1);
    for (entry, target) in [
        ("src/use.ts:start", "src/lib.ts:parseRow"),
        ("src/use.ts:2:17", "src/lib.ts:1:17"),
        ("src/use.ts:3", "src/lib.ts:2"),
        ("src/use.ts:start", "src/lib.ts:1"),
    ] {
        let output = project.both(&["--call-paths", entry, "--to", target]);
        assert_eq!(result(&output, 1), expected, "{entry} {target}");
    }
    // Several entry points from one operand, in order, as from one each.
    let search = |entries: &[&str]| {
        let args = [&["--call-paths"], entries, &["--to", "parseRow", "--json"]].concat();
        document(&project.both(&args), 1)
    };
    let listed = search(&["src/lib.ts:Store.read,11", "src/use.ts:start"]);
    let reached: Vec<_> = listed["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (entry["name"].as_str().unwrap(), &entry["reaches"]))
        .collect();
    assert_eq!(
        reached,
        [
            ("Store.read", &json!(true)),
            ("pick", &json!(false)),
            ("start", &json!(true)),
        ]
    );
    let apart = search(&["Store.read", "pick", "start"]);
    assert_eq!(listed, apart);
    // A position that is no callable is named as text names a file.
    let elsewhere = project
        .command()
        .current_dir(project.fixture.root.parent().unwrap())
        .args(["--call-paths", "--direct", "--project"])
        .arg(project.fixture.path("tsconfig.json"))
        .arg(format!(
            "{}:1:1",
            project.fixture.path("src/lib.ts").display()
        ))
        .args(["--to", "parseRow"])
        .output()
        .unwrap();
    let directory = project.fixture.root.file_name().unwrap().to_str().unwrap();
    assert_eq!(
        diagnostic(&elsewhere, 1),
        format!("{directory}/tsconfig.json: no callable matches {directory}/src/lib.ts:1:1\n")
    );
    // A line that names no declaration stops the question, which has one
    // answer.
    let output = project.both(&["--call-paths", "src/lib.ts:4", "--to", "parseRow"]);
    assert!(
        diagnostic(&output, 1).starts_with("src/lib.ts:4: 2 declarations match this line;"),
        "{output:?}"
    );
    for (args, expected) in [
        (
            &["--call-paths", "start", "--to", "src/lib.ts:parseRow,a"][..],
            "--to takes one selector",
        ),
        (
            &["--call-paths", "src/use.ts", "--to", "parseRow"],
            "src/use.ts names a file; write src/use.ts:NAME, src/use.ts:LINE or src/use.ts:LINE:COLUMN",
        ),
        (
            &["--call-paths", "start", "--to", "src/use.ts"],
            "src/use.ts names a file; write src/use.ts:NAME",
        ),
    ] {
        let message = diagnostic(&project.run(args), 2);
        assert!(message.contains(expected), "{args:?}: {message}");
    }
}

/// A bare FILE names nothing to search for, and a definition follows one
/// identifier: alone a usage error, and among several one failed selection.
#[test]
fn operands_an_operation_cannot_answer_say_what_to_write() {
    let project = project();
    for operation in ["--references", "--definition", "--type"] {
        let message = diagnostic(&project.run(&[operation, "src/use.ts"]), 2);
        assert!(
            message.contains("src/use.ts names a file; write src/use.ts:NAME, src/use.ts:LINE or src/use.ts:LINE:COLUMN"),
            "{message}"
        );
        let message = diagnostic(&project.run(&[operation]), 2);
        assert!(message.contains("FILE:NAME"), "{message}");
    }
    // The same refusal as of --name, whose command finds the member from a
    // file that only imports its class.
    for file in ["src/lib.ts", "src/use.ts"] {
        for json in [&[][..], &["--json"]] {
            let selector = format!("{file}:Store.read");
            let selector = project.run(&[&["--definition", &selector], json].concat());
            let named = ["--definition", "--name", "Store.read", file];
            let named = project.run(&[&named, json].concat());
            assert_eq!(selector, named);
        }
    }
    let message = diagnostic(&project.run(&["--definition", "src/use.ts:Store.read"]), 2);
    let command = "tsparse --show --project tsconfig.json --name Store.read";
    assert!(
        message.contains("takes one identifier, not Store.read")
            && message.ends_with(&format!("next: {command}\n")),
        "{message}"
    );
    let args: Vec<&str> = command.split(' ').skip(1).collect();
    let shown = result(&project.command().args(args).output().unwrap(), 0);
    assert!(
        shown.starts_with("src/lib.ts:6:3 method read (Store.read)\n"),
        "{shown}"
    );
    let output = project.both(&["--definition", "src/lib.ts:Store.read,parseRow"]);
    let shown = result(&output, 2);
    assert!(
        shown.starts_with("1 of 2 selections found; failed: src/lib.ts:Store.read\n"),
        "{shown}"
    );
    assert!(
        shown.contains("\n\n[src/lib.ts:parseRow] found\n"),
        "{shown}"
    );
}

/// Text names a file under the working directory relative to it and any
/// other absolutely; JSON keeps absolute and project-relative names.
#[test]
fn text_names_files_relative_to_the_working_directory() {
    let project = project();
    let root = &project.fixture.root;
    let src = root.join("src");
    let command = |directory: &Path, args: &[&str]| {
        let mut command = project.command();
        command.current_dir(directory).env_remove("PWD").args(args);
        command.output().unwrap()
    };
    let config = root.join("tsconfig.json");
    let config = config.to_str().unwrap();
    // Under the directory, below it, and beside it.
    let shown = result(&command(root, &["--show", "src/lib.ts:Store.read"]), 0);
    assert!(shown.starts_with("src/lib.ts:6:3 "), "{shown}");
    let shown = result(&command(&src, &["--show", "lib.ts:Store.read"]), 0);
    assert!(shown.starts_with("lib.ts:6:3 "), "{shown}");
    let outside = root.join("outside.ts");
    let outside = outside.to_str().unwrap();
    let shown = result(
        &command(&src, &["--show", &format!("{outside}:outside")]),
        0,
    );
    assert!(shown.starts_with(&format!("{outside}:1:14 ")), "{shown}");
    // `..` leaves the directory, so the file is absolute, as it always was.
    let shown = result(&command(&src, &["--show", "../outside.ts:outside"]), 0);
    assert!(shown.starts_with('/'), "{shown}");
    let shown = result(&command(root, &["--show", "src/../outside.ts:outside"]), 0);
    assert!(!shown.starts_with('/'), "{shown}");
    let empty = root.join("empty");
    std::fs::create_dir(&empty).unwrap();
    // Every project operation, its configuration included.
    for args in [
        &["--references", "parseRow"][..],
        &["--definition", "parseRow"],
        &["--type", "src/lib.ts:parseRow"],
        &["--outline", "-H", "src/lib.ts"],
        &["--show", "Store.read"],
        &["--call-paths", "start", "--to", "parseRow"],
        &["--value-flow", "--sources", "--name", "parseRow"],
        &["--constructs", "--name", "Store"],
        &["--references", "absent"],
        &["--type", "absent"],
        &["--show", "absent"],
        &["--value-flow", "--sources", "--name", "absent"],
        &["--constructs", "--name", "absent"],
        &["--call-paths", "absent", "--to", "parseRow"],
    ] {
        let run = |directory: &Path, config: &str| {
            let args: Vec<String> = args
                .iter()
                .map(|arg| match arg.starts_with("src/") {
                    true if directory != root => format!("{}/{arg}", root.to_str().unwrap()),
                    _ => arg.to_string(),
                })
                .collect();
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let output = command(directory, &[&args, &["--project", config][..]].concat());
            [text(&output.stdout), text(&output.stderr)].concat()
        };
        let relative = run(root, "tsconfig.json");
        assert!(!relative.contains(root.to_str().unwrap()), "{relative}");
        // From a directory that holds none of the files every name is
        // absolute: the same text with the project's directory before each.
        let elsewhere = run(&empty, config);
        assert_ne!(relative, elsewhere, "{args:?}");
        assert!(elsewhere.contains(root.to_str().unwrap()), "{elsewhere}");
        assert_eq!(
            elsewhere.replace(&format!("{}/", root.to_str().unwrap()), ""),
            relative,
            "{args:?}"
        );
    }
    let shown = document(
        &command(root, &["--show", "--json", "src/lib.ts:Store.read"]),
        0,
    );
    assert_eq!(shown["file"], root.join("src/lib.ts").to_str().unwrap());
}

/// A document is the same from any working directory, the commands in it
/// included.
#[test]
fn documents_do_not_depend_on_the_working_directory() {
    let project = project();
    let root = &project.fixture.root;
    let empty = root.join("empty");
    std::fs::create_dir(&empty).unwrap();
    let config = root.join("tsconfig.json");
    let named = |file: &str| root.join(file).to_str().unwrap().to_owned();
    for args in [
        vec!["--show".into(), "run".into()],
        vec!["--show".into(), format!("{}:absent", named("src/lib.ts"))],
        vec!["--show".into(), format!("{}:parseRow", named("src/use.ts"))],
        vec!["--show".into(), format!("{}:7:5", named("src/lib.ts"))],
        vec!["--show".into(), format!("{}:4", named("src/lib.ts"))],
        vec!["--show".into(), format!("{}:9,4", named("src/lib.ts"))],
        vec!["--show".into(), named("src/lib.ts")],
        vec![
            "--definition".into(),
            format!("{}:6:3", named("src/lib.ts")),
        ],
        vec!["--definition".into(), "parseRow".into()],
        vec!["--references".into(), "parseRow".into()],
        vec!["--type".into(), format!("{}:4", named("src/lib.ts"))],
        vec!["--outline".into(), named("src/lib.ts")],
        vec![
            "--call-paths".into(),
            "start".into(),
            "--to".into(),
            "parseRow".into(),
        ],
    ] {
        let run = |directory: &Path| {
            let output = project
                .command()
                .current_dir(directory)
                .args(&args)
                .args(["--json", "--project", config.to_str().unwrap()])
                .output()
                .unwrap();
            assert_eq!(text(&output.stderr), "", "{args:?}");
            text(&output.stdout)
        };
        assert_eq!(run(root), run(&empty), "{args:?}");
    }
    // A member's search names its file absolutely, and as text names it.
    let args = ["--definition", "src/lib.ts:6:3"];
    let shown = document(&project.both(&[&args[..], &["--json"]].concat()), 1);
    assert_eq!(
        shown["next"]["argv"],
        json!([
            "tsparse",
            "--references",
            "--project",
            "tsconfig.json",
            "--at",
            format!("{}:6:3", named("src/lib.ts")),
        ])
    );
    let command = "tsparse --references --project tsconfig.json --at src/lib.ts:6:3";
    let shown = diagnostic(&project.both(&args), 1);
    assert!(shown.ends_with(&format!("{command}\n")), "{shown}");
}

/// A working directory reached through a symbolic link: names given either
/// way under it are relative, and a stale or false `PWD` is not believed.
#[cfg(unix)]
#[test]
fn a_linked_working_directory_still_gives_relative_names() {
    let fixture = fixture();
    let real = fixture.path("src");
    let link = fixture.path("linked");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let show = |pwd: Option<&Path>, operand: &str| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
        command
            .args(["--show", operand])
            .current_dir(&link)
            .env_remove("PWD")
            .stdin(Stdio::null());
        if let Some(pwd) = pwd {
            command.env("PWD", pwd);
        }
        let shown = result(&command.output().unwrap(), 0);
        shown.lines().next().unwrap().to_owned()
    };
    let linked = format!("{}:parseRow", link.join("a.ts").display());
    let through_real = format!("{}:parseRow", real.join("a.ts").display());
    let relative = "a.ts:1:17 function parseRow";
    assert_eq!(show(None, "a.ts:parseRow"), relative);
    assert_eq!(show(Some(&link), "a.ts:parseRow"), relative);
    assert_eq!(show(Some(&link), &linked), relative);
    assert_eq!(show(Some(&link), &through_real), relative);
    let absolute = format!("{}:1:17 function parseRow", link.join("a.ts").display());
    assert_eq!(show(None, &linked), absolute);
    // A `PWD` that names another directory.
    assert_eq!(show(Some(&fixture.root), &linked), absolute);
    assert_eq!(show(Some(Path::new("linked")), &linked), absolute);
}

/// A printed command runs as printed, also for a file whose relative name
/// begins with `-` or needs quoting.
#[test]
fn printed_commands_run_from_the_working_directory() {
    // Too long to print, so that an ambiguous name lists commands.
    let body = "    work();\n".repeat(49);
    let source =
        format!("class A {{\n  run() {{\n{body}  }}\n}}\nclass B {{\n  run() {{\n{body}  }}\n}}\n");
    let fixture = Fixture::new(&[
        ("-dash.ts", &source),
        ("a b's.ts", &source),
        ("a:b.ts", &source),
        ("src/x.ts", &source),
    ]);
    for (file, name) in ["./-dash.ts", "a b's.ts", "a:b.ts", "src/x.ts"]
        .iter()
        // The candidates of a name, and the names close to one.
        .flat_map(|file| [(file, "run"), (file, "C.run")])
    {
        let output = tsparse(&fixture.root, &["--show", &format!("{file}:{name}")]);
        let listed = diagnostic(&output, 1);
        let commands: Vec<&str> = listed
            .lines()
            .filter(|row| row.contains(" method run "))
            .map(|row| &row[row.find("tsparse ").unwrap()..])
            .collect();
        assert_eq!(commands.len(), 2, "{listed}");
        for (command, (line, class)) in commands.iter().zip([(2, "A"), (55, "B")]) {
            let script = command.replacen("tsparse", "\"$0\"", 1);
            let output = Command::new("sh")
                .args(["-c", &script])
                .arg(env!("CARGO_BIN_EXE_tsparse"))
                .current_dir(&fixture.root)
                .output()
                .unwrap();
            let shown = result(&output, 0);
            assert!(
                shown.starts_with(&format!("{file}:{line}:3 method run ({class}.run)\n")),
                "{command}: {shown}"
            );
        }
    }
}
