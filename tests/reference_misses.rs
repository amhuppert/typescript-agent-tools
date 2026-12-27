//! What `--references` answers when no declaration, import or export has the
//! name, or no name is at the position (`docs/agent-reading-design.md`, "Misses
//! and gaps"). Every answer is asked through the project's service and loaded
//! directly, which must agree byte for byte.
//!
//! Which declarations are one symbol, and what a library declares, is what the
//! pinned compiler's `getSymbolAtLocation` says of each name.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use support::Fixture;
use support::service::Service;

struct Answer {
    code: i32,
    stdout: String,
    stderr: String,
}

fn ask(service: &Service, args: &[&str]) -> Answer {
    let output = service.both(&[&["--references"], args].concat());
    Answer {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// The diagnostic of a search that selects no symbol: exit 1, on stderr.
fn unselected(service: &Service, args: &[&str]) -> String {
    let answer = ask(service, args);
    assert_eq!(answer.stdout, "", "{args:?}");
    assert_eq!(answer.code, 1, "{args:?}: {}", answer.stderr);
    answer.stderr
}

/// Its document, which exits the same and leaves stderr empty.
fn document(service: &Service, args: &[&str], code: i32) -> Value {
    let answer = ask(service, &[args, &["--json"]].concat());
    assert_eq!(answer.stderr, "", "{args:?}");
    assert_eq!(answer.code, code, "{args:?}: {}", answer.stdout);
    serde_json::from_str(&answer.stdout).unwrap()
}

/// The command a line of `text` ends with, after `with: `.
fn commands(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.find("tsparse ").map(|at| &line[at..]))
        .collect()
}

/// `command` as a shell reads it, from the project's directory.
fn follow(service: &Service, command: &str) -> Answer {
    let binary = Path::new(env!("CARGO_BIN_EXE_tsparse"));
    let path = format!(
        "{}:{}",
        binary.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new("sh")
        .args(["-c", command])
        .current_dir(&service.fixture.root)
        .env("PATH", path)
        .env("TSPARSE_SERVICE_DIR", &service.runtime)
        .env("TSPARSE_SERVICE_IDLE_SECS", support::service::IDLE_SECS)
        .output()
        .unwrap();
    Answer {
        code: output.status.code().unwrap(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

const STRICT: &str =
    r#"{"compilerOptions":{"strict":true,"target":"es2022","types":[]},"include":["src"]}"#;

/// Each member name of `members.ts`, whose declarations the comment counts as
/// symbols, and uses of members that only a library or an alias declares.
fn members() -> Service {
    Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/members.ts",
            "\
export class Both { static run(): void {} run(): void {} }
export class Over {
  over(a: string): void;
  over(a: number): void;
  over(a: unknown): void {}
}
export class Access { get acc() { return 1; } set acc(v: number) {} }
export interface Merged { mer: string }
export interface Merged { mer: string }
export interface Shape { cls(): void }
export class Shape { cls() {} }
export type First = { kind: \"a\" }; export type Second = { kind: \"b\" };
export type Only = { only: string };
export enum Color { Red }
",
        ),
        (
            "src/use.ts",
            "\
import { Over, Only } from \"./members\";
new Over().over(\"a\");
export const upper = (s: string) => s.toUpperCase() + s.toUpperCase();
export const parsed = parseInt(\"1\"); // plain
export const only = (o: Only) => o.only;
",
        ),
    ]))
}

/// The members that have the name are one symbol, so the answer is that
/// member's, as at its declaration, and says so first.
#[test]
fn a_name_of_one_member_is_answered_for_that_member() {
    let service = members();
    for (name, member, at, groups) in [
        (
            "over",
            "Over.over",
            "src/members.ts:3:3",
            "\
group 1: over, declared at src/members.ts:3:3, src/members.ts:4:3, src/members.ts:5:3
src/members.ts:3:3 declaration over
src/members.ts:4:3 declaration over
src/members.ts:5:3 declaration over
src/use.ts:2:12 use over
",
        ),
        (
            "acc",
            "Access.acc",
            "src/members.ts:7:27",
            "\
group 1: acc, declared at src/members.ts:7:27, src/members.ts:7:51
src/members.ts:7:27 declaration acc
src/members.ts:7:51 declaration acc
",
        ),
        (
            "mer",
            "Merged.mer",
            "src/members.ts:8:27",
            "\
group 1: mer, declared at src/members.ts:8:27, src/members.ts:9:27
src/members.ts:8:27 declaration mer
src/members.ts:9:27 declaration mer
",
        ),
        (
            "cls",
            "Shape.cls",
            "src/members.ts:10:26",
            "\
group 1: cls, declared at src/members.ts:10:26, src/members.ts:11:22
src/members.ts:10:26 declaration cls
src/members.ts:11:22 declaration cls
",
        ),
        (
            "Red",
            "Color.Red",
            "src/members.ts:14:21",
            "\
group 1: Red, declared at src/members.ts:14:21
src/members.ts:14:21 declaration Red
",
        ),
    ] {
        let answer = ask(&service, &[name]);
        assert_eq!(answer.stderr, "", "{name}");
        assert_eq!(answer.code, 0, "{name}: {}", answer.stdout);
        let (first, rest) = answer.stdout.split_once('\n').unwrap();
        assert!(
            first.starts_with(&format!(
                "tsconfig.json: `{name}` names one member, {member} at {at}: 1 group, "
            )) && first.ends_with("; coverage member, complete"),
            "{first}"
        );
        assert_eq!(rest, groups, "{name}");
        for spelled in [&["--name", name][..], &["--name", name, "src/members.ts"]] {
            let same = ask(&service, spelled);
            assert_eq!(same.code, 0, "{spelled:?}");
            assert!(
                same.stdout.ends_with(groups),
                "{spelled:?}: {}",
                same.stdout
            );
        }
        let found = document(&service, &[name], 0);
        assert_eq!(found["outcome"], "complete");
        assert_eq!(
            found["selection"],
            json!({"name": {"name": name, "file": null}})
        );
        assert_eq!(found["selectedMember"]["selector"], member, "{found}");
        let search = &found["selectedMember"]["search"];
        assert_eq!(
            format!(
                "{}:{}:{}",
                search["file"].as_str().unwrap(),
                search["line"],
                search["column"]
            ),
            at
        );
        let positioned = document(&service, &[at], 0);
        assert_eq!(found["groups"], positioned["groups"], "{name}");
        assert_eq!(positioned.get("selectedMember"), None);
    }
}

/// Several members are listed by the position that selects each, a static
/// and an instance method apart, and those that an alias declares too.
#[test]
fn a_name_of_several_members_lists_a_position_for_each() {
    let service = members();
    for (name, listed) in [
        (
            "run",
            &[
                "src/members.ts:1:28 Both.run",
                "src/members.ts:1:43 Both.run",
            ][..],
        ),
        (
            "kind",
            &[
                "src/members.ts:12:23 (position only)",
                "src/members.ts:12:59 (position only)",
            ],
        ),
    ] {
        let text = unselected(&service, &[name]);
        assert_eq!(
            text,
            format!(
                "tsconfig.json: `{name}` matches 2 symbols; select one with --at FILE:LINE:COLUMN\n  {}\n",
                listed.join("\n  ")
            )
        );
        let ambiguous = document(&service, &[name], 1);
        assert_eq!(ambiguous["outcome"], "ambiguous");
        let candidates = ambiguous["candidates"].as_array().unwrap();
        assert_eq!(candidates.len(), 2);
        for (row, candidate) in listed.iter().zip(candidates) {
            let at = row.split(' ').next().unwrap();
            let anchor = &candidate["anchor"];
            assert_eq!(
                format!(
                    "{}:{}:{}",
                    anchor["file"].as_str().unwrap(),
                    anchor["line"],
                    anchor["column"]
                ),
                at
            );
            assert_eq!(candidate["question"], "member");
            let selected = document(&service, &["--at", at], 0);
            assert_eq!(
                selected["groups"][0]["declarations"], candidate["declarations"],
                "{row}"
            );
        }
    }
}

/// Declarations that merge across files are one symbol, and the property of a
/// JSON module is a member as any, whose name is a position to select it by.
#[test]
fn members_of_several_files_and_of_json_are_named_too() {
    let config = STRICT.replace(
        "\"strict\":true",
        "\"strict\":true,\"module\":\"esnext\",\"moduleResolution\":\"bundler\",\"resolveJsonModule\":true",
    );
    let shared = "export {};\ndeclare global { interface Shared { across: number } }\n";
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", &*config),
        ("src/a.ts", shared),
        ("src/b.ts", shared),
        ("src/one.json", "{\"key\": 1, \"twice\": 1}\n"),
        ("src/two.json", "{\"twice\": 1}\n"),
        (
            "src/use.ts",
            "import one from \"./one.json\";\nimport two from \"./two.json\";\none.key; one.twice; two.twice;\nexport const across = (s: Shared) => s.across;\n",
        ),
    ]));
    // The constant has the name too, so its members are counted: one symbol.
    let value = ask(&service, &["across"]);
    assert_eq!(value.code, 0, "{}", value.stderr);
    assert!(
        value.stdout.starts_with("tsconfig.json: `across` 1 group, 1 occurrence in 1 file; 1 member named across not searched; "),
        "{}",
        value.stdout
    );
    let across = follow(&service, commands(&value.stdout)[0]);
    assert!(
        across.stdout.ends_with(
            "\
group 1: across, declared at src/a.ts:2:37, src/b.ts:2:37
src/a.ts:2:37 declaration across
src/b.ts:2:37 declaration across
src/use.ts:4:40 use across
"
        ),
        "{}",
        across.stdout
    );
    let key = ask(&service, &["key"]);
    assert_eq!(
        key.stdout,
        "\
tsconfig.json: `key` names one member, at src/one.json:1:2: 1 group, 2 occurrences in 2 files; coverage member, complete
group 1: key, declared at src/one.json:1:2
src/one.json:1:3 declaration key
src/use.ts:3:5 use key
"
    );
    assert_eq!(
        unselected(&service, &["twice"]),
        "\
tsconfig.json: `twice` matches 2 symbols; select one with --at FILE:LINE:COLUMN
  src/one.json:1:12 (position only)
  src/two.json:1:2 (position only)
"
    );
    for (at, used) in [
        ("src/one.json:1:12", "src/use.ts:3:14"),
        ("src/two.json:1:2", "src/use.ts:3:25"),
    ] {
        let selected = ask(&service, &["--at", at]).stdout;
        assert!(
            selected.contains(&format!("\n{used} use twice\n")),
            "{selected}"
        );
        assert!(selected.contains(": 1 group, 2 occurrences "), "{selected}");
    }
}

/// The members are the same in whatever order the declarations of a file are
/// collected, which is not always that of their names, and a member inside the
/// computed name of another is not the other.
#[test]
fn members_are_told_apart_in_any_order_of_binding() {
    let source = "\
const first = { odd: 1 };
{ const inner = { odd: 2 }; function hoisted() { return { odd: 3 }; } }
class Late { constructor(private odd: string) {} }
class Named { [(() => { class Deep { odd() {} } return \"x\"; })()]() {} [\"odd\"]() {} }
function last(argument: { odd: number }) { return { odd: argument.odd }; }
namespace Space { export interface In { odd(): void; odd(a: string): void } }
";
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", source),
        (
            "src/b.ts",
            "class B<X extends { odd(): 1; odd(a: 1): 2 }> { odd = 2; m(p: { odd(): 1; odd(a: 1): 2 }): { odd(): 1; odd(a: 1): 2 } { return null!; } }\n",
        ),
    ]));
    let pairs = document(&service, &["src/b.ts:odd"], 1);
    let pairs: Vec<Vec<u64>> = pairs["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|candidate| {
            let declarations = candidate["declarations"].as_array().unwrap().iter();
            let column = |at: &Value| at["location"]["start"]["column"].as_u64().unwrap();
            declarations.map(column).collect()
        })
        .collect();
    assert_eq!(pairs, [vec![21, 31], vec![49], vec![65, 75], vec![94, 104]]);
    // The parameter that is a property is found by its name, so the members are
    // those that the search leaves out.
    let answer = document(&service, &["src/a.ts:odd"], 0);
    let members = &answer["unsearchedMembers"];
    let mut listed: Vec<(u64, u64)> = members["selectors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| {
            let at = |field: &str| member["search"][field].as_u64().unwrap();
            (at("line"), at("column"))
        })
        .collect();
    listed.sort_unstable();
    // The parameter property is searched at its modifier, and the computed name
    // inside its brackets.
    let places = [
        (1, 17),
        (2, 19),
        (2, 59),
        (3, 26),
        (4, 38),
        (4, 73),
        (5, 27),
        (5, 53),
        (6, 41),
    ];
    assert_eq!(listed, places);
    assert_eq!(members["count"], places.len());
    for (line, column) in places {
        let answer = document(&service, &["--at", &format!("src/a.ts:{line}:{column}")], 0);
        let groups = answer["groups"].as_array().unwrap();
        assert_eq!(groups.len(), 1, "{line}:{column}");
        let declarations = groups[0]["declarations"].as_array().unwrap();
        // Overloads are one symbol.
        assert_eq!(declarations.len(), if line == 6 { 2 } else { 1 });
        assert_eq!(declarations[0]["location"]["start"]["line"], line);
    }
}

