//! The text form of a reference answer and the selection it echoes (design,
//! step 4: "References in text" and "Selection echo"). Every answer is asked
//! through the project's service and loaded directly, which must print the
//! same bytes. The groups, occurrences, roles, and gaps rendered here are
//! the pinned compiler's: `fixtures/references/aliases-shadowing` is checked
//! against TypeScript 7.0.2 by the semantic validation, the member search is
//! `tests/member_references.rs`'s, and the selections are
//! `tests/reference_selection.rs`'s.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Output};
use support::Fixture;
use support::service::Service;

/// One answer, the same bytes through the service and loaded directly.
struct Answer {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// `args` for the project's `tsconfig.json`, from its directory, through the
/// service and with `--direct`, which must agree byte for byte.
fn both(service: &Service, args: &[&str]) -> Answer {
    answer(service.both(args))
}

fn answer(output: Output) -> Answer {
    Answer {
        code: output.status.code(),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

/// A result: exit `code`, `text` on stdout, nothing on stderr.
fn result(answer: Answer, code: i32, text: &str) {
    assert_eq!(answer.stderr, "");
    assert_eq!(answer.stdout, format!("{text}\n"));
    assert_eq!(answer.code, Some(code));
}

/// A selection that selected nothing: exit 1, `text` on stderr, nothing on
/// stdout.
fn unselected(answer: Answer, text: &str) {
    assert_eq!(answer.stdout, "");
    assert_eq!(answer.stderr, format!("{text}\n"));
    assert_eq!(answer.code, Some(1));
}

/// The design's alias example, compiler-checked: `start` imports `run`
/// through the barrel's `execute`, and a parameter `start` shadows it.
fn aliases() -> Service {
    Service::of(Fixture::copy_of("aliases-shadowing"))
}

/// The member search of `tests/member_references.rs`: `Box.value` has a use
/// on an `unknown` receiver it cannot establish.
fn members() -> Service {
    Service::of(Fixture::copy_from_repository(
        "fixtures/types/member-search-core",
    ))
}

/// The selections of `tests/reference_selection.rs`: `Both.run` names a
/// static and an instance member.
fn selections() -> Service {
    Service::of(Fixture::new(&[
        (
            "cases.ts",
            "\
export class Overloaded {
  run(value: string): void;
  run(value: number): void;
  run(value: string | number): void {}
}
export class Both {
  static run(): void {}
  run(): void {}
}
export class Parameter { constructor(public run: number) {} }
export namespace Outer.Inner { export const run = 1; }
",
        ),
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"strict":true,"noLib":true},"files":["cases.ts"]}"#,
        ),
    ]))
}

/// The `run` group of `aliases()`, which `start` and `execute` alias.
fn run_group(number: usize) -> String {
    format!(
        "\
group {number}: run, declared at api.ts:2:28
api.ts:2:28 declaration, export run
api.ts:3:35 use run
app.ts:2:20 import (execute) run
app.ts:2:41 import (start) run
app.ts:3:11 use (start) run
barrel.ts:1:20 export run
barrel.ts:1:37 export (execute) run"
    )
}

#[test]
fn a_complete_answer_prints_its_groups_and_each_alias_spelling() {
    let service = aliases();
    result(
        both(&service, &["--references", "--at", "app.ts:3:11"]),
        0,
        &format!(
            "tsconfig.json: at app.ts:3:11: 1 group, 7 occurrences in 3 files; coverage lexical, complete\n{}",
            run_group(1)
        ),
    );
}

#[test]
fn a_name_prints_every_group_it_selects() {
    let service = aliases();
    result(
        both(&service, &["--references", "--name", "start"]),
        0,
        &format!(
            "\
tsconfig.json: `start` 2 groups, 9 occurrences in 3 files; coverage lexical, complete
{}
group 2: start, declared at app.ts:4:40
app.ts:4:40 declaration start
app.ts:4:73 use start",
            run_group(1)
        ),
    );
}

#[test]
fn a_file_operand_is_stated_as_narrowing_the_candidates() {
    let service = aliases();
    result(
        both(&service, &["--references", "--name", "start", "app.ts"]),
        0,
        &format!(
            "\
tsconfig.json: `start` 2 groups, 9 occurrences in 3 files; candidates narrowed to app.ts; coverage lexical, complete
{}
group 2: start, declared at app.ts:4:40
app.ts:4:40 declaration start
app.ts:4:73 use start",
            run_group(1)
        ),
    );
    // No candidate there is not "no references".
    unselected(
        both(&service, &["--references", "--name", "start", "./api.ts"]),
        "\
tsconfig.json: no declaration, import, or export matches `start`; candidates narrowed to api.ts
  another file declares it; search without api.ts with: tsparse --references --project tsconfig.json --name start",
    );
}

