//! What a `--show` that selects no one declaration answers
//! (`docs/agent-reading-design.md`, step 1, part 2): the source its retry
//! would print, when that is at most 100 lines, and for a missed name the
//! close names and a project search. Project answers are compared between
//! the service and `--direct`, byte for byte, and every printed command is
//! followed as printed.
mod support;

use serde_json::{Value, json};
use std::process::{Command, Output};
use support::Fixture;
use support::service::Service;

const STORES: &str = "\
export class Memory {
  read(key: string) {
    return this.rows.get(key);
  }
  rows = new Map();
}

export class Disk {
  read(key: string) {
    return open(key);
  }
}
";

fn local(service: &Service, args: &[&str]) -> Output {
    service.command().args(args).output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// A failed read that prints source: a result on stdout that exits 1.
fn printed(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stderr.is_empty(), "{}", text(&output.stderr));
    text(&output.stdout)
}

/// A failed read that prints none: a diagnostic on stderr.
fn listed(output: &Output) -> String {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{}", text(&output.stdout));
    text(&output.stderr)
}

fn document(output: &Output, code: i32) -> Value {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The answer of a printed command, run by a shell as printed.
fn follow(service: &Service, line: &str) -> Output {
    let command = &line[line.find("tsparse --").expect("a command")..];
    let mut shell = Command::new("sh");
    shell
        .current_dir(&service.fixture.root)
        .env("TSPARSE_SERVICE_DIR", &service.runtime)
        .env("TSPARSE_SERVICE_IDLE_SECS", support::service::IDLE_SECS)
        .args([
            "-c",
            &format!("tsparse() {{ \"$TSPARSE\" \"$@\"; }}; {command}"),
        ])
        .env("TSPARSE", env!("CARGO_BIN_EXE_tsparse"));
    shell.output().unwrap()
}

/// `name` declared `lines` lines long, each naming its own number.
fn function(name: &str, lines: usize) -> String {
    if lines == 1 {
        return format!("function {name}() {{ body(); }}\n");
    }
    let mut source = format!("function {name}() {{\n");
    for line in 2..lines {
        source.push_str(&format!("  use({line});\n"));
    }
    source.push_str("}\n");
    source
}

/// A declaration of `run` of `lines` lines, in a block of its own that
/// takes no line.
fn run(lines: usize) -> String {
    format!("{{ {} }}\n", function("run", lines).trim_end())
}

/// Two declarations of `run`, of `first` and `second` lines.
fn two(first: usize, second: usize) -> String {
    run(first) + &run(second)
}

#[test]
fn an_ambiguous_name_prints_the_source_of_each_match() {
    let service = Service::new(&[("a.ts", STORES)]);
    let body = "a.ts:2:3 method read (Memory.read)
2 | read(key: string) {
3 |     return this.rows.get(key);
4 |   }

a.ts:9:3 method read (Disk.read)
 9 | read(key: string) {
10 |     return open(key);
11 |   }
";
    let expected =
        format!("a.ts: `read` matches 2 declarations; the source of each follows\n\n{body}");
    assert_eq!(
        printed(&local(&service, &["--show", "a.ts:read"])),
        expected
    );
    let named = ["--show", "--name", "read", "a.ts"];
    assert_eq!(printed(&local(&service, &named)), expected);
    assert_eq!(printed(&service.both(&named)), expected);
    assert_eq!(printed(&service.both(&["--show", "a.ts:read"])), expected);
    // Across the project, without a FILE.
    assert_eq!(
        printed(&service.both(&["--show", "read"])),
        format!(
            "tsconfig.json: `read` matches 2 declarations; the source of each follows\n\n{body}"
        )
    );

    // Each source is the one its retry prints, and carries its retry.
    let args = ["--show", "a.ts:read", "--json"];
    for output in [local(&service, &args), service.both(&args)] {
        let answer = document(&output, 1);
        assert_eq!(answer["outcome"], "ambiguous");
        let candidates = answer["candidates"].as_array().unwrap();
        assert_eq!(candidates.len(), 2);
        for candidate in candidates {
            let argv: Vec<&str> = candidate["next"]["argv"]
                .as_array()
                .unwrap()
                .iter()
                .map(|word| word.as_str().unwrap())
                .collect();
            let retry = document(&local(&service, &[&argv[1..], &["--json"]].concat()), 0);
            assert_eq!(candidate["source"], retry["source"]);
            assert_eq!(candidate["range"], retry["declaration"]["range"]);
        }
    }
}

/// Overloads, members of two classes and declarations of two files all
/// print, and so do tests with one title.
#[test]
fn every_kind_of_ambiguity_prints_its_candidates() {
    let tests = "\
describe(\"rows\", () => {
  it(\"adds\", () => { first(); });
  it(\"adds\", () => { second(); });
});
const left = 1, right = 2;
function load(id: string): void;
function load(id: number): void;
function load(id: unknown) {}
";
    let service = Service::new(&[("a.test.ts", tests), ("b.ts", "export const load = 1;\n")]);
    assert_eq!(
        printed(&local(&service, &["--show", "a.test.ts:load"])),
        "\
a.test.ts: `load` matches 3 declarations; the source of each follows

a.test.ts:6:10 function load (load)
6 | function load(id: string): void;

a.test.ts:7:10 function load (load)
7 | function load(id: number): void;

a.test.ts:8:10 function load (load)
8 | function load(id: unknown) {}
"
    );
    let path = r#"["describe \"rows\"","it \"adds\""]"#;
    assert_eq!(
        printed(&local(
            &service,
            &["--show", "--test-path", path, "a.test.ts"]
        )),
        format!(
            "\
a.test.ts: test path {path} matches 2 statements; the source of each follows

a.test.ts:2:3 statement it(\"adds\", () => {{ … }})
2 | it(\"adds\", () => {{ first(); }});

a.test.ts:3:3 statement it(\"adds\", () => {{ … }})
3 | it(\"adds\", () => {{ second(); }});
"
        )
    );
    // The declarations that share a line.
    assert_eq!(
        printed(&service.both(&["--show", "a.test.ts:5"])),
        "\
a.test.ts:5: 2 declarations match this line; the source of each follows

a.test.ts:5:7 variable left (left)
5 | const left = 1, right = 2;

a.test.ts:5:17 variable right (right)
5 | const left = 1, right = 2;
"
    );
    let across = printed(&service.both(&["--show", "--name", "load"]));
    assert!(across.starts_with("tsconfig.json: `load` matches 4 declarations;"));
    assert!(across.ends_with("\nb.ts:1:14 variable load (load)\n1 | export const load = 1;\n"));
}

/// At most 100 lines are printed in all, however they are shared out.
#[test]
fn the_lines_of_all_candidates_together_decide() {
    for (first, second, prints) in [
        (50, 50, true),
        (50, 51, false),
        (99, 1, true),
        (100, 1, false),
        (1, 99, true),
        (1, 100, false),
        (400, 1, false),
    ] {
        let service = Service::new(&[("a.ts", &two(first, second))]);
        for args in [
            &["--show", "a.ts:run"][..],
            &["--show", "--name", "run", "a.ts"],
        ] {
            for output in [local(&service, args), service.both(args)] {
                if prints {
                    let shown = printed(&output);
                    assert_eq!(
                        shown.lines().filter(|line| line.contains(" |")).count(),
                        first + second
                    );
                    assert!(!shown.contains("tsparse"), "{shown}");
                } else {
                    let shown = listed(&output);
                    assert_eq!(shown.lines().count(), 3, "{shown}");
                    assert!(shown.contains("select one with --at"), "{shown}");
                    assert!(shown.contains("tsparse --show"), "{shown}");
                }
            }
        }
        let args = ["--show", "a.ts:run", "--json"];
        for output in [local(&service, &args), service.both(&args)] {
            for candidate in document(&output, 1)["candidates"].as_array().unwrap() {
                assert_eq!(candidate.get("source").is_some(), prints);
                assert_eq!(candidate.get("range").is_some(), prints);
                assert!(candidate.get("next").is_some());
            }
        }
    }
}

/// The lines counted are those the filters leave, as the retry's are.
#[test]
fn line_filters_apply_before_the_count() {
    let service = Service::new(&[("a.ts", &two(200, 300))]);
    let shown = |args: &[&str]| {
        let args = [&["--show", "a.ts:run"], args].concat();
        let shown = printed(&local(&service, &args));
        assert_eq!(printed(&service.both(&args)), shown);
        shown
    };
    assert_eq!(
        shown(&["--match", "use(7)"]),
        "\
a.ts: `run` matches 2 declarations; the source of each follows

a.ts:1:12 function run (run)
… lines 1-6 omitted
  7 |   use(7);
… lines 8-200 omitted

a.ts:201:12 function run (run)
… lines 201-206 omitted
207 |   use(7);
… lines 208-500 omitted
"
    );
    // A candidate without such a line says so, as its retry does.
    assert_eq!(
        shown(&["--lines", "2-3", "--compact"]),
        "\
a.ts: `run` matches 2 declarations; the source of each follows

a.ts:1:12 function run (run)
… lines 1-1 omitted
a.ts:2-3
  use(2);
  use(3);
… lines 4-200 omitted

a.ts:201:12 function run (run)
no lines selected
… lines 201-500 omitted
"
    );
    // 100 lines of one declaration or of both, and 101. One that shows no
    // line adds none.
    shown(&["--lines", "101-200"]);
    shown(&["--lines", "151-250"]);
    let over = ["--show", "a.ts:run", "--lines", "151-251"];
    listed(&local(&service, &over));
    listed(&service.both(&over));
    listed(&local(&service, &["--show", "a.ts:run", "--compact"]));

    let args = ["--show", "a.ts:run", "--match", "use(7)", "--json"];
    for output in [local(&service, &args), service.both(&args)] {
        let answer = document(&output, 1);
        let second = &answer["candidates"][1];
        assert_eq!(
            second["spans"],
            json!([{"start": 207, "end": 207, "source": "  use(7);"}])
        );
        assert_eq!(second["omitted"][0], json!({"start": 201, "end": 206}));
        assert_eq!(second["range"]["end"]["line"], 500);
        assert!(second.get("source").is_none());
    }
}

/// `--limit` cuts each candidate as it cuts the retry, and never decides
/// whether source is printed. Where none is, it bounds the list as before.
#[test]
fn a_limit_cuts_each_candidate_and_moves_no_bound() {
    let service = Service::new(&[("a.ts", &two(4, 3)), ("long.ts", &two(60, 60))]);
    assert_eq!(
        printed(&local(&service, &["--show", "a.ts:run", "--limit", "3"])),
        "\
a.ts: `run` matches 2 declarations; the source of each follows, 1 of 2 cut

a.ts:1:12 function run (run)
1 | function run() {
2 |   use(2);
3 |   use(3);
… 1 more line; see all with: tsparse --show a.ts:run --limit all, or write them to a file with -o FILE

a.ts:5:12 function run (run)
5 | function run() {
6 |   use(2);
7 | }
"
    );
    let cut = document(
        &local(&service, &["--show", "a.ts:run", "--limit", "3", "--json"]),
        1,
    );
    assert_eq!(
        cut["candidates"][0]["display"]["lines"],
        json!({"returned": 3, "total": 4})
    );
    assert!(cut["candidates"][1].get("display").is_none());
    assert!(cut.get("display").is_none());
    for limit in ["1", "500", "all"] {
        let args = ["--show", "long.ts:run", "--limit", limit];
        let shown = listed(&local(&service, &args));
        assert_eq!(
            listed(&service.both(&args)).lines().count(),
            shown.lines().count()
        );
        assert_eq!(shown.contains("1 more candidate"), limit == "1", "{shown}");
    }
}

/// The first line says that a limit cut what follows, for a reader who keeps
/// only the start.
#[test]
fn the_first_line_says_what_is_cut() {
    let long = function("long", 60);
    let service = Service::new(&[
        ("a.ts", &two(44, 56)),
        ("long.ts", &long),
        (
            "a.test.ts",
            "describe(\"rows\", () => {\n\n  reset();\n});\n",
        ),
    ]);
    let first = |args: &[&str]| {
        let args = [&["--show"], args].concat();
        let shown = printed(&local(&service, &args));
        let line = shown.lines().next().unwrap().to_owned();
        assert_eq!(printed(&service.both(&args)).lines().next().unwrap(), line);
        line
    };
    let ambiguous = "a.ts: `run` matches 2 declarations; the source of each follows";
    let missed = "long.ts:30:6: no declaration is named or anchored at this position";
    let line = "a.test.ts:2: no declaration, test or hook covers this line";
    for (args, start, cut) in [
        (&["a.ts:run"][..], ambiguous, ""),
        (&["a.ts:run", "--limit", "56"], ambiguous, ""),
        (&["a.ts:run", "--limit", "55"], ambiguous, ", 1 of 2 cut"),
        (&["a.ts:run", "--limit", "43"], ambiguous, ", 2 of 2 cut"),
        // Lines that nobody asked for are not cut.
        (
            &["a.ts:run", "--lines", "1-9", "--limit", "9"],
            ambiguous,
            "",
        ),
        (
            &["a.ts:run", "--lines", "1-9", "--limit", "8"],
            ambiguous,
            ", 1 of 2 cut",
        ),
        (&["long.ts:30:6"], missed, ""),
        (&["long.ts:30:6", "--limit", "60"], missed, ""),
        (
            &["long.ts:30:6", "--limit", "59"],
            missed,
            "; the source that follows is cut",
        ),
        (&["a.test.ts:2"], line, ""),
        (
            &["a.test.ts:2", "--limit", "3"],
            line,
            "; the source that follows is cut",
        ),
    ] {
        assert_eq!(first(args), format!("{start}{cut}"), "{args:?}");
    }
    // The first line of several names each that is cut, and so does a batch's.
    let several = [
        "--show",
        "a.ts:run",
        "long.ts:30:6",
        "a.test.ts:2",
        "--limit",
        "50",
    ];
    assert!(printed(&local(&service, &several)).starts_with(
        "0 of 3 selections found; failed: a.ts:run, long.ts:30:6, a.test.ts:2; cut: a.ts:run, long.ts:30:6\n"
    ));
    let batch = json!({"selections": [
        {"file": "a.ts", "name": "run"},
        {"at": "a.test.ts:3:8"},
        {"at": "long.ts:30:6"},
    ]});
    std::fs::write(service.fixture.path("reads.json"), batch.to_string()).unwrap();
    for (limit, cut) in [("all", ""), ("50", "; cut: 1, 3")] {
        let args = ["--show-batch", "reads.json", "--limit", limit];
        let shown = printed(&local(&service, &args));
        assert_eq!(
            shown.lines().next().unwrap(),
            format!("0 of 3 selections found{cut}")
        );
    }
}

/// More than 100 declarations are listed, whatever a filter leaves of each,
/// so none of very many is read.
#[test]
fn more_candidates_than_lines_are_listed() {
    for (count, prints) in [(100, true), (101, false)] {
        let source = run(1).repeat(count);
        let service = Service::new(&[("a.ts", &source)]);
        for args in [
            &["--show", "a.ts:run"][..],
            &["--show", "a.ts:run", "--lines", "1"],
        ] {
            for output in [local(&service, args), service.both(args)] {
                if prints {
                    assert_eq!(printed(&output).matches("\na.ts:").count(), count);
                } else {
                    assert!(listed(&output).contains("… 51 more candidates; "));
                }
            }
        }
    }
}

/// Filters that leave no line of any declaration print no source, so the
/// answer is a diagnostic that lists as before, and the file that `-o` names
/// is left alone.
#[test]
fn filters_that_leave_no_line_print_no_source() {
    let service = Service::new(&[
        ("a.ts", STORES),
        ("a.test.ts", "it(\"a\", b);\n".repeat(2).as_str()),
    ]);
    let output = service.fixture.path("read.txt");
    std::fs::write(&output, "before").unwrap();
    let path = r#"["it \"a\""]"#;
    for (selection, rows) in [
        (&["a.ts:read"][..], 2),
        (&["--name", "read", "a.ts"], 2),
        (&["a.ts:3:15"], 2),
        (&["--test-path", path, "a.test.ts"], 2),
    ] {
        for filter in [
            &["--match", "absent"][..],
            &["--lines", "900-950"],
            &["--match", "absent", "--compact"],
        ] {
            let args = [&["--show"], selection, filter, &["-o", "read.txt"]].concat();
            let served = (selection[0] != "--test-path").then(|| service.both(&args));
            for answer in [local(&service, &args)].into_iter().chain(served) {
                let shown = listed(&answer);
                assert_eq!(shown.lines().count(), 1 + rows, "{shown}");
                assert!(!shown.contains("follow"), "{shown}");
                assert!(!shown.contains("contains"), "{shown}");
                assert_eq!(shown.matches("  tsparse --show ").count(), rows, "{shown}");
                assert_eq!(std::fs::read_to_string(&output).unwrap(), "before");
            }
            let args = [&["--show"], selection, filter, &["--json"]].concat();
            let answer = document(&local(&service, &args), 1);
            let listed = answer.get("candidates").or(answer.get("suggestions"));
            for candidate in listed.unwrap().as_array().unwrap() {
                for field in ["range", "source", "spans", "omitted", "contains"] {
                    assert!(candidate.get(field).is_none(), "{field}: {candidate}");
                }
            }
        }
    }
    // One line of one of them is source, beside those without any.
    let args = ["--show", "a.ts:read", "--match", "open", "-o", "read.txt"];
    assert_eq!(printed(&local(&service, &args)), "");
    let shown = std::fs::read_to_string(&output).unwrap();
    assert!(
        shown.contains("(Memory.read)\nno lines selected\n"),
        "{shown}"
    );
    assert!(shown.contains("\n10 |     return open(key);\n"), "{shown}");
}

/// A failed selection stays a failure among several, with its source, and a
/// limit holds for each.
#[test]
fn one_of_several_selections_prints_its_candidates() {
    let service = Service::new(&[
        ("a.ts", &two(60, 40)),
        ("b.ts", &two(40, 60)),
        ("c.ts", &two(60, 60)),
        ("d.ts", "export const kept = 1;\n"),
    ]);
    let args = ["--show", "a.ts:run", "d.ts:kept", "b.ts:run", "c.ts:run"];
    let shown = printed(&local(&service, &args));
    // Only the retries of a list name the project.
    let project = printed(&service.both(&args)).replace(" --project tsconfig.json", "");
    assert_eq!(project, shown);
    assert!(
        shown.starts_with(
            "1 of 4 selections found; failed: a.ts:run, b.ts:run, c.ts:run\n\n[a.ts:run] failed\na.ts: `run` matches 2 declarations; the source of each follows\n\na.ts:1:12 function run (run)\n"
        ),
        "{shown}"
    );
    assert!(shown.contains(
        "\n\n[b.ts:run] failed\nb.ts: `run` matches 2 declarations; the source of each follows\n\n"
    ));
    assert!(shown.contains("\n\n[c.ts:run] failed\nc.ts: `run` matches 2 declarations; select one with --at FILE:LINE:COLUMN\nc.ts:1:12 "));
    assert!(shown.contains("\n\n[d.ts:kept] found\n"));
    let answer = document(&local(&service, &[&args[..], &["--json"]].concat()), 1);
    assert_eq!(answer["found"], 1);
    assert_eq!(answer["outcome"], "partial");
    let sourced = |index: usize| {
        answer["results"][index]["candidates"][0]
            .get("source")
            .is_some()
    };
    assert_eq!([sourced(0), sourced(2), sourced(3)], [true, true, false]);
    // One that a limit cut is named as cut, too.
    let shown = printed(&local(
        &service,
        &["--show", "a.ts:run", "d.ts:kept", "--limit", "50"],
    ));
    assert!(shown.starts_with("1 of 2 selections found; failed: a.ts:run; cut: a.ts:run\n"));
}

#[test]
fn a_batch_prints_the_candidates_of_each_selection() {
    let service = Service::new(&[
        ("a.ts", STORES),
        ("long.ts", &two(60, 60)),
        ("a.test.ts", "it(\"adds\", one);\nit(\"adds\", two);\n"),
    ]);
    let batch = json!({"selections": [
        {"file": "a.ts", "name": "read"},
        {"file": "long.ts", "name": "run"},
        {"at": "a.ts:3:15"},
        {"file": "a.test.ts", "test_path": ["it \"adds\""]},
    ]});
    std::fs::write(service.fixture.path("reads.json"), batch.to_string()).unwrap();
    let shown = printed(&local(&service, &["--show-batch", "reads.json"]));
    assert!(shown.starts_with("0 of 4 selections found\n\n[1] ambiguous\na.ts: `read` matches 2 declarations; the source of each follows\n\na.ts:2:3 method read (Memory.read)\n2 | read(key: string) {\n"), "{shown}");
    assert!(shown.contains(
        "\n\n[2] ambiguous\nlong.ts: `run` matches 2 declarations; select one with --at"
    ));
    assert!(shown.contains("\na.ts:2:3 method read (Memory.read) contains 3:15\n2 | "));
    assert!(
        shown.contains("\n\na.test.ts:2:1 statement it(\"adds\", two)\n2 | it(\"adds\", two);")
    );
    let answer = document(
        &local(&service, &["--show-batch", "reads.json", "--json"]),
        1,
    );
    assert_eq!(answer["found"], 0);
    let results = &answer["results"];
    assert!(results[0]["candidates"][1].get("source").is_some());
    assert!(results[1]["candidates"][1].get("source").is_none());
    assert!(results[2]["suggestions"][1].get("source").is_some());
    assert_eq!(results[3]["candidates"][0]["source"], "it(\"adds\", one);");
}

#[test]
fn a_missed_position_prints_the_declaration_around_it() {
    let service = Service::new(&[("a.ts", STORES)]);
    let expected = |config: &str| {
        format!(
            "\
a.ts:3:15: no declaration is named or anchored at this position
a.ts:3:5 statement return this.rows.get(key)  tsparse --show{config} --at a.ts:3:5

a.ts:2:3 method read (Memory.read) contains 3:15
2 | read(key: string) {{
3 |     return this.rows.get(key);
4 |   }}
"
        )
    };
    for args in [
        &["--show", "a.ts:3:15"][..],
        &["--show", "--at", "3:15", "a.ts"],
        &["--show", "--at", "a.ts:3:15"],
    ] {
        assert_eq!(printed(&local(&service, args)), expected(""));
        assert_eq!(
            printed(&service.both(args)),
            expected(" --project tsconfig.json")
        );
    }
    let args = ["--show", "a.ts:3:15", "--json"];
    for output in [local(&service, &args), service.both(&args)] {
        let answer = document(&output, 1);
        assert_eq!(answer["outcome"], "not_found");
        let suggestions = answer["suggestions"].as_array().unwrap();
        assert_eq!(suggestions.len(), 2);
        assert!(suggestions[0].get("source").is_none());
        assert!(suggestions[0].get("contains").is_none());
        assert_eq!(suggestions[1]["contains"], true);
        assert_eq!(
            suggestions[1]["range"],
            json!({"start": {"line": 2, "column": 3}, "end": {"line": 4, "column": 4}})
        );
        assert_eq!(
            suggestions[1]["source"],
            "read(key: string) {\n    return this.rows.get(key);\n  }"
        );
    }
    // Filters apply, and a limit keeps the lines around the position.
    let long = function("long", 100);
    let service = Service::new(&[("long.ts", &long)]);
    let shown = printed(&local(
        &service,
        &["--show", "long.ts:60:6", "--limit", "3"],
    ));
    assert!(shown.contains("… lines 1-58 omitted\n 59 |   use(59);\n 60 |   use(60);\n 61 |   use(61);\n… lines 62-100 omitted\n… 97 more lines; see all with: tsparse --show long.ts:60:6 --limit all"), "{shown}");
}

/// Only a declaration that contains the position prints its source, and only
/// a short one.
#[test]
fn a_position_outside_or_in_a_long_declaration_keeps_its_suggestions() {
    let source = "const a = 1;\n\n// Between.\n\nfunction b() {}\n";
    let service = Service::new(&[
        ("a.ts", source),
        ("limit.ts", &function("long", 100)),
        ("over.ts", &function("longer", 101)),
    ]);
    for operand in ["a.ts:2:1", "a.ts:3:4", "a.ts:2", "a.ts:4"] {
        for output in [
            local(&service, &["--show", operand]),
            service.both(&["--show", operand]),
        ] {
            let shown = listed(&output);
            assert_eq!(shown.lines().count(), 2, "{shown}");
            assert!(shown.contains("tsparse --show "), "{shown}");
            assert!(!shown.contains("contains"), "{shown}");
        }
        let answer = document(&local(&service, &["--show", operand, "--json"]), 1);
        assert!(answer["suggestions"][0].get("source").is_none());
    }
    printed(&local(&service, &["--show", "limit.ts:50:6"]));
    for output in [
        local(&service, &["--show", "over.ts:50:6"]),
        service.both(&["--show", "over.ts:50:6"]),
    ] {
        let shown = listed(&output);
        assert_eq!(shown.lines().count(), 3, "{shown}");
        assert!(shown.contains("function longer (longer)  tsparse --show"));
    }
    printed(&local(
        &service,
        &["--show", "over.ts:50:6", "--match", "use(50)"],
    ));
}

/// A function or class that an assignment or `export default` names contains
/// all of that statement, as it does for a line.
#[test]
fn a_position_in_the_statement_that_names_a_function_prints_it() {
    let service = Service::new(&[
        (
            "a.ts",
            "export function open(recorder: any) {\n  use(1);\n  recorder.ondata = (event: any) => {\n    use(event);\n  };\n}\n",
        ),
        ("b.ts", "export default () => {\n  use(1);\n};\n"),
    ]);
    for (at, first, lines) in [
        ("a.ts:3:12", "a.ts:3:21 function ondata", 3),
        ("b.ts:1:9", "b.ts:1:16 function default", 3),
    ] {
        let (file, position) = at.split_once(':').unwrap();
        let line = position.split_once(':').unwrap().0;
        let found = text(&local(&service, &["--show", &format!("{file}:{line}")]).stdout);
        assert!(found.starts_with(first), "{found}");
        for output in [
            local(&service, &["--show", at]),
            service.both(&["--show", at]),
        ] {
            let shown = printed(&output);
            assert!(
                shown.contains(&format!("\n{first}"))
                    && shown.contains(&format!(" contains {position}\n")),
                "{shown}"
            );
            let source = |text: &str| -> Vec<String> {
                text.lines()
                    .filter(|line| line.contains(" |"))
                    .map(str::to_owned)
                    .collect()
            };
            assert_eq!(source(&shown).len(), lines, "{shown}");
            assert_eq!(source(&shown), source(&found));
        }
    }
}

/// Names that share a statement each contain their own part of it, and none
/// contains the rest, though each is shown with all of it.
#[test]
fn a_name_does_not_contain_what_its_sibling_declares() {
    let source = "\
export const first = compute(
  \"first input\",
  \"last input\"
), second = 2 + 2;
import { one as two, three } from \"./pair\";
import main, * as rest from \"./pair\";
export { first as last, second as next };
const { a = 1 + 1, b: [c, d], ...e } = compute(
  3,
);
for (let i = 1 + 1, j = i + 1; ; ) {}
export const sole = 1;
const { lone } = compute(1);
import { load } from \"./pair\";
function outer() {
  const left = f(1), right = 2;
  const { x, y } = f(
    2,
  );
}
";
    let pair = "export const one = 1, three = 3, load = 4;\nexport default 5;\n";
    let service = Service::new(&[("a.ts", source), ("pair.ts", pair)]);
    for (place, around) in [
        ("3:6", Some("first")),
        ("1:24", Some("first")),
        ("4:14", Some("second")),
        // The keywords and the comma of a statement are no name's own.
        ("1:9", None),
        ("4:2", None),
        // An import's name with what it renames, and not its module.
        ("5:11", Some("two")),
        ("5:14", Some("two")),
        ("5:29", None),
        ("5:38", None),
        ("6:14", Some("rest")),
        ("6:18", Some("rest")),
        ("6:30", None),
        ("7:18", Some("last")),
        ("7:32", Some("next")),
        ("7:23", None),
        // A default belongs to its name, and the destructured value to none.
        ("8:13", Some("a")),
        ("8:20", None),
        ("8:31", Some("e")),
        ("9:3", None),
        ("11:14", Some("i")),
        ("11:25", Some("j")),
        // A statement of one name is all that name's.
        ("12:9", Some("sole")),
        ("13:18", Some("lone")),
        ("14:24", Some("load")),
        // Where no name does, what is around the statement contains it.
        ("16:16", Some("left")),
        ("16:20", Some("outer")),
        ("18:5", Some("outer")),
    ] {
        let operand = format!("a.ts:{place}");
        let args = ["--show", &operand];
        for output in [local(&service, &args), service.both(&args)] {
            if let Some(name) = around {
                let shown = printed(&output);
                let label = format!(" contains {place}\n");
                let heading = shown.lines().find(|line| line.ends_with(label.trim_end()));
                let heading = heading.unwrap_or_else(|| panic!("{place}: {shown}"));
                assert_eq!(heading.split(' ').nth(2), Some(name), "{place}: {shown}");
            } else {
                assert!(!listed(&output).contains(" contains "), "{place}");
            }
        }
        let args = [&args[..], &["--json"]].concat();
        for output in [local(&service, &args), service.both(&args)] {
            let answer = document(&output, 1);
            let suggestions = answer["suggestions"].as_array().unwrap();
            let containing: Vec<_> = suggestions
                .iter()
                .filter(|suggestion| suggestion.get("contains").is_some())
                .map(|suggestion| suggestion["label"].as_str().unwrap())
                .collect();
            assert_eq!(containing, Vec::from_iter(around), "{place}");
            let sourced = suggestions.iter().filter(|s| s.get("source").is_some());
            assert_eq!(sourced.count(), containing.len(), "{place}");
        }
    }
    // The whole statement is shown for the part of it.
    let shown = printed(&local(&service, &["--show", "a.ts:3:6"]));
    assert!(
        shown.ends_with(
            "\n\na.ts:1:14 variable first (first) contains 3:6
1 | export const first = compute(
2 |   \"first input\",
3 |   \"last input\"
4 | ), second = 2 + 2;
"
        ),
        "{shown}"
    );
}

/// A line asks about the same parts: the name whose part is there, and the
/// statement where none is.
#[test]
fn a_line_of_a_shared_statement_names_its_own_part() {
    let source = "\
const first = f(
  1,
), second = f(
  2,
);
import {
  one
    as two,
  three,
} from \"./pair\";
const {
  a = f(
    3,
  ),
  b,
} = f(
  4,
);
import { x, y } from \"./pair\"; f(() => {
  z();
});
";
    let service = Service::new(&[("a.ts", source)]);
    for (line, start) in [
        (2, "a.ts:1:7 variable first\n"),
        (4, "a.ts:3:4 variable second\n"),
        (7, "a.ts:8:8 import two\n"),
        (8, "a.ts:8:8 import two\n"),
        (13, "a.ts:12:3 variable a\n"),
        (15, "a.ts:15:3 variable b\n"),
        (17, "a.ts:11:1 statement const "),
    ] {
        let operand = format!("a.ts:{line}");
        let output = local(&service, &["--show", &operand]);
        assert_eq!(output.status.code(), Some(0), "{line}: {output:?}");
        let shown = text(&output.stdout);
        assert!(shown.starts_with(start), "{line}: {shown}");
    }
    // A statement that begins the line contains no more than itself.
    let shown = listed(&local(&service, &["--show", "a.ts:19"]));
    assert!(!shown.contains(" contains "), "{shown}");
    assert!(
        printed(&local(&service, &["--show", "a.ts:20"]))
            .contains("\na.ts:19:34 function f() callback contains line 20\n")
    );
}

/// A line that no declaration covers prints the callback around it, which
/// must contain the whole line.
#[test]
fn a_missed_line_prints_the_callback_that_contains_it() {
    let source = "\
describe(\"rows\", () => {

  describe(\"inner\", () => {
    reset();
  });
});
";
    let service = Service::new(&[("a.test.ts", source)]);
    let shown = printed(&local(&service, &["--show", "a.test.ts:2"]));
    assert_eq!(
        printed(&service.both(&["--show", "a.test.ts:2"]))
            .lines()
            .count(),
        shown.lines().count()
    );
    assert_eq!(
        shown,
        "\
a.test.ts:2: no declaration, test or hook covers this line
a.test.ts:1:1 statement describe(\"rows\", () => { … })  tsparse --show --at a.test.ts:1:1

a.test.ts:1:18 function describe(\"rows\") callback contains line 2
1 | () => {
2 | 
3 |   describe(\"inner\", () => {
4 |     reset();
5 |   });
6 | }
"
        .replace("2 | \n", "2 |\n")
    );
    assert!(
        printed(&local(&service, &["--show", "a.test.ts:4"]))
            .contains("\na.test.ts:3:21 function describe(\"inner\") callback contains line 4\n")
    );
    // The inner callback ends on its line, before the `)` there: the outer
    // one contains the line.
    assert!(
        printed(&local(&service, &["--show", "a.test.ts:5"]))
            .contains("\na.test.ts:1:18 function describe(\"rows\") callback contains line 5\n")
    );
    // No declaration contains all of the first or the last line.
    for operand in ["a.test.ts:1", "a.test.ts:6"] {
        listed(&local(&service, &["--show", operand]));
    }
}