/// More members than the limit of candidates are cut on display alone.
#[test]
fn many_members_are_counted_and_cut() {
    let source: String = (0..60)
        .map(|index| format!("export class C{index} {{ id = {index}; }}\n"))
        .collect();
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", &source),
    ]));
    let text = unselected(&service, &["id"]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 52, "{text}");
    assert_eq!(
        lines[0],
        "tsconfig.json: `id` matches 60 symbols; select one with --at FILE:LINE:COLUMN"
    );
    assert_eq!(lines[1], "  src/a.ts:1:19 C0.id");
    assert_eq!(
        lines[51],
        "… 10 more candidates; narrow with --name a.b or --at FILE:LINE:COLUMN, or see all with: tsparse --references id --project tsconfig.json --limit all"
    );
    let all = unselected(&service, &["id", "--limit", "all"]);
    assert_eq!(all.lines().count(), 61);
    let cut = document(&service, &["id"], 1);
    assert_eq!(cut["candidates"].as_array().unwrap().len(), 50);
    assert_eq!(
        cut["display"]["candidates"],
        json!({"total": 60, "returned": 50})
    );
}

/// A name that nothing in the project declares, but that it spells: the miss
/// counts the places and names the search of the symbol at the first.
#[test]
fn a_name_that_only_a_library_declares_is_no_absence_of_uses() {
    let service = members();
    for (name, places, at, uses) in [
        ("toUpperCase", "2 places", "src/use.ts:3:39", 2),
        ("parseInt", "1 place", "src/use.ts:4:23", 1),
    ] {
        for (args, wanted) in [
            (
                &[name][..],
                format!(
                    "tsconfig.json: no declaration, import, or export matches `{name}`, which is spelled at {places} in the searched files"
                ),
            ),
            (
                &["--name", name, "src/use.ts"],
                format!(
                    "tsconfig.json: no declaration, import, or export matches `{name}`; candidates narrowed to src/use.ts; the name is spelled at {places} there"
                ),
            ),
            (
                &["--name", name, "src/members.ts"],
                format!(
                    "tsconfig.json: no declaration, import, or export matches `{name}`; candidates narrowed to src/members.ts; the name is spelled at {places} in the searched files"
                ),
            ),
        ] {
            let text = unselected(&service, args);
            let command = format!("tsparse --references --project tsconfig.json --at {at}");
            assert_eq!(
                text,
                format!("{wanted}\n  search the symbol at the first with: {command}\n")
            );
            let found = follow(&service, &command);
            assert_eq!(found.code, 0, "{}", found.stderr);
            assert!(
                found.stdout.contains(&format!(" {uses} occurrence")),
                "{}",
                found.stdout
            );
        }
        let missed = document(&service, &[name], 1);
        assert_eq!(missed["outcome"], "not_found");
        assert_eq!(missed["candidates"], json!([]));
        assert_eq!(missed["spelled"]["count"], uses);
        let argv: Vec<&str> = missed["next"]["argv"]
            .as_array()
            .unwrap()
            .iter()
            .map(|word| word.as_str().unwrap())
            .collect();
        assert_eq!(
            argv.join(" "),
            format!(
                "tsparse --references --project tsconfig.json --at {}",
                service.fixture.path(at).display()
            )
        );
    }
}

