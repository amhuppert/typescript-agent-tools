//! Which of the places a reference search finds give the selected symbol a value.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use support::Fixture;
use support::service::Service;

fn answer(service: &Service, args: &[&str], code: i32) -> String {
    let output = service.run(&[&["--references", "--writes"], args].concat());
    assert_eq!(output.status.code(), Some(code), "{args:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn places(service: &Service, selector: &str, expected: &[&str]) {
    let text = answer(service, &[selector, "--json"], 0);
    let result: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        result["filters"],
        json!({"calls":false,"writes":true,"excludeTests":false})
    );
    let occurrences = result["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|group| group["occurrences"].as_array().unwrap().iter());
    let found: Vec<_> = occurrences
        .map(|occurrence| {
            let at = &occurrence["location"];
            format!(
                "{}:{}:{}",
                at["file"].as_str().unwrap(),
                at["start"]["line"],
                at["start"]["column"]
            )
        })
        .collect();
    assert_eq!(found, expected, "{selector}: {text}");
}

#[test]
fn assignment_targets_include_updates_deletion_and_destructuring_but_never_the_receiver() {
    let service = Service::new(&[(
        "a.ts",
        r#"interface Job { state?: number }
function change(x: Job, other: Job, n: number) {
    x.state = n;
    x.state += n;
    x.state ??= n;
    x.state++;
    --x.state;
    delete x.state;
    x["state"] = n;
    ({ state: x.state } = other);
    [x.state, n] = [n, n];
    x.state;
    x["state"];
    other.state = x.state;
    n = x.state;
    n++;
    n += n;
}
"#,
    )]);
    places(
        &service,
        "Job.state",
        &[
            "a.ts:3:7",
            "a.ts:4:7",
            "a.ts:5:7",
            "a.ts:6:7",
            "a.ts:7:9",
            "a.ts:8:14",
            "a.ts:9:8",
            "a.ts:10:17",
            "a.ts:11:8",
            "a.ts:14:11",
        ],
    );
    places(
        &service,
        "n",
        &[
            "a.ts:2:37",
            "a.ts:11:15",
            "a.ts:15:5",
            "a.ts:16:5",
            "a.ts:17:5",
        ],
    );
    places(&service, "x", &["a.ts:2:17"]);
    let output = service.both(&[
        "--references",
        "--writes",
        "--file",
        "a.ts",
        "--at",
        "a.ts:2:37",
    ]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "\
tsconfig.json: at a.ts:2:37: 1 group, 5 occurrences in 1 file; filtered by --writes, --file a.ts; coverage lexical, complete
group 1: n, declared at a.ts:2:37
a.ts:2:37 declaration n
a.ts:11:15 use n
a.ts:15:5 use n
a.ts:16:5 use n
a.ts:17:5 use n
");
}

#[test]
fn the_same_token_writes_only_one_side_of_a_shorthand_or_pattern() {
    let service = Service::new(&[(
        "a.ts",
        "interface Job { state: number; run(): void }
function update(job: Job) {
    let { state } = job;
    const next: Job = { state, run() {} };
    ({ state } = job);
    const { state: value } = job;
    const last: Job = { state: value, run: next.run };
    return { ...job };
}
",
    )]);
    places(&service, "Job.state", &["a.ts:4:25", "a.ts:7:25"]);
    places(&service, "Job.run", &["a.ts:4:32", "a.ts:7:39"]);
    places(&service, "state", &["a.ts:3:11", "a.ts:5:8"]);
    places(&service, "value", &["a.ts:6:20"]);
    let summary = answer(&service, &["--summary", "Job.state"], 0);
    assert!(
        summary.ends_with("Job.state  2 writes: 2 own\n"),
        "{summary}"
    );
    let ordinary = service.run(&["--references", "--summary", "Job.state"]);
    let text = String::from_utf8(ordinary.stdout).unwrap();
    assert!(
        text.ends_with("Job.state  3 uses: 3 own; 2 literals\n"),
        "{text}"
    );
}

#[test]
fn a_value_at_the_declaration_counts_but_imports_exports_types_and_empty_declarations_do_not() {
    let service = Service::new(&[
        (
            "a.ts",
            "export let ready = 1;
let later: number;
export { ready as alias };
export class Box {
    size = 1;
    empty: number;
    constructor(public label: string) {}
    read() { return this.label; }
}
type Shape = { key: string };
enum Mode { On }
function work(arg: number): void;
function work(arg: number) { try { work(arg); } catch (err) { err; } }
",
        ),
        (
            "b.ts",
            "import { ready as live } from './a'; export { live }; live;",
        ),
        ("c.ts", "export { ready } from './a';"),
        ("types.d.ts", "declare class Ambient {}"),
    ]);
    for (name, at) in [
        ("ready", "a.ts:1:12"),
        ("Box", "a.ts:4:14"),
        ("Box.size", "a.ts:5:5"),
        ("Box.label", "a.ts:7:24"),
        ("Box.read", "a.ts:8:5"),
        ("Mode", "a.ts:11:6"),
        ("Mode.On", "a.ts:11:13"),
        ("work", "a.ts:13:10"),
        ("err", "a.ts:13:56"),
    ] {
        places(&service, name, &[at]);
    }
    for name in ["later", "Box.empty", "Shape", "Shape.key", "Ambient"] {
        places(&service, name, &[]);
    }
}

/// No search types the props of a tag. The filter must not hide that an
/// attribute may set the member.
#[test]
fn a_jsx_attribute_stays_the_gap_that_it_is_without_the_filter() {
    let service = Service::of(Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true,"jsx":"preserve"}}"#,
        ),
        (
            "a.tsx",
            "export interface Props { title: string }
export function Panel(props: Props) { return props.title; }
const data: Props = { title: 'new' };
const view = <Panel title={data.title} />;
",
        ),
    ]));
    let search = |filter: &[&str]| {
        let output = service.run(&[&["--references", "Props.title", "--json"], filter].concat());
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let mut result: Value = serde_json::from_slice(&output.stdout).unwrap();
        let lines: Vec<_> = result["groups"][0]["occurrences"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["location"]["start"]["line"].as_u64().unwrap())
            .collect();
        (lines, result["coverage"].take())
    };
    let (all, coverage) = search(&[]);
    assert_eq!(all, [1, 2, 3, 4]);
    assert_eq!(coverage["gaps"][0]["reason"], "jsx_typing_required");
    assert_eq!(search(&["--writes"]), (vec![3], coverage));
}

