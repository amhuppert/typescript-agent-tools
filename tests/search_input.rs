//! Input from a search: `--show -`, `--outline -`, and a pasted line of a
//! search as the operand of `--show`. The grammar of the lines is
//! `src/cli/search_line.rs`'s and what they select `src/cli/hits.rs`'s;
//! every case here asserts what the command prints. The searches are stored
//! as ripgrep 14.1.1, GNU grep 3.12, git 2.53.0 and TypeScript 7.0.2 printed
//! them, run in the fixture's directory, so that no test needs those tools.
mod support;

use serde_json::{Value, json};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::Fixture;
use support::service::Service;

const STORE: &str = "\
import { z } from \"zod\";

export function claimOne(id: string) {
\tconst at = 12;
\treturn { id, at, url: \"http://x:80/a.ts:3:4: y\" };
}

export const releaseClaim = (id: string) => {
  return claimOne(id);
};
";
const SPACE: &str = "\
export interface P {
  claimOne(id: string): void;

  b: number;
}
";
const CRLF: &str = "const claimOne = 1;\r\nfunction f() {\r\n  return claimOne;\r\n}\r\n";
const NOTES: &str = "# claimOne\n\nsee src/store.ts:3: claimOne\n";
const BAD: &str = "\
export const odd: string = 1;
export function g(): { a: { b: number } } {
  return { a: { b: \"x\" } };
}
";

/// So that a project resolves what `STORE` imports.
const ZOD: (&str, &str) = (
    "src/zod.d.ts",
    "declare module \"zod\" { export const z: unknown; }\n",
);

const FILES: &[(&str, &str)] = &[
    ZOD,
    ("src/store.ts", STORE),
    ("src/with space.ts", SPACE),
    ("src/crlf.ts", CRLF),
    ("src/notes.md", NOTES),
    ("src/bad.ts", BAD),
];

fn fixture() -> Fixture {
    Fixture::new(FILES)
}

/// What `rg -n claimOne src`, `grep -rn` and `git grep -n` print.
const RG_N: &str = "\
src/crlf.ts:1:const claimOne = 1;\r
src/crlf.ts:3:  return claimOne;\r
src/notes.md:1:# claimOne
src/notes.md:3:see src/store.ts:3: claimOne
src/store.ts:3:export function claimOne(id: string) {
src/store.ts:9:  return claimOne(id);
src/with space.ts:2:  claimOne(id: string): void;
";
/// The operands that select what the hits of `RG_N` do.
const RG_N_SELECTS: &[&str] = &[
    "src/crlf.ts:1",
    "src/crlf.ts:3",
    "src/store.ts:3",
    "src/store.ts:9",
    "src/with space.ts:2",
];
const SKIPPED_2_OF_7: &str =
    "-: 2 of 7 lines name nothing in a TypeScript or JavaScript file and were skipped\n";

fn command(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
    command.current_dir(directory).stdin(Stdio::null());
    command
}

fn tsparse(directory: &Path, args: &[&str]) -> Output {
    command(directory).args(args).output().unwrap()
}

/// `command` with `input` piped into it.
fn piped(command: &mut Command, input: &[u8]) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_vec();
    // A command that refuses its input may leave it unread.
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    output
}

fn pipe(directory: &Path, args: &[&str], input: impl AsRef<[u8]>) -> Output {
    piped(command(directory).args(args), input.as_ref())
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The stdout and stderr of a command that exits with `code`.
fn streams(output: &Output, code: i32) -> (String, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    (text(&output.stdout), text(&output.stderr))
}

/// The stdout of a command that exits with `code` and says nothing on
/// stderr.
fn result(output: &Output, code: i32) -> String {
    let (stdout, stderr) = streams(output, code);
    assert_eq!(stderr, "", "{output:?}");
    stdout
}

/// The stderr of a command that exits with `code` and prints no result.
fn diagnostic(output: &Output, code: i32) -> String {
    let (stdout, stderr) = streams(output, code);
    assert_eq!(stdout, "", "{output:?}");
    stderr
}

fn document(output: &Output, code: i32) -> Value {
    serde_json::from_str(&result(output, code)).unwrap()
}

/// What `--show` prints of `operands`, which are found.
fn shown(directory: &Path, operands: &[&str], flags: &[&str]) -> String {
    result(
        &tsparse(directory, &[&["--show"], operands, flags].concat()),
        0,
    )
}

/// The declarations around the hits, each once, in the order of the hits,
/// as the same selections are printed when they are operands.
#[test]
fn a_search_shows_the_declarations_around_its_hits() {
    let fixture = fixture();
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], RG_N), 0);
    assert_eq!(
        stdout,
        "\
5 of 5 selections found

[src/crlf.ts:1] found
src/crlf.ts:1:7 variable claimOne
1 | const claimOne = 1;

[src/crlf.ts:3] found
src/crlf.ts:2:10 function f
2 | function f() {
3 |   return claimOne;
4 | }

[src/store.ts:3] found
src/store.ts:3:17 function claimOne
3 | export function claimOne(id: string) {
4 | \tconst at = 12;
5 | \treturn { id, at, url: \"http://x:80/a.ts:3:4: y\" };
6 | }

[src/store.ts:9] found
src/store.ts:8:14 variable releaseClaim
 8 | export const releaseClaim = (id: string) => {
 9 |   return claimOne(id);
10 | };

[src/with space.ts:2] found
src/with space.ts:1:18 interface P
1 | export interface P {
2 |   claimOne(id: string): void;
3 |
4 |   b: number;
5 | }
"
    );
    assert_eq!(stderr, SKIPPED_2_OF_7);
    assert_eq!(stdout, shown(&fixture.root, RG_N_SELECTS, &[]));
}

/// What each tool prints of the same search, and how many of its lines name
/// nothing.
#[test]
fn every_form_of_a_search_selects_the_same() {
    let fixture = fixture();
    let expected = shown(&fixture.root, RG_N_SELECTS, &[]);
    let vimgrep = "\
src/crlf.ts:1:7:const claimOne = 1;\r
src/crlf.ts:3:10:  return claimOne;\r
src/notes.md:1:3:# claimOne
src/notes.md:3:21:see src/store.ts:3: claimOne
src/store.ts:3:17:export function claimOne(id: string) {
src/store.ts:9:10:  return claimOne(id);
src/with space.ts:2:3:  claimOne(id: string): void;
";
    let only_matching = "\
src/crlf.ts:1:claimOne
src/crlf.ts:3:claimOne
src/notes.md:1:claimOne
src/notes.md:3:claimOne
src/store.ts:3:claimOne
src/store.ts:9:claimOne
src/with space.ts:2:claimOne
";
    let context = "\
src/crlf.ts:1:const claimOne = 1;\r
src/crlf.ts-2-function f() {\r
src/crlf.ts:3:  return claimOne;\r
src/crlf.ts-4-}\r
--
src/notes.md:1:# claimOne
src/notes.md-2-see src/a.ts:12: claimOne
src/notes.md:3:see src/store.ts:3: claimOne
--
src/store.ts-2-
src/store.ts:3:export function claimOne(id: string) {
src/store.ts-4-\tconst at = 12;
src/store.ts-5-\treturn { id, at, url: \"http://x:80/a.ts:3:4: y\" };
--
src/store.ts-8-export const releaseClaim = (id: string) => {
src/store.ts:9:  return claimOne(id);
src/store.ts-10-};
--
src/with space.ts-1-export interface P {
src/with space.ts:2:  claimOne(id: string): void;
src/with space.ts-3-
";
    let cut = "\
src/crlf.ts:1:const claimOne =
src/crlf.ts:3:  return claimOn
src/notes.md:1:# claimOne
src/notes.md:3:see src/store.t
src/store.ts:3:export function
src/store.ts:9:  return claimO
src/with space.ts:2:  claimOne
";
    let stats = format!("{RG_N}\n7 matches\n7 matched lines\n0.003458 seconds\n");
    let rg_color = "\
\x1b[0m\x1b[35msrc/crlf.ts\x1b[0m:\x1b[0m\x1b[32m1\x1b[0m:const \x1b[0m\x1b[1m\x1b[31mclaimOne\x1b[0m = 1;\r
\x1b[0m\x1b[35msrc/crlf.ts\x1b[0m:\x1b[0m\x1b[32m3\x1b[0m:  return \x1b[0m\x1b[1m\x1b[31mclaimOne\x1b[0m;\r
\x1b[0m\x1b[35msrc/notes.md\x1b[0m:\x1b[0m\x1b[32m1\x1b[0m:# \x1b[0m\x1b[1m\x1b[31mclaimOne\x1b[0m
\x1b[0m\x1b[35msrc/store.ts\x1b[0m:\x1b[0m\x1b[32m3\x1b[0m:export function \x1b[0m\x1b[1m\x1b[31mclaimOne\x1b[0m(id: string) {
\x1b[0m\x1b[35msrc/store.ts\x1b[0m:\x1b[0m\x1b[32m9\x1b[0m:  return \x1b[0m\x1b[1m\x1b[31mclaimOne\x1b[0m(id);
\x1b[0m\x1b[35msrc/with space.ts\x1b[0m:\x1b[0m\x1b[32m2\x1b[0m:  \x1b[0m\x1b[1m\x1b[31mclaimOne\x1b[0m(id: string): void;
";
    let grep_color = "\
\x1b[35m\x1b[Ksrc/crlf.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K1\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[Kconst \x1b[01;31m\x1b[KclaimOne\x1b[m\x1b[K = 1;\r
\x1b[35m\x1b[Ksrc/crlf.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K3\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K  return \x1b[01;31m\x1b[KclaimOne\x1b[m\x1b[K;\r
\x1b[35m\x1b[Ksrc/store.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K3\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[Kexport function \x1b[01;31m\x1b[KclaimOne\x1b[m\x1b[K(id: string) {
\x1b[35m\x1b[Ksrc/store.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K9\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K  return \x1b[01;31m\x1b[KclaimOne\x1b[m\x1b[K(id);
\x1b[35m\x1b[Ksrc/with space.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K2\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K  \x1b[01;31m\x1b[KclaimOne\x1b[m\x1b[K(id: string): void;
";
    let git_color = "\
\x1b[35msrc/crlf.ts\x1b[m\x1b[36m:\x1b[m\x1b[32m1\x1b[m\x1b[36m:\x1b[mconst \x1b[1;31mclaimOne\x1b[m = 1;\r
\x1b[35msrc/crlf.ts\x1b[m\x1b[36m:\x1b[m\x1b[32m3\x1b[m\x1b[36m:\x1b[m  return \x1b[1;31mclaimOne\x1b[m;\r
\x1b[35msrc/store.ts\x1b[m\x1b[36m:\x1b[m\x1b[32m3\x1b[m\x1b[36m:\x1b[mexport function \x1b[1;31mclaimOne\x1b[m(id: string) {
\x1b[35msrc/store.ts\x1b[m\x1b[36m:\x1b[m\x1b[32m9\x1b[m\x1b[36m:\x1b[m  return \x1b[1;31mclaimOne\x1b[m(id);
\x1b[35msrc/with space.ts\x1b[m\x1b[36m:\x1b[m\x1b[32m2\x1b[m\x1b[36m:\x1b[m  \x1b[1;31mclaimOne\x1b[m(id: string): void;
";
    let omitted = "\
src/crlf.ts:1:[Omitted long matching line]
src/crlf.ts:3:  return clai [... omitted end of long line]
src/store.ts:3:export function  [... 1 more match]
src/store.ts:9:[Omitted long line with 1 matches]
src/with space.ts:2:claimOne(id: string): void;
";
    let crlf = RG_N.replace("\r\n", "\n").replace('\n', "\r\n");
    let selectors = RG_N_SELECTS.join("\n");
    for (tool, input, skipped) in [
        ("rg --vimgrep", vimgrep, "2 of 7 lines name"),
        ("rg -o -n", only_matching, "2 of 7 lines name"),
        ("rg -n -C 1", context, "16 of 21 lines name"),
        ("rg -n | cut -c1-30", cut, "2 of 7 lines name"),
        ("rg -n --stats", &stats, "6 of 11 lines name"),
        ("rg -n --color always", rg_color, "1 of 6 lines names"),
        ("grep -rn --color=always", grep_color, ""),
        ("git grep -n --color=always", git_color, ""),
        ("rg -n -M 20 and rg -n --trim", omitted, ""),
        ("a pipe that writes CRLF", &crlf, "2 of 7 lines name"),
        ("selectors", &selectors, ""),
        ("no final line break", RG_N.trim_end(), "2 of 7 lines name"),
        (
            "a byte order mark",
            &format!("\u{feff}{RG_N}"),
            "2 of 7 lines name",
        ),
    ] {
        let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], input), 0);
        assert_eq!(stdout, expected, "{tool}");
        let verb = if skipped.ends_with('s') && skipped.starts_with("1 ") {
            "was"
        } else {
            "were"
        };
        let expected = match skipped {
            "" => String::new(),
            skipped => format!(
                "-: {skipped} nothing in a TypeScript or JavaScript file and {verb} skipped\n"
            ),
        };
        assert_eq!(stderr, expected, "{tool}");
    }
}

/// The rows that this tool prints are input too: one of `--outline` or of a
/// long `--show -` is its declaration, and an occurrence of `--references`
/// the code around it.
#[test]
fn rows_of_tsparse_select_what_they_name() {
    let store = "\
export class Store {
  constructor(private readonly limit: number) {}
  read(id: string) {
    return id + this.limit;
  }
}
export function createStore(limit: number) { return new Store(limit); }
export { createStore as makeStore };
";
    let app = "\
import { createStore, makeStore as make } from \"./store\";
import { gone } from \"./gone\";

export function main() {
  const store = createStore(1);
  return store.read(\"a\") + make(2).read(\"b\") + gone;
}

[1].map((one) => {
  return one;
});
";
    let service = Service::new(&[("src/store.ts", store), ("src/app.ts", app)]);
    let root = &service.fixture.root;
    let rows = result(&tsparse(root, &["--outline", "src", "--all"]), 0);
    assert!(rows.lines().count() > 9, "{rows}");
    for row in rows.lines() {
        let place = row.split(' ').next().unwrap();
        // An import or export has its line, which holds one statement here.
        let kind = row.split(' ').nth(1).unwrap();
        let selector = match kind {
            "import" | "export" => place.rsplit_once(':').unwrap().0,
            _ => place,
        };
        let stdout = result(&pipe(root, &["--show", "-"], format!("{row}\n")), 0);
        let expected = shown(root, &[selector], &[]);
        assert_eq!(
            stdout,
            format!("1 of 1 selections found\n\n[{selector}] found\n{expected}"),
            "{row}"
        );
        assert_eq!(
            result(&tsparse(root, &["--show", row]), 0),
            expected,
            "{row}"
        );
    }
    // All rows at once: nothing is lost, and nothing is said to be missing.
    let (stdout, stderr) = streams(&pipe(root, &["--show", "-"], &rows), 0);
    assert_eq!(stderr, "");
    assert!(stdout.contains("  read(id: string) {\n"), "{stdout}");
    // One file's rows name no file without the flag that adds it.
    let one = result(&tsparse(root, &["--outline", "src/app.ts"]), 0);
    let message = diagnostic(&pipe(root, &["--show", "-"], one), 2);
    assert!(message.contains(" -H "), "{message}");

    // The whole answer of `--references`, with its header, gap and groups.
    let output = service.both(&["--references", "src/store.ts:createStore"]);
    let uses = streams(&output, 1).0;
    for part in ["gap src/app.ts:2:", "group 1: createStore, declared at "] {
        assert!(uses.contains(part), "{uses}");
    }
    let (stdout, stderr) = streams(&pipe(root, &["--show", "-"], &uses), 0);
    let lines = [
        "src/app.ts:1",
        "src/app.ts:5",
        "src/store.ts:7",
        "src/store.ts:8",
    ];
    assert_eq!(stdout, shown(root, &lines, &[]), "{uses}");
    let total = uses.lines().count();
    assert_eq!(
        stderr,
        format!(
            "-: 3 of {total} lines name nothing in a TypeScript or JavaScript file and were skipped\n"
        )
    );

    // A text that only looks like the start of a row is one.
    let fixture = Fixture::new(&[("src/a.ts", "export const a = `\n3 items\n`;\n")]);
    let stdout = result(
        &pipe(&fixture.root, &["--show", "-"], "src/a.ts:2:3 items\n"),
        0,
    );
    assert!(stdout.contains("[src/a.ts:2] found"), "{stdout}");
}

/// An answer of `--references` selects what its rows alone do, whatever was
/// asked: its headings, gaps, failures and notices are skipped and counted.
#[test]
fn a_whole_answer_of_references_selects_what_its_rows_do() {
    let store = "\
export class Cache {
  read(id: string) {
    return id;
  }
}
export class Disk {
  read(id: string) {
    return id;
  }
}
export function createStore(limit: number) {
  return new Cache().read(\"a\") + limit;
}
";
    let app = "\
import { createStore } from \"./store\";
import { gone } from \"./gone\";
export const app = createStore(1) + gone;
";
    let service = Service::new(&[("src/store.ts", store), ("src/app.ts", app)]);
    let root = &service.fixture.root;
    for (asked, parts) in [
        (
            &["src/store.ts:11:17"][..],
            &["tsconfig.json: at src/store.ts:11:17: 1 group, "][..],
        ),
        (
            &["read", "createStore"],
            &[
                "1 of 2 selections found; partial: read, createStore",
                "[read] partial",
                "2 catalog members named read were not searched; search ",
            ],
        ),
        (
            &[
                "src/store.ts:Cache.read",
                "src/store.ts:Cache.nope",
                "src/store.ts:11:17",
                "src/nope.ts:1:1",
                "createStore",
            ],
            &[
                "3 of 5 selections found; failed: src/store.ts:Cache.nope, ",
                "[src/store.ts:11:17] partial",
                "[src/store.ts:Cache.nope] failed",
                "; candidates narrowed to src/store.ts\n",
            ],
        ),
        (
            &["createStore", "--limit", "1", "--file", "src/store.ts"],
            &["1 occurrence in 1 file; filtered by --file src/store.ts; "],
        ),
        (
            &["createStore", "--limit", "1"],
            &["tsconfig.json: 3 occurrences, the first 1 shown; "],
        ),
        (
            &[
                "src/store.ts:11:17",
                "src/store.ts:createStore",
                "createStore",
                "src/store.ts:2:3",
                "--limit",
                "1",
            ],
            &[
                "\nsrc/store.ts:11:17: 3 occurrences, the first 1 shown; ",
                "\nsrc/store.ts:createStore: 3 occurrences, the first 1 shown; ",
                "\ncreateStore: 3 occurrences, the first 1 shown; ",
            ],
        ),
    ] {
        let config = ["--references", "--project", "tsconfig.json"];
        let output = service.run(&[&config[..], asked].concat());
        // As `2>&1` joins them.
        let answer = format!("\n{}{}", text(&output.stderr), text(&output.stdout));
        for part in parts {
            assert!(answer.contains(part), "{asked:?} lacks {part}: {answer}");
        }
        // A failure is `FILE: MESSAGE`.
        let is_row = |line: &&str| line.starts_with("src/") && !line.contains(": ");
        let rows: Vec<&str> = answer.lines().filter(is_row).collect();
        assert!(!rows.is_empty(), "{asked:?}: {answer}");
        let expected = result(&pipe(root, &["--show", "-"], rows.join("\n")), 0);
        let (stdout, stderr) = streams(&pipe(root, &["--show", "-"], &answer), 0);
        assert_eq!(stdout, expected, "{asked:?}: {answer}");
        let total = answer.lines().count();
        assert_eq!(
            stderr,
            format!(
                "-: {} of {total} lines name nothing in a TypeScript or JavaScript file and were skipped\n",
                total - rows.len()
            ),
            "{asked:?}: {answer}"
        );
    }
}

/// A file whose name begins as a line of an answer does is a file.
#[test]
fn a_file_may_be_named_as_an_answer_begins() {
    let names = [
        "gap report.ts",
        "group 1.ts",
        "2 catalog members.ts",
        "1 of 2 selections found.ts",
        "[id] found.ts",
        "[id].ts",
    ];
    let source = "function f(n: string) { return n; }\n";
    let files: Vec<(&str, &str)> = names.iter().map(|name| (*name, source)).collect();
    let fixture = Fixture::new(&files);
    for name in names {
        for line in [
            format!("{name}:1:10 function function f(n: string)  1 line"),
            format!("{name}:1:{source}"),
            format!("{name}:1:10:{}", source.trim_end()),
            format!("{name}:1"),
            name.to_owned(),
        ] {
            let (stdout, _) = streams(&pipe(&fixture.root, &["--show", "-"], &line), 0);
            assert!(stdout.contains(&format!("[{name}")), "{line}: {stdout}");
        }
    }
}

/// A `tsc` message selects by its line, in the plain form and with
/// `--pretty`, whose quoted source, related places and summary name nothing.
#[test]
fn compiler_messages_select_by_their_lines() {
    let fixture = fixture();
    let expected = shown(
        &fixture.root,
        &["src/bad.ts:1", "src/bad.ts:3", "src/store.ts:1"],
        &[],
    );
    let plain = "\
src/bad.ts(1,14): error TS2322: Type 'number' is not assignable to type 'string'.
src/bad.ts(3,17): error TS2322: Type '{ a: { b: string; }; }' is not assignable to type 'A'.
  The types of 'a.b' are incompatible between these types.
    Type 'string' is not assignable to type 'number'.
src/store.ts(1,19): error TS2307: Cannot find module 'zod' or its corresponding type declarations.
tsconfig.json(3,5): error TS5023: Unknown compiler option 'x'.
error TS5058: The specified path does not exist: '/nonexist'.
";
    let pretty = "\
\x1b[96msrc/bad.ts\x1b[0m:\x1b[93m1\x1b[0m:\x1b[93m14\x1b[0m - \x1b[91merror\x1b[0m\x1b[90m TS2322: \x1b[0mType 'number' is not assignable to type 'string'.

\x1b[7m1\x1b[0m export const odd: string = \"x.ts:1:2: y\";
\x1b[7m \x1b[0m \x1b[91m             ~~~\x1b[0m

\x1b[96msrc/bad.ts\x1b[0m:\x1b[93m3\x1b[0m:\x1b[93m17\x1b[0m - \x1b[91merror\x1b[0m\x1b[90m TS2322: \x1b[0mType 'string' is not assignable to type 'number'.

\x1b[7m3\x1b[0m   return { a: { b: \"x\" } };
\x1b[7m \x1b[0m \x1b[91m                ~\x1b[0m

  \x1b[96msrc/bad.ts\x1b[0m:\x1b[93m2\x1b[0m:\x1b[93m29\x1b[0m
    \x1b[7m2\x1b[0m export function g(): { a: { b: number } } {
    \x1b[7m \x1b[0m \x1b[96m                            ~\x1b[0m
    The expected type comes from property 'b' which is declared here on type '{ b: number; }'

\x1b[96msrc/store.ts\x1b[0m:\x1b[93m1\x1b[0m:\x1b[93m19\x1b[0m - \x1b[91merror\x1b[0m\x1b[90m TS2307: \x1b[0mCannot find module 'zod' or its corresponding type declarations.

\x1b[7m1\x1b[0m import { z } from \"zod\";
\x1b[7m \x1b[0m \x1b[91m                  ~~~~~\x1b[0m


Found 3 errors in 2 files.

Errors  Files
     2  src/bad.ts\x1b[90m:1\x1b[0m
     1  src/store.ts\x1b[90m:1\x1b[0m
";
    let one = "\
src/bad.ts:1:14 - error TS2322: Type 'number' is not assignable to type 'string'.
src/bad.ts:3:17 - error TS2322: Type 'string' is not assignable to type 'number'.
src/store.ts:1:19 - error TS2307: Cannot find module 'zod' or its corresponding type declarations.
Found 1 error in src/bad.ts:1
Found 3 errors in the same file, starting at: src/bad.ts:1
";
    for (tool, input, skipped) in [
        ("tsc --pretty false", plain, "4 of 7"),
        ("tsc --pretty", pretty, "23 of 26"),
        ("tsc --pretty without colours", one, "2 of 5"),
    ] {
        let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], input), 0);
        assert_eq!(stdout, expected, "{tool}");
        assert_eq!(
            stderr,
            format!(
                "-: {skipped} lines name nothing in a TypeScript or JavaScript file and were skipped\n"
            ),
            "{tool}"
        );
    }
}

/// Every line that is a selector selects as that operand does, in the order
/// of the input: `rg -l` names files and `rg -o` without `-n` names.
#[test]
fn a_whole_line_that_is_a_selector_selects_as_the_operand_does() {
    let fixture = fixture();
    let operands = [
        "src/store.ts",
        "src/store.ts:releaseClaim",
        "src/with space.ts:4",
        "src/crlf.ts:2:10",
        "src/bad.ts:odd,g",
    ];
    let input = operands.join("\n") + "\nsrc/store.ts\nsrc/notes.md\nclaimOne\n12\n";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], input), 0);
    assert_eq!(stdout, shown(&fixture.root, &operands, &[]));
    assert!(
        stderr.starts_with("-: 3 of 9 lines name nothing"),
        "{stderr}"
    );
    // One alone keeps the form of several, which its reader cannot foresee.
    let one = pipe(&fixture.root, &["--show", "-"], "src/bad.ts:odd\n");
    assert_eq!(
        result(&one, 0),
        "1 of 1 selections found\n\n[src/bad.ts:odd] found\nsrc/bad.ts:1:14 variable odd\n1 | export const odd: string = 1;\n"
    );
    let missed = pipe(
        &fixture.root,
        &["--show", "-"],
        "src/bad.ts:od\nsrc/bad.ts:g\n",
    );
    let stdout = result(&missed, 1);
    assert!(
        stdout.starts_with("1 of 2 selections found; failed: src/bad.ts:od\n\n[src/bad.ts:od] failed\nsrc/bad.ts: no declaration matches `od`"),
        "{stdout}"
    );
}

const NESTED: &str = "\
import {
  claimOne as base,
  releaseClaim,
} from \"./store\";
import \"./setup\";

export class Claims {
  held = new Set<string>();

  claimOne(id: string) {
    return base(id);
  }

  releaseClaim(id: string) {
    return releaseClaim(id);
  }
}

const {
  first,
  second,
} = pair();

base(\"loose\");

test(\"claims\", () => {
  base(\"tested\");
});
";

/// Hits in one declaration are one selection, whichever of its lines and
/// names they are on, and a declaration inside another that is printed is
/// not printed again.
#[test]
fn hits_in_one_declaration_are_one_selection() {
    let fixture = Fixture::new(&[("src/a.ts", NESTED), ("src/b.ts", STORE)]);
    let show = |input: &str| pipe(&fixture.root, &["--show", "-"], input);
    // The same hit twice, a hit elsewhere in between, and another line of
    // the same method.
    let input = "\
src/a.ts:15:    return releaseClaim(id);
src/b.ts:9:  return claimOne(id);
src/a.ts:15:    return releaseClaim(id);
./src/a.ts:14:  releaseClaim(id: string) {
";
    assert_eq!(
        result(&show(input), 0),
        shown(&fixture.root, &["src/a.ts:15", "src/b.ts:9"], &[])
    );
    // Two names of one import, and of one destructuring, are its statement.
    for (input, one, heading) in [
        (
            "src/a.ts:2:  claimOne as base,\nsrc/a.ts:3:  releaseClaim,\n",
            "src/a.ts:2",
            "src/a.ts:1:1 statement import { claimOne as base, releaseClaim, } from \"./store\"\n1 | import {\n",
        ),
        (
            "src/a.ts:20:  first,\nsrc/a.ts:21:  second,\n",
            "src/a.ts:20",
            "src/a.ts:19:1 statement const { first, second, } = pair()\n19 | const {\n",
        ),
    ] {
        let stdout = result(&show(input), 0);
        assert!(
            stdout.starts_with(&format!(
                "1 of 1 selections found\n\n[{one}] found\n{heading}"
            )),
            "{stdout}"
        );
    }
    // The class contains the method, whichever comes first.
    for input in [
        "src/a.ts:11:base(id)\nsrc/a.ts:7:export class Claims {\nsrc/a.ts:14:releaseClaim\n",
        "src/a.ts:8:  held = new Set\nsrc/a.ts:11:base(id)\n",
    ] {
        let stdout = result(&show(input), 0);
        let label = if input.contains(":8:") { 8 } else { 7 };
        assert_eq!(
            stdout,
            result(&show(&format!("src/a.ts:{label}\n")), 0),
            "{input}"
        );
        assert_eq!(stdout.matches("return base(id);").count(), 1);
    }
    // A limit cuts the class, and says so.
    let args = ["--show", "-", "--limit", "2"];
    let input = "src/a.ts:7:export class Claims {\nsrc/a.ts:14:releaseClaim\n";
    let stdout = result(&pipe(&fixture.root, &args, input), 0);
    assert!(
        stdout.starts_with("1 of 1 selections found; cut: src/a.ts:7\n"),
        "{stdout}"
    );
    // A test, a hook and an import without a name are read whole; a line
    // that none of them covers fails as its FILE:LINE does.
    let input = "src/a.ts:27:  base(\"tested\");\nsrc/a.ts:5:setup\nsrc/a.ts:24:base(\"loose\");\n";
    let operands = ["--show", "src/a.ts:27", "src/a.ts:5", "src/a.ts:24"];
    let expected = result(&tsparse(&fixture.root, &operands), 1);
    assert_eq!(result(&show(input), 1), expected);
    assert!(expected.contains("failed: src/a.ts:24\n"), "{expected}");
}

/// A hit whose text is not on its line fails and selects nothing near it:
/// the file changed, or the tool splits lines at LF alone where TypeScript
/// also splits them at CR, U+2028 and U+2029.
#[test]
fn a_hit_whose_text_is_not_on_its_line_fails() {
    let odd = "const a = \"\u{2028}\u{2029}\";\nconst b = 1;\rconst c = 2;\nconst d = 3;\n";
    let fixture = Fixture::new(&[("src/store.ts", STORE), ("src/odd.ts", odd)]);
    let reason = "the text that the search printed is not on this line: the file changed after the search, or the tool splits lines differently";
    let input = "\
src/store.ts:4:export function claimOne(id: string) {
src/store.ts:9:  return claimOne(id);
src/store.ts:900:};
";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], input), 1);
    assert_eq!(
        stderr,
        format!("src/store.ts:4:1: {reason}\nsrc/store.ts:900:1: {reason}\n")
    );
    let found = shown(&fixture.root, &["src/store.ts:9"], &[]);
    assert_eq!(
        stdout,
        format!(
            "1 of 3 selections found; failed: src/store.ts:4, src/store.ts:900\n\n[src/store.ts:9] found\n{found}"
        )
    );
    // Lines as rg numbers them. Only the last is one of TypeScript's.
    let input = "src/odd.ts:2:const b = 1;\rconst c = 2;\nsrc/odd.ts:3:const d = 3;\nsrc/odd.ts:6:const d = 3;\n";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], input), 1);
    assert_eq!(
        stderr,
        format!("src/odd.ts:2:1: {reason}\nsrc/odd.ts:3:1: {reason}\n")
    );
    assert!(stdout.contains("[src/odd.ts:6] found\n"), "{stdout}");
    // A line with a text of its own that starts as a column does, an empty
    // text, and leading whitespace that a tool wrote anew.
    let digits = "export const table = {\n  12: 3,\n\n\tlast: 4,\n};\n";
    let fixture = Fixture::new(&[("src/d.ts", digits)]);
    for hit in [
        "2:12: 3,",
        "2:3:  12: 3,",
        "3:",
        "3:1:",
        "4:        last: 4,",
        "4:\t\tlast",
    ] {
        let hit = format!("src/d.ts:{hit}\n");
        let stdout = result(&pipe(&fixture.root, &["--show", "-"], &hit), 0);
        assert!(
            stdout.contains("d.ts:1:14 variable table\n"),
            "{hit}: {stdout}"
        );
    }
    let output = pipe(&fixture.root, &["--show", "-"], "src/d.ts:2:13: 4,\n");
    assert_eq!(streams(&output, 1).1, format!("src/d.ts:2:1: {reason}\n"));
    // Any whitespace that TypeScript knows may stand before a text, and a
    // byte order mark, which grep prints and rg does not, before a file's.
    let source = "\u{feff}export const a = [\n\u{a0}\u{3000}1,\n];\n";
    let fixture = Fixture::new(&[("src/w.ts", source)]);
    for hit in [
        "1:\u{feff}export const a = [",
        "1:export const a = [",
        "2:\u{a0}\u{3000}1,",
        "2: 1,",
        "2:1,",
    ] {
        let hit = format!("src/w.ts:{hit}\n");
        let stdout = result(&pipe(&fixture.root, &["--show", "-"], &hit), 0);
        assert!(
            stdout.contains("src/w.ts:1:14 variable a\n"),
            "{hit}: {stdout}"
        );
    }
}

/// Only the line without its colours says where its hit is and what stands
/// there: a text may quote what looks like another place.
#[test]
fn a_coloured_hit_is_read_without_its_colours() {
    let rg = "\x1b[0m\x1b[35msrc/a.ts\x1b[0m:\x1b[0m\x1b[32m1\x1b[0m:\x1b[0m\x1b[1m\x1b[31mconst\x1b[0m a = \"01:12:00\";";
    let grep = "\x1b[35m\x1b[Ksrc/a.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K1\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[01;31m\x1b[Kconst\x1b[m\x1b[K a = \"01:12:00\";";
    // A real sequence in the source is taken for a colour, and the hit fails
    // rather than selecting by a part of its line.
    let odd = "src/a.ts:1:const a = \"\x1b[0m:12:00\";";
    for (source, hit, code) in [
        ("const a = \"01:12:00\";\n", rg, 0),
        ("const a = \"01:12:00\";\n", grep, 0),
        ("const b = \"02:34:00\";\n", rg, 1),
        ("const b = \"02:34:00\";\n", grep, 1),
        ("const a = \"\x1b[0m:12:00\";\n", odd, 1),
    ] {
        let fixture = Fixture::new(&[("src/a.ts", source)]);
        for output in [
            pipe(&fixture.root, &["--show", "-", "--json"], hit),
            tsparse(&fixture.root, &["--show", hit, "--json"]),
        ] {
            let json = document(&output, code);
            let error = json.get("results").map_or(&json, |results| &results[0]);
            let kind = &error["error"]["kind"];
            match code {
                0 => assert_eq!(*kind, Value::Null, "{hit:?}: {json}"),
                _ => assert_eq!(*kind, "LineMismatch", "{hit:?}: {json}"),
            }
        }
    }
}

/// What ripgrep's `--max-columns` prints for the part of a line that it
/// leaves out, with and without `--max-columns-preview`, `-o`, `-r` and
/// `--column`, is no text of the line. Any other text in brackets is.
#[test]
fn only_ripgreps_own_marks_stand_for_an_omission() {
    let written = [
        "[Omitted long matching line]",
        "[Omitted long context line]",
        "[Omitted long line with 1 matches]",
        "[Omitted long line with 12 matches]",
        "export const xs = [... omitted end of long line]",
        "export const xs = [... 0 more matches]",
        "export const xs = [... 1 more match]",
        "export const xs = [... 12 more matches]",
    ];
    let source = [
        "export const xs = [... rest]",
        "export const xs = [... 1 more]",
        "export const xs = [... more matches]",
        "export const xs = [... x more matches]",
        "export const xs = [... 2 more match]",
        "export const xs = [... omitted end of line]",
        "[Omitted long line]",
        "[Omitted long line with matches]",
        "[Omitted long line with many matches]",
        "x [Omitted long matching line]",
    ];
    let fixture = Fixture::new(&[("src/a.ts", "export const xs = [];\n")]);
    for (texts, code) in [(&written[..], 0), (&source[..], 1)] {
        for text in texts {
            for hit in [
                format!("src/a.ts:1:{text}\n"),
                format!("src/a.ts:1:14:{text}\n"),
            ] {
                let output = pipe(&fixture.root, &["--show", "-"], &hit);
                assert_eq!(output.status.code(), Some(code), "{hit}: {output:?}");
            }
        }
    }
    // Such a line is found while it stands as the search printed it.
    let fixture = Fixture::new(&[("src/a.ts", "export const xs = [... rest]\n")]);
    let hit = "src/a.ts:1:export const xs = [... rest]\n";
    let stdout = result(&pipe(&fixture.root, &["--show", "-"], hit), 0);
    assert!(stdout.starts_with("1 of 1 selections found\n"), "{stdout}");
}

/// `cut` may end a coloured line anywhere, inside a colour sequence too.
#[test]
fn a_coloured_line_may_be_cut_anywhere() {
    let source = "export function f() {\n\tconst needle = 1;\n}\n";
    let fixture = Fixture::new(&[("src/a.ts", source)]);
    for (place, text) in [
        // `rg --color=always --column -H` and `grep --color=always -Hn`.
        (
            "\x1b[0m\x1b[35msrc/a.ts\x1b[0m:\x1b[0m\x1b[32m2\x1b[0m:\x1b[0m8\x1b[0m:",
            "\tconst \x1b[0m\x1b[1m\x1b[31mneedle\x1b[0m = 1;",
        ),
        (
            "\x1b[35m\x1b[Ksrc/a.ts\x1b[m\x1b[K\x1b[36m\x1b[K:\x1b[m\x1b[K\x1b[32m\x1b[K2\x1b[m\x1b[K\x1b[36m\x1b[K:",
            "\x1b[m\x1b[K\tconst \x1b[01;31m\x1b[Kneedle\x1b[m\x1b[K = 1;",
        ),
    ] {
        for end in 0..=text.len() {
            let hit = format!("{place}{}", &text[..end]);
            let stdout = result(&pipe(&fixture.root, &["--show", "-"], &hit), 0);
            assert!(
                stdout.starts_with("1 of 1 selections found\n\n[src/a.ts:2] found\n"),
                "{hit:?}: {stdout}"
            );
        }
    }
}

/// One pasted line is an operand of `--show`, alone and among others.
#[test]
fn a_pasted_search_line_is_an_operand() {
    let fixture = Fixture::new(&[
        ("src/store.ts", STORE),
        ("src/a:b.ts", STORE),
        ("src/(app)/a.ts", STORE),
        ("src/space.ts", SPACE),
        ("src/marks.ts", "export const marks = `\n---\n,\n`;\n"),
    ]);
    let service = Service::new(&[ZOD, ("src/store.ts", STORE)]);
    for (pasted, selects) in [
        ("src/store.ts:9:  return claimOne(id);", "src/store.ts:9"),
        ("src/store.ts:9:10:  return claimOne(id);", "src/store.ts:9"),
        ("src/store.ts:4:\tconst at = 12;", "src/store.ts:4"),
        ("src/store.ts:4:", "src/store.ts:4"),
        ("src/marks.ts:2:---", "src/marks.ts:2"),
        ("src/marks.ts:2:1:---", "src/marks.ts:2"),
        ("src/marks.ts:3:,", "src/marks.ts:3"),
        // An empty line, as `rg -n` prints it and with `--column`.
        ("src/space.ts:3:", "src/space.ts:3"),
        ("src/space.ts:3:1:", "src/space.ts:3"),
        (
            "src/store.ts:5:\treturn { id, at, url: \"http://x:80/a.ts:3:4: y\" };",
            "src/store.ts:5",
        ),
        (
            "src/store.ts(1,19): error TS2307: Cannot find module 'zod'.",
            "src/store.ts:1",
        ),
        (
            "src/store.ts:1:19 - error TS2307: Cannot find module 'zod'.",
            "src/store.ts:1",
        ),
        ("src/a:b.ts:9:  return claimOne(id);", "src/a:b.ts:9"),
        (
            "src/(app)/a.ts(9,3): error TS1: x.ts:3:4: y",
            "src/(app)/a.ts:9",
        ),
    ] {
        let expected = shown(&fixture.root, &[selects], &[]);
        assert_eq!(shown(&fixture.root, &[pasted], &[]), expected, "{pasted}");
        let several = shown(&fixture.root, &[pasted, "src/store.ts:claimOne"], &[]);
        assert!(
            several.contains(&format!("[{selects}] found\n")),
            "{several}"
        );
        if selects.starts_with("src/store") {
            let output = service.both(&["--show", pasted]);
            assert_eq!(result(&output, 0), expected, "{pasted}");
        }
    }
    // Numbers alone are a position or a range written wrong.
    for wrong in ["1:0", "1:2:3", "1:2-", "1:2,"] {
        let operand = format!("src/marks.ts:{wrong}");
        let message = diagnostic(&tsparse(&fixture.root, &["--show", &operand]), 2);
        assert!(message.starts_with("usage."), "{operand}: {message}");
    }
    let moved = "src/store.ts:8:  return claimOne(id);";
    for output in [
        tsparse(&fixture.root, &["--show", moved]),
        service.both(&["--show", moved]),
    ] {
        let message = diagnostic(&output, 1);
        assert!(
            message.starts_with("src/store.ts:8:1: the text that the search printed is not on"),
            "{message}"
        );
    }
    let json = document(&service.both(&["--show", moved, "--json"]), 1);
    assert_eq!(json["error"]["kind"], "LineMismatch", "{json}");
    assert_eq!(json["error"]["position"], json!({"line": 8, "column": 1}));
}

/// The source of every declaration of `count`, each of `lines` lines, in
/// one file.
fn declarations(count: usize, lines: usize) -> String {
    let mut source = String::new();
    for index in 0..count {
        let _ = writeln!(source, "export function f{index}(needle: string) {{");
        for line in 0..lines - 2 {
            let _ = writeln!(source, "  needle.at({line});");
        }
        source.push_str("}\n");
    }
    source
}

/// Hits on the first line of the first `count` of `declarations`.
fn hits(file: &str, count: usize, lines: usize) -> String {
    (0..count).fold(String::new(), |mut hits, index| {
        let line = index * lines + 1;
        let _ = writeln!(
            hits,
            "{file}:{line}:export function f{index}(needle: string) {{"
        );
        hits
    })
}

/// Up to 100 lines of source are printed, and above that one row for each
/// declaration, with its hits.
#[test]
fn more_than_100_lines_of_source_are_rows_with_their_hits() {
    let source = declarations(60, 5) + "// end\n";
    let long = format!("const long = [\n{}];\n", "  1,\n".repeat(98));
    let fixture = Fixture::new(&[
        ("src/a.ts", &source),
        ("src/long.ts", &long),
        ("src/tests.ts", &(NESTED.to_owned() + &long)),
    ]);
    // Just under, at, and over the bound.
    for (count, printed) in [(19, true), (20, true), (21, false)] {
        let output = pipe(&fixture.root, &["--show", "-"], hits("src/a.ts", count, 5));
        let (stdout, stderr) = streams(&output, 0);
        assert_eq!(
            stdout.starts_with(&format!("{count} of {count} selections found\n")),
            printed,
            "{stdout}"
        );
        assert_eq!(stderr.is_empty(), printed, "{stderr}");
    }
    let input = hits("src/a.ts", 21, 5)
        + "src/a.ts:3:  needle.at(1);\nsrc/a.ts:2:needle\nsrc/a.ts:3:needle.at(1)\n";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], &input), 0);
    let rows: Vec<&str> = stdout.lines().collect();
    assert_eq!(rows.len(), 21);
    assert_eq!(
        rows[..2],
        [
            "src/a.ts:1:17 function export function f0(needle: string)  5 lines  hits 1, 2, 3",
            "src/a.ts:6:17 function export function f1(needle: string)  5 lines  hits 6",
        ]
    );
    assert_eq!(
        stderr,
        "-: 21 declarations have 105 lines of source, and each has a row; print all source with the same input to: tsparse --show - --all\n"
    );
    // A row is what --outline prints of the declaration, and its place is a
    // selector.
    let outline = result(&tsparse(&fixture.root, &["--outline", "-H", "src/a.ts"]), 0);
    for (row, outlined) in rows.iter().zip(outline.lines()) {
        assert_eq!(row.rsplit_once("  hits ").unwrap().0, outlined);
    }
    // The statements that declare nothing, an import of several names, a
    // member under its qualified name, and what has no hit line.
    let input = "\
src/tests.ts:30:  1,
src/tests.ts:27:  base(\"tested\");
src/tests.ts:3:  releaseClaim,
src/tests.ts:2:  claimOne as base,
src/tests.ts:5:import \"./setup\";
src/tests.ts:11:    return base(id);
src/tests.ts:7:export class Claims {
src/tests.ts:long
src/tests.ts:24:base(\"loose\");
src/a.ts
";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], input), 1);
    let (first, rest) = stdout.split_once('\n').unwrap();
    // A signature ends where that of an outline does.
    assert!(
        first.starts_with("src/tests.ts:29:7 variable const long = [ 1, 1,"),
        "{first}"
    );
    assert!(first.ends_with(" 1,…  100 lines  hits 30"), "{first}");
    assert_eq!(
        rest,
        "\
src/tests.ts:26:1 statement test(\"claims\", () => { … })  3 lines  hits 27
src/tests.ts:2:15 import base, releaseClaim from \"./store\"  hits 2, 3
src/tests.ts:5:1 statement import \"./setup\"  hits 5
src/tests.ts:10:3 method Claims.claimOne(id: string)  3 lines  hits 11
src/tests.ts:7:14 class export class Claims  11 lines  hits 7
src/a.ts  60 declarations
"
    );
    assert_eq!(
        stderr,
        "\
src/tests.ts:24: no declaration, test or hook covers this line
-: 6 declarations have 119 lines of source and 1 file has 60 declarations, and each has a row; print it all with the same input to: tsparse --show - --all
"
    );
}

/// A class of ten lines, whose method of six has a function of three.
const LEVELS: &str = "\
export class Outer {
  before = 1;
  method() {
    function inner() {
      return 1;
    }
    return inner;
  }
  after = 2;
}
";
/// Hits on the class, its method, and the function in that.
const ON_LEVELS: &str = "src/levels.ts:1\nsrc/levels.ts:3\nsrc/levels.ts:4\n";

/// A selection is not printed again inside another. Only where the source is
/// longer than 100 lines, so that a cut may withhold much of it, does one
/// that is cut not stand for those in it.
#[test]
fn a_selection_is_printed_once_at_each_depth() {
    let long = declarations(1, 101);
    let fixture = Fixture::new(&[("src/levels.ts", LEVELS), ("src/long.ts", &long)]);
    let show = |input: &str, flags: &[&str]| {
        let args = [&["--show", "-"], flags].concat();
        result(&pipe(&fixture.root, &args, input), 0)
    };
    let found = |stdout: &str| -> Vec<String> {
        let headings = stdout.lines().filter(|line| line.ends_with("] found"));
        headings.map(str::to_owned).collect()
    };
    let (outer, method, inner, other) = (
        "[src/levels.ts:1] found",
        "[src/levels.ts:3] found",
        "[src/levels.ts:4] found",
        "[src/long.ts:1] found",
    );
    let with_long = ON_LEVELS.to_owned() + "src/long.ts:1\n";
    for (limit, expected) in [
        ("all", &[outer, other][..]),
        ("10", &[outer, other]),
        ("9", &[outer, method, other]),
        ("6", &[outer, method, other]),
        ("5", &[outer, method, inner, other]),
        ("3", &[outer, method, inner, other]),
        ("2", &[outer, method, inner, other]),
    ] {
        let stdout = show(&with_long, &["--all", "--limit", limit]);
        assert_eq!(found(&stdout), expected, "{limit}");
        let short = show(ON_LEVELS, &["--limit", limit]);
        assert_eq!(found(&short), [outer], "{limit}");
        let cut = short.starts_with("1 of 1 selections found; cut: src/levels.ts:1\n");
        assert_eq!(cut, !["all", "10"].contains(&limit), "{limit}: {short}");
    }
    // The function comes first, so the method that prints it does.
    let input = "src/levels.ts:4\nsrc/levels.ts:1\nsrc/levels.ts:3\nsrc/long.ts:1\n";
    let stdout = show(input, &["--all", "--limit", "6"]);
    assert_eq!(found(&stdout), [method, outer, other]);
    // The hits are those of what prints them.
    let args = ["--show", "-", "--limit", "6", "--json"];
    let json = document(&pipe(&fixture.root, &args, with_long), 0);
    let results = json["results"].as_array().unwrap();
    assert_eq!(results.len(), 3, "{json}");
    assert_eq!(results[1]["hits"], json!([3, 4]));
}

/// A limit does not decide whether the answer is source or rows, so a command
/// that lifts it shows the rest of the same answer.
#[test]
fn the_command_for_the_rest_shows_the_rest() {
    let class = |count: usize| {
        let mut source = "export class Host {\n".to_owned();
        for index in 0..count {
            let _ = write!(source, "  method{index}() {{\n    return {index};\n  }}\n");
        }
        source + "}\n"
    };
    let input = |count: usize| {
        (0..count).fold("src/class.ts:1\n".to_owned(), |mut hits, index| {
            let _ = writeln!(hits, "src/class.ts:{}", index * 3 + 2);
            hits
        })
    };
    for (count, selections, flags) in [
        // 98 lines of source, and 101.
        (32, None, &[][..]),
        (33, Some(34), &[]),
        // 100 lines that hold a text, and 101.
        (100, None, &["--match", "method"]),
        (101, Some(102), &["--match", "method"]),
    ] {
        let fixture = Fixture::new(&[("src/class.ts", &class(count))]);
        let run = |flags: &[&str]| {
            let args = [&["--show", "-"], flags].concat();
            streams(&pipe(&fixture.root, &args, input(count)), 0)
        };
        for limit in ["1", "8", "200"] {
            let (stdout, stderr) = run(&[flags, &["--limit", limit]].concat());
            let Some(selections) = selections else {
                assert!(stdout.starts_with("1 of 1 selections found"), "{stdout}");
                assert_eq!(stderr, "");
                continue;
            };
            let limit: usize = limit.parse().unwrap();
            let rows: Vec<&str> = stdout.lines().collect();
            assert_eq!(rows.len(), limit.min(selections), "{stdout}");
            if limit > selections {
                continue;
            }
            let rest = stderr
                .lines()
                .find_map(|line| line.split_once(" too with the same input to: tsparse "))
                .expect("a command for the other rows")
                .1;
            let words: Vec<&str> = rest.split(' ').collect();
            assert_eq!(words[..2], ["--show", "-"]);
            let (every, _) = run(&words[2..]);
            let every: Vec<&str> = every.lines().collect();
            assert_eq!(every.len(), selections);
            assert_eq!(every[..rows.len()], rows);
            assert!(every.iter().all(|row| row.contains("  hits ")), "{every:?}");
        }
    }
}

/// The limits count what is left after the filters and without the selections
/// in another: 100 lines, and 100 selections, however few lines they have.
#[test]
fn the_limits_count_what_the_filters_and_the_folding_leave() {
    // A class with `count` methods of three lines each.
    let class = |count: usize| {
        let mut source = "export class Host {\n".to_owned();
        for index in 0..count {
            let _ = write!(source, "  method{index}() {{\n    return {index};\n  }}\n");
        }
        source + "}\n"
    };
    let on_class = |count: usize| {
        (0..count).fold("src/class.ts:1\n".to_owned(), |mut hits, index| {
            let _ = writeln!(hits, "src/class.ts:{}", index * 3 + 2);
            hits
        })
    };
    let singles: String = (0..120).fold(String::new(), |mut source, index| {
        let _ = writeln!(source, "export const c{index} = {index};");
        source
    });
    let on_singles = |count: usize| {
        (1..=count).fold(String::new(), |mut hits, line| {
            let _ = writeln!(hits, "src/singles.ts:{line}");
            hits
        })
    };
    // Whether `input` prints the source of `selections`, or that many rows.
    let check = |source: &str, input: String, flags: &[&str], selections: usize, printed: bool| {
        let fixture = Fixture::new(&[
            ("src/class.ts", source),
            ("src/singles.ts", &singles),
            ("src/levels.ts", LEVELS),
            ("src/a.ts", &declarations(60, 5)),
        ]);
        let args = [&["--show", "-"], flags].concat();
        let (stdout, stderr) = streams(&pipe(&fixture.root, &args, input), 0);
        if printed {
            assert!(
                stdout.starts_with(&format!("{selections} of {selections} selections found")),
                "{flags:?} {selections}: {stdout}"
            );
            return;
        }
        let shown = flags
            .iter()
            .position(|&flag| flag == "--limit")
            .map_or(50, |at| flags[at + 1].parse().unwrap());
        assert_eq!(stdout.lines().count(), shown.min(selections), "{stdout}");
        assert!(
            stderr.starts_with(&format!("-: {selections} declarations have ")),
            "{flags:?} {selections}: {stderr}"
        );
        if shown < selections {
            let rest = selections - shown;
            assert!(
                stderr.contains(&format!("see the other {rest} too")),
                "{stderr}"
            );
        }
    };

    // 100 lines after folding: a class of 98 that prints its 32 methods, and
    // two lines or three besides.
    check(&class(32), on_class(32) + &on_singles(2), &[], 3, true);
    check(&class(32), on_class(32) + &on_singles(3), &[], 36, false);
    // The class of 10 lines prints the method in it and the function in that,
    // whatever a limit cuts.
    let levels = |singles: usize| ON_LEVELS.to_owned() + &on_singles(singles);
    for limit in [&[][..], &["--limit", "6"]] {
        check("", levels(90), limit, 91, true);
        check("", levels(91), limit, 94, false);
    }
    // 100 lines after a filter.
    let functions = || hits("src/a.ts", 60, 5);
    check("", functions(), &["--lines", "1-100"], 60, true);
    check("", functions(), &["--lines", "1-101"], 60, false);

    // 100 selections after a filter that leaves few of their lines.
    let few = &["--match", "c1 "][..];
    check("", on_singles(100), few, 100, true);
    check("", on_singles(101), few, 101, false);
    // 100 after folding too, of which the class is one.
    check(&class(9), on_class(9) + &on_singles(99), few, 100, true);
    check(&class(9), on_class(9) + &on_singles(100), few, 110, false);
}

/// At most 50 rows, unless `--limit` is given; the cut is announced on
/// stderr, before the rows, with the commands for the rows and the source.
#[test]
fn rows_are_limited_and_all_prints_the_source() {
    let fixture = Fixture::new(&[
        ("src/a.ts", &declarations(60, 5)),
        ("src/b.ts", &declarations(60, 5)),
    ]);
    let both = |count: usize| hits("src/a.ts", 30, 5) + &hits("src/b.ts", count - 30, 5);
    for (count, flags, returned) in [
        (50, &[][..], 50),
        (51, &[], 50),
        (80, &[], 50),
        (80, &["--limit", "3"], 3),
        (80, &["--limit", "79"], 79),
        (80, &["--limit", "80"], 80),
        (80, &["--limit", "all"], 80),
    ] {
        let args = [&["--show", "-"], flags].concat();
        let (stdout, stderr) = streams(&pipe(&fixture.root, &args, both(count)), 0);
        assert_eq!(stdout.lines().count(), returned, "{count} {flags:?}");
        let lines = count * 5;
        let expected = if returned < count {
            let rest = match count - returned {
                1 => "one".to_owned(),
                rest => rest.to_string(),
            };
            format!(
                "-: {count} declarations have {lines} lines of source, and the first {returned} have a row; see the other {rest} too with the same input to: tsparse --show - --limit all\n-: print all source with the same input to: tsparse --show - --all\n"
            )
        } else {
            format!(
                "-: {count} declarations have {lines} lines of source, and each has a row; print all source with the same input to: tsparse --show - --all\n"
            )
        };
        assert_eq!(stderr, expected);
    }
    // The commands do what they say.
    let output = pipe(&fixture.root, &["--show", "-", "--all"], both(80));
    let stdout = result(&output, 0);
    assert!(
        stdout.starts_with("80 of 80 selections found\n"),
        "{stdout}"
    );
    assert_eq!(stdout.matches("  needle.at(2);\n").count(), 80);
    // A file takes all of it, as it takes every list whole.
    let args = ["--show", "-", "-o", "out.txt"];
    assert_eq!(result(&pipe(&fixture.root, &args, both(80)), 0), "");
    assert_eq!(
        std::fs::read_to_string(fixture.path("out.txt")).unwrap(),
        stdout
    );
    // Among many that fail, the first are named and the others counted.
    let moved: String = (0..80).fold(String::new(), |mut moved, index| {
        let _ = writeln!(moved, "src/a.ts:{}:moved", index + 1);
        moved
    });
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], both(80) + &moved), 1);
    assert_eq!(stdout.lines().count(), 50);
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 53, "{stderr}");
    assert!(
        lines[49].starts_with("src/a.ts:50:1: the text that"),
        "{stderr}"
    );
    assert_eq!(
        lines[50],
        "-: 80 selections failed, the first 50 named; name the other 30 too with the same input to: tsparse --show - --limit all"
    );
}

/// The filters choose the lines before they are counted, and the flags of
/// several selections work as they do for operands.
#[test]
fn filters_and_forms_work_as_for_several_selections() {
    let fixture = Fixture::new(&[("src/a.ts", &declarations(60, 5))]);
    let input = hits("src/a.ts", 60, 5);
    let operands: Vec<String> = (0..60)
        .map(|index| format!("src/a.ts:{}", index * 5 + 1))
        .collect();
    let operands: Vec<&str> = operands.iter().map(String::as_str).collect();
    // 60 lines after the filter, though 300 before it.
    for flags in [
        &["--match", "at(2)"][..],
        &["--match", "at(2)", "--compact"],
        &["--match", "at(2)", "--json"],
        &["--lines", "3-90"],
        &["--json"],
        &["--json", "--pretty", "--limit", "2"],
        &["--all"],
    ] {
        let args = [&["--show", "-"], flags].concat();
        let output = pipe(&fixture.root, &args, &input);
        let expected = tsparse(&fixture.root, &[&["--show"], &operands[..], flags].concat());
        assert_eq!(output, expected, "{flags:?}");
        assert_eq!(output.status.code(), Some(0));
    }
    // A whole file has rows and no lines, which is refused as for operands.
    let args = ["--show", "-", "--match", "at(2)"];
    let refused = diagnostic(&pipe(&fixture.root, &args, "src/a.ts:1:f0\nsrc/a.ts\n"), 2);
    let operands = ["--show", "src/a.ts:1", "src/a.ts", "--match", "at(2)"];
    assert_eq!(refused, diagnostic(&tsparse(&fixture.root, &operands), 2));
    assert!(refused.starts_with("usage.flag_scope: "), "{refused}");
    // 180 after this one.
    let args = ["--show", "-", "--match", "at(2)", "--context", "1"];
    let (stdout, stderr) = streams(&pipe(&fixture.root, &args, &input), 0);
    assert_eq!(stdout.lines().count(), 50, "{stdout}");
    assert!(
        stderr.starts_with(
            "-: 60 declarations have 180 selected lines of source, and the first 50 have a row; "
        ),
        "{stderr}"
    );
    assert!(
        stderr.ends_with("tsparse --show - --match 'at(2)' --context 1 --all\n"),
        "{stderr}"
    );
    // A limit bounds each declaration that is printed, and names the
    // command for that one alone.
    let args = ["--show", "-", "--limit", "2"];
    let stdout = result(&pipe(&fixture.root, &args, hits("src/a.ts", 2, 5)), 0);
    assert_eq!(
        stdout,
        result(
            &tsparse(
                &fixture.root,
                &["--show", "src/a.ts:1", "src/a.ts:6", "--limit", "2"]
            ),
            0
        )
    );
    assert!(stdout.contains("tsparse --show src/a.ts:6 --limit all"));
    // A document is silent on stderr, so it says itself what the lines
    // leave out, and which hits a declaration has besides its selector's.
    let input = "src/a.ts:1:needle\nREADME.md:1:needle\nsrc/a.ts:3:at(1)\nsrc/a.ts:7:gone\n";
    let json = document(&pipe(&fixture.root, &["--show", "-", "--json"], input), 1);
    assert_eq!(json["skipped"], 1);
    assert_eq!(json["found"], 1);
    assert_eq!(json["outcome"], "partial");
    let results = json["results"].as_array().unwrap();
    assert_eq!(results.len(), 2, "{json}");
    assert_eq!(results[0]["selector"], "src/a.ts:1");
    assert_eq!(results[0]["hits"], json!([1, 3]));
    assert_eq!(results[1]["selector"], "src/a.ts:7");
    assert_eq!(results[1]["error"]["kind"], "LineMismatch");
}

/// The service, a project loaded here, and file mode agree.
#[test]
fn a_project_answers_as_files_do() {
    let service = Service::new(FILES);
    let big = declarations(60, 5);
    let large = Service::new(&[ZOD, ("src/a.ts", &big), ("src/store.ts", STORE)]);
    std::fs::write(service.fixture.path("src/nested.ts"), NESTED).unwrap();
    std::fs::write(service.fixture.path("src/setup.ts"), "export {};\n").unwrap();
    let many = "src/a.ts:1:gone\n".to_owned() + &hits("src/a.ts", 60, 5);
    for (service, args, input) in [
        (&service, &["--show", "-"][..], RG_N.to_owned()),
        (&service, &["--show", "-", "--json"], RG_N.to_owned()),
        (
            &service,
            &["--show", "-", "--compact", "--match", "claim"],
            RG_N.to_owned(),
        ),
        (&service, &["--show", "-"], RG_N.replace("9:", "8:")),
        (
            &service,
            &["--show", "-"],
            "src/store.ts\nsrc/store.ts:claimTwo\nsrc/store.ts:3:17\n".into(),
        ),
        (
            &service,
            &["--show", "-"],
            "src/nested.ts:24:loose\nsrc/nested.ts:7:Claims\nsrc/nested.ts:11:base\n".into(),
        ),
        (&service, &["--outline", "-"], RG_N.to_owned()),
        (&service, &["--outline", "-", "--jsonl"], RG_N.to_owned()),
        (&large, &["--show", "-"], many.clone()),
        (&large, &["--show", "-", "--limit", "7"], many.clone()),
        (&large, &["--show", "-", "--all"], many),
    ] {
        let run =
            |flags: &[&str]| piped(service.command().args(args).args(flags), input.as_bytes());
        let file = run(&[]);
        let served = run(&["--project", "tsconfig.json"]);
        let direct = run(&["--project", "tsconfig.json", "--direct"]);
        assert_eq!(served, direct, "{args:?}");
        assert_eq!(served.status, file.status, "{args:?}");
        if args.contains(&"--json") || args.contains(&"--jsonl") {
            // Documents name project files relative to the configuration.
            continue;
        }
        let project = |output: &Output| {
            let strip = |bytes: &[u8]| {
                text(bytes)
                    .replace(" --project tsconfig.json", "")
                    // What file mode has to look for.
                    .replace("the whole project", "the nearest project")
            };
            (strip(&output.stdout), strip(&output.stderr))
        };
        assert_eq!(project(&served), project(&file), "{args:?}");
    }
    // A file that the project does not search fails, as the operand does.
    let outside = service.fixture.path("node_modules/pkg");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("a.ts"), STORE).unwrap();
    let args = ["--show", "-", "--project", "tsconfig.json"];
    let input = "node_modules/pkg/a.ts:3:claimOne\nsrc/store.ts:3:claimOne\n";
    let output = piped(service.command().args(args), input.as_bytes());
    let operands = service.run(&["--show", "node_modules/pkg/a.ts:3", "src/store.ts:3"]);
    assert_eq!(output, operands);
    assert_eq!(output.status.code(), Some(2));
}

/// Files are named from where the command runs, however the search did.
#[test]
fn paths_are_those_of_the_working_directory() {
    let fixture = fixture();
    let inner = fixture.path("src");
    let absolute = fixture.path("src/store.ts");
    let absolute = absolute.to_str().unwrap();
    for (directory, file, printed) in [
        (&fixture.root, "./src/store.ts", "src/store.ts"),
        (&fixture.root, absolute, "src/store.ts"),
        (&inner, "store.ts", "store.ts"),
        (&inner, "./store.ts", "store.ts"),
        // As every operation names a file that is not below the directory.
        (
            &inner,
            "../src/store.ts",
            &format!("{}/src/../src/store.ts", fixture.root.display()),
        ),
    ] {
        let input = format!("{file}:9:  return claimOne(id);\n{file}:8:releaseClaim\n");
        let stdout = result(&pipe(directory, &["--show", "-"], input), 0);
        assert!(
            stdout.starts_with(&format!(
                "1 of 1 selections found\n\n[{file}:9] found\n{printed}:8:14 variable releaseClaim\n"
            )),
            "{stdout}"
        );
        let input = format!("{file}:9:x\n{file}\n");
        let stdout = result(&pipe(directory, &["--outline", "-"], input), 0);
        assert_eq!(stdout.lines().count(), 5, "{stdout}");
        assert!(
            stdout.starts_with(&format!("{printed}:1:10 import z")),
            "{stdout}"
        );
    }
}

/// `--outline -` outlines each file that a line names once, in the order of
/// its first line, with the rows and flags of `--outline`.
#[test]
fn an_outline_of_the_files_that_a_search_names() {
    let fixture = fixture();
    let files = ["src/crlf.ts", "src/store.ts", "src/with space.ts"];
    let outlined = |flags: &[&str], code: i32| {
        streams(
            &tsparse(&fixture.root, &[&["--outline"], &files[..], flags].concat()),
            code,
        )
    };
    let list = "src/crlf.ts\nsrc/notes.md\nsrc/store.ts\nsrc/with space.ts\n";
    for flags in [
        &[][..],
        &["--depth", "1"],
        &["--all"],
        &["--jsonl"],
        &["--jsonl", "--match", "claim"],
        &["--match", "releaseClaim"],
        &["--limit", "1"],
        &["-H", "--limit", "2", "--match", "claim|b"],
    ] {
        let code = i32::from(flags.contains(&"releaseClaim"));
        let (stdout, stderr) = outlined(flags, code);
        for (input, skipped) in [
            (RG_N, SKIPPED_2_OF_7),
            (
                list,
                "-: 1 of 4 lines names nothing in a TypeScript or JavaScript file and was skipped\n",
            ),
        ] {
            let args = [&["--outline", "-"], flags].concat();
            let output = streams(&pipe(&fixture.root, &args, input), code);
            assert_eq!(output.0, stdout, "{flags:?}");
            assert_eq!(output.1, format!("{skipped}{stderr}"), "{flags:?}");
        }
    }
    // One file is named in its rows too, since a reader cannot foresee how
    // many a search finds, and its cut names a command that reads it.
    let output = pipe(
        &fixture.root,
        &["--outline", "-", "--limit", "1"],
        "src/crlf.ts:3:x\n",
    );
    let (stdout, stderr) = streams(&output, 0);
    assert_eq!(stdout, "src/crlf.ts:1:7 variable const claimOne = 1\n");
    assert!(
        stderr.ends_with("see all with: tsparse --outline src/crlf.ts --limit all -H\n"),
        "{stderr}"
    );
    // A file that is gone is named, and stops no other.
    let input = "src/gone.ts:1:x\nsrc/crlf.ts:1:x\n";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--outline", "-"], input), 2);
    assert_eq!(stdout.lines().count(), 2);
    assert!(stderr.starts_with("src/gone.ts: "), "{stderr}");
    // A document is of one file, and a search may name any number.
    let output = pipe(
        &fixture.root,
        &["--outline", "-", "--json"],
        "src/crlf.ts\n",
    );
    let json = document(&output, 2);
    assert_eq!(json["error"]["code"], "usage.operands");
    let message = json["error"]["message"].as_str().unwrap();
    assert!(message.contains("--jsonl"), "{message}");
}

/// Output without line numbers or file names says which flag to add. One
/// such line among others is skipped as any that names nothing.
#[test]
fn a_search_without_its_places_names_the_flag_to_add() {
    let fixture = fixture();
    let no_number = "\
src/crlf.ts:const claimOne = 1;\r
src/crlf.ts:  return claimOne;\r
src/notes.md:# claimOne
src/notes.md:see src/store.ts:3: claimOne
src/store.ts:export function claimOne(id: string) {
src/store.ts:claimOne
src/with space.ts:  claimOne(id: string): void;
";
    let context = "\
src/store.ts-
src/store.ts:export function claimOne(id: string) {
src/store.ts-\tconst at = 12;
--
src/store.ts:  return claimOne(id);
";
    let no_file = "3:export function claimOne(id: string) {\n9:  return claimOne(id);\n";
    let no_file_column = "3:17:export function claimOne(id: string) {\n";
    let heading = "\
src/crlf.ts
1:const claimOne = 1;\r

src/store.ts
3:export function claimOne(id: string) {
";
    // `-C 2` prints lines between a file and its first hit.
    let heading_context = "\
src/crlf.ts
2-function f() {\r
3-\r
4:  return claimOne;\r
5-}\r

src/store.ts
7-
8-export const releaseClaim = (id: string) => {
9:  return claimOne(id);
10-};
";
    // The lines around a hit may look like a file, a selector or a hit.
    let heading_code = "\
src/crlf.ts
1-// src/**/*.ts
2-x.ts: see example
3-src/store.ts:3:x
4:  return claimOne;\r
5-// a.ts
--
8-y.ts
9:  claimOne;
";
    let no_file_context = "2-// x.ts\n3:export function claimOne(id: string) {\n4-// y.ts\n";
    let heading_colours = heading_context
        .replace("src/crlf.ts", "\x1b[0m\x1b[35msrc/crlf.ts\x1b[0m")
        .replace("2-function", "\x1b[0m\x1b[32m2\x1b[0m-function");
    // Texts with what looks like the place of a hit.
    let times = "\
src/store.ts:const b = \"02:34:00\";
src/store.ts:const c = [\"02:35:00\", \"x(3,4): error TS1: y\"];
";
    for operation in ["--show", "--outline"] {
        for (input, flag) in [
            (no_number, " -n "),
            (context, " -n "),
            (no_file, " -H "),
            (no_file_column, " -H "),
            (heading, " --no-heading "),
            (heading_context, " --no-heading "),
            (heading_code, " --no-heading "),
            (no_file_context, " -H "),
            (&heading_colours, " --no-heading "),
            (times, " -n "),
        ] {
            let message = diagnostic(&pipe(&fixture.root, &[operation, "-"], input), 2);
            assert!(message.starts_with("usage.operands: "), "{message}");
            assert!(message.contains(flag), "{message}");
            let other = if flag == " -n " { " -H " } else { " -n " };
            assert!(!message.contains(other), "{message}");
        }
        for odd in [
            "src/store.ts:export function claimOne(id: string) {\n",
            "3:x\n",
        ] {
            for good in [RG_N, "src/crlf.ts\nsrc/store.ts\n", "src/store.ts:3\n"] {
                for input in [format!("{good}{odd}"), format!("{odd}{good}")] {
                    let output = pipe(&fixture.root, &[operation, "-"], &input);
                    let (_, stderr) = streams(&output, 0);
                    assert!(stderr.starts_with("-: "), "{stderr}");
                    assert!(stderr.contains("skipped"), "{stderr}");
                }
            }
        }
    }
    let output = pipe(&fixture.root, &["--show", "-", "--json"], no_file);
    assert_eq!(document(&output, 2)["error"]["code"], "usage.operands");
    // Files may have such names, as those of migrations do.
    let fixture = Fixture::new(&[("0001-a.ts", STORE), ("0002-b.ts", STORE)]);
    let output = pipe(&fixture.root, &["--show", "-"], "0001-a.ts\n0002-b.ts\n");
    let stdout = result(&output, 0);
    assert!(stdout.starts_with("2 of 2 selections found\n"), "{stdout}");
}

/// Input that selects nothing says so, and exits 1.
#[test]
fn input_that_selects_nothing_exits_1() {
    let fixture = fixture();
    for operation in ["--show", "--outline"] {
        for (input, expected) in [
            (&b""[..], "the input is empty"),
            (b"\xef\xbb\xbf", "the input is empty"),
            (b"\n", "its one line names nothing"),
            (
                b"--\n\nsrc/notes.md:3:see src/store.ts:3: x\n",
                "none of its 3 lines names",
            ),
            (b"  return claimOne(id);\n", "its one line names nothing"),
            (b"\xff\xfe\xff\n\xff\n", "none of its 2 lines names"),
            (
                b"{\"type\":\"begin\",\"data\":{\"path\":{\"text\":\"src/a.ts\"}}}\n",
                "its one line names nothing",
            ),
        ] {
            let message = diagnostic(&pipe(&fixture.root, &[operation, "-"], input), 1);
            assert!(message.starts_with("-: "), "{message}");
            assert!(message.contains(expected), "{message}");
            assert!(message.contains("rg -n"), "{message}");
            assert_eq!(message.lines().count(), 1, "{message}");
        }
    }
    let output = pipe(&fixture.root, &["--show", "-", "--json"], "--\n");
    assert_eq!(
        document(&output, 1),
        json!({"operation": "show", "outcome": "partial", "found": 0, "skipped": 1, "results": []})
    );
}

/// Bytes that are no UTF-8 stop only the line they are in: a text that a
/// cut ends inside a character is on its line, and a file name keeps its
/// exact bytes or fails.
#[test]
fn input_need_not_be_utf_8() {
    let source = "export function menu() {\n  return \"caf\u{e9}\";\n}\n";
    let fixture = Fixture::new(&[("src/a.ts", source), ("src/caf\u{e9}.ts", source)]);
    let cut = b"src/a.ts:2:  return \"caf\xc3\n\xff\xfe\nsrc/caf\xc3\xa9.ts:1:menu\n";
    let (stdout, stderr) = streams(&pipe(&fixture.root, &["--show", "-"], cut), 0);
    assert!(stdout.starts_with("2 of 2 selections found\n"), "{stdout}");
    assert!(stdout.contains("[src/caf\u{e9}.ts:1] found\n"), "{stdout}");
    assert!(
        stderr.starts_with("-: 1 of 3 lines names nothing"),
        "{stderr}"
    );
    for (operation, code) in [("--show", 1), ("--outline", 1)] {
        let named = b"src/caf\xe9.ts:1:menu\nsrc/caf\xe9.ts:2:x\nsrc/a.ts:1:menu\n";
        let (stdout, stderr) = streams(&pipe(&fixture.root, &[operation, "-"], named), code);
        assert!(stdout.contains("src/a.ts:1:17 function"), "{stdout}");
        assert_eq!(
            stderr,
            "src/caf\u{fffd}.ts: the file name is not Unicode, so it cannot be named exactly\n"
        );
    }
    // Two names are two files, though a message shows both alike, in every
    // form that a search prints.
    for (input, answers) in [
        // `rg -o`, `rg -o -n`, `rg -n`, `rg -c` and `rg -l`.
        (&b"src/\xff.ts:menu\nsrc/\xfe.ts:menu\nsrc/a.ts:menu\n"[..], 3),
        (b"src/\xff.ts:1:menu\nsrc/\xfe.ts:1:menu\nsrc/a.ts:1:menu\n", 3),
        (
            b"src/\xff.ts:1:export function menu() {\nsrc/\xfe.ts:1:export function menu() {\nsrc/a.ts:1:export function menu() {\n",
            3,
        ),
        (b"src/\xff.ts:1\nsrc/\xfe.ts:1\nsrc/a.ts:1\n", 3),
        (b"src/\xff.ts\nsrc/\xfe.ts\nsrc/a.ts:1\n", 3),
        // `rg -m 1 --vimgrep`, `tsc`, and one file with several hits.
        (b"src/\xff.ts:1:17:menu\nsrc/\xff.ts(2,3): error TS1: x\nsrc/a.ts:menu\n", 2),
    ] {
        let json = document(&pipe(&fixture.root, &["--show", "-", "--json"], input), 1);
        assert_eq!(json["skipped"], Value::Null, "{json}");
        assert_eq!(json["found"], 1, "{json}");
        let results = json["results"].as_array().unwrap();
        assert_eq!(results.len(), answers, "{json}");
        // After the others, and exact fields have no other form of a name.
        for failed in &results[1..] {
            let error = &failed["error"];
            assert_eq!(error["kind"], "Unsupported", "{json}");
            assert_eq!(
                [&failed["selector"], &failed["file"], &error["path"]],
                [&Value::Null; 3]
            );
            assert_eq!(
                error["message"],
                "src/\u{fffd}.ts: the file name is not Unicode, so it cannot be named exactly"
            );
        }
        let output = pipe(&fixture.root, &["--outline", "-"], input);
        let (_, stderr) = streams(&output, 1);
        assert_eq!(stderr.lines().count(), answers - 1, "{stderr}");
    }
    // The name decides, and not the text: without its number, a line lacks
    // that, whether its file has such a name or its text such bytes.
    for input in [
        &b"src/\xff.ts:  return x;\n"[..],
        b"src/\xff.ts:see b.ts\n",
        b"src/a.ts:  return \"caf\xe9\";\n",
        b"src/a.ts:see caf\xe9.ts\n",
    ] {
        let message = diagnostic(&pipe(&fixture.root, &["--show", "-"], input), 2);
        assert!(message.contains("add -n to the search"), "{message}");
    }
    // A text that is on no line as it is.
    let latin = b"src/a.ts:2:  return \"caf\xe9\";\n";
    let output = pipe(&fixture.root, &["--show", "-"], latin);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

/// The input is read whole or refused, whatever its lines are.
#[test]
fn a_very_long_input_is_refused() {
    let fixture = fixture();
    let hit = "src/store.ts:9:  return claimOne(id);\n";
    const LIMIT: usize = 16 << 20;
    for (length, refused) in [(LIMIT - 1, false), (LIMIT, false), (LIMIT + 1, true)] {
        // One very long line, and very many short ones.
        for filler in ["x", "src/notes.md:1:a\n"] {
            let mut input = hit.to_owned();
            while input.len() + filler.len() <= length {
                input.push_str(filler);
            }
            input.push_str(&"x".repeat(length - input.len()));
            let output = pipe(&fixture.root, &["--show", "-"], input);
            if refused {
                let message = diagnostic(&output, 2);
                assert!(
                    message.starts_with("input.read: -: the input is over 16 MiB"),
                    "{message}"
                );
            } else {
                let (stdout, _) = streams(&output, 0);
                assert!(stdout.starts_with("1 of 1 selections found\n"), "{stdout}");
            }
        }
    }
}

/// `-` is the only operand of its call, and no other operation takes it.
#[test]
fn the_dash_stands_alone_and_other_operations_refuse_it() {
    let service = Service::new(FILES);
    let refused = |args: &[&str]| {
        let output = piped(service.command().args(args), RG_N.as_bytes());
        let message = diagnostic(&output, 2);
        assert!(
            message.starts_with("usage.operands: "),
            "{args:?}: {message}"
        );
        message
    };
    for args in [
        &["--show", "-", "src/store.ts:3"][..],
        &["--show", "src/store.ts:3", "-"],
        &["--show", "-", "-"],
        &["--outline", "src/store.ts", "-"],
        &["--outline", "-", "-", "--jsonl"],
        &[
            "--show",
            "-",
            "src/store.ts:3",
            "--project",
            "tsconfig.json",
        ],
    ] {
        let message = refused(args);
        assert!(message.contains("- is the only operand"), "{message}");
    }
    let project = ["--project", "tsconfig.json"];
    for args in [
        &["--show", "--name", "claimOne", "-"][..],
        &["--show", "--at", "1:1", "-"],
        &["--test-outline", "-"],
        &["--references", "-", project[0], project[1]],
        &[
            "--references",
            "--name",
            "claimOne",
            "-",
            project[0],
            project[1],
        ],
        &["--definition", "-", project[0], project[1]],
        &["--type", "-", project[0], project[1]],
        &["--type", "src/store.ts:3", "-", project[0], project[1]],
        &["--constructs", "--name", "P", "-", project[0], project[1]],
        &[
            "--call-paths",
            "-",
            "--to",
            "claimOne",
            project[0],
            project[1],
        ],
        &[
            "--call-paths",
            "claimOne",
            "--to",
            "-",
            project[0],
            project[1],
        ],
        &[
            "--value-flow",
            "--sources",
            "--name",
            "claimOne",
            "-",
            project[0],
            project[1],
        ],
        &[
            "--replace-body",
            "--name",
            "claimOne",
            "-",
            "--from",
            "x.ts",
        ],
        &[
            "--insert-after",
            "--name",
            "claimOne",
            "-",
            "--from",
            "x.ts",
        ],
    ] {
        let message = refused(args);
        assert!(
            message.contains("stdin; --show - and --outline - read the lines of a search"),
            "{args:?}: {message}"
        );
    }
}

/// With a terminal for stdin there is nothing to read, so the command says
/// what to pipe in, and does not wait.
#[cfg(target_os = "linux")]
#[test]
fn a_terminal_is_not_read() {
    use std::fs::OpenOptions;
    use std::os::fd::AsRawFd;
    unsafe extern "C" {
        fn unlockpt(fd: i32) -> i32;
        fn ptsname_r(fd: i32, name: *mut std::ffi::c_char, length: usize) -> i32;
    }
    let fixture = fixture();
    let leader = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/ptmx")
        .unwrap();
    let mut name = [0u8; 64];
    // SAFETY: `leader` is an open terminal leader and `name` a buffer of the
    // length given, which the call ends with a zero.
    unsafe {
        assert_eq!(unlockpt(leader.as_raw_fd()), 0);
        assert_eq!(
            ptsname_r(leader.as_raw_fd(), name.as_mut_ptr().cast(), name.len()),
            0
        );
    }
    let name = std::ffi::CStr::from_bytes_until_nul(&name).unwrap();
    for (operation, piped) in [
        ("--show", "rg -n PATTERN DIR | tsparse --show -"),
        ("--outline", "rg -l PATTERN DIR | tsparse --outline -"),
    ] {
        let terminal = OpenOptions::new()
            .read(true)
            .write(true)
            .open(name.to_str().unwrap())
            .unwrap();
        let output = command(&fixture.root)
            .args([operation, "-"])
            .stdin(terminal)
            .output()
            .unwrap();
        let message = diagnostic(&output, 2);
        assert!(message.starts_with("usage.operands: "), "{message}");
        assert!(message.contains(piped), "{message}");
    }
}