/// The command asks the same question of the symbol: it keeps the filters.
#[test]
fn a_miss_keeps_the_filters_in_its_command() {
    let service = members();
    let text = unselected(
        &service,
        &[
            "toUpperCase",
            "--calls",
            "--no-tests",
            "--file",
            "src/use.ts",
        ],
    );
    let command = commands(&text)[0];
    assert_eq!(
        command,
        "tsparse --references --project tsconfig.json --at src/use.ts:3:39 --calls --no-tests --file src/use.ts"
    );
    let found = follow(&service, command);
    assert_eq!(found.code, 0, "{}", found.stderr);
    assert!(found.stdout.contains("2 occurrences"), "{}", found.stdout);
}

/// Nothing declares or spells the name.
#[test]
fn a_name_that_nothing_spells_is_not_found() {
    let service = members();
    for name in ["absent", "plain", "Absent.none"] {
        let text = unselected(&service, &["--name", name]);
        assert_eq!(text.lines().count(), 1, "{text}");
        assert!(text.starts_with("tsconfig.json: no declaration"), "{text}");
        let missed = document(&service, &["--name", name], 1);
        assert_eq!(missed["outcome"], "not_found");
        assert_eq!(missed.get("next"), None, "{missed}");
    }
    assert_eq!(
        unselected(&service, &["absent"]),
        "tsconfig.json: no declaration, import, or export matches `absent`, and no name in the searched files is spelled so\n"
    );
    assert_eq!(
        unselected(&service, &["Absent.none"]),
        "tsconfig.json: no declaration matches `Absent.none`; nothing declares `Absent`\n"
    );
}