/// Source goes where a result goes; a list never touches the `-o` file.
#[test]
fn an_output_file_receives_only_source() {
    let service = Service::new(&[("a.ts", STORES), ("long.ts", &two(60, 60))]);
    let output = service.fixture.path("read.txt");
    std::fs::write(&output, "before").unwrap();
    listed(&local(
        &service,
        &["--show", "long.ts:run", "-o", "read.txt"],
    ));
    assert_eq!(std::fs::read_to_string(&output).unwrap(), "before");
    let shown = printed(&local(&service, &["--show", "a.ts:read", "-o", "read.txt"]));
    assert_eq!(shown, "");
    assert_eq!(
        std::fs::read_to_string(&output).unwrap(),
        printed(&local(&service, &["--show", "a.ts:read"]))
    );
    let shown = printed(&service.both(&["--show", "a.ts:3:15", "-o", "read.txt"]));
    assert_eq!(shown, "");
    assert!(
        std::fs::read_to_string(&output)
            .unwrap()
            .contains(" contains 3:15\n")
    );
}

const NAMES: &str = "\
export const runReviewDecisionRequestSchema = 1;
export function parseRow() {}
export function parserow() {}
class Store {
  read() {}
  #secret = 1;
  readAll() {}
}
class Cache {
  read() {}
  \"display-name\" = 1;
  \"two words\" = 2;
  \"a.b\" = 3;
}
function over(a: string): void;
function over(a: number): void;
function over(a: unknown) {}
const $price = 1;
";

