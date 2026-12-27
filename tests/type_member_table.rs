//! `--type --expand`: the members of a type, one row each
//! (`docs/agent-reading-design.md`, "The member table"). Every answer is asked
//! through the project's service and loaded directly, which must agree byte
//! for byte.
//!
//! The members, their order and their types are what TypeScript 7.0.2 gives
//! these types: `getPropertiesOfType`, and the types that its hover prints.
#![cfg(unix)]
mod support;

use serde_json::Value;
use std::path::Path;
use std::process::Command;
use support::Fixture;
use support::service::Service;

const STRICT: &str = r#"{"compilerOptions":{"strict":true,"target":"es2022","module":"esnext","moduleResolution":"bundler","lib":["es2022"],"types":[]},"include":["src"]}"#;

const SCHEMA: &str = "\
type Kind<T> = { readonly out: T };
type Infer<S> = S extends { fields: infer F } ? { [K in keyof F]: F[K] extends Kind<infer T> ? T : never } : never;
declare const text: Kind<string>; declare const num: Kind<number>;
declare function object<F extends Record<string, Kind<unknown>>>(fields: F): { fields: F };
export const conversationSchema = object({ id: text, promptCount: num });
export type Conversation = Infer<typeof conversationSchema>;
";

const MODEL: &str = "\
export interface Base { id: string; readonly tag?: number }
export interface Shape extends Base {
  \"a-b\": string;
  run(x: number): void;
  run(x: string): string;
  cb: (x: number) => string;
  (x: number): string;
  new (y: string): Base;
  [key: `k${string}`]: unknown;
}
export class Box<T> {
  static count = 1;
  #secret = 2;
  private hidden = \"x\";
  protected prot = 1;
  readonly ro: T;
  constructor(public param: string, value: T) { this.ro = value; }
  get size(): number { return this.#secret; }
  set both(value: string) {}
  get both(): string { return \"\"; }
  set only(value: number) {}
  static make(): number { return 1; }
}
export enum Color { Red, Green = \"g\" }
export type Rec = { next: Rec | null; items: Rec[] };
export type Picked = Pick<Shape, \"id\" | \"run\">;
export type Part = Partial<Base>;
export type Sides = Record<\"left\" | \"right\", number>;
export type Both = Base & { extra: string };
export const launch = () => 1;
export const api = { launch, stop() { return 1; }, \"x-y\": 2, [\"comp\"]: 3 };
export type Lines = { text: \"a\\nb\\\"c\"; two: string };
";

const UNIONS: &str = "\
export interface Base { id: string }
export type Event = { kind: \"a\"; r: number } | { kind: \"b\"; w: number } | Base | string | null | undefined;
export type Maybe = Base | null;
export function f(event: Event, maybe: Maybe) {
  if (event && typeof event === \"object\" && \"r\" in event) event;
  return maybe;
}
";

const PLAIN: &str = "\
export type Text = string;
export type Name = \"a\" | \"b\";
export type Fn = (x: number) => string;
export type Any = any;
export type Never = never;
export type Unknown = unknown;
export const list = [1];
export const pair: [first: string, second?: number] = [\"x\"];
export function over(a: string): string;
export function over(a: number): number;
export function over(a: unknown): unknown { return a; }
export interface Call { (x: number): string }
export function of<T extends { inner: number }>(value: T) { return value; }
";

struct Answer {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Answer {
    fn of(output: std::process::Output) -> Self {
        Self {
            code: output.status.code().unwrap(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }
}

fn project() -> Service {
    Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/schema.ts", SCHEMA),
        ("src/model.ts", MODEL),
        ("src/unions.ts", UNIONS),
        ("src/plain.ts", PLAIN),
    ]))
}

fn ask(service: &Service, args: &[&str]) -> Answer {
    Answer::of(service.both(&[&["--type", "--expand"], args].concat()))
}

/// The table of a type that is shown whole. Nothing is said of it but what
/// selects a shorthand property.
fn table(service: &Service, args: &[&str]) -> String {
    let answer = ask(service, args);
    let mut notices = answer.stderr.lines();
    assert!(
        notices.all(|notice| notice.contains(" a shorthand property ")),
        "{args:?}: {}",
        answer.stderr
    );
    assert_eq!(answer.code, 0, "{args:?}: {}", answer.stdout);
    answer.stdout
}

/// `command` as a shell reads it, from `directory`.
fn shell(service: &Service, directory: &Path, command: &str) -> Answer {
    let binary = Path::new(env!("CARGO_BIN_EXE_tsparse"));
    let path = format!(
        "{}:{}",
        binary.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new("sh")
        .args(["-c", command])
        .current_dir(directory)
        .env("PATH", path)
        .env("TSPARSE_SERVICE_DIR", &service.runtime)
        .env("TSPARSE_SERVICE_IDLE_SECS", support::service::IDLE_SECS)
        .output()
        .unwrap();
    Answer::of(output)
}

#[test]
fn a_row_has_the_position_the_kind_the_name_and_the_type_of_a_member() {
    let service = project();
    assert_eq!(
        table(&service, &["src/schema.ts:Conversation"]),
        "\
src/schema.ts:6:13 type Conversation: { id: string; promptCount: number; }
src/schema.ts:5:44 property id: string
src/schema.ts:5:54 property promptCount: number
"
    );
    // By a name in any file, by a position of the declaration, and of a use.
    for asked in [
        &["--name", "Conversation"][..],
        &["--at", "src/schema.ts:6:13"],
    ] {
        assert_eq!(
            table(&service, asked),
            table(&service, &["src/schema.ts:Conversation"])
        );
    }
}

#[test]
fn an_interface_a_class_an_enum_and_an_object_have_a_row_for_each_member() {
    let service = project();
    for (name, expected) in [
        // Signatures come first, as TypeScript prints a type.
        (
            "src/model.ts:Shape",
            "\
src/model.ts:2:18 interface Shape: Shape
src/model.ts:7:3 call (x: number): string
src/model.ts:8:3 construct (y: string): Base
src/model.ts:9:3 index [key: `k${string}`]: unknown
src/model.ts:3:3 property \"a-b\": string
src/model.ts:4:3 method run: { (x: number): void; (x: string): string; }
src/model.ts:6:3 property cb: (x: number) => string
src/model.ts:1:25 property id: string
src/model.ts:1:46 property readonly tag?: number | undefined
",
        ),
        // The side of its instances.
        (
            "src/model.ts:Box",
            "\
src/model.ts:11:14 class Box: Box<T>
src/model.ts:13:3 property #secret: number
src/model.ts:14:11 property private hidden: string
src/model.ts:15:13 property protected prot: number
src/model.ts:16:12 property readonly ro: T
src/model.ts:17:15 property param: string
src/model.ts:18:7 getter readonly size: number
src/model.ts:20:7 getter both: string
src/model.ts:21:7 setter only: number
",
        ),
        (
            "src/model.ts:Color",
            "\
src/model.ts:24:13 enum Color: Color
src/model.ts:24:21 enum_member Red: Color.Red
src/model.ts:24:26 enum_member Green: Color.Green
",
        ),
        (
            "src/model.ts:api",
            "\
src/model.ts:31:14 variable api: { launch: () => number; stop(): number; \"x-y\": number; comp: number; }
src/model.ts:31:22 property launch: () => number
src/model.ts:31:30 method stop: () => number
src/model.ts:31:52 property \"x-y\": number
src/model.ts:31:62 property comp: number
",
        ),
        (
            "src/plain.ts:Call",
            "\
src/plain.ts:12:18 interface Call: Call
src/plain.ts:12:25 call (x: number): string
",
        ),
    ] {
        assert_eq!(table(&service, &[name]), expected, "{name}");
    }
}

#[test]
fn a_computed_type_has_the_members_that_typescript_gives_it() {
    let service = project();
    for (name, expected) in [
        (
            "src/model.ts:Rec",
            "\
src/model.ts:25:13 type Rec: { next: Rec | null; items: Rec[]; }
src/model.ts:25:21 property next: Rec | null
src/model.ts:25:39 property items: Rec[]
",
        ),
        (
            "src/model.ts:Picked",
            "\
src/model.ts:26:13 type Picked: { id: string; run: { (x: number): void; (x: string): string; }; }
src/model.ts:1:25 property id: string
src/model.ts:4:3 method run: { (x: number): void; (x: string): string; }
",
        ),
        (
            "src/model.ts:Part",
            "\
src/model.ts:27:13 type Part: { id?: string | undefined; readonly tag?: number | undefined; }
src/model.ts:1:25 property id?: string | undefined
src/model.ts:1:46 property readonly tag?: number | undefined
",
        ),
        // No declaration has them.
        (
            "src/model.ts:Sides",
            "\
src/model.ts:28:13 type Sides: { left: number; right: number; }
- property left: number
- property right: number
",
        ),
        (
            "src/model.ts:Both",
            "\
src/model.ts:29:13 type Both: Base & { extra: string; }
src/model.ts:1:25 property id: string
src/model.ts:1:46 property readonly tag?: number | undefined
src/model.ts:29:29 property extra: string
",
        ),
        // On one line, whatever it holds.
        (
            "src/model.ts:Lines",
            "\
src/model.ts:32:13 type Lines: { text: \"a\\nb\\\"c\"; two: string; }
src/model.ts:32:23 property text: \"a\\nb\\\"c\"
src/model.ts:32:40 property two: string
",
        ),
    ] {
        assert_eq!(table(&service, &[name]), expected, "{name}");
    }
}

#[test]
fn a_union_has_a_heading_for_each_alternative() {
    let service = project();
    let members = "\
src/unions.ts:2:23 property kind: \"a\"
src/unions.ts:2:34 property r: number
";
    assert_eq!(
        table(&service, &["src/unions.ts:Event"]),
        format!(
            "\
src/unions.ts:2:13 type Event: string | Base | {{ kind: \"a\"; r: number; }} | {{ kind: \"b\"; w: number; }} | null | undefined
- alternative string
src/unions.ts:1:18 alternative Base
src/unions.ts:1:25 property id: string
- alternative {{ kind: \"a\"; r: number; }}
{members}- alternative {{ kind: \"b\"; w: number; }}
src/unions.ts:2:50 property kind: \"b\"
src/unions.ts:2:61 property w: number
"
        )
    );
    // One alternative besides null is no choice; the first line has the null
    // that a name hides.
    let row = "src/unions.ts:1:25 property id: string\n";
    assert_eq!(
        table(&service, &["src/unions.ts:Maybe"]),
        format!("src/unions.ts:3:13 type Maybe: Base | null\n{row}")
    );
    assert_eq!(
        table(&service, &["--at", "src/unions.ts:6:10"]),
        format!("src/unions.ts:6:10 expression maybe: Maybe | null\n{row}")
    );
    // A use is narrowed.
    assert_eq!(
        table(&service, &["--at", "src/unions.ts:5:59"]),
        format!("src/unions.ts:5:59 expression event: {{ kind: \"a\"; r: number; }}\n{members}")
    );
    // A member that some alternatives have.
    assert_eq!(
        table(&service, &["src/unions.ts:Event.r"]),
        "src/unions.ts:2:34 property r: number — `Event.r` in 1 of 4 alternatives\n"
    );
}

#[test]
fn a_type_without_members_of_its_own_is_its_first_line() {
    let service = project();
    for (name, line) in [
        ("Text", "src/plain.ts:1:13 type Text: string"),
        ("Name", "src/plain.ts:2:13 type Name: \"a\" | \"b\""),
        ("Fn", "src/plain.ts:3:13 type Fn: (x: number) => string"),
        ("Any", "src/plain.ts:4:13 type Any: any"),
        ("Never", "src/plain.ts:5:13 type Never: never"),
        ("Unknown", "src/plain.ts:6:13 type Unknown: unknown"),
        ("list", "src/plain.ts:7:14 variable list: number[]"),
        (
            "pair",
            "src/plain.ts:8:14 variable pair: [first: string, second?: number | undefined]",
        ),
        (
            "over",
            "src/plain.ts:9:17 function over: { (a: string): string; (a: number): number; }",
        ),
    ] {
        let name = format!("src/plain.ts:{name}");
        assert_eq!(table(&service, &[&name]), format!("{line}\n"), "{name}");
    }
    // A type parameter has the members of its constraint.
    assert_eq!(
        table(&service, &["--at", "src/plain.ts:13:68"]),
        "\
src/plain.ts:13:68 expression value: T
src/plain.ts:13:32 property inner: number
"
    );
}

/// The class itself, by a use of its value: not what every function has.
#[test]
fn the_value_of_a_class_has_its_static_members() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export class Box<T> { static count = 1; own?: T; static make(): number { return 1; } }\nBox;\n",
        ),
    ]));
    let answer = table(&service, &["--at", "src/a.ts:2:1"]);
    assert_eq!(
        answer,
        "\
src/a.ts:2:1 expression Box: typeof Box
- construct <T>(): Box<T>
src/a.ts:1:30 property count: number
src/a.ts:1:57 method make: () => number
- property prototype: Box<any>
"
    );
}

/// `FILE:LINE:COLUMN`, the kind, and the name of each row that has a place.
fn placed(table: &str) -> Vec<(&str, &str, &str)> {
    table
        .lines()
        .skip(1)
        .filter(|row| !row.starts_with("- "))
        .map(|row| {
            let mut words = row.splitn(3, ' ');
            let place = words.next().unwrap();
            let kind = words.next().unwrap();
            let rest = words.next().unwrap();
            let name = rest.split(": ").next().unwrap();
            let name = name.rsplit(' ').next().unwrap();
            (place, kind, name.trim_end_matches('?').trim_matches('"'))
        })
        .collect()
}

#[test]
fn the_position_of_a_row_selects_its_member() {
    let service = project();
    let mut asked = 0;
    for name in [
        "src/schema.ts:Conversation",
        "src/model.ts:Shape",
        "src/model.ts:Box",
        "src/model.ts:Color",
        "src/model.ts:api",
        "src/model.ts:Picked",
        "src/model.ts:Part",
        "src/unions.ts:Event",
    ] {
        let table = table(&service, &[name]);
        for (place, kind, member) in placed(&table) {
            // A signature has no name to search, and the position of a
            // shorthand property is a use of its value.
            if matches!(kind, "call" | "construct" | "index") || member == "launch" {
                continue;
            }
            let found = Answer::of(service.both(&["--references", "--at", place]));
            assert_eq!(found.code, 0, "{place}: {}", found.stderr);
            // The name of a parameter property selects the parameter, and its
            // modifier the member.
            let declared = match member {
                "param" => "src/model.ts:17:22",
                _ => place,
            };
            // The row of an alternative has the position of its type's name.
            let coverage = match kind {
                "alternative" => "lexical",
                _ => "member",
            };
            // An overloaded method and a pair of accessors have several.
            let group = format!("group 1: {member}, declared at ");
            let is_it = |line: &str| {
                let places = line.strip_prefix(&group);
                places.is_some_and(|places| places.split(", ").any(|at| at == declared))
            };
            assert!(
                found.stdout.lines().any(is_it),
                "{group}{declared}: {}",
                found.stdout
            );
            assert!(
                found
                    .stdout
                    .contains(&format!("; coverage {coverage}, complete\n")),
                "{place}: {}",
                found.stdout
            );
            let typed = Answer::of(service.both(&["--type", "--at", place]));
            assert_eq!(typed.code, 0, "{place}: {}", typed.stderr);
            asked += 1;
        }
    }
    assert_eq!(asked, 30);
}

#[test]
fn the_rows_show_their_declarations() {
    let service = project();
    let root = &service.fixture.root;
    let command = |name: &str, more: &str| {
        let ask = format!("tsparse --type --expand --project tsconfig.json {name} {more}");
        shell(&service, root, &format!("{ask} | tsparse --show -"))
    };
    let shown = command("src/model.ts:Shape", "");
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    for declaration in [
        "(x: number): string;",
        "new (y: string): Base;",
        "[key: `k${string}`]: unknown;",
        "\"a-b\": string;",
        "run(x: number): void;",
        "cb: (x: number) => string;",
        "id: string;",
        "readonly tag?: number",
    ] {
        assert!(shown.stdout.contains(declaration), "{}", shown.stdout);
    }
    // The first line of a use names no declaration, nor does a row without a
    // place, or a heading.
    let shown = command("--at src/unions.ts:5:59", "");
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("kind: \"a\""), "{}", shown.stdout);
    assert!(!shown.stdout.contains("typeof event"), "{}", shown.stdout);
    let shown = command("src/model.ts:Sides", "");
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(shown.stdout.contains("type Sides ="), "{}", shown.stdout);
    // The notices of a cut are no rows.
    let shown = command("src/model.ts:Shape", "--limit 4 2>&1");
    assert_eq!(shown.code, 0, "{}", shown.stderr);
    assert!(
        shown.stdout.contains("\"a-b\": string;"),
        "{}",
        shown.stdout
    );
}

#[test]
fn a_member_whose_type_cannot_be_established_keeps_its_row() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export interface Row { good: string; bad: Missing; last: number }
export type Alias = { bad: Missing; last: number };
",
        ),
    ]));
    let answer = ask(&service, &["src/a.ts:Row"]);
    assert_eq!(answer.code, 1, "{}", answer.stderr);
    let rows: Vec<&str> = answer.stdout.lines().collect();
    assert_eq!(
        rows,
        [
            "src/a.ts:1:18 interface Row: Row",
            "src/a.ts:1:24 property good: string",
            "src/a.ts:1:38 property bad: not established: cannot find `Missing` (src/a.ts:1:43)",
            "src/a.ts:1:52 property last: number",
        ]
    );
    assert_eq!(
        answer.stderr,
        "tsconfig.json: partial: src/a.ts:1:18: 1 of 3 rows without an established type\n"
    );
    // A type that is spelled with it has its rows too.
    let answer = ask(&service, &["src/a.ts:Alias"]);
    assert_eq!(answer.code, 1, "{}", answer.stderr);
    let rows: Vec<&str> = answer.stdout.lines().collect();
    assert!(
        rows[0].starts_with("src/a.ts:2:13 type Alias: not established: "),
        "{}",
        rows[0]
    );
    assert_eq!(rows[2], "src/a.ts:2:37 property last: number");
}

/// The name of a shorthand property is a use of its value, so that no position
/// on it selects the member (K8 in `docs/references.md`).
#[test]
fn a_shorthand_property_says_what_selects_it() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "const launch = 1;
const stop = 2;
export const api = { launch, stop, own: 3 };
export type Api = typeof api;
export function use(x: typeof api) { return x.launch; }
export function make() { return { launch }; }
export type Made = ReturnType<typeof make>;
",
        ),
    ]));
    let answer = ask(&service, &["src/a.ts:Api"]);
    assert_eq!(answer.code, 0, "{}", answer.stderr);
    assert!(
        answer
            .stdout
            .contains("\nsrc/a.ts:3:22 property launch: number\n"),
        "{}",
        answer.stdout
    );
    let command = "tsparse --references --project tsconfig.json src/a.ts:api.launch";
    assert_eq!(
        answer.stderr,
        format!(
            "tsconfig.json: src/a.ts:4:13: the positions of 2 shorthand properties select their \
             values; search api.launch with: {command}\n"
        )
    );
    let searched = shell(&service, &service.fixture.root, command);
    assert_eq!(searched.code, 0, "{}", searched.stderr);
    assert!(
        searched.stdout.contains("src/a.ts:5:47 use launch"),
        "{}",
        searched.stdout
    );
    // An object without a name has none that selects its members.
    let answer = ask(&service, &["src/a.ts:Made"]);
    assert_eq!(answer.code, 0, "{}", answer.stderr);
    assert_eq!(
        answer.stderr,
        "tsconfig.json: src/a.ts:7:13: the position of a shorthand property selects its value; \
         a position on a use of it, such as x.launch, searches it\n"
    );
    // Rows that are not shown are not told of, and a notice is no row.
    assert_eq!(
        ask(&service, &["src/a.ts:Api", "--limit", "1"])
            .stderr
            .lines()
            .count(),
        2
    );
    let shown = shell(
        &service,
        &service.fixture.root,
        "tsparse --type --expand --project tsconfig.json src/a.ts:Api 2>&1 | tsparse --show -",
    );
    assert_eq!(shown.code, 0, "{}{}", shown.stdout, shown.stderr);
    assert!(
        shown.stderr.starts_with("-: 1 of 5 lines names nothing"),
        "{}",
        shown.stderr
    );
}