/// `FILE:NAME` that misses in FILE, where another file declares the name:
/// a value, one member, several members, and a dotted name.
#[test]
fn a_miss_in_one_file_gives_the_search_without_it() {
    let service = members();
    for (selector, name, code, first) in [
        ("src/members.ts:upper", "upper", 0, "`upper` 1 group, "),
        (
            "src/use.ts:mer",
            "mer",
            0,
            "`mer` names one member, Merged.mer at ",
        ),
        ("src/use.ts:run", "run", 1, "`run` matches 2 symbols; "),
        (
            "src/use.ts:Merged.mer",
            "Merged.mer",
            0,
            "`Merged.mer` 1 group, ",
        ),
    ] {
        let text = unselected(&service, &[selector]);
        let command = format!("tsparse --references --project tsconfig.json --name {name}");
        let file = selector.split(':').next().unwrap();
        assert!(
            text.ends_with(&format!(
                "\n  another file declares it; search without {file} with: {command}\n"
            )),
            "{text}"
        );
        assert_eq!(commands(&text), [command.as_str()], "{text}");
        let found = follow(&service, &command);
        assert_eq!(found.code, code, "{}", found.stderr);
        let shown = format!("{}{}", found.stdout, found.stderr);
        assert!(
            shown.starts_with(&format!("tsconfig.json: {first}")),
            "{shown}"
        );
        let missed = document(&service, &[selector], 1);
        assert_eq!(missed["declaredElsewhere"], true);
        assert_eq!(missed["next"]["argv"][5], name, "{missed}");
    }
    // FILE spells the member too: the symbol there is the nearer answer.
    let text = unselected(&service, &["src/use.ts:over"]);
    assert_eq!(
        text,
        "\
tsconfig.json: no declaration, import, or export matches `over`; candidates narrowed to src/use.ts; the name is spelled at 1 place there
  search the symbol at the first with: tsparse --references --project tsconfig.json --at src/use.ts:2:12
  another file declares it; search without src/use.ts with: tsparse --references --project tsconfig.json --name over
"
    );
    for (command, uses) in commands(&text).into_iter().zip([
        "group 1: over, declared at ",
        "tsconfig.json: `over` names one member, Over.over at ",
    ]) {
        let found = follow(&service, command);
        assert_eq!(found.code, 0, "{}", found.stderr);
        assert!(found.stdout.contains(uses), "{}", found.stdout);
        assert!(
            found.stdout.contains("\nsrc/use.ts:2:12 use over\n"),
            "{}",
            found.stdout
        );
    }
    // An import in FILE is found, as it always was.
    assert_eq!(ask(&service, &["src/use.ts:Over"]).code, 0);
}