/// The close names of a miss: the start of each listed line, up to its
/// command, and that command.
fn close(service: &Service, name: &str) -> Vec<(String, String)> {
    let shown = listed(&local(service, &["--show", "--name", name, "names.ts"]));
    let rows: Vec<_> = shown
        .lines()
        .filter(|line| line.starts_with("names.ts:") && line.contains("  tsparse --show "))
        .map(|line| {
            let (row, command) = line.split_once("  ").unwrap();
            (row.to_owned(), command.to_owned())
        })
        .collect();
    assert_eq!(
        shown
            .lines()
            .next()
            .unwrap()
            .ends_with("; names close to it:"),
        !rows.is_empty(),
        "{shown}"
    );
    rows
}

/// Close names follow the contract's four rules in order, each once, and
/// each command selects the one declaration it is printed for.
#[test]
fn a_missed_name_lists_close_names_that_work() {
    let service = Service::new(&[("names.ts", NAMES)]);
    for (name, expected) in [
        // One name in the other, at a word boundary.
        (
            "reviewDecisionRequestSchema",
            &["1:14 variable runReviewDecisionRequestSchema"][..],
        ),
        // The same last segment under another parent.
        (
            "Queue.read",
            &[
                "5:3 method read (Store.read)",
                "10:3 method read (Cache.read)",
                "7:3 method readAll",
            ],
        ),
        // The same name in another case, in source order.
        (
            "PARSEROW",
            &["2:17 function parseRow", "3:17 function parserow"],
        ),
        // A spelling, of the last segment first, then of the parent.
        ("Cache.readd", &["10:3 method read (Cache.read)"]),
        ("parseRwo", &["2:17 function parseRow"]),
        // It comes before the names that are one word of the asked one.
        (
            "Store.readAlll",
            &[
                "7:3 method readAll",
                "5:3 method read (Store.read)",
                "10:3 method read (Cache.read)",
            ],
        ),
        // Names keep their exact spelling.
        ("secret", &["6:3 property #secret (Store.#secret)"]),
        (
            "displayName",
            &["11:3 property \"display-name\" (Cache.display-name)"],
        ),
        (
            "twoWords",
            &["12:3 property \"two words\" (Cache.two words)"],
        ),
        ("Cache.b", &["13:3 property \"a.b\""]),
        ("price", &["18:7 variable $price"]),
        // Overloads are one name.
        ("ovr", &["15:10 function over"]),
        ("nothingLikeIt", &[]),
    ] {
        let found = close(&service, name);
        assert_eq!(found.len(), expected.len(), "{name}: {found:?}");
        for ((row, command), expected) in found.iter().zip(expected) {
            assert!(
                row.starts_with(&format!("names.ts:{expected}")),
                "{name}: {row} is not {expected}"
            );
            let place = row.split(' ').next().unwrap();
            let followed = follow(&service, command);
            assert_eq!(followed.status.code(), Some(0), "{command}: {followed:?}");
            assert!(
                text(&followed.stdout).starts_with(&format!("{place} ")),
                "{command}: {followed:?}"
            );
        }
    }
    // A unique name is its own selector, and any other its position.
    let commands = |name| -> Vec<String> {
        close(&service, name)
            .into_iter()
            .map(|(_, command)| command)
            .collect()
    };
    assert_eq!(
        commands("Queue.read"),
        [
            "tsparse --show names.ts:Store.read",
            "tsparse --show names.ts:Cache.read",
            "tsparse --show names.ts:Store.readAll",
        ]
    );
    assert_eq!(
        commands("secret"),
        ["tsparse --show 'names.ts:Store.#secret'"]
    );
    assert_eq!(commands("price"), ["tsparse --show 'names.ts:$price'"]);
    assert_eq!(commands("twoWords"), ["tsparse --show --at names.ts:12:3"]);
    assert_eq!(commands("ovr"), ["tsparse --show --at names.ts:15:10"]);

    // The document gives the same, and so does a project.
    let args = ["--show", "names.ts:Queue.read", "--json"];
    for (output, config) in [
        (local(&service, &args), &[][..]),
        (service.both(&args), &["--project", "tsconfig.json"]),
    ] {
        let answer = document(&output, 1);
        assert_eq!(answer["outcome"], "not_found");
        let names = answer["suggestions"].as_array().unwrap();
        let selectors: Vec<_> = names.iter().map(|name| &name["selector"]).collect();
        assert_eq!(selectors, ["Store.read", "Cache.read", "Store.readAll"]);
        let file = service.fixture.path("names.ts");
        let operand = format!("{}:Store.read", file.display());
        let mut argv = vec!["tsparse", "--show"];
        argv.extend(config);
        argv.push(&operand);
        assert_eq!(names[0]["next"], json!({ "argv": argv }));
        assert!(names[0].get("source").is_none());
    }
}