/// TypeScript gives a function the members that assignments to its name
/// declare, which this checker does not have (`bindExpandoPropertyAssignment`).
#[test]
fn a_member_that_an_assignment_to_a_function_declares_has_a_row() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export function Chip(x: number): string { return \"\"; }
Chip.displayName = \"Chip\";
Chip[\"a-b\"] = 1;
export const Tag = (x: number) => x;
Tag.displayName = \"Tag\";
export const Plain = (x: number) => x;
export function inner() { const Chip = { displayName: \"\" }; Chip.displayName = \"b\"; }
export type OfChip = typeof Chip;
",
        ),
    ]));
    let lacks = "not established: a member that an assignment to a function declares is not \
                 supported";
    let partial = |at: &str, count: &str| {
        format!("tsconfig.json: partial: {at}: {count} rows without an established type\n")
    };
    let answer = ask(&service, &["--at", "src/a.ts:1:17"]);
    assert_eq!(answer.code, 1, "{}", answer.stdout);
    assert_eq!(
        answer.stdout,
        format!(
            "src/a.ts:1:17 function Chip: (x: number) => string\n\
             src/a.ts:2:6 property displayName: {lacks} (src/a.ts:2:6)\n\
             src/a.ts:3:6 property \"a-b\": {lacks} (src/a.ts:3:6)\n"
        )
    );
    assert_eq!(answer.stderr, partial("src/a.ts:1:17", "2 of 2"));
    let answer = ask(&service, &["src/a.ts:Tag"]);
    assert_eq!(answer.code, 1, "{}", answer.stdout);
    assert_eq!(
        answer.stdout,
        format!(
            "src/a.ts:4:14 variable Tag: (x: number) => number\n\
             src/a.ts:5:5 property displayName: {lacks} (src/a.ts:5:5)\n"
        )
    );
    // By a type that is that of the function.
    let answer = ask(&service, &["src/a.ts:OfChip"]);
    assert_eq!(answer.code, 1, "{}", answer.stdout);
    assert_eq!(answer.stdout.lines().count(), 3, "{}", answer.stdout);
    assert_eq!(
        table(&service, &["src/a.ts:Plain"]),
        "src/a.ts:6:14 variable Plain: (x: number) => number\n"
    );
    assert_eq!(table(&service, &["src/a.ts:inner"]).lines().count(), 1);
}