/// A position in a keyword, punctuation, a string, a comment, white space or
/// an empty line holds no name.
#[test]
fn a_position_without_a_name_is_not_found() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export const text = \"plain\"; // comment\n\nexport { text as other };\n",
        ),
    ]));
    for at in [
        "src/a.ts:1:1",
        "src/a.ts:1:13",
        "src/a.ts:1:19",
        "src/a.ts:1:23",
        "src/a.ts:1:28",
        "src/a.ts:1:34",
        "src/a.ts:1:40",
        "src/a.ts:2:1",
    ] {
        for args in [&[at][..], &["--at", at], &["--at", at, "--calls"]] {
            assert_eq!(
                unselected(&service, args),
                format!(
                    "tsconfig.json: no name is at {at}, so nothing was searched; give a position in the name of a symbol\n"
                )
            );
            let missed = document(&service, args, 1);
            assert_eq!(missed["outcome"], "not_found", "{args:?}");
        }
    }
    // A position in no text at all is no position.
    for at in ["src/a.ts:1:99", "src/a.ts:9:1"] {
        let answer = ask(&service, &[at]);
        assert_eq!((answer.code, answer.stdout.as_str()), (2, ""), "{at}");
    }
    // A line that declares nothing is as `--show` answers it.
    for line in ["src/a.ts:2", "src/a.ts:3"] {
        let code = ask(&service, &[line]).code;
        assert_eq!(code, i32::from(line.ends_with(":2")), "{line}");
    }
}

/// A miss among several selections fails there as it does alone.
#[test]
fn a_miss_among_several_selections_exits_as_alone() {
    let service = members();
    let answer = ask(&service, &["upper", "toUpperCase", "src/use.ts:3:1", "run"]);
    assert_eq!(answer.code, 1);
    assert_eq!(answer.stderr, "");
    let mut lines = answer.stdout.lines();
    assert_eq!(
        lines.next(),
        Some("1 of 4 selections found; failed: run; no match: toUpperCase, src/use.ts:3:1")
    );
    for (selector, state) in [("toUpperCase", "no match"), ("run", "failed")] {
        let alone = unselected(&service, &[selector]);
        assert!(
            answer
                .stdout
                .contains(&format!("\n\n[{selector}] {state}\n{alone}")),
            "{}",
            answer.stdout
        );
    }
    let combined = document(
        &service,
        &["upper", "toUpperCase", "src/use.ts:3:1", "run"],
        1,
    );
    let outcomes: Vec<&Value> = combined["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|result| &result["outcome"])
        .collect();
    assert_eq!(
        outcomes,
        ["complete", "not_found", "not_found", "ambiguous"]
    );
}

/// A symbol that was found is no miss, though a filter leaves none of its
/// occurrences.
#[test]
fn filters_that_leave_nothing_are_no_miss() {
    let service = members();
    for args in [
        &["parsed", "--calls"][..],
        &["parsed", "--file", "src/members.ts"],
        &["acc", "--calls"],
        &["--at", "src/members.ts:8:27", "--file", "src/use.ts"],
    ] {
        let answer = ask(&service, args);
        assert_eq!(answer.code, 0, "{args:?}: {}", answer.stderr);
        assert!(
            answer
                .stdout
                .contains("1 group, 0 occurrences in 0 files; filtered by "),
            "{args:?}: {}",
            answer.stdout
        );
    }
}

/// A name that is a value and a member: the answer is the value's, exit 0,
/// and the first line counts the members it leaves out.
#[test]
fn the_first_line_counts_the_members_not_searched() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export function run() {}
export class Both { static run(): void {} run(): void {} }
export class Over { run(a: string): void; run(a: number): void; run() {} }
export type Alias = { run: string };
export const one = 1;
export const box = { one: 2 };
",
        ),
    ]));
    let answer = ask(&service, &["run", "--no-tests"]);
    assert_eq!(answer.code, 0);
    assert_eq!(
        answer.stdout,
        "\
tsconfig.json: `run` 1 group, 1 occurrence in 1 file; 4 members named run not searched; filtered by --no-tests (tests and stories); coverage lexical, complete
  search Both.run with: tsparse --references --project tsconfig.json --at src/a.ts:2:28 --no-tests
group 1: run, declared at src/a.ts:1:17
src/a.ts:1:17 declaration, export run
"
    );
    let command = commands(&answer.stdout)[0];
    let found = follow(&service, command);
    assert_eq!(found.code, 0, "{}", found.stderr);
    assert!(
        found
            .stdout
            .contains("group 1: run, declared at src/a.ts:2:28\n"),
        "{}",
        found.stdout
    );
    assert_eq!(
        document(&service, &["run"], 0)["unsearchedMembers"]["count"],
        4
    );
    let answer = ask(&service, &["one"]);
    assert!(
        answer.stdout.starts_with(
            "tsconfig.json: `one` 1 group, 1 occurrence in 1 file; 1 member named one not searched; coverage lexical, complete\n"
        ),
        "{}",
        answer.stdout
    );
}