/// Within a rule the names stand in the order of the file, and not in that
/// of the outline, which gives a constructor's parameters after its body.
#[test]
fn ties_between_close_names_keep_source_order() {
    let source = "\
export class Example {
  constructor(public readRows: number, public writez: number) {
    const readItems = 1;
    const readKeys = 2;
    const readValues = 3;
    const writex = 4;
    const LOADED = 5;
  }
}
class Other {
  constructor(public item: number, public Loaded: number) {
    const loaded = 2;
    class Local { item = 1 }
  }
}
";
    let service = Service::new(&[("names.ts", source)]);
    for (name, expected) in [
        ("read", &["2:22", "3:11", "4:11"][..]),
        ("Example.read", &["2:22", "3:11", "4:11"]),
        // TypeScript suggests one name; of two as near, the earlier.
        ("writes", &["2:47"]),
        // The same last segment, and the same but for case.
        ("Absent.item", &["11:22", "13:19"]),
        ("lOADED", &["7:11", "11:43", "12:11"]),
    ] {
        let places: Vec<_> = close(&service, name)
            .into_iter()
            .map(|(row, _)| row.split(' ').next().unwrap().to_owned())
            .collect();
        let expected: Vec<_> = expected
            .iter()
            .map(|place| format!("names.ts:{place}"))
            .collect();
        assert_eq!(places, expected, "{name}");
        let args = ["--show", "--name", name, "names.ts", "--json"];
        for output in [local(&service, &args), service.both(&args)] {
            let answer = document(&output, 1);
            let anchors: Vec<_> = answer["suggestions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|close| {
                    let at = &close["anchor"];
                    format!("names.ts:{}:{}", at["line"], at["column"])
                })
                .collect();
            assert_eq!(anchors, expected, "{name}");
        }
    }
}