#[test]
fn a_long_table_and_a_long_type_are_cut_and_say_so() {
    let members: String = (0..230).map(|at| format!("  m{at}: number;\n")).collect();
    let long = "x".repeat(300);
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            &format!(
                "export interface Many {{\n{members}}}\nexport interface Long {{ a: \"{long}\"; b: 1 }}\n"
            ),
        ),
    ]));
    let command = "tsparse --type --expand src/a.ts:Many --project tsconfig.json";
    let answer = ask(&service, &["src/a.ts:Many"]);
    assert_eq!(answer.code, 0);
    assert_eq!(answer.stdout.lines().count(), 201);
    assert!(answer.stdout.ends_with("property m199: number\n"));
    let served = Answer::of(service.run(&["--type", "--expand", "src/a.ts:Many"]));
    assert_eq!(
        served.stderr,
        format!(
            "src/a.ts:1:18: 230 members, the first 200 shown; see all with: {command} --limit all\n"
        )
    );
    let all = shell(
        &service,
        &service.fixture.root,
        &format!("{command} --limit all"),
    );
    assert_eq!(all.stdout.lines().count(), 231);
    assert_eq!(all.stderr, "");
    let two = ask(&service, &["src/a.ts:Many", "--limit", "2"]);
    assert_eq!(two.stdout.lines().count(), 3);
    assert!(two.stderr.contains("230 members, the first 2 shown"));

    let answer = Answer::of(service.run(&["--type", "--expand", "src/a.ts:Long"]));
    assert_eq!(answer.code, 0);
    let row = answer.stdout.lines().nth(1).unwrap();
    assert_eq!(
        row,
        format!("src/a.ts:233:25 property a: \"{}…", &long[..199])
    );
    assert_eq!(
        answer.stderr,
        "src/a.ts:233:18: 2 members, the first 200 characters of each shown; see all with: tsparse --type --expand src/a.ts:Long --project tsconfig.json --limit all\n"
    );
    let all = ask(&service, &["src/a.ts:Long", "--limit", "all"]);
    assert_eq!(all.stderr, "");
    assert!(all.stdout.contains(&format!("property a: \"{long}\"\n")));
    // A file takes it whole.
    let file = service.fixture.path("table.txt");
    let written = service.run(&[
        "--type",
        "--expand",
        "src/a.ts:Many",
        "-o",
        file.to_str().unwrap(),
    ]);
    assert!(
        written.status.success() && written.stderr.is_empty(),
        "{written:?}"
    );
    let written = std::fs::read_to_string(file).unwrap();
    assert_eq!(written.lines().count(), 231);
}

#[test]
fn a_member_of_a_library_has_a_row_without_a_position() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export interface Late extends Error { own: 1 }\nexport type Marked = string & { mark: 1 };\n",
        ),
    ]));
    assert_eq!(
        table(&service, &["src/a.ts:Late"]),
        "\
src/a.ts:1:18 interface Late: Late
src/a.ts:1:39 property own: 1
- property name: string
- property message: string
- property stack?: string | undefined
- property cause?: unknown
"
    );
    // The members of a string are not those of its brand.
    assert_eq!(
        table(&service, &["src/a.ts:Marked"]),
        "\
src/a.ts:2:13 type Marked: string & { mark: 1; }
src/a.ts:2:33 property mark: 1
"
    );
}