/// The command that searches a member that was not, after `search … with: `.
fn hint(stdout: &str) -> &str {
    let line = stdout.lines().find(|line| line.starts_with("  search "));
    let line = line.unwrap_or_else(|| panic!("{stdout}"));
    let (_, command) = line
        .split_once(" with: ")
        .unwrap_or_else(|| panic!("{line}"));
    command
}

/// A printed `command`, as a shell reads it, from the project's directory.
fn follow(service: &Service, command: &str) -> Answer {
    let binary = Path::new(env!("CARGO_BIN_EXE_tsparse"));
    let path = format!(
        "{}:{}",
        binary.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    answer(
        Command::new("sh")
            .arg("-c")
            .arg(format!("{command} --direct"))
            .current_dir(&service.fixture.root)
            .env("PATH", path)
            .env("TSPARSE_SERVICE_DIR", &service.runtime)
            .output()
            .unwrap(),
    )
}

/// A name that only members have, those of two symbols, is no search: each is
/// listed by the position that searches it.
#[test]
fn a_name_of_several_members_lists_what_searches_each() {
    let service = members();
    unselected(
        both(&service, &["--references", "--name", "value"]),
        "\
tsconfig.json: `value` matches 2 symbols; select one with --at FILE:LINE:COLUMN
  cases.ts:2:36 Box.value
  cases.ts:7:29 Other.value",
    );
    // That is a member search: a partial one, whose gap precedes the
    // occurrences.
    let partial = |selection: &str| {
        format!(
            "\
tsconfig.json: {selection} 1 group, 3 occurrences in 1 file; coverage member, partial
gap: error_type: native non-null checking consumes unknown-type error recovery (cases.ts:28:32)
group 1: value, declared at cases.ts:2:36
cases.ts:2:36 declaration value
cases.ts:5:17 use value
cases.ts:6:19 use value"
        )
    };
    result(
        both(&service, &["--references", "--at", "cases.ts:2:36"]),
        1,
        &partial("at cases.ts:2:36:"),
    );
    result(
        both(&service, &["--references", "--name", "Box.value"]),
        1,
        &partial("`Box.value`"),
    );
}

/// A default export without a name is declared at its `default` keyword,
/// whichever search answers: the lexical one from an import, or the member one
/// from a receiver that combines two modules, which reads the same symbol
/// through the checker. TypeScript lists that keyword as its reference.
#[test]
fn a_nameless_default_export_is_declared_at_its_keyword() {
    for (export, column) in [
        ("export default 42;", 8),
        ("export  default { a: 1 };", 9),
        ("export default () => 1;", 8),
        ("export default function () {}", 8),
        ("export default async function () {}", 8),
        ("export /* default */ default class { a = 1 }", 22),
        ("export\tdefault abstract class {}", 8),
    ] {
        let service = Service::of(Fixture::new(&[
            ("a.ts", &format!("{export}\n")),
            ("b.ts", "export { default } from \"./a\";\n"),
            (
                "u.ts",
                "\
import value from \"./a\";
declare const either: typeof import(\"./a\") | typeof import(\"./b\");
export const read = either.default;
export const used = value;
",
            ),
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"strict":true,"module":"esnext","moduleResolution":"bundler","types":[]},"files":["a.ts","b.ts","u.ts"]}"#,
            ),
        ]));
        let place = format!("a.ts:1:{column}");
        for at in ["u.ts:3:28", "u.ts:1:8"] {
            let answer = both(&service, &["--references", "--at", at]);
            assert_eq!(answer.code, Some(0), "{export} {at}: {}", answer.stderr);
            assert!(
                answer
                    .stdout
                    .contains(&format!("group 1: default, declared at {place}\n")),
                "{export} {at}: {}",
                answer.stdout
            );
            let answer = both(&service, &["--references", "--at", at, "--json"]);
            let document: Value = serde_json::from_str(&answer.stdout).unwrap();
            assert_eq!(
                document["groups"][0]["declarations"],
                json!([{"name": "default", "location": {
                    "file": "a.ts",
                    "start": {"line": 1, "column": column},
                    "end": {"line": 1, "column": column + 7},
                }}]),
                "{export} {at}: {document}"
            );
        }
    }
}