/// A shorthand property is a member of its own, which a position on its name
/// does not select, since that is a use of the value. The answer counts it and
/// says where it is, so that a search for calls does not read as "never
/// called" where `api.launch()` calls it.
#[test]
fn a_shorthand_property_is_a_member_not_searched() {
    let shorthand = |counted: &str, line: &str| {
        format!(
            "\
tsconfig.json: `launch` 1 group, 0 occurrences in 0 files; {counted} named launch not searched; filtered by --calls; coverage lexical, complete
{line}
group 1: launch, declared at src/a.ts:1:17
"
        )
    };
    for (more, count, counted, lines) in [
        (
            "",
            1,
            "1 member",
            "  a shorthand property declares launch at src/a.ts:2:22; search api.launch with: tsparse --references --project tsconfig.json src/a.ts:api.launch --calls",
        ),
        (
            "export function make() { return { launch }; }\nmake().launch();\n",
            2,
            "2 members",
            "  2 shorthand properties declare launch, the first at src/a.ts:2:22; search api.launch with: tsparse --references --project tsconfig.json src/a.ts:api.launch --calls",
        ),
        (
            "export interface Api { launch(): void }\nexport const typed: Api = { launch };\n",
            3,
            "3 members",
            "  search Api.launch with: tsparse --references --project tsconfig.json --at src/a.ts:4:24 --calls
  2 shorthand properties declare launch, the first at src/a.ts:2:22; search api.launch with: tsparse --references --project tsconfig.json src/a.ts:api.launch --calls",
        ),
    ] {
        let source = format!(
            "export function launch() {{}}\nexport const api = {{ launch }};\napi.launch();\n{more}"
        );
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", STRICT),
            ("src/a.ts", &source),
        ]));
        for spelled in [&["launch"][..], &["src/a.ts:launch"]] {
            let answer = ask(&service, &[spelled, &["--calls"]].concat());
            assert_eq!(answer.code, 0, "{}", answer.stderr);
            let narrowed = match spelled {
                ["launch"] => "",
                _ => "; candidates narrowed to src/a.ts",
            };
            assert_eq!(
                answer.stdout.replace(narrowed, ""),
                shorthand(counted, lines),
                "{spelled:?}"
            );
            for command in commands(&answer.stdout) {
                let found = follow(&service, command);
                let place = match command.contains("api.launch") {
                    true => "2:22",
                    false => "4:24",
                };
                let group = format!("\ngroup 1: launch, declared at src/a.ts:{place}");
                assert!(
                    found.stdout.contains(&group),
                    "{}{}",
                    found.stdout,
                    found.stderr
                );
            }
        }
        let found = document(&service, &["launch"], 0);
        assert_eq!(found["unsearchedMembers"]["count"], count);
        let suggested = found["unsearchedMembers"]["selectors"].as_array().unwrap();
        assert_eq!(suggested.len(), count);
        assert_eq!(
            suggested[0],
            json!({
                "file": "src/a.ts", "selector": null, "named": "api.launch",
                "anchor": {"file": "src/a.ts", "line": 2, "column": 22},
            })
        );
        let searchable = suggested.iter().filter(|one| one.get("search").is_some());
        assert_eq!(searchable.count(), count % 2 * (count / 3));
        // What the line says of a use holds.
        let used = ask(&service, &["--at", "src/a.ts:3:5", "--calls"]);
        assert!(
            used.stdout
                .ends_with("group 1: launch, declared at src/a.ts:2:22\nsrc/a.ts:3:5 use launch\n"),
            "{}",
            used.stdout
        );
    }
}