const KIT: &[(&str, &str)] = &[
    (
        "node_modules/kit/package.json",
        r#"{"name":"kit","types":"index.d.ts"}"#,
    ),
    (
        "node_modules/kit/index.d.ts",
        "\
export interface Attrs { (event: 1): 2; lang: string; id: string; [data: `data-${string}`]: 1 }
export declare function run(size: number): string;
export declare const state: { on: boolean };
export { state as \"odd-name\" };
",
    ),
];

/// A project's own members come before those of its libraries, in each
/// alternative of a union, and both in TypeScript's order: a list that is cut
/// keeps the project's. A key that nothing declares is the project's.
#[test]
fn the_members_of_a_library_follow_the_others() {
    let many: String = (0..250).map(|at| format!("  on{at}: 1;\n")).collect();
    let many = format!("export interface Many {{\n{many}}}\n");
    let service = Service::of(Fixture::new(
        &[
            KIT,
            &[
                ("node_modules/kit/many.d.ts", &many),
                ("tsconfig.json", STRICT),
                (
                    "src/a.ts",
                    "\
import type { Attrs } from \"kit\";
import type { Many } from \"kit/many\";
export type Props = Attrs & { (own: 3): 4; id: string; size: 1 } & Record<\"left\" | \"right\", 5>;
export type Either = (Attrs & { kind: \"a\" }) | { kind: \"b\"; lang: 1 } | (Attrs & { kind: \"c\" });
export type TabsProps = Many & { layoutClassName: string } | { other: 1 };
",
                ),
            ],
        ]
        .concat(),
    ));
    assert_eq!(
        table(&service, &["src/a.ts:Props"]),
        "\
src/a.ts:3:13 type Props: Attrs & { (own: 3): 4; id: string; size: 1; } & Record<\"left\" | \"right\", 5>
src/a.ts:3:31 call (own: 3): 4
src/a.ts:3:44 property id: string
src/a.ts:3:56 property size: 1
- property left: 5
- property right: 5
- call (event: 1): 2
- index [data: `data-${string}`]: 1
- property lang: string
"
    );
    assert_eq!(
        table(&service, &["src/a.ts:Either"]),
        "\
src/a.ts:4:13 type Either: { kind: \"b\"; lang: 1; } | (Attrs & { kind: \"a\"; }) | (Attrs & { kind: \"c\"; })
- alternative { kind: \"b\"; lang: 1; }
src/a.ts:4:50 property kind: \"b\"
src/a.ts:4:61 property lang: 1
- alternative Attrs & { kind: \"a\"; }
src/a.ts:4:33 property kind: \"a\"
- call (event: 1): 2
- index [data: `data-${string}`]: 1
- property lang: string
- property id: string
- alternative Attrs & { kind: \"c\"; }
src/a.ts:4:84 property kind: \"c\"
- call (event: 1): 2
- index [data: `data-${string}`]: 1
- property lang: string
- property id: string
"
    );
    let cut = service.run(&["--type", "--expand", "src/a.ts:TabsProps"]);
    let cut = Answer::of(cut);
    let rows: Vec<_> = cut.stdout.lines().collect();
    assert_eq!(rows.len(), 201, "{}", cut.stdout);
    assert_eq!(rows[2], "src/a.ts:5:64 property other: 1");
    assert_eq!(rows[4], "src/a.ts:5:34 property layoutClassName: string");
    assert_eq!(rows[5], "- property on0: 1");
}

/// A row and a search by its name say the same: the type, the declaration, or
/// why the member is not established. With `exactOptionalPropertyTypes` there is
/// one difference: a row writes an optional member as TypeScript does in a type,
/// without the `undefined` that a use of it may have, and which must not be
/// assigned to it.
#[test]
fn the_name_of_a_row_has_the_same_answer() {
    for is_exact in [false, true] {
        rows_have_the_answers_of_their_names(is_exact);
    }
}

fn rows_have_the_answers_of_their_names(is_exact: bool) {
    let exact = STRICT.replace(
        "\"strict\":true",
        "\"strict\":true,\"exactOptionalPropertyTypes\":true",
    );
    let config = if is_exact { &exact } else { STRICT };
    let service = Service::of(Fixture::new(
        &[
            KIT,
            &[
                ("tsconfig.json", config),
                (
                    "src/a.ts",
                    "\
import * as kit from \"kit\";
export const all = kit;
export type Props = kit.Attrs & { \"a-b\": 1; \"a b\"?: 2; \"it's\": 3; plain(): 4 };
export function Chip(x: number): string { return \"\"; }
Chip.displayName = \"Chip\";
Chip[\"a-b\"] = 1;
Chip.toString = () => \"\";
const inner = { displayName: 1, call: 2 };
export const Merged = Object.assign(Chip, inner);
export interface Builder { clone(): this; chain: this; both: [this, string]; map: Map<string, this> }
export type Wrapped<T extends Builder> = T;
export type Marked<T extends Builder> = T & { own: T };
export class Chain<T> {
  #secret = 1;
  private hidden?: T;
  protected static shared = 2;
  readonly of!: Record<\"a\", T>;
  constructor(public first: T) {}
  next(): this { return this; }
  get again(): this { return this; }
  set only(value: T) {}
  [key] = 1;
}
export const key = \"computed\";
export class Longer extends Chain<number> { more = this; }
export enum Level { Low, High = \"h\" }
export type Sides = Partial<Record<\"left\" | \"right\", Level>>;
export type Either = { kind: \"a\"; x: 1 } | { kind: \"b\"; y?: this_ } | null;
type this_ = Either;
export const object = { [key]: 1, [\"literal\"]: \"\", get got() { return 1; }, of: key };
export type Batch = string[] & { size: number };
export interface Loose { next?: Loose; clone?(): Loose; either?: 1 | undefined; }
",
                ),
            ],
        ]
        .concat(),
    ));
    let mut asked = Vec::new();
    for of in [
        "all", "Props", "Chip", "Merged", "Builder", "Wrapped", "Marked", "Chain", "Longer",
        "Level", "Sides", "Either", "object", "Batch", "Loose",
    ] {
        let answer = ask(&service, &["--name", of, "src/a.ts"]);
        for row in answer.stdout.lines().skip(1) {
            let mut words = row.splitn(3, ' ');
            let (place, kind) = (words.next().unwrap(), words.next().unwrap());
            // Both alternatives have it, and a use of it has both types.
            let is_common = row.contains(" kind: ");
            if matches!(kind, "call" | "index" | "alternative") || is_common {
                continue;
            }
            let (name, ty) = words.next().unwrap().split_once(": ").unwrap();
            let name = name.rsplit_once("readonly ").map_or(name, |(_, name)| name);
            let name = name.strip_prefix("private ").unwrap_or(name);
            let key = name.trim_end_matches('?').trim_matches('"');
            let named = format!("{of}.{key}");
            asked.push(named.clone());
            let search = |operation: &str| {
                Answer::of(service.both(&[operation, "--name", &named, "src/a.ts"]))
            };
            let (typed, found) = (search("--type"), search("--references"));
            if let Some(lacks) = ty.strip_prefix("not established: ") {
                let (why, _) = lacks.rsplit_once(" (").unwrap();
                for answer in [&typed, &found] {
                    assert_eq!(answer.code, 1, "{named}: {}", answer.stdout);
                    assert!(answer.stderr.contains(why), "{named}: {}", answer.stderr);
                    assert!(answer.stderr.contains(place), "{named}: {}", answer.stderr);
                }
                continue;
            }
            assert_eq!(typed.code, 0, "{named}: {}", typed.stderr);
            let of_name = typed.stdout.lines().last().unwrap();
            let mut of_use = ty.to_owned();
            if is_exact && name.ends_with('?') && !ty.ends_with(" | undefined") {
                of_use = match ty.contains(" => ") {
                    true => format!("({ty}) | undefined"),
                    false => format!("{ty} | undefined"),
                };
            }
            assert_eq!(of_name, of_use, "{named}: {}", typed.stdout);
            assert_eq!(found.code, 0, "{named}: {}", found.stderr);
            // The modifier of a parameter property selects the member, and its
            // name declares it.
            let declared = match key {
                "first" => "src/a.ts:18:22",
                _ => place,
            };
            assert!(
                place == "-" || found.stdout.contains(declared),
                "{row}: {}",
                found.stdout
            );
        }
    }
    assert_eq!(
        asked,
        [
            "all.run",
            "all.state",
            "all.odd-name",
            "Props.a-b",
            "Props.a b",
            "Props.it's",
            "Props.plain",
            "Props.lang",
            "Props.id",
            "Chip.displayName",
            "Chip.a-b",
            "Chip.toString",
            "Merged.call",
            "Merged.displayName",
            "Merged.a-b",
            "Merged.toString",
            "Builder.clone",
            "Builder.chain",
            "Builder.both",
            "Builder.map",
            "Wrapped.clone",
            "Wrapped.chain",
            "Wrapped.both",
            "Wrapped.map",
            "Marked.clone",
            "Marked.chain",
            "Marked.both",
            "Marked.map",
            "Marked.own",
            "Chain.#secret",
            "Chain.hidden",
            "Chain.of",
            "Chain.first",
            "Chain.next",
            "Chain.again",
            "Chain.only",
            "Chain.computed",
            "Longer.more",
            "Longer.#secret",
            "Longer.hidden",
            "Longer.of",
            "Longer.first",
            "Longer.next",
            "Longer.again",
            "Longer.only",
            "Longer.computed",
            "Level.Low",
            "Level.High",
            "Sides.left",
            "Sides.right",
            "Either.x",
            "Either.y",
            "object.computed",
            "object.literal",
            "object.got",
            "object.of",
            "Batch.size",
            "Loose.next",
            "Loose.clone",
            "Loose.either",
        ]
    );
    let or_undefined = |ty: &str| match (is_exact, ty) {
        (true, _) => ty.to_owned(),
        (false, "() => Loose") => format!("({ty}) | undefined"),
        (false, _) => format!("{ty} | undefined"),
    };
    assert_eq!(
        table(&service, &["src/a.ts:Loose"]),
        format!(
            "\
src/a.ts:32:18 interface Loose: Loose
src/a.ts:32:26 property next?: {}
src/a.ts:32:40 method clone?: {}
src/a.ts:32:57 property either?: 1 | undefined
",
            or_undefined("Loose"),
            or_undefined("() => Loose")
        )
    );
    // `this` is the type of the receiver, also where its constraint has the
    // member, or the type that declares it.
    for (name, this) in [("Builder", "Builder"), ("Wrapped", "T")] {
        let answer = table(&service, &[&format!("src/a.ts:{name}")]);
        let rows = answer.lines().skip(1);
        let rows: Vec<_> = rows.map(|row| row.split_once(' ').unwrap().1).collect();
        assert_eq!(
            rows,
            [
                format!("method clone: () => {this}"),
                format!("property chain: {this}"),
                format!("property both: [{this}, string]"),
                format!("property map: Map<string, {this}>"),
            ]
        );
    }
    // A position on the declaration has the type that this gives it.
    let declared = Answer::of(service.both(&["--type", "--at", "src/a.ts:10:28"]));
    assert_eq!(declared.stdout, "TYPE\nsrc/a.ts:10:28\n() => this\n");
}

/// A member that nothing declares is itself, by its name, and has no position:
/// neither the table, nor the plain answer, nor the document gives it that of
/// the type.
#[test]
fn a_member_without_a_declaration_is_named_by_itself() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export type Scores = Record<\"home\" | \"a b\", { n: 1 }>;
export declare const scores: Scores;
export type Late = Record<\"home\", Missing>;
",
        ),
    ]));
    for (key, of) in [("home", "Scores"), ("a b", "Scores"), ("home", "scores")] {
        let name = format!("{of}.{key}");
        let asked = ["--name", &name, "src/a.ts"];
        assert_eq!(
            table(&service, &asked),
            format!("- property {name}: {{ n: 1; }}\nsrc/a.ts:1:47 property n: 1\n")
        );
        let plain = Answer::of(service.both(&[&["--type"], &asked[..]].concat()));
        assert_eq!(plain.stdout, format!("TYPE\n- {name}\n{{ n: 1; }}\n"));
        for expand in [&["--expand"][..], &[]] {
            let asked = [&["--type", "--json"], expand, &asked].concat();
            let document = Answer::of(service.both(&asked));
            assert_eq!(document.code, 0, "{}", document.stderr);
            let document: Value = serde_json::from_str(&document.stdout).unwrap();
            let target = &document["target"];
            assert_eq!(target["member"], name.as_str(), "{target}");
            assert!(target.get("location").is_none(), "{target}");
            // Where the name begins, and called so.
            let head = &target["head"]["start"];
            let line = if of == "Scores" { 1 } else { 2 };
            assert_eq!(head["line"], line, "{target}");
        }
    }
    // The head is where a message about the member is.
    let answer = Answer::of(service.both(&["--type", "src/a.ts:Late.home"]));
    assert_eq!(answer.code, 1, "{}", answer.stdout);
    assert_eq!(answer.stderr, "src/a.ts:3:35: cannot find `Missing`\n");
}

/// Of an intersection only what the array, the function or the primitive in it
/// contributes is left out.
#[test]
fn an_intersection_with_an_array_keeps_the_index_signatures_of_the_others() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export type Metadata = { [key: `meta-${string}`]: number };
export type Batch = string[] & Metadata;
export type Marked = string & { [key: symbol]: 1; mark: 1 };
export type Tuple = [number, string] & Metadata & { [index: number]: unknown };
export type Nested<T extends string[] & Metadata> = T & { own: T };
export type Plain = string[] & { size: 1 };
",
        ),
    ]));
    let meta = "src/a.ts:1:26 index [key: `meta-${string}`]: number";
    for (name, rows) in [
        ("Batch", &[meta][..]),
        (
            "Marked",
            &[
                "src/a.ts:3:33 index [key: symbol]: 1",
                "src/a.ts:3:51 property mark: 1",
            ],
        ),
        // The number index of a tuple and that of the other are one.
        ("Tuple", &["- index [x: number]: string | number", meta]),
        ("Nested", &[meta, "src/a.ts:5:59 property own: T"]),
        ("Plain", &["src/a.ts:6:34 property size: 1"]),
    ] {
        let table = table(&service, &[&format!("src/a.ts:{name}")]);
        assert_eq!(table.lines().skip(1).collect::<Vec<_>>(), rows, "{name}");
    }
}

/// What cannot be established of a type leaves the rows of the rest. Where a
/// member could be missing without a trace, the first line says so.
#[test]
fn a_part_that_fails_leaves_the_others() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
interface Good { good: string }
export interface Lookup { [key: string]: Missing; [at: number]: string; valid: boolean }
export interface Call { (x: Missing): string; (x: string): number; valid: 1 }
export interface Child extends Good, Missing { own: 1 }
export class Sub extends Missing { own = 1 }
export type Both = Good & Child;
export type Mixed = Good & { [key: `a${string}`]: Missing; [key: `b${string}`]: number };
export type Either = { kind: \"a\" } | Child | { [key: string]: Missing } | { kind: \"b\" };
export type Kept = Good & Partial<Missing>;
export type Some = { kind: \"a\" } | { [K in keyof Missing]: 1 };
export type Keys = Record<\"left\", Missing>;
type Item = Missing;
export interface Shared extends Item { [key: string]: Item; valid: boolean }
export interface Heir extends Lookup { own: 1 }
export type Or = Good | Missing;
export type And = Good & Missing;
",
        ),
    ]));
    let lacks = |at: &str| format!("cannot find `Missing` ({at})");
    let no = |at: &str| format!("not established: {}", lacks(at));
    let may = |at: &str| format!(" — members may be missing: {}", lacks(at));
    for (name, rows, partial) in [
        (
            "Lookup",
            vec![
                "src/a.ts:2:18 interface Lookup: Lookup".to_owned(),
                format!("src/a.ts:2:27 index {}", no("src/a.ts:2:42")),
                "src/a.ts:2:51 index [at: number]: string".into(),
                "src/a.ts:2:73 property valid: boolean".into(),
            ],
            "1 of 3 rows without an established type",
        ),
        (
            "Call",
            vec![
                "src/a.ts:3:18 interface Call: Call".to_owned(),
                format!("src/a.ts:3:25 call {}", no("src/a.ts:3:29")),
                "src/a.ts:3:47 call (x: string): number".into(),
                "src/a.ts:3:68 property valid: 1".into(),
            ],
            "1 of 3 rows without an established type",
        ),
        (
            "Child",
            vec![
                format!(
                    "src/a.ts:4:18 interface Child: Child{}",
                    may("src/a.ts:4:38")
                ),
                "src/a.ts:4:48 property own: 1".into(),
                "src/a.ts:1:18 property good: string".into(),
            ],
            "src/a.ts:4:38: cannot find `Missing`",
        ),
        (
            "Sub",
            vec![
                format!("src/a.ts:5:14 class Sub: Sub{}", may("src/a.ts:5:26")),
                "src/a.ts:5:36 property own: number".into(),
            ],
            "src/a.ts:5:26: cannot find `Missing`",
        ),
        (
            "Both",
            vec![
                format!(
                    "src/a.ts:6:13 type Both: Good & Child{}",
                    may("src/a.ts:4:38")
                ),
                "src/a.ts:1:18 property good: string".into(),
                "src/a.ts:4:48 property own: 1".into(),
            ],
            "src/a.ts:4:38: cannot find `Missing`",
        ),
        (
            "Mixed",
            vec![
                format!("src/a.ts:7:13 type Mixed: {}", no("src/a.ts:7:51")),
                format!("src/a.ts:7:30 index {}", no("src/a.ts:7:51")),
                "src/a.ts:7:60 index [key: `b${string}`]: number".into(),
                "src/a.ts:1:18 property good: string".into(),
            ],
            "1 of 3 rows without an established type",
        ),
        (
            "Either",
            vec![
                format!(
                    "src/a.ts:8:13 type Either: {}{}",
                    no("src/a.ts:8:63"),
                    may("src/a.ts:4:38")
                ),
                "src/a.ts:4:18 alternative Child".into(),
                "src/a.ts:4:48 property own: 1".into(),
                "src/a.ts:1:18 property good: string".into(),
                "- alternative { kind: \"a\"; }".into(),
                "src/a.ts:8:24 property kind: \"a\"".into(),
                format!("- alternative {}", no("src/a.ts:8:63")),
                format!("src/a.ts:8:48 index {}", no("src/a.ts:8:63")),
                "- alternative { kind: \"b\"; }".into(),
                "src/a.ts:8:77 property kind: \"b\"".into(),
            ],
            "src/a.ts:4:38: cannot find `Missing`",
        ),
        (
            "Kept",
            vec![
                format!(
                    "src/a.ts:9:13 type Kept: Good & Partial<Missing>{}",
                    may("src/a.ts:9:35")
                ),
                "src/a.ts:1:18 property good: string".into(),
            ],
            "src/a.ts:9:35: cannot find `Missing`",
        ),
        (
            "Some",
            vec![
                format!(
                    "src/a.ts:10:13 type Some: {} — members may be missing",
                    no("src/a.ts:10:50")
                ),
                "- alternative { kind: \"a\"; }".into(),
                "src/a.ts:10:22 property kind: \"a\"".into(),
                format!("- alternative {}", no("src/a.ts:10:50")),
            ],
            "1 of 3 rows without an established type",
        ),
        (
            "Keys",
            vec![
                format!(
                    "src/a.ts:11:13 type Keys: {{ left: Missing; }}{}",
                    may("src/a.ts:11:35")
                ),
                "- property left: not established: its type is an error (src/a.ts:11:13)".into(),
            ],
            "src/a.ts:11:35: cannot find `Missing`",
        ),
        // The base and the index lack one name, and only the base has members.
        (
            "Shared",
            vec![
                format!(
                    "src/a.ts:13:18 interface Shared: Shared{}",
                    may("src/a.ts:12:13")
                ),
                format!("src/a.ts:13:40 index {}", no("src/a.ts:12:13")),
                "src/a.ts:13:61 property valid: boolean".into(),
            ],
            "1 of 2 rows without an established type",
        ),
        (
            "Heir",
            vec![
                "src/a.ts:14:18 interface Heir: Heir".to_owned(),
                format!("src/a.ts:2:27 index {}", no("src/a.ts:2:42")),
                "src/a.ts:2:51 index [at: number]: string".into(),
                "src/a.ts:14:40 property own: 1".into(),
                "src/a.ts:2:73 property valid: boolean".into(),
            ],
            "1 of 4 rows without an established type",
        ),
    ] {
        let answer = ask(&service, &[&format!("src/a.ts:{name}")]);
        assert_eq!(answer.code, 1, "{name}: {}", answer.stderr);
        assert_eq!(answer.stdout.lines().collect::<Vec<_>>(), rows, "{name}");
        assert!(
            answer.stderr.contains("tsconfig.json: partial: src/a.ts:")
                && answer.stderr.contains(partial),
            "{name}: {}",
            answer.stderr
        );
    }
    // To TypeScript the whole of these is an error, without any member.
    for (name, at) in [("Or", "src/a.ts:15:25"), ("And", "src/a.ts:16:26")] {
        let answer = ask(&service, &[&format!("src/a.ts:{name}")]);
        assert_eq!((answer.code, answer.stdout.as_str()), (1, ""), "{name}");
        assert_eq!(answer.stderr, format!("{at}: cannot find `Missing`\n"));
    }
    // In a list of several the others are found.
    let several = ask(&service, &["src/a.ts:Lookup", "src/a.ts:Good"]);
    assert_eq!(several.code, 1, "{}", several.stderr);
    for row in ["property valid: boolean", "property good: string"] {
        assert!(several.stdout.contains(row), "{}", several.stdout);
    }
    let document = ask(&service, &["src/a.ts:Child", "--json"]);
    assert_eq!(document.code, 1, "{}", document.stderr);
}