/// The member searches of `fixtures/types/reference-member-hints`, which
/// `tools/reference-member-hints-oracle.test.mjs` pins to TypeScript 7.0.2.
fn member_hints() -> Service {
    Service::of(Fixture::copy_from_repository(
        "fixtures/types/reference-member-hints",
    ))
}

/// Each member that a name in FILE leaves out is searched at the position that
/// the hint, the first line or the list of an ambiguous name gives it, and that
/// the library names for that (`search`): a member whose selector is a bare
/// name or names a static and an instance member alike, and a parameter
/// property, whose name is its lexical parameter, alone, beside a static member
/// of its name, or in an anonymous class.
#[test]
fn each_member_of_a_name_is_searched_at_its_position() {
    let service = member_hints();
    let found = |narrowed: &str, declared: &str, used: &str| {
        format!(
            "\
1 group, 2 occurrences in 2 files{narrowed}; coverage member, complete
group 1: run, declared at {declared}
{declared} declaration run
{used} use run"
        )
    };
    let named = |file: &str| both(&service, &["--references", "--name", "run", file]);
    let searched = |position: &str, declared: &str, used: &str| {
        let text = format!(
            "tsconfig.json: at {position}: {}",
            found("", declared, used)
        );
        result(
            both(&service, &["--references", "--at", position]),
            0,
            &text,
        );
        text
    };
    // The only symbol of the name.
    result(
        named("anon.ts"),
        0,
        &format!(
            "tsconfig.json: `run` names one member, run at anon.ts:1:24: {}",
            found(
                "; candidates narrowed to anon.ts",
                "anon.ts:1:24",
                "use.ts:4:12"
            )
        ),
    );
    searched("anon.ts:1:24", "anon.ts:1:24", "use.ts:4:12");
    // A static and an instance member are two.
    unselected(
        named("both.ts"),
        "\
tsconfig.json: `run` matches 2 symbols; candidates narrowed to both.ts; select one with --at FILE:LINE:COLUMN
  both.ts:1:28 Both.run
  both.ts:1:43 Both.run",
    );
    searched("both.ts:1:28", "both.ts:1:28", "use.ts:5:6");
    // A parameter has the name, so its property is left out.
    for (file, selector, members, position, declared, used) in [
        (
            "parameter.ts",
            "Parameter.run",
            "1 member",
            "1:38",
            "1:45",
            "use.ts:7:18",
        ),
        (
            "shared.ts",
            "Shared.run",
            "2 members",
            "1:35",
            "1:42",
            "use.ts:10:15",
        ),
        (
            "anonparam.ts",
            "run",
            "1 member",
            "1:36",
            "1:43",
            "use.ts:12:18",
        ),
    ] {
        let suggested = named(file);
        assert_eq!(suggested.code, Some(0), "{file}: {}", suggested.stderr);
        let position = format!("{file}:{position}");
        let first = format!("; {members} named run not searched; candidates narrowed to {file}; ");
        let next = format!(
            "\n  search {selector} with: tsparse --references --project tsconfig.json --at {position}\n"
        );
        for part in [first, next] {
            assert!(
                suggested.stdout.contains(&part),
                "{file}: {}",
                suggested.stdout
            );
        }
        let text = searched(&position, &format!("{file}:{declared}"), used);
        result(follow(&service, hint(&suggested.stdout)), 0, &text);
    }
}

/// The document has the position that searches a member beside the catalog
/// anchor that `--show --at` selects: for a parameter property, its modifier,
/// since its name is its lexical parameter.
#[test]
fn a_document_names_the_position_that_searches_each_member() {
    let service = member_hints();
    let suggested = both(
        &service,
        &["--references", "--name", "run", "./parameter.ts", "--json"],
    );
    assert_eq!(suggested.code, Some(0), "{}", suggested.stderr);
    let document: Value = serde_json::from_str(&suggested.stdout).unwrap();
    assert_eq!(
        document["unsearchedMembers"],
        json!({"count": 1, "selectors": [{
            "file": "parameter.ts",
            "selector": "Parameter.run",
            "anchor": {"file": "parameter.ts", "line": 1, "column": 45},
            "search": {"file": "parameter.ts", "line": 1, "column": 38},
        }]})
    );
    assert_eq!(document.get("selectedMember"), None);
    // In this order, after the anchor.
    let entry = suggested.stdout.split("\"selectors\":[").nth(1).unwrap();
    assert!(
        entry.starts_with(
            "{\"file\":\"parameter.ts\",\"selector\":\"Parameter.run\",\"anchor\":{\"file\":\"parameter.ts\",\"line\":1,\"column\":45},\"search\":{\"file\":\"parameter.ts\",\"line\":1,\"column\":38}}]"
        ),
        "{entry}"
    );
    let method = both(
        &service,
        &["--references", "--name", "run", "anon.ts", "--json"],
    );
    let document: Value = serde_json::from_str(&method.stdout).unwrap();
    assert_eq!(document["unsearchedMembers"]["count"], 0);
    assert_eq!(
        document["selectedMember"],
        json!({
            "file": "anon.ts",
            "selector": "run",
            "anchor": {"file": "anon.ts", "line": 1, "column": 24},
            "search": {"file": "anon.ts", "line": 1, "column": 24},
        })
    );
}