/// A selector in the document selects its declaration alone, so a name that
/// several have is given by its place only. The text keeps the name as a
/// label beside the command.
#[test]
fn an_ambiguous_close_name_has_no_selector() {
    let source = "\
class Both { static run() {} run() {} }
class Sole { run() {} }
function over(a: string): void;
function over(a: number): void;
function over(a: unknown) {}
class Outer { Inner = class { load() {} } }
class Inner { load() {} }
";
    let service = Service::new(&[("keys.ts", source)]);
    for (name, expected) in [
        ("Other.run", &[None, Some("Sole.run")][..]),
        ("overr", &[None]),
        // A name that ends another's is not alone either.
        ("Else.load", &[Some("Outer.Inner.load"), None]),
    ] {
        let operand = format!("keys.ts:{name}");
        let args = ["--show", &operand, "--json"];
        for output in [local(&service, &args), service.both(&args)] {
            let answer = document(&output, 1);
            let names = answer["suggestions"].as_array().unwrap();
            let selectors: Vec<_> = names.iter().map(|name| name.get("selector")).collect();
            let expected: Vec<_> = expected.iter().map(|name| name.map(Value::from)).collect();
            assert_eq!(
                selectors,
                expected.iter().map(Option::as_ref).collect::<Vec<_>>(),
                "{name}"
            );
            // Each handle that is given selects the one declaration.
            for close in names {
                let argv = close["next"]["argv"].as_array().unwrap();
                let argv: Vec<_> = argv[1..]
                    .iter()
                    .map(|word| word.as_str().unwrap())
                    .collect();
                let by_command = document(&local(&service, &[&argv[..], &["--json"]].concat()), 0);
                assert_eq!(by_command["declaration"]["anchor"], close["anchor"]);
                if let Some(selector) = close.get("selector") {
                    let args = [
                        "--show",
                        "--name",
                        selector.as_str().unwrap(),
                        "keys.ts",
                        "--json",
                    ];
                    let by_name = document(&local(&service, &args), 0);
                    assert_eq!(by_name["declaration"]["anchor"], close["anchor"]);
                }
            }
        }
    }
    let shown = listed(&local(&service, &["--show", "keys.ts:Other.run"]));
    assert!(
        shown.contains("\nkeys.ts:1:21 method run (Both.run)  tsparse --show --at keys.ts:1:21\n"),
        "{shown}"
    );
}