/// A miss counts the shorthand properties of the name and never gives one as the
/// place to search from, which would search the value again and find no call of
/// the property: the first other place that has a symbol of the name is, however
/// many properties stand before it.
#[test]
fn a_miss_gives_no_search_of_a_shorthand_value() {
    let property = "export const parse = { parseInt };\n";
    let properties = |count: usize| -> String {
        let one = |index| format!("export const parse{index} = {{ parseInt }};\n");
        (0..count).map(one).collect()
    };
    let of_property = |line: usize| {
        format!("group 1: parseInt, declared at src/a.ts:{line}:24\nsrc/a.ts:2:7 use parseInt\n")
    };
    for (source, places, found) in [
        // The use of the property that a call goes through.
        (
            format!("{property}parse.parseInt(\"1\");\n"),
            2,
            Some(("2:7", of_property(1))),
        ),
        (
            format!("{}parse2.parseInt(\"1\");\n", properties(3)),
            4,
            Some((
                "4:8",
                "group 1: parseInt, declared at src/a.ts:3:25\nsrc/a.ts:4:8 use parseInt\n".into(),
            )),
        ),
        (
            format!("{}parse59.parseInt(\"1\");\n", properties(60)),
            61,
            Some((
                "61:9",
                "group 1: parseInt, declared at src/a.ts:60:26\nsrc/a.ts:61:9 use parseInt\n"
                    .into(),
            )),
        ),
        // A use of the value, which is a call of what the library declares.
        (
            format!("parseInt(\"0\");\n{property}parse.parseInt(\"1\");\n"),
            3,
            Some(("1:1", "\nsrc/a.ts:1:1 use parseInt\n".into())),
        ),
        // No other place, or none that has a symbol.
        (property.to_owned(), 1, None),
        (properties(60), 60, None),
        (
            format!("{property}declare const o: any;\no.parseInt(\"1\");\n"),
            2,
            None,
        ),
    ] {
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", STRICT),
            ("src/a.ts", &source),
        ]));
        let text = unselected(&service, &["parseInt", "--calls"]);
        let spelled = match places {
            1 => "1 place".to_owned(),
            places => format!("{places} places"),
        };
        let mut lines = text.lines();
        assert_eq!(
            lines.next().unwrap(),
            format!(
                "tsconfig.json: no declaration, import, or export matches `parseInt`, which is spelled at {spelled} in the searched files"
            )
        );
        let missed = document(&service, &["parseInt", "--calls"], 1);
        assert_eq!(missed["spelled"]["count"], places, "{source}");
        assert_eq!(missed["spelled"].get("tried"), None, "{source}");
        if let Some((at, wanted)) = &found {
            let at = format!("src/a.ts:{at}");
            let command = format!("tsparse --references --project tsconfig.json --at {at} --calls");
            assert_eq!(
                lines.next().unwrap(),
                format!("  search the symbol at the first with: {command}")
            );
            let argv = missed["next"]["argv"].as_array().unwrap().iter();
            let argv: Vec<&str> = argv.map(|word| word.as_str().unwrap()).collect();
            let place = service.fixture.path(&at);
            assert_eq!(
                argv.join(" "),
                command.replace(&at, place.to_str().unwrap())
            );
            for command in [command, argv.join(" ")] {
                let answer = follow(&service, &command);
                assert_eq!(answer.code, 0, "{}", answer.stderr);
                assert!(
                    answer
                        .stdout
                        .contains(": 1 group, 1 occurrence in 1 file; ")
                        && answer.stdout.ends_with(wanted),
                    "{source}{}",
                    answer.stdout
                );
            }
        } else {
            assert_eq!(missed["spelled"].get("search"), None, "{source}");
            assert_eq!(missed.get("next"), None, "{source}");
        }
        // The properties are said in either case, and nothing else.
        let line = lines.next().unwrap();
        assert!(
            line.contains(" a shorthand property declares parseInt at src/a.ts:")
                || line.contains(" shorthand properties declare parseInt, the first at src/a.ts:"),
            "{text}"
        );
        assert_eq!(lines.next(), None, "{text}");
    }
}