#[test]
fn literal_keys_count_in_their_files_with_the_other_writes() {
    let service = Service::new(&[
        (
            "a.ts",
            "export interface Props { title: string; idle?: number }
export function reset(p: Props) { p.title = ''; }
",
        ),
        (
            "b.ts",
            "import { Props } from './a';
const data: Props = { title: 'new' };
",
        ),
    ]);
    let args = ["--summary", "Props.title", "Props.idle"];
    let text = answer(&service, &args, 0);
    assert_eq!(
        text,
        "tsconfig.json: 2 symbols: 1 without writes; filtered by --writes; coverage member, complete\na.ts:1:26 Props.title  2 writes: 1 own, 1 production\na.ts:1:41 Props.idle  no writes\n"
    );
    let lines = answer(&service, &[&args[..], &["--jsonl"]].concat(), 0);
    let rows: Vec<Value> = lines
        .lines()
        .map(|row| serde_json::from_str(row).unwrap())
        .collect();
    assert_eq!(rows[0]["outcome"], "used");
    assert_eq!(rows[0]["own"], 1);
    assert_eq!(rows[0]["production"], 1);
    for key in ["imports", "reExports", "literals"] {
        assert_eq!(rows[0].get(key), Some(&Value::Null));
    }
    assert_eq!(rows[1]["outcome"], "no_writes");
    let scoped = answer(
        &service,
        &["--summary", "--jsonl", "--no-tests", "Props.idle"],
        0,
    );
    assert_eq!(
        serde_json::from_str::<Value>(&scoped).unwrap()["outcome"],
        "no_writes_in_scope"
    );
}

#[test]
fn a_gap_stays_partial_and_the_command_to_search_a_member_repeats_the_filters() {
    let service = Service::new(&[
        (
            "a.ts",
            "export let state: number; export interface Job { state: number }",
        ),
        ("b.ts", "import { missing } from './missing'; missing();"),
    ]);
    let text = answer(&service, &["state", "--no-tests"], 1);
    assert!(
        text.contains(
            "filtered by --writes, --no-tests (tests and stories); coverage lexical, partial"
        ),
        "{text}"
    );
    assert!(
        text.contains(r#"gap: cannot resolve "./missing" (b.ts:1:25)"#),
        "{text}"
    );
    let retry = text
        .lines()
        .find_map(|line| line.split_once("with: tsparse "))
        .unwrap()
        .1;
    assert_eq!(
        retry,
        "--references --project tsconfig.json --at a.ts:1:50 --writes --no-tests"
    );
    let retried = service
        .command()
        .args(retry.split_whitespace())
        .output()
        .unwrap();
    assert_eq!(retried.status.code(), Some(1));
    assert!(
        String::from_utf8(retried.stdout)
            .unwrap()
            .contains("group 1: state, declared at a.ts:1:50")
    );
    let output = service.run(&["--references", "--writes", "--summary", "--jsonl", "state"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["outcome"],
        "no_writes_found"
    );
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("gap: cannot resolve")
    );
}

#[test]
fn a_pattern_that_reads_a_module_object_writes_the_variable_only() {
    let service = Service::new(&[
        ("a.ts", "export const live = 1;"),
        (
            "b.ts",
            "async function read() { const { live } = await import('./a'); return live; }",
        ),
    ]);
    places(&service, "a.ts:live", &["a.ts:1:14"]);
    places(&service, "b.ts:live", &["b.ts:1:33"]);
}

#[test]
fn calls_and_writes_are_mutually_exclusive() {
    let service = Service::new(&[]);
    let output = service.run(&["--references", "--calls", "--writes", "state"]);
    assert_eq!(output.status.code(), Some(2));
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(
        message.contains("give only one of --calls and --writes"),
        "{message}"
    );
}