/// The hint repeats the request's filters, so following it answers the
/// same question of the member.
#[test]
fn a_member_hint_keeps_the_filters() {
    let service = Service::new(&[(
        "api.ts",
        "export function run() {}\nexport class Box { run() {} }\n",
    )]);
    let filters = ["--no-tests", "--file", "api.ts"];
    let suggested = both(
        &service,
        &[&["--references", "--name", "run"], &filters[..]].concat(),
    );
    let stdout = suggested.stdout.clone();
    result(
        suggested,
        0,
        "\
tsconfig.json: `run` 1 group, 1 occurrence in 1 file; 1 member named run not searched; filtered by --no-tests (tests and stories), --file api.ts; coverage lexical, complete
  search Box.run with: tsparse --references --project tsconfig.json --at api.ts:2:20 --no-tests --file api.ts
group 1: run, declared at api.ts:1:17
api.ts:1:17 declaration, export run",
    );
    result(
        follow(&service, hint(&stdout)),
        0,
        "\
tsconfig.json: at api.ts:2:20: 1 group, 1 occurrence in 1 file; filtered by --no-tests (tests and stories), --file api.ts; coverage member, complete
group 1: run, declared at api.ts:2:20
api.ts:2:20 declaration run",
    );
}

#[test]
fn a_member_without_a_selector_is_named_by_its_position() {
    let service = Service::new(&[("a.ts", "export const nested = { 'a.b': { run() {} } };\n")]);
    let found = "\
1 group, 1 occurrence in 1 file; coverage member, complete
group 1: run, declared at a.ts:1:34
a.ts:1:34 declaration run";
    result(
        both(&service, &["--references", "--name", "run"]),
        0,
        &format!("tsconfig.json: `run` names one member, at a.ts:1:34: {found}"),
    );
    result(
        both(&service, &["--references", "--at", "a.ts:1:34"]),
        0,
        &format!("tsconfig.json: at a.ts:1:34: {found}"),
    );
}

/// Each row stands on its own: its place, its roles, how an alias spells the
/// symbol, and the symbol, so that a filter of several groups still tells
/// them apart. What the answer leaves out precedes the first row.
#[test]
fn a_row_ends_with_its_symbol_after_all_that_is_left_out() {
    let service = Service::new(&[
        (
            "api.ts",
            "export function run() {}\nexport class Box { run() {} }\n",
        ),
        ("barrel.ts", "export { run as execute } from \"./api\";\n"),
        (
            "use.ts",
            "import { execute as run } from \"./barrel\";\nrun();\nfunction f(run: number) { return run; }\n",
        ),
    ]);
    let answer = both(&service, &["--references", "--name", "run"]);
    result(
        answer,
        0,
        "\
tsconfig.json: `run` 2 groups, 8 occurrences in 3 files; 1 member named run not searched; coverage lexical, complete
  search Box.run with: tsparse --references --project tsconfig.json --at api.ts:2:20
group 1: run, declared at api.ts:1:17
api.ts:1:17 declaration, export run
barrel.ts:1:10 export run
barrel.ts:1:17 export (execute) run
use.ts:1:10 import (execute) run
use.ts:1:21 import run
use.ts:2:1 use run
group 2: run, declared at use.ts:3:12
use.ts:3:12 declaration run
use.ts:3:34 use run",
    );
}