#[test]
fn several_types_and_another_directory_have_the_same_rows() {
    let service = project();
    let root = &service.fixture.root;
    let several = shell(
        &service,
        root,
        "tsparse --type --expand --project tsconfig.json src/model.ts:Color,Both",
    );
    assert_eq!(several.code, 0, "{}", several.stderr);
    for name in ["src/model.ts:Color", "src/model.ts:Both"] {
        let alone = table(&service, &[name]);
        assert_eq!(
            alone.matches("\nsrc/model.ts:").count(),
            if name.ends_with('r') { 2 } else { 3 }
        );
        assert!(several.stdout.contains(&alone), "{}", several.stdout);
    }
    let below = shell(
        &service,
        &root.join("src"),
        "tsparse --type --expand --project ../tsconfig.json --direct model.ts:Color",
    );
    assert_eq!(
        below.stdout,
        table(&service, &["src/model.ts:Color"]).replace("src/", "")
    );
}

#[test]
fn a_document_has_the_positions_and_one_level() {
    let service = project();
    let document = |args: &[&str]| -> Value {
        let answer = ask(&service, &[args, &["--json"]].concat());
        assert_eq!(answer.code, 0, "{}", answer.stderr);
        serde_json::from_str(&answer.stdout).unwrap()
    };
    let shape = document(&["src/model.ts:Shape"]);
    assert_eq!(shape, document(&["src/model.ts:Shape", "--depth", "1"]));
    let root = &shape["type"]["expansion"]["nodes"][0];
    let at = |member: &Value| {
        let anchor = &member["anchor"];
        format!("{}:{}:{}", anchor["file"], anchor["line"], anchor["column"])
    };
    let key = |member: &Value| member["key"]["name"].as_str().map(str::to_owned);
    let properties = root["properties"].as_array().unwrap();
    let found: Vec<_> = properties
        .iter()
        .map(|property| (key(property).unwrap(), at(property)))
        .collect();
    let file = "\"src/model.ts\"";
    assert_eq!(
        found,
        [
            ("a-b", "3:3"),
            ("run", "4:3"),
            ("cb", "6:3"),
            ("id", "1:25"),
            ("tag", "1:46")
        ]
        .map(|(name, place)| (name.to_owned(), format!("{file}:{place}")))
    );
    for (field, place) in [
        ("callSignatures", "7:3"),
        ("constructSignatures", "8:3"),
        ("indexSignatures", "9:3"),
    ] {
        assert_eq!(at(&root[field][0]), format!("{file}:{place}"), "{field}");
    }
    // A member that nothing declares has none.
    let sides = document(&["src/model.ts:Sides"]);
    let left = &sides["type"]["expansion"]["nodes"][0]["properties"][0];
    assert_eq!(left["key"]["name"], "left");
    assert!(left.get("anchor").is_none(), "{left}");
}