/// The value of a shorthand property may be one that only a library declares:
/// the miss, and the list of a name of several members, say where it is.
#[test]
fn a_miss_names_the_shorthand_property_that_no_position_selects() {
    let miss = "\
tsconfig.json: no declaration, import, or export matches `parseInt`, which is spelled at 2 places in the searched files
  search the symbol at the first with: tsparse --references --project tsconfig.json --at src/a.ts:2:7
  a shorthand property declares parseInt at src/a.ts:1:24; search parse.parseInt with: tsparse --references --project tsconfig.json src/a.ts:parse.parseInt
";
    let source = "export const parse = { parseInt };\nparse.parseInt(\"1\");\n";
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", source),
        ("src/b.ts", "export {};\n"),
    ]));
    assert_eq!(unselected(&service, &["parseInt"]), miss);
    let missed = document(&service, &["parseInt"], 1);
    assert_eq!(missed["outcome"], "not_found");
    let place = json!({"file": "src/a.ts", "line": 1, "column": 24});
    assert_eq!(
        missed["unsearchedMembers"],
        json!({"count": 1, "selectors": [{"file": "src/a.ts", "selector": null, "named": "parse.parseInt", "anchor": place}]})
    );
    // No search without FILE finds a declaration that this one lacks.
    let elsewhere = unselected(&service, &["src/b.ts:parseInt"]);
    assert!(!elsewhere.contains("another file"), "{elsewhere}");
    assert!(!elsewhere.contains("shorthand"), "{elsewhere}");
    assert_eq!(
        document(&service, &["src/b.ts:parseInt"], 1).get("unsearchedMembers"),
        None
    );

    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", source),
        (
            "src/b.ts",
            "export interface Api { parseInt(text: string): number }\n",
        ),
    ]));
    assert_eq!(
        unselected(&service, &["parseInt"]),
        "\
tsconfig.json: `parseInt` matches 2 symbols; select one with --at FILE:LINE:COLUMN, or as its row says
  src/a.ts:1:24 (shorthand property: src/a.ts:parse.parseInt selects it)
  src/b.ts:1:24 Api.parseInt
"
    );
    let ambiguous = document(&service, &["parseInt"], 1);
    let candidates = ambiguous["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].get("anchor"), None);
    assert_eq!(candidates[0]["selector"], Value::Null);
    assert_eq!(
        candidates[0]["declarations"][0]["location"]["start"],
        json!({"line": 1, "column": 24})
    );
    assert_eq!(candidates[1]["anchor"]["file"], "src/b.ts");
}

/// The key in brackets of a destructured property declares no member, and reads
/// one: the compiler has an error there without it, though TypeScript gives the
/// key the symbol of the variable beside it. So it is a place to search from.
#[test]
fn a_computed_key_of_a_binding_reads_a_member_and_declares_none() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export const { [\"length\"]: len } = \"x\";\nexport const size = \"text\".length;\n",
        ),
    ]));
    let command = "tsparse --references --project tsconfig.json --at src/a.ts:1:17";
    assert_eq!(
        unselected(&service, &["length"]),
        format!(
            "\
tsconfig.json: no declaration, import, or export matches `length`, which is spelled at 2 places in the searched files
  search the symbol at the first with: {command}
"
        )
    );
    let found = follow(&service, command);
    assert_eq!(found.code, 0, "{}", found.stderr);
    assert!(
        found.stdout.contains("group 1: length, "),
        "{}",
        found.stdout
    );
    assert!(
        found
            .stdout
            .ends_with("\nsrc/a.ts:1:18 use length\nsrc/a.ts:2:28 use length\n"),
        "{}",
        found.stdout
    );
    // Beside a member of the name, it is not counted.
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export function key() {}\nexport const { [\"key\"]: one, [`key`]: two } = { key: 1 };\n",
        ),
    ]));
    assert_eq!(
        document(&service, &["key"], 0)["unsearchedMembers"]["count"],
        1
    );
}

/// The search that a miss names is of the first place whose symbol has the
/// name, among as many as are asked. A receiver of type `any` has no symbol
/// there, and an index signature has one without a name.
#[test]
fn a_miss_asks_fifty_places_for_a_symbol() {
    for (blind, more, found) in [
        (5, "\"ok\".toUpperCase();\n", true),
        (49, "\"ok\".toUpperCase();\n", true),
        (50, "\"ok\".toUpperCase();\n", false),
        (50, "", false),
        (1, "", false),
    ] {
        let source = format!(
            "declare const o: any;\ndeclare const r: Record<string, () => void>;\n{}r.toUpperCase();\n{more}",
            "o.toUpperCase();\n".repeat(blind - 1)
        );
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", STRICT),
            ("src/a.ts", &source),
        ]));
        let places = source.matches("toUpperCase").count();
        let case = format!("{blind} {more}");
        let spelled = match places {
            1 => "1 place".to_owned(),
            places => format!("{places} places"),
        };
        let miss = format!(
            "tsconfig.json: no declaration, import, or export matches `toUpperCase`, which is spelled at {spelled} in the searched files\n"
        );
        let text = unselected(&service, &["toUpperCase", "--limit", "all"]);
        let missed = document(&service, &["toUpperCase"], 1);
        assert_eq!(missed["spelled"]["count"], places, "{case}");
        let stopped = !found && places > 50;
        assert_eq!(
            missed["spelled"].get("tried"),
            stopped.then_some(&json!(50)),
            "{case}"
        );
        if found {
            let command = format!(
                "tsparse --references --project tsconfig.json --at src/a.ts:{}:6",
                blind + 3
            );
            assert_eq!(
                text,
                format!("{miss}  search the symbol at the first with: {command}\n"),
                "{case}"
            );
            let answer = follow(&service, &command);
            assert!(answer.stdout.contains("group 1: toUpperCase, "), "{case}");
            continue;
        }
        let said = match stopped {
            true => format!("  the first 50 of {places} places select no symbol\n"),
            false => String::new(),
        };
        assert_eq!(text, format!("{miss}{said}"), "{case}");
        assert_eq!(missed["spelled"].get("search"), None, "{case}");
        assert_eq!(missed.get("next"), None, "{case}");
    }
}