/// A name that holds a line break, which a string or a module may, is
/// written with its escape, as in the rows of an outline.
#[test]
fn a_row_is_one_line_whatever_its_name_holds() {
    let service = Service::new(&[
        (
            "a.d.ts",
            "declare module \"a\\nb\" { export const q: 1; }\n",
        ),
        (
            "b.ts",
            "import * as n from \"a\\nb\";\nn;\nclass C { \"x\\u2028\\ty\"() {} }\n",
        ),
    ]);
    result(
        both(&service, &["--references", "--at", "b.ts:2:1"]),
        0,
        "\
tsconfig.json: at b.ts:2:1: 1 group, 2 occurrences in 1 file; coverage lexical, complete
group 1: a\\u000Ab, declared at a.d.ts:1:16
b.ts:1:13 import (n) a\\u000Ab
b.ts:2:1 use (n) a\\u000Ab",
    );
    result(
        both(&service, &["--references", "--at", "b.ts:3:11"]),
        0,
        "\
tsconfig.json: at b.ts:3:11: 1 group, 1 occurrence in 1 file; coverage member, complete
group 1: x\\u2028\ty, declared at b.ts:3:11
b.ts:3:12 declaration x\\u2028\ty",
    );
    result(
        both(&service, &["--definition", "--at", "b.ts:2:1"]),
        0,
        "\
tsconfig.json: at b.ts:2:1: 1 group, 1 declaration
group 1: a\\u000Ab
a.d.ts:1:16 declaration a\\u000Ab",
    );
}

/// Every reporting filter is stated where the counts it bounds are.
#[test]
fn filters_are_stated_with_the_counts() {
    let service = aliases();
    result(
        both(
            &service,
            &["--references", "--name", "run", "--calls", "--no-tests"],
        ),
        0,
        "\
tsconfig.json: `run` 1 group, 1 occurrence in 1 file; filtered by --calls, --no-tests (tests and stories); coverage lexical, complete
group 1: run, declared at api.ts:2:28
app.ts:3:11 use (start) run",
    );
}

#[test]
fn ambiguous_and_missing_selections_name_the_selection() {
    let service = selections();
    unselected(
        both(&service, &["--references", "--name", "Both.run"]),
        "\
tsconfig.json: `Both.run` matches 2 symbols; select one with --at FILE:LINE:COLUMN
  cases.ts:7:10 Both.run
  cases.ts:8:3 Both.run",
    );
    unselected(
        both(&service, &["--references", "--name", "Both.run", "cases.ts"]),
        "\
tsconfig.json: `Both.run` matches 2 symbols; candidates narrowed to cases.ts; select one with --at FILE:LINE:COLUMN
  cases.ts:7:10 Both.run
  cases.ts:8:3 Both.run",
    );
    unselected(
        both(&service, &["--references", "--name", "Absent.run"]),
        "\
tsconfig.json: no declaration matches `Absent.run`; nothing declares `Absent`
  5 declarations have the name run, among them:
  cases.ts:2:3 Overloaded.run
  cases.ts:7:10 Both.run
  cases.ts:10:38 Parameter.run",
    );
    unselected(
        both(
            &service,
            &["--references", "--name", "Absent.run", "cases.ts"],
        ),
        "\
tsconfig.json: no declaration matches `Absent.run`; candidates narrowed to cases.ts; nothing there declares or imports `Absent`
  5 declarations have the name run, among them:
  cases.ts:2:3 Overloaded.run
  cases.ts:7:10 Both.run
  cases.ts:10:38 Parameter.run",
    );
    // A candidate's location selects it.
    let candidate = both(&service, &["--references", "--at", "cases.ts:8:3"]);
    assert_eq!(candidate.code, Some(0), "{}", candidate.stderr);
    assert!(
        candidate
            .stdout
            .starts_with("tsconfig.json: at cases.ts:8:3: 1 group,"),
        "{}",
        candidate.stdout
    );
}

/// `--pretty` without `--json` keeps the indented document, of a result and
/// of a selection that selected nothing, which `--json` writes compactly.
#[test]
fn pretty_alone_keeps_the_indented_document() {
    let service = selections();
    for (args, code) in [
        (&["--references", "--name", "Overloaded.run"][..], 0),
        (&["--references", "--name", "Both.run"], 1),
        (&["--references", "--name", "Absent.run"], 1),
    ] {
        let pretty = both(&service, &[args, &["--pretty"]].concat());
        let json = both(&service, &[args, &["--json"]].concat());
        assert_eq!(pretty.code, Some(code), "{args:?}");
        assert_eq!(json.code, Some(code), "{args:?}");
        assert_eq!(pretty.stderr, "");
        assert_eq!(json.stderr, "");
        assert_eq!(
            serde_json::from_str::<Value>(&pretty.stdout).unwrap(),
            serde_json::from_str::<Value>(&json.stdout).unwrap(),
            "{args:?}"
        );
        assert_eq!(keys(&pretty.stdout), keys(&json.stdout), "{args:?}");
        assert!(
            pretty
                .stdout
                .starts_with("{\n  \"operation\": \"references\",\n")
        );
        assert_eq!(json.stdout.matches('\n').count(), 1, "{args:?}");
    }
}