/// A name's filters hold for the names close to it.
#[test]
fn close_names_pass_the_filters_of_the_missed_one() {
    let service = Service::new(&[("names.ts", NAMES)]);
    let shown = |args: &[&str]| {
        listed(&local(
            &service,
            &[&["--show", "names.ts", "--name"], args].concat(),
        ))
    };
    let miss = shown(&["parseRow", "--kind", "method"]);
    assert!(
        miss.starts_with("names.ts: no declaration matches `parseRow` --kind method\n"),
        "{miss}"
    );
    assert!(shown(&["reads", "--kind", "method"]).contains("method read "));
    assert!(!shown(&["reads", "--top-level"]).contains("method read "));
    assert!(
        miss.ends_with("tsparse --show --project tsconfig.json --name parseRow --kind method\n"),
        "{miss}"
    );
}

/// A miss ends with a search of the project, whose configuration is the
/// nearest above FILE, and which finds what FILE does not declare.
#[test]
fn a_missed_name_ends_with_a_search_of_the_nearest_project() {
    let config = "{ \"compilerOptions\": { \"strict\": true, \"noLib\": true } }\n";
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", config),
        ("lib.ts", "export function shared() {}\n"),
        ("my app/tsconfig.json", config),
        (
            "my app/src/use.ts",
            "import { helper } from \"./helper\";\nhelper();\n",
        ),
        ("my app/src/helper.ts", "export function helper() {}\n"),
        // A directory of that name configures nothing.
        ("deep/tsconfig.json/x.ts", "export {};\n"),
        ("deep/a.ts", "export {};\n"),
    ]));
    let last = |output: &Output| listed(output).lines().last().unwrap().to_owned();
    for (operand, config) in [
        ("lib.ts:helper", "tsconfig.json"),
        ("my app/src/use.ts:helper", "'my app/tsconfig.json'"),
        ("my app/src/../../lib.ts:helper", "tsconfig.json"),
        ("deep/a.ts:helper", "tsconfig.json"),
    ] {
        let line = last(&local(&service, &["--show", operand]));
        assert_eq!(
            line,
            format!(
                "search the nearest project for it with: tsparse --show --project {config} --name helper"
            ),
            "{operand}"
        );
    }
    // Nothing is loaded to say so.
    assert!(!service.runtime.exists());
    let line = last(&local(&service, &["--show", "my app/src/use.ts:helper"]));
    let found = follow(&service, &line);
    let _stop = follow(
        &service,
        "tsparse --references-stop --project 'my app/tsconfig.json'",
    );
    assert_eq!(found.status.code(), Some(0), "{found:?}");
    assert!(text(&found.stdout).starts_with("my app/src/helper.ts:1:17 function helper\n"));
    // From another directory the configuration is named absolutely.
    let output = service
        .command()
        .current_dir(service.fixture.path("my app/src"))
        .args(["--show", "use.ts:absent"])
        .output()
        .unwrap();
    assert!(last(&output).contains(&format!(
        " --project '{}' --name absent",
        service.fixture.path("my app/tsconfig.json").display()
    )));
    // The document's command is complete, and names it absolutely.
    let answer = document(&local(&service, &["--show", "lib.ts:helper", "--json"]), 1);
    assert_eq!(
        answer["next"]["argv"],
        json!([
            "tsparse",
            "--show",
            "--project",
            service.fixture.path("tsconfig.json"),
            "--name",
            "helper"
        ])
    );
    // In a project the search is of that project, without FILE.
    let args = ["--show", "lib.ts:helper"];
    assert_eq!(
        last(&service.both(&args)),
        "search the whole project for it with: tsparse --show --project tsconfig.json --name helper"
    );
    // A name that no file of the project declares has nowhere else to look.
    assert_eq!(
        listed(&service.both(&["--show", "absent"])),
        "tsconfig.json: no declaration matches `absent`\n"
    );
}

