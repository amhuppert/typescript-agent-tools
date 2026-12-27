//! `--references -` (`docs/agent-reading-design.md`, "4. Who uses these"): who
//! uses what the lines of a search, of the compiler, of a stack trace or of
//! this tool name. `src/cli/search_line.rs` owns the grammar of the lines,
//! which `tests/search_input.rs` tests, and `tests/reference_filters.rs` the
//! filters; every case here asserts what the command prints. A name that a
//! line's column is on is searched, and otherwise the declaration around the
//! line, as `FILE:LINE` selects it.
#![cfg(unix)]
mod support;

use serde_json::Value;
use std::io::Write as _;
use std::process::{Output, Stdio};
use support::service::Service;

const ROWS: &str = "\
export function toRow(line: string) {
  const size = line.length;
  return { line, size };
}

export function parseRow(line: string) {
  return toRow(line).line;
}

export class Table {
  constructor(public id: number) {}
  read() {
    return this.id;
  }
}
";
const USE: &str = "\
import { toRow, parseRow } from \"./rows\";
import { Table } from \"./rows\";

/* é😀 */ export const first = toRow(\"a\");
export const second = () => parseRow(\"b\");
export const third = new Table(1).id;
";
const TEST: &str = "\
import { toRow } from \"./rows\";
toRow(\"t\");
export const inTest = 1;
inTest;
";
const STORY: &str = "\
import { toRow } from \"./rows\";
toRow(\"s\");
";

const FILES: &[(&str, &str)] = &[
    ("src/rows.ts", ROWS),
    ("src/use.ts", USE),
    ("src/rows.test.ts", TEST),
    ("src/rows.stories.ts", STORY),
];

/// `--references --project tsconfig.json ARGS` with `input`, the same through
/// the service and loaded directly.
fn ask(service: &Service, args: &[&str], input: &str) -> Output {
    let run = |entry: &[&str]| {
        let mut child = service
            .command()
            .args(["--references", "--project", "tsconfig.json"])
            .args(args)
            .args(entry)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // A command that refuses its input may leave it unread.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        child.wait_with_output().unwrap()
    };
    let direct = run(&["--direct"]);
    let served = run(&[]);
    // A command that is printed repeats the flags of its request.
    let text = |bytes: &[u8]| {
        String::from_utf8(bytes.to_vec())
            .unwrap()
            .replace(" --direct", "")
    };
    assert_eq!(
        served.status.code(),
        direct.status.code(),
        "{served:?} {direct:?}"
    );
    assert_eq!(text(&served.stdout), text(&direct.stdout));
    assert_eq!(text(&served.stderr), text(&direct.stderr));
    served
}

/// The stdout and stderr of an answer that exits with `code`.
fn streams(output: &Output, code: i32) -> (String, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    (text(&output.stdout), text(&output.stderr))
}

/// The first line of the answer to several selections, and each heading with
/// what stands below it.
fn sections(stdout: &str) -> (String, Vec<(String, String)>) {
    let mut parts = stdout.split("\n\n[");
    let first = parts.next().unwrap().trim_end().to_owned();
    let sections = parts.map(|part| {
        let (heading, body) = part.split_once('\n').unwrap();
        (format!("[{heading}"), format!("{}\n", body.trim_end()))
    });
    (first, sections.collect())
}

/// The input has the answers `expected`, `(HEADING, SELECTOR)` each: below a
/// heading stands what its own selector alone prints, which has the
/// occurrences of SELECTOR.
fn answers(service: &Service, flags: &[&str], input: &str, expected: &[(&str, &str)]) -> String {
    let output = ask(service, &[flags, &["-"]].concat(), input);
    let code = output.status.code().unwrap();
    let (stdout, stderr) = streams(&output, code);
    let (first, sections) = sections(&stdout);
    assert_eq!(
        first.split(';').next().unwrap(),
        format!("{0} of {0} selections found", expected.len()),
        "{stdout}{stderr}"
    );
    let headings: Vec<&str> = sections.iter().map(|(heading, _)| &**heading).collect();
    let expect: Vec<&str> = expected.iter().map(|(heading, _)| *heading).collect();
    assert_eq!(headings, expect, "{stdout}");
    let alone = |selector: &str| {
        let output = ask(service, &[flags, &[selector]].concat(), "");
        String::from_utf8(output.stdout).unwrap()
    };
    let occurrences = |selector: &str| alone(selector).split_once('\n').unwrap().1.to_owned();
    for ((heading, body), (_, selector)) in sections.iter().zip(expected) {
        assert_eq!(body.split_once('\n').unwrap().1, occurrences(selector));
        let label = heading.trim_start_matches('[').split([' ', ']']).next();
        assert_eq!(*body, alone(label.unwrap()), "{heading}");
    }
    stderr
}

#[test]
fn a_symbol_that_several_lines_name_is_answered_once() {
    let service = Service::new(FILES);
    let input = "\
src/rows.ts:toRow
src/rows.ts:parseRow
src/rows.ts:1
src/use.ts:4:32
src/rows.ts:Table.id
src/use.ts:6:35
src/rows.ts:toRow
Table.id
";
    // A name without a file says nothing here, as for `--show -`.
    let stderr = answers(
        &service,
        &[],
        input,
        &[
            ("[src/rows.ts:toRow and 3 more] found", "src/rows.ts:toRow"),
            ("[src/rows.ts:parseRow] found", "src/rows.ts:parseRow"),
            (
                "[src/rows.ts:Table.id and 1 more] found",
                "src/rows.ts:Table.id",
            ),
        ],
    );
    assert_eq!(
        stderr,
        "-: 1 of 8 lines names nothing in a TypeScript or JavaScript file and was skipped\n"
    );
    // The project is loaded once for all of them.
    assert_eq!(service.generation(), 1);
}

#[test]
fn a_hit_searches_the_name_at_its_column_or_else_the_declaration_around_it() {
    let service = Service::new(FILES);
    // `rg -n toRow`, whose lines have no column. An import of several names
    // lists them, as the operand does.
    let hits = "\
src/rows.ts:1:export function toRow(line: string) {
src/rows.ts:7:  return toRow(line).line;
src/use.ts:4:/* é😀 */ export const first = toRow(\"a\");
";
    answers(
        &service,
        &[],
        hits,
        &[
            ("[src/rows.ts:1] found", "src/rows.ts:toRow"),
            ("[src/rows.ts:7] found", "src/rows.ts:parseRow"),
            ("[src/use.ts:4] found", "src/use.ts:first"),
        ],
    );
    // `rg --column toRow`, `rg -o --column` and `rg --column 'return toRow'`:
    // the column counts bytes, and the heading has the one to select by.
    for (line, heading, selector) in [
        (
            "src/rows.ts:7:10:  return toRow(line).line;",
            "src/rows.ts:7:10",
            "src/rows.ts:toRow",
        ),
        (
            "src/use.ts:4:35:/* é😀 */ export const first = toRow(\"a\");",
            "src/use.ts:4:32",
            "src/rows.ts:toRow",
        ),
        (
            "src/use.ts:4:35:toRow",
            "src/use.ts:4:32",
            "src/rows.ts:toRow",
        ),
        (
            "src/rows.ts:7:3:  return toRow(line).line;",
            "src/rows.ts:7",
            "src/rows.ts:parseRow",
        ),
        (
            "src/rows.ts:12:3:  read() {",
            "src/rows.ts:12:3",
            "src/rows.ts:Table.read",
        ),
        // `tsc`, whose column counts UTF-16 units.
        (
            "src/use.ts(4,32): error TS2345: Argument",
            "src/use.ts:4:32",
            "src/rows.ts:toRow",
        ),
        (
            "src/use.ts:4:32 - error TS2345: Argument",
            "src/use.ts:4:32",
            "src/rows.ts:toRow",
        ),
        (
            "src/rows.ts(7,3): error TS2322: Type",
            "src/rows.ts:7",
            "src/rows.ts:parseRow",
        ),
        // A stack trace.
        (
            "    at parseRow (src/rows.ts:7:10)",
            "src/rows.ts:7:10",
            "src/rows.ts:toRow",
        ),
        (
            "    at parseRow (src/rows.ts:7:3)",
            "src/rows.ts:7",
            "src/rows.ts:parseRow",
        ),
    ] {
        answers(
            &service,
            &[],
            &format!("{line}\n"),
            &[(&format!("[{heading}] found"), selector)],
        );
    }
}

/// `rg` counts a column without the byte order mark, as it prints the line.
#[test]
fn a_column_counts_from_the_start_of_the_text() {
    let service = Service::new(&[
        ("a.ts", "\u{feff}export const one = 1, two = one;\n"),
        (
            "b.ts",
            "export const n = { a: 12 };\n// 5:n\nconst m = 5;\n",
        ),
    ]);
    answers(
        &service,
        &[],
        "a.ts:1:23:export const one = 1, two = one;\na.ts:1:26:\u{feff}export const one = 1, two = one;\n",
        &[("[a.ts:1:23 and 1 more] found", "a.ts:two")],
    );
    // A text may begin as a column does: here the line says `5:n`, and is of
    // the declaration below.
    answers(
        &service,
        &[],
        "b.ts:2:5:n\n",
        &[("[b.ts:2] found", "b.ts:m")],
    );
}

/// The rows of this tool search what they name.
#[test]
fn rows_of_tsparse_search_what_they_name() {
    let service = Service::new(FILES);
    let answer = |args: &[&str]| {
        let output = service.command().args(args).output().unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    // An outline has a row for each declaration. One that no reference can
    // name fails, as its line does, and a parameter property is the member.
    let outline = answer(&["--outline", "-H", "--all", "src/rows.ts"]);
    let output = ask(&service, &["-"], &outline);
    let (stdout, stderr) = streams(&output, 1);
    let (_, found) = sections(&stdout);
    let found: Vec<&str> = found.iter().map(|(heading, _)| &**heading).collect();
    assert_eq!(
        found,
        [
            "[src/rows.ts:1:17] found",
            "[src/rows.ts:2:9] found",
            "[src/rows.ts:6:17] found",
            "[src/rows.ts:10:14] found",
            "[src/rows.ts:11:3] failed",
            "[src/rows.ts:11:15] found",
            "[src/rows.ts:12:3] found",
        ],
        "{outline}{stdout}"
    );
    let (_, bodies) = sections(&stdout);
    assert!(bodies[5].1.contains("src/use.ts:6:35 use id"), "{stdout}");
    assert_eq!(stderr, "");
    // Each occurrence of a symbol is one of it, and so is a definition.
    for args in [
        &[
            "--references",
            "--project",
            "tsconfig.json",
            "src/rows.ts:toRow",
        ][..],
        &[
            "--definition",
            "--project",
            "tsconfig.json",
            "src/use.ts:4:32",
        ],
    ] {
        let rows = answer(args);
        let output = ask(&service, &["-"], &rows);
        let (stdout, _) = streams(&output, 0);
        let (first, found) = sections(&stdout);
        assert_eq!(
            (&*first, found.len()),
            ("1 of 1 selections found", 1),
            "{rows}{stdout}"
        );
        assert!(found[0].1.contains("src/use.ts:4:32 use toRow"), "{stdout}");
    }
    // The members of a type.
    let members = answer(&[
        "--type",
        "--expand",
        "--project",
        "tsconfig.json",
        "src/rows.ts:Table",
    ]);
    let output = ask(&service, &["-"], &members);
    let (stdout, _) = streams(&output, output.status.code().unwrap());
    assert!(
        stdout.contains("[src/rows.ts:12:3] found"),
        "{members}{stdout}"
    );
}

/// `tsparse --outline FILE --jsonl | jq -r .selector`: the declarations of a
/// file, each with its uses.
#[test]
fn the_selectors_of_rows_of_json_search_each_declaration() {
    let service = Service::new(FILES);
    let rows = service
        .command()
        .args(["--outline", "src/rows.ts", "--jsonl", "--depth", "1"])
        .output()
        .unwrap();
    let rows = String::from_utf8(rows.stdout).unwrap();
    let selectors: String = rows
        .lines()
        .map(|row| {
            let row: Value = serde_json::from_str(row).unwrap();
            format!("{}\n", row["selector"].as_str().unwrap())
        })
        .collect();
    let stderr = answers(
        &service,
        &[],
        &selectors,
        &[
            ("[src/rows.ts:toRow] found", "src/rows.ts:toRow"),
            ("[src/rows.ts:parseRow] found", "src/rows.ts:parseRow"),
            ("[src/rows.ts:Table] found", "src/rows.ts:Table"),
        ],
    );
    assert_eq!(stderr, "");
}

/// What a line says is gone, a line that names nothing, a name that is not
/// there and a name with several declarations: each is told, the others are
/// answered, and the exit code is the highest.
#[test]
fn what_is_skipped_stale_or_missed_hides_no_answer() {
    let service = Service::new(FILES);
    let input = "\
src/rows.ts:toRow
src/rows.ts:9:export function toRow(line: string) {
src/rows.ts:nothing
README.md:3:toRow
src/use.ts:1:import { toRow, parseRow } from \"./rows\";
src/rows.ts:9:export function toRow(line: string) {
";
    let output = ask(&service, &["-"], input);
    let (stdout, stderr) = streams(&output, 1);
    let (first, found) = sections(&stdout);
    assert_eq!(
        first,
        "1 of 4 selections found; failed: src/rows.ts:9, src/use.ts:1; no match: src/rows.ts:nothing"
    );
    assert_eq!(found[0].0, "[src/rows.ts:toRow] found");
    assert!(
        stderr.starts_with(
            "-: 1 of 6 lines names nothing in a TypeScript or JavaScript file and was skipped\n"
        ),
        "{stderr}"
    );
    assert!(
        stderr.contains(
            "src/rows.ts:9:1: the text that the search printed is not on this line: the file changed"
        ),
        "{stderr}"
    );
    for listed in ["src/use.ts:1:10", "src/use.ts:1:17"] {
        assert!(found[2].1.contains(listed), "{stdout}");
    }
    // A file that the project does not search is exit 2, whatever else is.
    let output = ask(&service, &["-"], "src/rows.ts:toRow\nsrc/absent.ts:3:x\n");
    let (stdout, _) = streams(&output, 2);
    assert!(stdout.contains("[src/rows.ts:toRow] found"), "{stdout}");
    assert!(
        stdout.contains(
            "[src/absent.ts:3] failed\nsrc/absent.ts: not one of the project's searched files"
        ),
        "{stdout}"
    );
    // A whole file is no symbol.
    let output = ask(&service, &["-"], "src/rows.ts:toRow\nsrc/use.ts\n");
    let (stdout, _) = streams(&output, 2);
    assert!(stdout.contains("[src/rows.ts:toRow] found"), "{stdout}");
    assert!(
        stdout.contains("src/use.ts names a file; write src/use.ts:NAME"),
        "{stdout}"
    );
}

#[test]
fn a_partial_search_is_the_exit_code_of_the_list() {
    let service = Service::new(&[
        (
            "a.ts",
            "export interface P { b: number }\nexport function f() {}\nf();\n",
        ),
        ("c.ts", "export const y = nope.b;\n"),
    ]);
    let output = ask(&service, &["-"], "a.ts:f\na.ts:P.b\n");
    let (stdout, _) = streams(&output, 1);
    assert!(
        stdout.starts_with("2 of 2 selections found; partial: a.ts:P.b\n"),
        "{stdout}"
    );
}

#[test]
fn the_filters_and_the_limit_are_of_each_selection() {
    let service = Service::new(FILES);
    let stderr = answers(
        &service,
        &["--no-tests"],
        "src/rows.ts:toRow\nsrc/rows.test.ts:3:14\n",
        &[
            ("[src/rows.ts:toRow] found", "src/rows.ts:toRow"),
            ("[src/rows.test.ts:3:14] found", "src/rows.test.ts:inTest"),
        ],
    );
    assert_eq!(stderr, "");
    let output = ask(&service, &["--no-tests", "-"], "src/rows.ts:toRow\n");
    let (stdout, _) = streams(&output, 0);
    assert!(
        !stdout.contains("rows.test.ts") && !stdout.contains("rows.stories.ts"),
        "{stdout}"
    );
    let output = ask(
        &service,
        &["--limit", "1", "-"],
        "src/rows.ts:toRow\nsrc/rows.ts:parseRow\n",
    );
    let (stdout, stderr) = streams(&output, 0);
    assert!(
        stdout
            .starts_with("2 of 2 selections found; cut: src/rows.ts:toRow, src/rows.ts:parseRow\n"),
        "{stdout}"
    );
    for selector in ["src/rows.ts:toRow", "src/rows.ts:parseRow"] {
        assert!(
            stderr.contains(&format!(
                "see all with: tsparse --references --project tsconfig.json --limit all {selector}\n"
            )),
            "{stderr}"
        );
    }
}

#[test]
fn a_document_has_the_selectors_of_each_answer() {
    let service = Service::new(FILES);
    let output = ask(
        &service,
        &["--json", "-"],
        "src/rows.ts:toRow\n\nsrc/use.ts:4:35:toRow\nsrc/rows.ts:parseRow\nsrc/rows.ts:9:gone\n",
    );
    let (stdout, stderr) = streams(&output, 1);
    assert_eq!(stderr, "");
    let document: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(document["operation"], "references");
    assert_eq!(
        (&document["found"], &document["skipped"]),
        (&2.into(), &1.into())
    );
    let results = document["results"].as_array().unwrap();
    let named: Vec<_> = results
        .iter()
        .map(|result| {
            (
                result["selector"].as_str().unwrap(),
                result.get("others").cloned(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            (
                "src/rows.ts:toRow",
                Some(serde_json::json!(["src/use.ts:4:32"]))
            ),
            ("src/rows.ts:parseRow", None),
            ("src/rows.ts:9", None),
        ]
    );
    assert_eq!(results[2]["error"]["kind"], "LineMismatch");
}

#[test]
fn input_that_selects_nothing_exits_1() {
    let service = Service::new(FILES);
    let names =
        "; names go on the command line, as in tsparse --references --project TSCONFIG NAME…";
    for (input, why, names) in [
        ("", "the input is empty", ""),
        (
            "README.md\n",
            "its one line names nothing in a TypeScript or JavaScript file",
            names,
        ),
        // A name alone may be a word of a message.
        (
            "Table.read\ntoRow\n",
            "none of its 2 lines names anything in a TypeScript or JavaScript file",
            names,
        ),
    ] {
        let output = ask(&service, &["-"], input);
        assert_eq!(
            streams(&output, 1),
            (
                String::new(),
                format!(
                    "-: nothing is selected: {why}; pipe in a search, as in rg -n PATTERN DIR | tsparse --references --project TSCONFIG -{names}\n"
                )
            )
        );
        let (stdout, _) = streams(&ask(&service, &["--json", "-"], input), 1);
        let document: Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!(document["results"], serde_json::json!([]), "{document}");
    }
}