/// The keys of a document, in the order it writes them.
fn keys(document: &str) -> Vec<String> {
    struct Keys(Vec<String>);
    impl<'de> serde::Deserialize<'de> for Keys {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct Visitor;
            impl<'de> serde::de::Visitor<'de> for Visitor {
                type Value = Keys;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("an object")
                }
                fn visit_map<A: serde::de::MapAccess<'de>>(
                    self,
                    mut map: A,
                ) -> Result<Keys, A::Error> {
                    let mut keys = Vec::new();
                    while let Some((key, _)) = map.next_entry::<String, serde::de::IgnoredAny>()? {
                        keys.push(key);
                    }
                    Ok(Keys(keys))
                }
            }
            deserializer.deserialize_map(Visitor)
        }
    }
    serde_json::from_str::<Keys>(document).unwrap().0
}

/// A result echoes its selection after `project`, tagged in snake case,
/// with its file named relative to the configuration's directory as every
/// location is, whatever the working directory.
#[test]
fn results_echo_the_selection_after_the_project() {
    let service = aliases();
    let named = both(
        &service,
        &["--references", "--name", "start", "./app.ts", "--json"],
    );
    assert_eq!(named.code, Some(0));
    assert_eq!(
        keys(&named.stdout),
        [
            "operation",
            "outcome",
            "project",
            "selection",
            "groups",
            "filters",
            "coverage",
            "unsearchedMembers"
        ]
    );
    let document: Value = serde_json::from_str(&named.stdout).unwrap();
    assert_eq!(
        document["selection"],
        json!({"name": {"name": "start", "file": "app.ts"}})
    );
    let bare = both(&service, &["--references", "--name", "start", "--json"]);
    let document: Value = serde_json::from_str(&bare.stdout).unwrap();
    assert_eq!(
        document["selection"],
        json!({"name": {"name": "start", "file": null}})
    );
    let at = both(
        &service,
        &["--references", "--at", "3:11", "app.ts", "--json"],
    );
    let document: Value = serde_json::from_str(&at.stdout).unwrap();
    assert_eq!(
        document["selection"],
        json!({"at": {"file": "app.ts", "position": {"line": 3, "column": 11}}})
    );
    // From another directory, the echo is the same.
    let root = &service.fixture.root;
    let elsewhere = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .current_dir(root.parent().unwrap())
        .args(["--references", "--direct", "--json", "--project"])
        .arg(root.join("tsconfig.json"))
        .args(["--name", "start"])
        .arg(root.join("app.ts"))
        .output()
        .unwrap();
    assert_eq!(elsewhere.status.code(), Some(0));
    assert_eq!(String::from_utf8(elsewhere.stdout).unwrap(), named.stdout);
}

/// A selection that selected nothing echoes it in the same form.
#[test]
fn unselected_documents_echo_the_selection_in_snake_case() {
    let service = selections();
    let missing = both(
        &service,
        &[
            "--references",
            "--name",
            "Absent.none",
            "./cases.ts",
            "--json",
        ],
    );
    assert_eq!(missing.code, Some(1));
    let document: Value = serde_json::from_str(&missing.stdout).unwrap();
    assert_eq!(
        document,
        json!({
            "operation": "references",
            "project": service.fixture.root.join("tsconfig.json"),
            "selection": {"name": {"name": "Absent.none", "file": "cases.ts"}},
            "outcome": "not_found",
            "candidates": [],
            "member": {"declaredCount": 0},
        })
    );
    assert_eq!(
        keys(&missing.stdout),
        [
            "operation",
            "project",
            "selection",
            "outcome",
            "candidates",
            "member"
        ]
    );
    let ambiguous = both(&service, &["--references", "--name", "Both.run", "--json"]);
    let document: Value = serde_json::from_str(&ambiguous.stdout).unwrap();
    assert_eq!(
        document["selection"],
        json!({"name": {"name": "Both.run", "file": null}})
    );
    assert_eq!(document["outcome"], "ambiguous");
}