/// Without a configuration the command keeps its placeholder.
#[test]
fn a_file_without_a_project_keeps_the_placeholder() {
    let service = Service::of(Fixture::new(&[("a.ts", "export const a = 1;\n")]));
    assert_eq!(
        listed(&local(&service, &["--show", "a.ts:other"])),
        "a.ts: no declaration matches `other`\nsearch a project for it with: tsparse --show --project TSCONFIG --name other\n"
    );
    let answer = document(&local(&service, &["--show", "a.ts:other", "--json"]), 1);
    assert!(answer.get("next").is_none(), "{answer}");
}

/// A configuration that cannot be looked for is neither absent nor a
/// failure of the read.
#[cfg(unix)]
#[test]
fn a_configuration_that_cannot_be_looked_for_is_said() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", "{}\n"),
        ("src/a.ts", "import { other } from \"./b\";\n"),
    ]));
    // A link to itself cannot be followed.
    std::os::unix::fs::symlink("tsconfig.json", service.fixture.path("src/tsconfig.json")).unwrap();
    let shown = listed(&local(&service, &["--show", "src/a.ts:other"]));
    let lines: Vec<_> = shown.lines().collect();
    assert_eq!(lines[0], "src/a.ts: no declaration matches `other`");
    assert!(lines[1].starts_with("`other` is imported from \"./b\" at src/a.ts:1:10; "));
    assert!(
        lines[2].starts_with("cannot look for the nearest tsconfig.json: src/tsconfig.json: "),
        "{shown}"
    );
    assert!(lines[2].ends_with(
        "; search a project for it with: tsparse --show --project TSCONFIG --name other"
    ));
    let answer = document(&local(&service, &["--show", "src/a.ts:other", "--json"]), 1);
    assert_eq!(answer["outcome"], "not_found");
    assert!(answer["next"].get("argv").is_none());
    assert!(
        answer["next"]["failure"]
            .as_str()
            .unwrap()
            .contains("src/tsconfig.json: ")
    );
}