/// With `--depth`, `--expand` prints the graph.
#[test]
fn a_depth_asks_for_the_graph() {
    let service = project();
    assert_eq!(
        table(&service, &["src/model.ts:Both", "--depth", "1"]),
        "\
TYPE
src/model.ts:29:13
Both
  alias \"Both\"
  alternative: Base (src/model.ts:1:18) (t1)
  alternative: { extra: string; } (t2)
t1: Base (src/model.ts:1:18)
  omitted (Depth): properties
t2: { extra: string; }
  omitted (Depth): properties
Display omitted details; see the marked fields and edges.
"
    );
}

/// Whatever row the table prints, `--show -` reads it: alone, and among the
/// others of its table. So it does the first line about a member, which has the
/// name that the row of the member has.
#[test]
fn every_kind_of_row_is_read_back() {
    let long = "x".repeat(230);
    let source = format!(
        "\
export interface Broken {{ (id: Missing): string; new (id: string): Missing; readonly [key: string]: Missing; valid: 1 }}
export interface Works {{ (id: 1): string; new (id: 2): Works; readonly [key: string]: unknown; \"a b\"?: 1; readonly 'it\"s': 2; 7: 3; readonly: 4 }}
export class Box<T> extends Missing {{
  private readonly one = 1;
  protected two?: Missing;
  #three = 3;
  constructor(public readonly four: T) {{ super(); }}
  get five() {{ return 5; }}
  set six(value: Missing) {{}}
  seven(): Missing {{ return null!; }}
  static eight = 8;
  [computed] = 9;
  [\"ten\"] = 10;
  [symbol] = 11;
}}
export const computed = \"nine\";
export const symbol: unique symbol = Symbol();
export enum Level {{ Low, High = \"h\", [\"Up\"] = 3 }}
export type Either = Works | {{ kind: \"a: b\"; cut: \"{long}\" }} | {{ kind: Missing }} | null;
export type Keys = Record<\"left\" | \"property: a\", Missing>;
export function used<T extends {{ inner: 1 }}>(value: T, either: Either) {{ return [value, either, Whole, used]; }}
used.assigned = 1;
export type Sides = Record<\"left\", {{ n: 1 }}>;
class Whole<T> {{ static one = 1; static two?: Missing; constructor(readonly three: T) {{}} }}
export type Odd = {{ \"it\\u0065m\": 1; \"multi\\nline\"(): 2; \"\": 3; [0x10]: 4; \\u0061: 5; readonly [\"title\"]?: 6; 'label: x': 7; 1e2: 8; [\"space key\"]: 9; [`tick`]: 10; \"a?: b\": 11; [computed]: 12; [symbol]: 13 }};
export const odd = {{ \"it\\u0065m\": 1, [0x10]: 4, \\u0061: 5, get [\"title\"]() {{ return 6; }}, 1e2: 8, [`tick`]: 10, [computed]: 12, \"\": 3 }};
export function take<Item>({{ q, r: [s] }}: {{ q: 1; r: [2] }}, p\\u0061: Item) {{ return [q, s, p\\u0061]; }}
import * as self from \"./a\";
import {{ computed as other }} from \"./a\";
export default class {{ d = 1 }}
export const esc\\u0061pe = 1;
"
    );
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", &source),
    ]));
    let root = &service.fixture.root;
    let mut kinds = std::collections::BTreeSet::new();
    let mut members = std::collections::BTreeSet::new();
    let (mut placed, mut placeless) = (0, 0);
    let value = source.lines().nth(20).unwrap();
    let column = |word: &str| value.rfind(word).unwrap() + 1;
    let uses = [
        column("value"),
        column("either"),
        column("Whole"),
        column("used"),
        value.find("either: ").unwrap() + 1,
        value.find("Either)").unwrap() + 1,
    ]
    .map(|column| format!("src/a.ts:21:{column}"));
    let declared = [
        "Item>(",
        "q, r: [",
        "s] }: {",
        "p\\u0061: Item",
        "self from",
        "other }",
        "esc\\u0061pe",
    ]
    .map(|text| {
        let before = &source[..source.find(text).unwrap()];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap().len() + 1;
        format!("src/a.ts:{line}:{column}")
    });
    let mut selections: Vec<Vec<&str>> = [
        "Broken",
        "Works",
        "Box",
        "Level",
        "Either",
        "Keys",
        "used",
        "computed",
        "Sides.left",
        "Odd",
        "odd",
        "Odd.item",
        "Odd.title",
    ]
    .map(|name| vec!["--name", name, "src/a.ts"])
    .to_vec();
    let places = uses.iter().chain(&declared);
    selections.extend(places.map(|at| vec!["--at", at.as_str()]));
    for selection in selections {
        let answer = ask(&service, &selection);
        assert!(
            !answer.stdout.is_empty(),
            "{selection:?}: {}",
            answer.stderr
        );
        let mut skipped = 0;
        for row in answer.stdout.lines() {
            let (place, rest) = row.split_once(' ').unwrap();
            let is_unknown = rest.contains("not established: ");
            kinds.insert((rest.split(' ').next().unwrap().to_owned(), is_unknown));
            let shown = Answer::of(typed(root, row));
            // What nothing declares, and a use, which declares nothing.
            let word = rest.split(' ').next().unwrap();
            if place == "-" || matches!(word, "expression" | "reference") {
                skipped += 1;
                placeless += 1;
                assert_eq!(shown.code, 1, "{row}: {}", shown.stdout);
                assert!(
                    shown.stderr.contains("its one line names nothing"),
                    "{row}: {}",
                    shown.stderr
                );
                continue;
            }
            placed += 1;
            assert_eq!(shown.code, 0, "{row}: {}", shown.stderr);
            assert_eq!(shown.stderr, "", "{row}");
            // What is at the place, to the end of its word.
            let mut place = place
                .rsplitn(3, ':')
                .map(|part| part.parse::<usize>().unwrap_or(0));
            let (column, line) = (place.next().unwrap(), place.next().unwrap());
            let there = &source.lines().nth(line - 1).unwrap()[column - 1..];
            let word = there.split([' ', ';', ',']).next().unwrap();
            assert!(shown.stdout.contains(word), "{row}: {}", shown.stdout);
            let kind = rest.split(' ').next().unwrap();
            if ["property", "method", "getter", "setter", "enum_member"].contains(&kind) {
                members.insert(row.to_owned());
            }
        }
        let shown = Answer::of(typed(root, &answer.stdout));
        assert_eq!(shown.code, 0, "{selection:?}: {}", shown.stderr);
        assert_eq!(
            shown.stderr.contains("-: "),
            skipped > 0,
            "{}",
            shown.stderr
        );
    }
    let kinds: Vec<_> = kinds
        .iter()
        .map(|(kind, no)| format!("{kind}{}", if *no { "!" } else { "" }))
        .collect();
    assert_eq!(
        kinds.join(" "),
        "alternative alternative! call call! class class! construct construct! enum enum_member \
         expression expression! function function! getter import index index! interface method \
         method! parameter property property! reference setter! type type! type_parameter variable"
    );
    assert!(placed > 40 && placeless > 5, "{placed} {placeless}");
    for row in &members {
        let (place, _) = row.split_once(' ').unwrap();
        let answer = ask(&service, &["--at", place]);
        let heading = answer.stdout.lines().next().unwrap_or_default();
        if heading.is_empty() {
            // A member without a type has no table, and says so.
            assert!(
                row.contains("not established: "),
                "{row}: {}",
                answer.stderr
            );
            continue;
        }
        let shown = Answer::of(typed(root, heading));
        assert_eq!(shown.code, 0, "{heading}: {}", shown.stderr);
        assert_eq!(shown.stderr, "", "{heading}");
        // The row has the modifiers besides, and marks an optional member.
        let (of_member, named) = heading.split_once(' ').unwrap();
        assert_eq!(of_member, place, "{heading}");
        let (kind, rest) = named.split_once(' ').unwrap();
        let (row_kind, row_rest) = row[place.len() + 1..].split_once(' ').unwrap();
        let modifiers = ["private ", "protected ", "readonly "];
        let row_rest = modifiers.iter().fold(row_rest, |rest, modifier| {
            let after = rest.strip_prefix(modifier);
            after
                .filter(|after| !after.starts_with(':'))
                .unwrap_or(rest)
        });
        let name = |of: &str| {
            let of = match of.strip_prefix('"').and_then(|of| of.split_once('"')) {
                Some((name, _)) => format!("\"{name}\""),
                None => of.split_once(':').unwrap().0.to_owned(),
            };
            of.trim_end_matches('?').to_owned()
        };
        assert_eq!((kind, name(rest)), (row_kind, name(row_rest)), "{heading}");
    }
    assert!(members.len() > 40, "{members:#?}");
}

/// What `tsparse --show -` says of `input`.
fn typed(root: &Path, input: &str) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(["--show", "-"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// The limits at their edges: a table, or a type, of exactly as many is whole.
#[test]
fn a_table_and_a_type_are_cut_at_their_limits() {
    let mut source = String::new();
    for count in [199, 200, 201] {
        let members: String = (0..count).map(|at| format!("m{at}: 1; ")).collect();
        source.push_str(&format!("export interface Rows{count} {{ {members}}}\n"));
        // With its quotes the type has `count` characters.
        let text = "é".repeat(count - 2);
        source.push_str(&format!(
            "export interface Text{count} {{ a: \"{text}\"; b: 1 }}\n"
        ));
    }
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", &source),
    ]));
    for (index, count) in [199, 200, 201].into_iter().enumerate() {
        let shown =
            Answer::of(service.run(&["--type", "--expand", &format!("src/a.ts:Rows{count}")]));
        assert_eq!(shown.code, 0);
        let rows: Vec<_> = shown.stdout.lines().skip(1).collect();
        assert_eq!(rows.len(), count.min(200));
        let last = format!(" property m{}: 1", count.min(200) - 1);
        assert!(rows.last().unwrap().ends_with(&last), "{rows:?}");
        let (line, command) = (
            2 * index + 1,
            format!(
                "tsparse --type --expand src/a.ts:Rows{count} --project tsconfig.json --limit all"
            ),
        );
        let notice = format!(
            "src/a.ts:{line}:18: 201 members, the first 200 shown; see all with: {command}\n"
        );
        assert_eq!(shown.stderr, if count > 200 { &notice } else { "" });
        if count > 200 {
            let all = shell(&service, &service.fixture.root, &command);
            assert_eq!((all.code, all.stderr.as_str()), (0, ""));
            assert_eq!(all.stdout.lines().count(), 1 + count);
            assert!(all.stdout.ends_with(" property m200: 1\n"));
        }

        let shown =
            Answer::of(service.run(&["--type", "--expand", &format!("src/a.ts:Text{count}")]));
        assert_eq!(shown.code, 0);
        let row = shown.stdout.lines().nth(1).unwrap();
        let (_, spelled) = row.split_once(" property a: ").unwrap();
        let whole = format!("\"{}\"", "é".repeat(count - 2));
        let (line, command) = (
            2 * index + 2,
            format!(
                "tsparse --type --expand src/a.ts:Text{count} --project tsconfig.json --limit all"
            ),
        );
        if count > 200 {
            let first: String = whole.chars().take(200).collect();
            assert_eq!(spelled, format!("{first}…"));
            assert_eq!(
                shown.stderr,
                format!(
                    "src/a.ts:{line}:18: 2 members, the first 200 characters of each shown; see all with: {command}\n"
                )
            );
            let all = shell(&service, &service.fixture.root, &command);
            assert_eq!((all.code, all.stderr.as_str()), (0, ""));
            assert!(
                all.stdout.contains(&format!(" property a: {whole}\n")),
                "{}",
                all.stdout
            );
        } else {
            assert_eq!(spelled, whole);
            assert_eq!(shown.stderr, "");
        }
    }
}

/// `--limit all` and `-o` print a type whole, however long it is and however
/// deep, and what no limit prints is said to be cut.
#[test]
fn a_type_is_printed_whole_or_said_to_be_cut() {
    let keys: Vec<_> = (0..3100)
        .map(|at| format!("\"namespace.field_{at:04}\""))
        .collect();
    let keys = keys.join(" | ");
    let nested = |depth: usize| format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
    let long = "x".repeat(65_535);
    let source = format!(
        "\
export type Stack<T> = [T, Stack<T>?];
export type Node<T> = {{ value: T; children: Node<T>[] }};
export interface Large {{ key: {keys}; b: 1 }}
export interface Deep {{ just: {}; more: {} }}
export declare const itself: {{ next: {{ back: typeof itself }} }};
export type Grows<T> = {{ value: T; next: Grows<T[]> }};
export declare const both: {{ again: typeof both; deep: {} }};
export interface Long {{ value: \"{long}\"; short: 1 }}
",
        nested(32),
        nested(100),
        nested(40),
    );
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", &source),
    ]));
    // An alias is printed by its name inside itself.
    assert_eq!(
        table(&service, &["src/a.ts:Stack"]),
        "src/a.ts:1:13 type Stack: [T, (Stack<T> | undefined)?]\n"
    );
    assert_eq!(
        table(&service, &["src/a.ts:Node"]),
        "\
src/a.ts:2:13 type Node: { value: T; children: Node<T>[]; }
src/a.ts:2:25 property value: T
src/a.ts:2:35 property children: Node<T>[]
"
    );
    assert_eq!(
        table(&service, &["src/a.ts:Grows"]),
        "\
src/a.ts:6:13 type Grows: { value: T; next: Grows<T[]>; }
src/a.ts:6:26 property value: T
src/a.ts:6:36 property next: Grows<T[]>
"
    );
    for (name, whole, cut) in [
        (
            "Large",
            vec![format!(" property key: {keys}\n")],
            "200 characters",
        ),
        (
            "Deep",
            vec![
                format!(" property just: {}\n", nested(32)),
                format!(" property more: {}\n", nested(100)),
            ],
            "32 nested types",
        ),
    ] {
        let name = format!("src/a.ts:{name}");
        let shown = Answer::of(service.run(&["--type", "--expand", &name]));
        assert_eq!(shown.code, 0, "{}", shown.stderr);
        assert!(shown.stdout.contains('…'), "{}", shown.stdout);
        let line = if name.ends_with("Large") { 3 } else { 4 };
        let command = format!("tsparse --type --expand {name} --project tsconfig.json --limit all");
        assert_eq!(
            shown.stderr,
            format!(
                "src/a.ts:{line}:18: 2 members, the first {cut} of each shown; see all with: {command}\n"
            )
        );
        let all = shell(&service, &service.fixture.root, &command);
        assert_eq!((all.code, all.stderr.as_str()), (0, ""));
        let file = service.fixture.path("whole.txt");
        let written = service.run(&["--type", "--expand", &name, "-o", file.to_str().unwrap()]);
        assert!(
            written.status.success() && written.stderr.is_empty(),
            "{written:?}"
        );
        for text in [all.stdout, std::fs::read_to_string(file).unwrap()] {
            assert!(!text.contains('…'));
            for row in &whole {
                assert!(text.contains(row), "{name}");
            }
        }
    }
    // A type without a name that contains itself has no whole spelling.
    for limit in [&[][..], &["--limit", "all"]] {
        let shown = ask(&service, &[&["src/a.ts:itself"], limit].concat());
        assert_eq!(shown.code, 0, "{}", shown.stderr);
        assert_eq!(
            shown.stdout,
            "\
src/a.ts:5:22 variable itself: { next: { back: …; }; }
src/a.ts:5:32 property next: { back: { next: …; }; }
"
        );
        assert_eq!(
            shown.stderr,
            "tsconfig.json: src/a.ts:5:22: 2 types are cut at `…`, where a type without a name contains itself; no --limit shows more\n"
        );
    }
    // Each reason is said at once, also where one type has two.
    let command = |name: &str| {
        format!("tsparse --type --expand src/a.ts:{name} --project tsconfig.json --limit all")
    };
    let itself = "tsconfig.json: src/a.ts:7:22: 2 types are cut at `…`, where a type without a name contains itself; no --limit shows more\n";
    let shown = Answer::of(service.run(&["--type", "--expand", "src/a.ts:both"]));
    assert_eq!(
        shown.stderr,
        format!(
            "src/a.ts:7:22: 2 members, the first 32 nested types of each shown; see all with: {}\n{itself}",
            command("both")
        )
    );
    let all = shell(&service, &service.fixture.root, &command("both"));
    assert_eq!((all.code, all.stderr.as_str()), (0, itself));
    assert!(all.stdout.contains(&nested(40)), "{}", all.stdout);
    // A type of which no characters are shown is not said to show some.
    let output = service.run(&["--type", "--expand", "src/a.ts:Long"]);
    let shown = Answer::of(output);
    let answer = format!("{}{}", shown.stderr, shown.stdout);
    assert_eq!(
        shown.stdout,
        "\
src/a.ts:8:18 interface Long: Long
src/a.ts:8:25 property value: …
src/a.ts:8:65571 property short: 1
"
    );
    assert_eq!(
        shown.stderr,
        format!(
            "tsconfig.json: src/a.ts:8:18: 1 type is cut at `…`, where a type has more than 65536 bytes; see all with: {}\n",
            command("Long")
        )
    );
    let read = Answer::of(typed(&service.fixture.root, &answer));
    assert_eq!(read.code, 0, "{}", read.stderr);
    let all = shell(&service, &service.fixture.root, &command("Long"));
    assert_eq!((all.code, all.stderr.as_str()), (0, ""));
    assert!(all.stdout.contains(&long));
}

/// The bracket of a computed name selects the member, whichever question asks
/// it, and the name inside it stays a use of the constant.
#[test]
fn the_bracket_of_a_computed_name_selects_the_member() {
    let source = "\
export const key = \"count\";
export const seven = 7;
export const symbol: unique symbol = Symbol();
export interface Stats { [key]: number; [\"label\"]: string }
export class Box { [seven] = \"\"; static [key]() {} get [symbol]() { return 1; } }
export const made = { [key]: true, [String(key)]: 1 };
export enum Level { [\"Up\"] = 1 }
export type Alias = { [key]: { [seven]: 1 } };
declare const stats: Stats; declare const box: Box; declare const alias: Alias;
stats.count; stats.label; box[7]; Box.count; made.count; Level.Up; alias.count[7];
const { [key]: read } = stats;
";
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", source),
    ]));
    let uses = source.lines().nth(9).unwrap();
    let place = |line: usize, needle: &str| {
        let text = source.lines().nth(line - 1).unwrap();
        format!("src/a.ts:{line}:{}", text.find(needle).unwrap() + 1)
    };
    let run = |operation: &str, at: &str| Answer::of(service.both(&[operation, "--at", at]));
    for (line, name, end, member, ty, of) in [
        (4, "[key]", 4, "count", "number", "stats.count"),
        (4, "[\"label\"]", 8, "label", "string", "stats.label"),
        (5, "[seven]", 6, "7", "string", "box[7"),
        (5, "[key]", 4, "count", "() => void", "Box.count"),
        (6, "[key]", 4, "count", "boolean", "made.count"),
        (7, "[\"Up\"]", 5, "Up", "Level.Up", "Level.Up"),
        (8, "[key]", 4, "count", "{ 7: 1; }", "alias.count"),
        (8, "[seven]", 6, "7", "1", "alias.count[7"),
    ] {
        let open = place(line, name);
        let (file, column) = open.rsplit_once(':').unwrap();
        let close = format!("{file}:{}", column.parse::<usize>().unwrap() + end);
        let used = uses.find(of).unwrap() + of.len() - member.len() + 1;
        for at in [&open, &close] {
            let typed = run("--type", at);
            assert_eq!(
                typed.stdout,
                format!("TYPE\n{open}\n{ty}\n"),
                "{at}: {}",
                typed.stderr
            );
            let found = run("--references", at);
            assert_eq!(found.code, 0, "{at}: {}", found.stderr);
            assert!(
                found.stdout.contains("; coverage member, complete\n"),
                "{}",
                found.stdout
            );
            assert!(
                found
                    .stdout
                    .contains(&format!("group 1: {member}, declared at {open}\n")),
                "{at}: {}",
                found.stdout
            );
            assert!(
                found
                    .stdout
                    .contains(&format!("src/a.ts:10:{used} use {member}\n")),
                "{at}: {}",
                found.stdout
            );
            // Which a definition does not follow, as elsewhere.
            let defined = run("--definition", at);
            assert_eq!(defined.code, 1, "{at}: {}", defined.stdout);
            assert!(
                defined.stderr.contains(&format!(
                    "`{member}` is a member, which --definition does not follow"
                )),
                "{at}: {}",
                defined.stderr
            );
        }
        // The same as by a use.
        let used = format!("src/a.ts:10:{used}");
        let rows = |answer: Answer| {
            answer
                .stdout
                .lines()
                .skip(1)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            rows(run("--references", &open)),
            rows(run("--references", &used))
        );
    }
    // Inside the brackets is the constant.
    let inside = place(4, "key]");
    let found = run("--references", &inside);
    assert!(
        found
            .stdout
            .contains("group 1: key, declared at src/a.ts:1:14\n"),
        "{}",
        found.stdout
    );
    let defined = run("--definition", &inside);
    assert_eq!(defined.code, 0, "{}", defined.stderr);
    assert!(
        defined.stdout.contains("src/a.ts:1:14"),
        "{}",
        defined.stdout
    );
    // The table prints the bracket.
    assert!(table(&service, &["src/a.ts:Stats"]).ends_with(&format!(
        "\n{} property count: number\n{} property label: string\n",
        place(4, "[key]"),
        place(4, "[\"label"),
    )));
    // A key that is a symbol has a type, and no name that a search looks for.
    let symbol = place(5, "[symbol]");
    assert_eq!(
        run("--type", &symbol).stdout,
        format!("TYPE\n{symbol}\nnumber\n")
    );
    let found = run("--references", &symbol);
    assert_eq!(found.code, 1, "{}", found.stdout);
    assert!(
        found
            .stderr
            .contains("a member whose key is a symbol has no name to search for"),
        "{}",
        found.stderr
    );
    // An expression that is no constant names no member, and the key of a
    // binding declares none.
    for at in [place(6, "[String"), place(11, "[key]")] {
        for operation in ["--type", "--references", "--definition"] {
            let answer = run(operation, &at);
            assert_eq!(answer.code, 1, "{at}: {}", answer.stdout);
        }
    }
}

/// A JSON file computes no name: a position in none of its keys has the
/// answer of any other position without a name.
#[test]
fn a_json_position_in_no_key_has_no_name() {
    let service = Service::of(Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"strict":true,"module":"esnext","moduleResolution":"bundler","resolveJsonModule":true},"include":["src"]}"#,
        ),
        ("src/data.json", "{ \"a\": 1, \"b\": [2] }\n"),
        (
            "src/a.ts",
            "import data from \"./data.json\";\nexport const a = data.a;\n",
        ),
    ]));
    for (column, place) in [(1, "brace"), (8, "value"), (16, "bracket")] {
        let at = format!("src/data.json:1:{column}");
        for (operation, message) in [
            (
                "--references",
                format!("no name is at {at}, so nothing was searched"),
            ),
            (
                "--definition",
                format!("{at}: no identifier is at this position"),
            ),
        ] {
            let answer = Answer::of(service.both(&[operation, "--at", &at]));
            assert_eq!(answer.code, 1, "{place}: {}", answer.stdout);
            assert!(
                answer.stderr.contains(&message),
                "{operation} {place}: {}",
                answer.stderr
            );
        }
    }
    let key = Answer::of(service.both(&["--references", "--at", "src/data.json:1:3"]));
    assert!(
        key.stdout.contains("src/a.ts:2:23 use a\n"),
        "{}{}",
        key.stdout,
        key.stderr
    );
}