/// Edits take the same selectors and refuse as before, with no source.
#[test]
fn edits_refuse_without_source() {
    let service = Service::new(&[("a.ts", STORES), ("body.ts", "{}")]);
    fn edit<'a>(selection: &[&'a str]) -> Vec<&'a str> {
        [&["--replace-body"], selection, &["--from", "body.ts"]].concat()
    }
    let by_name = edit(&["--name", "read", "a.ts"]);
    for output in [local(&service, &by_name), service.both(&by_name)] {
        assert_eq!(
            listed(&output),
            "\
edit 1: a.ts: `read` matches 2 declarations; select one with --at FILE:LINE:COLUMN
a.ts:2:3 method read (Memory.read)
a.ts:9:3 method read (Disk.read)
"
        );
    }
    let missed = edit(&["--at", "a.ts:3:15"]);
    assert_eq!(
        listed(&local(&service, &missed)),
        "edit 1: a.ts:3:15: no declaration is named or anchored at this position\n"
    );
    let absent = edit(&["--name", "raed", "a.ts"]);
    for output in [local(&service, &absent), service.both(&absent)] {
        assert_eq!(
            listed(&output),
            "edit 1: a.ts: no declaration matches `raed`\n"
        );
    }
    let answer = document(&local(&service, &[&absent[..], &["--json"]].concat()), 1);
    assert!(answer.get("next").is_none());
    assert!(answer.get("suggestions").is_none());
    let answer = document(&local(&service, &[&by_name[..], &["--json"]].concat()), 1);
    assert!(answer["candidates"][0].get("source").is_none());
}

/// The other operations that take a line list its declarations as before.
#[test]
fn only_show_prints_source() {
    let service = Service::new(&[("a.ts", "export const left = 1, right = 2;\n")]);
    let shown = listed(&service.both(&["--references", "a.ts:1"]));
    assert_eq!(shown.lines().count(), 3, "{shown}");
    assert!(!shown.contains(" | "), "{shown}");
}

#[test]
fn depth_zero_is_the_top_level() {
    let service = Service::new(&[("a.ts", STORES)]);
    for form in [&[][..], &["--json"]] {
        let outline = |depth| [&["--outline", "a.ts", "--depth", depth][..], form].concat();
        let one = local(&service, &outline("1"));
        assert_eq!(one.status.code(), Some(0));
        assert_eq!(local(&service, &outline("0")), one);
        assert_eq!(service.both(&outline("0")), service.both(&outline("1")));
    }
}
