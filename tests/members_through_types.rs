//! A dotted name whose last segments no declaration contains, and which the
//! type of the declaration before them has (`docs/agent-reading-design.md`,
//! "Members through a type"): `Conversation.promptCount`, where `Conversation`
//! is inferred from a schema. Every answer is asked through the project's
//! service and loaded directly, which must agree byte for byte.
//!
//! What a name must answer is what a position on a use of the member does, and
//! that is compared with TypeScript 7.0.2 elsewhere (`docs/validation.md`). That
//! each use below type checks, and that no miss would, is what its `tsc` says.
#![cfg(unix)]
mod support;

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use support::Fixture;
use support::service::Service;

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

fn ask(service: &Service, operation: &str, args: &[&str]) -> Answer {
    Answer::of(service.both(&[&[operation], args].concat()))
}

/// The diagnostic of a selection of nothing or of several: exit 1, on stderr.
fn unselected(service: &Service, operation: &str, args: &[&str]) -> String {
    let answer = ask(service, operation, args);
    assert_eq!(answer.stdout, "", "{args:?}");
    assert_eq!(answer.code, 1, "{args:?}: {}", answer.stderr);
    answer.stderr
}

fn document(service: &Service, operation: &str, args: &[&str], code: i32) -> Value {
    let answer = ask(service, operation, &[args, &["--json"]].concat());
    assert_eq!(answer.stderr, "", "{args:?}");
    assert_eq!(answer.code, code, "{args:?}: {}", answer.stdout);
    serde_json::from_str(&answer.stdout).unwrap()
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
    Answer::of(output)
}

/// The commands that `text` prints.
fn commands(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.find("tsparse ").map(|at| &line[at..]))
        .collect()
}

/// The `FILE:LINE:COLUMN` that begins each indented row of `text`.
fn rows(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .filter_map(|line| line.strip_prefix("  "))
        .filter_map(|line| line.split_once(' '))
        .filter(|(place, _)| place.matches(':').count() == 2)
        .collect()
}

/// `FILE:LINE:COLUMN` of `needle` in the line of `file` that has `line`.
fn position(service: &Service, file: &str, line: &str, needle: &str) -> String {
    let text = std::fs::read_to_string(service.fixture.root.join(file)).unwrap();
    let mut lines = text.lines().enumerate();
    let (number, found) = lines
        .find(|(_, text)| text.contains(line))
        .unwrap_or_else(|| panic!("{file} has no line with {line}"));
    let column = found.find(line).unwrap() + line.rfind(needle).unwrap() + 1;
    format!("{file}:{}:{column}", number + 1)
}

/// What follows the name of the selection in the first line, and the rows.
fn answered<'a>(text: &'a str, subject: &str) -> (&'a str, &'a str) {
    let (first, rows) = text.split_once('\n').unwrap();
    let rest = first
        .strip_prefix(&format!("tsconfig.json: {subject} "))
        .unwrap_or_else(|| panic!("{first} names no {subject}"));
    (rest, rows)
}

const STRICT: &str = r#"{"compilerOptions":{"strict":true,"target":"es2022","module":"esnext","moduleResolution":"bundler","types":[]},"include":["src"]}"#;

const SCHEMA: &str = "\
type Kind<T> = { readonly out: T };
type Infer<S> = S extends { fields: infer F } ? { [K in keyof F]: F[K] extends Kind<infer T> ? T : never } : never;
declare const num: Kind<number>;
declare const meta: Kind<{ count: number } | undefined>;
declare function object<F extends Record<string, Kind<unknown>>>(fields: F): { fields: F };
export const conversationFieldsSchema = object({ promptCount: num, meta });
export const conversationSchema = object(conversationFieldsSchema.fields);
export type Conversation = Infer<typeof conversationSchema>;
";

const TYPES: &str = "\
export class Base { static make(): Sub { return new Sub(); } run(): number { return 1; } both(): void {} static both(): void {} }
export class Sub extends Base { go(): void {} }
export class Loud extends Base { run(): number { return 2; } }
export interface Named { name: string; opt?: { deep: { end: 1 } | null } }
export interface Special extends Named { id: number }
export class Done implements Named { name = \"\" }
export type Box<T> = { value: T };
export type Few = Pick<Special, \"id\">;
export type Less = Omit<Special, \"id\">;
export type Some = Partial<Special>;
export type Both = Named & { extra: boolean };
export type Either = { kind: \"a\"; a: 1 } | { kind: \"b\"; b: 1 };
export type Table = Record<\"left\" | \"right\", number>;
export type Chosen<T> = T extends string ? { text: T } : { other: T };
export type Text = Chosen<\"x\">;
export function launch(): void {}
export const api = { launch };
export function makeApi() { return { launch, port: 1 }; }
export type Api = ReturnType<typeof makeApi>;
export const spread = { ...api, port: 2 };
export type Spread = typeof spread;
export enum Color { Red, Blue }
export namespace NS { export const inner = { ...spread }; export type T = Few }
export default { ...spread, start: 1 };
";

const USE: &str = "\
import fallback, { Sub, NS, api, spread, Color } from \"./types\";
import type { Conversation as Talk } from \"./schema\";
import * as types from \"./types\";
import type * as T from \"./types\";
export const talk = (c: Talk) => [c.promptCount, c.meta?.count];
export const sub = (s: Sub, l: T.Loud) => [s.run(), l.run(), Sub.make()];
export const both = (s: Sub) => [s.both(), Sub.both()];
export const special = (s: T.Special, d: T.Done) => [s.name, d.name, s.opt?.deep?.end];
export const mapped = (f: T.Few, l: T.Less, s: T.Some) => [f.id, l.name, s.opt];
export const algebra = (b: T.Both, e: T.Either, t: T.Table) => [b.extra, e.kind, t.left];
export const generic = (b: T.Box<string>, t: T.Text) => [b.value, t.text];
export const made = (a: T.Api, s: T.Spread) => [a.launch, a.port, s.port, s.launch];
api.launch(); spread.launch(); Color.Red.toFixed(); NS.inner.port; fallback.start; fallback.launch; types.launch();
";

/// `Conversation.promptCount` and every other form of a head.
fn project() -> Service {
    Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/schema.ts", SCHEMA),
        ("src/types.ts", TYPES),
        ("src/use.ts", USE),
    ]))
}

/// A name, by itself or as `FILE:NAME`, and a use of what it selects: its file, a
/// piece of its line, and the name in that.
type Pair = (&'static str, &'static str, &'static str, &'static str);

const OWN: &[Pair] = &[
    // Inferred from a schema, whose fields another schema declares.
    (
        "Conversation.promptCount",
        "src/use.ts",
        "[c.promptCount",
        "promptCount",
    ),
    // `meta` is optional, and its members are found as `?.` finds them.
    ("Conversation.meta", "src/use.ts", "c.meta", "meta"),
    (
        "Conversation.meta.count",
        "src/use.ts",
        "c.meta?.count",
        "count",
    ),
    // Inherited: by an instance, by a constructor, and from an interface.
    ("Sub.run", "src/use.ts", "s.run", "run"),
    ("Sub.make", "src/use.ts", "Sub.make", "make"),
    ("Special.name", "src/use.ts", "[s.name", "name"),
    ("Special.opt.deep.end", "src/use.ts", "deep?.end", "end"),
    // The instance side comes first.
    ("Sub.both", "src/use.ts", "s.both", "both"),
    // Mapped types.
    ("Few.id", "src/use.ts", "f.id", "id"),
    ("Less.name", "src/use.ts", "l.name", "name"),
    ("Some.opt", "src/use.ts", "s.opt]", "opt"),
    ("Table.left", "src/use.ts", "t.left", "left"),
    // An intersection, a union, generic and conditional aliases.
    ("Both.extra", "src/use.ts", "b.extra", "extra"),
    ("Either.kind", "src/use.ts", "e.kind", "kind"),
    ("Box.value", "src/use.ts", "b.value", "value"),
    ("Text.text", "src/use.ts", "t.text", "text"),
    // Values: an object with a shorthand property, one with a spread, and what
    // a function returns.
    ("api.launch", "src/use.ts", "api.launch", "launch"),
    ("spread.launch", "src/use.ts", "spread.launch", "launch"),
    ("Api.launch", "src/use.ts", "a.launch", "launch"),
    ("Api.port", "src/use.ts", "a.port", "port"),
    ("Spread.port", "src/use.ts", "s.port", "port"),
    ("Color.Red.toFixed", "src/use.ts", "Red.toFixed", "toFixed"),
    ("NS.inner.port", "src/use.ts", "inner.port", "port"),
    ("NS.T.id", "src/use.ts", "f.id", "id"),
    // Imported names, which only their file has.
    (
        "src/use.ts:Talk.promptCount",
        "src/use.ts",
        "[c.promptCount",
        "promptCount",
    ),
    (
        "src/use.ts:fallback.start",
        "src/use.ts",
        "fallback.start",
        "start",
    ),
    (
        "src/use.ts:fallback.launch",
        "src/use.ts",
        "fallback.launch",
        "launch",
    ),
    (
        "src/use.ts:types.launch",
        "src/use.ts",
        "types.launch",
        "launch",
    ),
    ("src/use.ts:T.Some.opt", "src/use.ts", "s.opt]", "opt"),
];

const PACKAGES: &[(&str, &str)] = &[
    (
        "node_modules/kit/package.json",
        r#"{"name":"kit","types":"index.d.ts"}"#,
    ),
    (
        "node_modules/kit/index.d.ts",
        "\
export interface State { count: number; }
export declare const state: State;
export declare function run(): string;
export declare class Client { connect(): boolean; static create(): Client; static both: 1; both: 2; }
export declare namespace Util { export function work(): void; }
export type Dual = { id: string };
export declare const Dual: { make(): Dual };
export declare enum Kind { One, Two }
export declare class Pack { static stat: 1; inst: 2 }
export declare namespace Pack { const val: 3; }
export * as deep from \"./deep\";
export { T as Renamed } from \"./deep\";
declare const chosen: { x: 1 };
export default chosen;
export interface Open { a: 1 }
export declare const unused: 1;
",
    ),
    (
        "node_modules/kit/deep.d.ts",
        "export declare const inner: 1;\nexport type T = { t: 1 };\n",
    ),
    (
        "node_modules/schemas/package.json",
        r#"{"name":"schemas","types":"index.d.ts"}"#,
    ),
    // How zod exports what it has.
    (
        "node_modules/schemas/index.d.ts",
        "import * as z from \"./external\";\nexport * from \"./external\";\nexport { z };\nexport default z;\n",
    ),
    (
        "node_modules/schemas/external.d.ts",
        "export * from \"./make\";\nexport type { output as infer } from \"./core\";\n",
    ),
    (
        "node_modules/schemas/core.d.ts",
        "export type output<T> = T extends { out: infer O } ? O : never;\n",
    ),
    (
        "node_modules/schemas/make.d.ts",
        "\
export declare function object<F>(fields: F): { out: F };
export declare function text(): { out: string };
export declare function text(size: number): { out: string };
",
    ),
    (
        "node_modules/legacy/package.json",
        r#"{"name":"legacy","types":"index.d.ts"}"#,
    ),
    (
        "node_modules/legacy/index.d.ts",
        "\
declare function legacy(): void;
declare namespace legacy { interface Options { deep: boolean } function go(): void; }
export = legacy;
",
    ),
];

const PACKAGE_USE: &str = "\
import * as kit from \"kit\";
import chosen, { run as start, Client, State, Dual } from \"kit\";
import { z } from \"schemas\";
import * as all from \"schemas\";
import legacy from \"legacy\";
kit.run(); start(); kit.state.count; kit.Util.work(); kit.Client.create().connect(); Client.both;
kit.Kind.One; kit.deep.inner; kit.default.x; chosen.x; kit.Pack.stat; kit.Pack.val; Dual.make(); kit.Dual.make();
export const read = (s: kit.State, t: State, d: kit.Dual, p: kit.Pack, r: kit.Renamed, o: kit.Open, c: Client) => [s.count, t.count, d.id, p.inst, r.t, o.b, c.both];
const schema = z.object({ name: all.text() });
export type Shape = z.infer<typeof schema>;
all.z.object({}); legacy(); legacy.go();
export const options: legacy.Options = { deep: true };
";

const PACKAGED: &[Pair] = &[
    // Exports of a package that no searched file declares: a value that an
    // import renames, a type, a namespace, a class, and what these have.
    ("src/use.ts:kit.run", "src/use.ts", "kit.run", "run"),
    ("src/use.ts:kit.run", "src/use.ts", "start();", "start"),
    (
        "src/use.ts:kit.State",
        "src/use.ts",
        "s: kit.State",
        "State",
    ),
    (
        "src/use.ts:kit.State.count",
        "src/use.ts",
        "s.count",
        "count",
    ),
    ("src/use.ts:kit.state", "src/use.ts", "kit.state", "state"),
    (
        "src/use.ts:kit.state.count",
        "src/use.ts",
        "state.count",
        "count",
    ),
    ("src/use.ts:kit.Util", "src/use.ts", "kit.Util", "Util"),
    (
        "src/use.ts:kit.Util.work",
        "src/use.ts",
        "Util.work",
        "work",
    ),
    (
        "src/use.ts:kit.Client",
        "src/use.ts",
        "kit.Client",
        "Client",
    ),
    (
        "src/use.ts:kit.Client.create",
        "src/use.ts",
        "Client.create",
        "create",
    ),
    (
        "src/use.ts:Client.create",
        "src/use.ts",
        "Client.create",
        "create",
    ),
    (
        "src/use.ts:kit.Client.connect",
        "src/use.ts",
        "connect",
        "connect",
    ),
    ("src/use.ts:kit.Client.both", "src/use.ts", "c.both", "both"),
    ("src/use.ts:kit.deep", "src/use.ts", "kit.deep", "deep"),
    (
        "src/use.ts:kit.deep.inner",
        "src/use.ts",
        "deep.inner",
        "inner",
    ),
    (
        "src/use.ts:kit.Renamed",
        "src/use.ts",
        "kit.Renamed",
        "Renamed",
    ),
    ("src/use.ts:kit.Renamed.t", "src/use.ts", "r.t", "t"),
    (
        "src/use.ts:kit.default",
        "src/use.ts",
        "kit.default",
        "default",
    ),
    ("src/use.ts:kit.default", "src/use.ts", "chosen.x", "chosen"),
    ("src/use.ts:kit.default.x", "src/use.ts", "chosen.x", "x"),
    ("src/use.ts:kit.Kind", "src/use.ts", "kit.Kind", "Kind"),
    ("src/use.ts:kit.Kind.One", "src/use.ts", "Kind.One", "One"),
    ("src/use.ts:kit.Pack", "src/use.ts", "p: kit.Pack", "Pack"),
    (
        "src/use.ts:kit.Pack.stat",
        "src/use.ts",
        "Pack.stat",
        "stat",
    ),
    ("src/use.ts:kit.Pack.val", "src/use.ts", "Pack.val", "val"),
    ("src/use.ts:kit.Pack.inst", "src/use.ts", "p.inst", "inst"),
    // Of a type and a value with one name an import has both, and a member of
    // the type comes first.
    ("src/use.ts:kit.Dual", "src/use.ts", "State, Dual", "Dual"),
    ("src/use.ts:kit.Dual.id", "src/use.ts", "d.id", "id"),
    (
        "src/use.ts:Dual.make",
        "src/use.ts",
        "kit.Dual.make",
        "make",
    ),
    // One that the project adds to.
    ("src/use.ts:kit.Open", "src/use.ts", "o: kit.Open", "Open"),
    ("src/use.ts:kit.Open.b", "src/use.ts", "o.b", "b"),
    // As zod has them: `z` is a module that exports what others declare.
    (
        "src/use.ts:z.object",
        "src/use.ts",
        "z.object({ name",
        "object",
    ),
    ("src/use.ts:z.infer", "src/use.ts", "z.infer", "infer"),
    ("src/use.ts:z.text", "src/use.ts", "all.text", "text"),
    ("src/use.ts:all.z", "src/use.ts", "all.z", "z"),
    (
        "src/use.ts:all.z.object",
        "src/use.ts",
        "all.z.object",
        "object",
    ),
    ("src/use.ts:Shape.name", "src/use.ts", "{ name", "name"),
    // A module that is one value, with a namespace.
    ("src/use.ts:legacy.go", "src/use.ts", "legacy.go", "go"),
    (
        "src/use.ts:legacy.Options",
        "src/use.ts",
        "legacy.Options",
        "Options",
    ),
    (
        "src/use.ts:legacy.Options.deep",
        "src/use.ts",
        "{ deep",
        "deep",
    ),
];

const MERGED: &[(&str, &str)] = &[
    (
        "src/a.ts",
        "\
export const User = { create() { return { id: 1 }; } };
export type User = { id: string };
export class Base { hello = \"ok\"; }
export class Hybrid extends Base { static own = 1; }
export namespace Hybrid { export const hello = 3; export const only = 4; }
export type Data = { tag: 1 };
export namespace Data { export type Row = { cell: 2 }; }
export namespace Types { export namespace Inner { export type Meta = { tag: number }; } }
",
    ),
    (
        "src/b.ts",
        "\
import { User, Hybrid } from \"./a\";
import type { Types, Data } from \"./a\";
import * as mod from \"./a\";
export const read = (u: User, h: Hybrid, m: Types.Inner.Meta, d: Data, r: Data.Row) => [u.id, h.hello, m.tag, d.tag, r.cell];
Hybrid.hello; Hybrid.only; Hybrid.own; User.create().id; mod.Hybrid.only;
export let other: mod.User;
",
    ),
    (
        "src/links.ts",
        "\
export { fn as launch, One as Single, Child as Small, Traffic as Lights, api as actions, val as count, val as default } from \"./d\";
export * from \"./d\";
",
    ),
    (
        "src/d.ts",
        "\
export type One = { left: string };
export const val = { id: 42 };
export function fn() { return 1; }
export const api = { fn };
export class Base { run() { return 3; } }
export class Child extends Base {}
export enum Traffic { Stop, Go }
export type Events = { \"user:created\": { timestamp: number }; \"full name\": string; [\"status\"]: 1 };
export const obj = { [\"status\"]: true };
",
    ),
    (
        "src/use.ts",
        "\
import * as links from \"./links\";
import first, { Small, Single, Lights, actions } from \"./links\";
import type { Events } from \"./d\";
import { obj } from \"./d\";
export const read = (e: Events, s: Small, o: Single) => [e[\"user:created\"].timestamp, e[\"full name\"], e.status, s.run(), o.left, obj.status, obj.toString()];
links.launch(); links.count; actions.fn(); links.default.id; first.id; Lights.Go; links.Lights.Stop; links.fn(); links.Small;
",
    ),
];

const JOINED: &[Pair] = &[
    // The declared type first, then the namespace, and then the constructor.
    ("src/b.ts:User.id", "src/b.ts", "u.id", "id"),
    ("src/b.ts:User.create", "src/b.ts", "User.create", "create"),
    ("src/b.ts:mod.User", "src/b.ts", "import { User", "User"),
    ("src/b.ts:mod.User.id", "src/b.ts", "u.id", "id"),
    ("src/b.ts:Hybrid.hello", "src/b.ts", "h.hello", "hello"),
    ("src/b.ts:mod.Hybrid.hello", "src/b.ts", "h.hello", "hello"),
    ("src/b.ts:Hybrid.only", "src/b.ts", "Hybrid.only", "only"),
    (
        "src/b.ts:mod.Hybrid.only",
        "src/b.ts",
        "mod.Hybrid.only",
        "only",
    ),
    ("src/b.ts:Hybrid.own", "src/b.ts", "Hybrid.own", "own"),
    ("src/b.ts:mod.Hybrid", "src/b.ts", "h: Hybrid", "Hybrid"),
    ("src/b.ts:Data.tag", "src/b.ts", "d.tag", "tag"),
    ("src/b.ts:Data.Row", "src/b.ts", "Data.Row", "Row"),
    ("src/b.ts:mod.Data.Row.cell", "src/b.ts", "r.cell", "cell"),
    ("src/b.ts:Types.Inner", "src/b.ts", "Types.Inner", "Inner"),
    (
        "src/b.ts:Types.Inner.Meta",
        "src/b.ts",
        "Inner.Meta",
        "Meta",
    ),
    (
        "src/b.ts:mod.Types.Inner.Meta.tag",
        "src/b.ts",
        "m.tag",
        "tag",
    ),
    // Exports of exports, renamed.
    (
        "src/use.ts:links.launch",
        "src/use.ts",
        "links.launch",
        "launch",
    ),
    ("src/use.ts:links.fn", "src/use.ts", "links.fn", "fn"),
    (
        "src/use.ts:links.count",
        "src/use.ts",
        "links.count",
        "count",
    ),
    (
        "src/use.ts:links.default",
        "src/use.ts",
        "links.default",
        "default",
    ),
    (
        "src/use.ts:links.default.id",
        "src/use.ts",
        "first.id",
        "id",
    ),
    (
        "src/use.ts:links.Small",
        "src/use.ts",
        "links.Small",
        "Small",
    ),
    ("src/use.ts:links.Small.run", "src/use.ts", "s.run", "run"),
    (
        "src/use.ts:links.Single.left",
        "src/use.ts",
        "o.left",
        "left",
    ),
    (
        "src/use.ts:links.Lights.Stop",
        "src/use.ts",
        "Lights.Stop",
        "Stop",
    ),
    ("src/use.ts:Lights.Go", "src/use.ts", "Lights.Go", "Go"),
    (
        "src/use.ts:links.actions.fn",
        "src/use.ts",
        "actions.fn",
        "fn",
    ),
    // Keys that are no names, and those that a computed name declares.
    (
        "src/d.ts:Events.user:created",
        "src/use.ts",
        "[\"user:created",
        "user:created",
    ),
    (
        "src/d.ts:Events.user:created.timestamp",
        "src/use.ts",
        "].timestamp",
        "timestamp",
    ),
    (
        "src/use.ts:Events.full name",
        "src/use.ts",
        "[\"full name",
        "full name",
    ),
    ("src/d.ts:Events.status", "src/use.ts", "e.status", "status"),
    (
        "src/use.ts:obj.status",
        "src/use.ts",
        "obj.status",
        "status",
    ),
    // What every object has.
    (
        "src/use.ts:obj.toString",
        "src/use.ts",
        "obj.toString",
        "toString",
    ),
];

/// The answer to a name is that of a position on a use, for every kind of
/// member: the same groups, the same coverage and the same exit code, in text
/// and in JSON.
#[test]
fn a_member_of_the_type_of_a_declaration_is_answered_as_at_a_use() {
    let packaged = [
        PACKAGES,
        &[
            ("tsconfig.json", STRICT),
            ("src/use.ts", PACKAGE_USE),
            (
                "src/open.ts",
                "import \"kit\";\ndeclare module \"kit\" { interface Open { b: 2 } }\n",
            ),
        ],
    ]
    .concat();
    let joined = [&[("tsconfig.json", STRICT)], MERGED].concat();
    let projects = [
        (project(), OWN),
        (Service::of(Fixture::new(&packaged)), PACKAGED),
        (Service::of(Fixture::new(&joined)), JOINED),
    ];
    let mut wrong = Vec::new();
    for (service, pairs) in &projects {
        for (name, file, line, member) in *pairs {
            let at = position(service, file, line, member);
            let (file, dotted) = match name.split_once(".ts:") {
                Some((file, name)) => (Some(format!("{file}.ts")), name),
                None => (None, *name),
            };
            let by_name = [
                &["--name", dotted][..],
                &file.as_deref().map_or(vec![], |file| vec![file]),
            ]
            .concat();
            let answer = |selection: &[&str], format: &[&str]| {
                let request = [&["--references"], selection, format].concat();
                Answer::of(service.run(&request))
            };
            let (used, found) = (answer(&["--at", &at], &[]), answer(&by_name, &[]));
            assert_eq!(used.stderr, "", "{at}");
            assert!(used.stdout.contains("\ngroup 1: "), "{at}: {}", used.stdout);
            let only = file.as_deref();
            let only = only.map(|file| format!("; candidates narrowed to {file}"));
            let head = |text: &str, subject: &str| {
                let text = text.replacen(only.as_deref().unwrap_or("\0"), "", 1);
                let (first, rows) = text.split_once('\n').unwrap_or((&text, ""));
                let start = format!("tsconfig.json: {subject} ");
                (first.replacen(&start, "", 1), rows.to_owned())
            };
            let expected = (used.code, head(&used.stdout, &format!("at {at}:")));
            let named = (found.code, head(&found.stdout, &format!("`{dotted}`")));
            if named != expected {
                wrong.push(format!(
                    "{name}: {}{}\n not {expected:?}",
                    found.stdout, found.stderr
                ));
                continue;
            }
            let json = |selection: &[&str]| -> Value {
                serde_json::from_str(&answer(selection, &["--json"]).stdout).unwrap()
            };
            let (by_position, by_name) = (json(&["--at", &at]), json(&by_name));
            assert_eq!(by_name["selection"]["name"]["name"], dotted);
            for field in ["outcome", "groups", "coverage", "unsearchedMembers"] {
                assert_eq!(by_name[field], by_position[field], "{name}: {field}");
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A module for each way to export: `export default` of a declaration, of an
/// expression and of a name, a renamed export, and those of other modules.
const EXPORTS: &[(&str, &str)] = &[
    (
        "src/declared.ts",
        "export default function made(): { id: 1 } { return { id: 1 }; }\nmade();\n",
    ),
    (
        "src/nameless.ts",
        "export default class { static one = 1; run() {} }\n",
    ),
    ("src/expression.ts", "export default { id: 1 };\n"),
    (
        "src/named.ts",
        "const value = { id: 1 };\nexport default value;\n",
    ),
    (
        "src/listed.ts",
        "const local = { id: 1 };\nexport { local as default, local as other };\nlocal.id;\n",
    ),
    (
        "src/both.ts",
        "interface Both { a: 1 }\nconst Both = { b: 1 };\nexport default Both;\n",
    ),
    (
        "src/star.ts",
        "\
export const starred = { a: 1 };
export interface Shape { a: 1 }
export class Klass { static own = 1; run() {} }
export namespace Klass { export const extra = 1; }
export enum Light { Stop, Go }
export namespace Light { export const all = 2; }
export namespace Deep { export namespace Er { export type T = 1; export const T = 2; } }
",
    ),
    (
        "src/again.ts",
        "\
export { default } from \"./declared\";
export { default as expression } from \"./expression\";
export { default as second, other as third } from \"./listed\";
export { default as flags } from \"pkg\";
export * from \"./star\";
export * as inner from \"./expression\";
import whole from \"./expression\";
export { whole };
import type { Shape as Mixed } from \"./star\";
const Mixed = 1;
export { Mixed, Mixed as Renamed };
",
    ),
    (
        "node_modules/pkg/package.json",
        "{\"name\":\"pkg\",\"version\":\"1.0.0\",\"types\":\"index.ts\"}",
    ),
    (
        "node_modules/pkg/index.ts",
        "\
export default { flag: true };
export interface Model { id: 1 }
export const Model = { create() {} };
const inside = { deep: 1 };
export { inside as renamed };
export * from \"./star\";
",
    ),
    (
        "node_modules/pkg/star.ts",
        "export const starred = { a: 1 };\n",
    ),
    (
        "node_modules/made/package.json",
        "{\"name\":\"made\",\"version\":\"1.0.0\",\"types\":\"index.d.ts\"}",
    ),
    (
        "node_modules/made/index.d.ts",
        "declare const _default: { flag: boolean };\nexport default _default;\n",
    ),
    (
        "src/use.ts",
        "\
import * as declared from \"./declared\";
import * as nameless from \"./nameless\";
import * as expression from \"./expression\";
import * as named from \"./named\";
import * as listed from \"./listed\";
import * as both from \"./both\";
import * as star from \"./star\";
import * as again from \"./again\";
import * as pkg from \"pkg\";
import * as made from \"made\";
import own from \"./expression\";
import settings, { Model } from \"pkg\";
declared.default();
nameless.default.one;
expression.default.id;
own.id;
named.default.id;
listed.default.id;
listed.other.id;
both.default.b;
declare const a: both.default;
star.starred.a;
star.Klass.own;
star.Klass.extra;
star.Light.Go;
star.Light.all;
star.Deep.Er.T.toFixed();
declare const b: star.Deep.Er.T;
again.default();
again.expression.id;
again.second.id;
again.third.id;
again.flags.flag;
again.starred.a;
again.inner.default.id;
again.whole.id;
declare const c: again.Shape;
again.Mixed.toFixed();
declare const d: again.Mixed;
again.Renamed.toFixed();
declare const e: again.Renamed;
pkg.default.flag;
settings.flag;
pkg.renamed.deep;
pkg.starred.a;
pkg.Model.create();
declare const f: pkg.Model;
Model.create();
made.default.flag;
export { a, b, c, d, e, f };
",
    ),
];

/// Every name after a module in `file`, up to each of its segments, with the
/// position of that segment in each use of it.
fn uses_through_modules(service: &Service, file: &str) -> BTreeMap<String, Vec<String>> {
    let text = std::fs::read_to_string(service.fixture.root.join(file)).unwrap();
    let mut uses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        if line.starts_with("import ") || !line.contains('.') {
            continue;
        }
        let name = line.rsplit(' ').next().unwrap();
        let start = line.len() - name.len();
        let name = name.trim_end_matches([';', '(', ')']);
        for (end, _) in name.match_indices('.').skip(1).chain([(name.len(), "")]) {
            let part = &name[..end];
            let column = start + part.rfind('.').unwrap() + 2;
            let place = format!("{file}:{}:{column}", number + 1);
            uses.entry(part.to_owned()).or_default().push(place);
        }
    }
    uses
}

/// What an answer to `--references` says of what it found.
fn found_groups(answer: &Value) -> Vec<Value> {
    answer["groups"].as_array().cloned().unwrap_or_default()
}

/// An export that a name selects through a module or a namespace has the
/// groups, the coverage and the exit code of its uses: of all of them together,
/// as a position on one asks for the type or for the value, and the name for
/// both.
#[test]
fn an_export_is_answered_by_name_as_at_its_uses() {
    let service = Service::of(Fixture::new(
        &[&[("tsconfig.json", STRICT)], EXPORTS].concat(),
    ));
    let uses = uses_through_modules(&service, "src/use.ts");
    for name in [
        "declared.default",
        "expression.default",
        "named.default",
        "listed.default",
        "again.default",
        "again.inner.default",
        "again.Mixed",
        "pkg.default",
        "pkg.renamed",
        "made.default",
        "star.Light.Go",
    ] {
        assert!(uses.contains_key(name), "{name}");
    }
    let mut wrong = Vec::new();
    for (name, places) in &uses {
        let json = |selection: &[&str]| -> (i32, Value) {
            let request = [&["--references", "--json"], selection].concat();
            let answer = Answer::of(service.run(&request));
            let value = serde_json::from_str(&answer.stdout);
            (answer.code, value.unwrap_or(Value::Null))
        };
        let (code, by_name) = json(&[&format!("src/use.ts:{name}")]);
        let mut expected: Vec<Value> = Vec::new();
        let mut coverages = Vec::new();
        for place in places {
            let (used, at) = json(&["--at", place]);
            assert_eq!(used, 0, "{place}: {at}");
            coverages.push(at["coverage"].clone());
            for group in found_groups(&at) {
                if !expected.contains(&group) {
                    expected.push(group);
                }
            }
        }
        assert!(!expected.is_empty(), "{name}");
        let found = found_groups(&by_name);
        let same = found.len() == expected.len()
            && found.iter().all(|group| expected.contains(group))
            && coverages.iter().all(|used| *used == by_name["coverage"])
            && code == 0;
        if !same {
            wrong.push(format!("{name}: exit {code}, {by_name}\n not {expected:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let found = ask(&service, "--references", &["src/use.ts:pkg.default"]);
    assert_eq!(
        found.stdout,
        "\
tsconfig.json: `pkg.default` 1 group, 6 occurrences in 2 files; candidates narrowed to src/use.ts; coverage lexical, complete
group 1: default, declared at node_modules/pkg/index.ts:1:8
src/again.ts:4:10 export default
src/again.ts:4:21 export (flags) default
src/use.ts:12:8 import (settings) default
src/use.ts:33:7 use (flags) default
src/use.ts:42:5 use default
src/use.ts:43:1 use (settings) default
"
    );
}

/// A module that is missing takes only its own exports with it. What another
/// module has beside them is found, and a name that only a star export of the
/// missing one could have is a failure, as at a use, and no miss.
#[test]
fn a_missing_module_fails_for_its_own_exports_alone() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/star.ts", "export const starred = { a: 1 };\n"),
        (
            "src/listed.ts",
            "export const here = 1;\nexport { gone } from \"./missing\";\nexport * from \"./star\";\n",
        ),
        (
            "src/stars.ts",
            "export const here = 1;\nexport * from \"./missing\";\nexport * from \"./star\";\n",
        ),
        (
            "src/use.ts",
            "\
import * as listed from \"./listed\";
import * as stars from \"./stars\";
listed.here;
listed.starred;
listed.gone;
stars.here;
stars.starred;
stars.other;
",
        ),
    ]));
    let missing = [
        position(&service, "src/listed.ts", "\"./missing\"", "\"./missing"),
        position(&service, "src/stars.ts", "\"./missing\"", "\"./missing"),
    ];
    for (name, places) in uses_through_modules(&service, "src/use.ts") {
        let by_name = [&*format!("src/use.ts:{name}")];
        let at = ["--at", &*places[0]];
        if matches!(&*name, "listed.gone" | "stars.other") {
            for selection in [&by_name[..], &at] {
                let text = unselected(&service, "--references", selection);
                let place = &missing[usize::from(name == "stars.other")];
                assert!(text.starts_with(&format!("{place}: ")), "{name}: {text}");
            }
            continue;
        }
        let named = document(&service, "--references", &by_name, 1);
        let used = document(&service, "--references", &at, 1);
        assert_eq!(used["outcome"], "partial");
        assert_eq!(found_groups(&used).len(), 1, "{used}");
        for field in ["outcome", "groups", "coverage"] {
            assert_eq!(named[field], used[field], "{name}: {field}");
        }
    }
}

const ONE_USER: &str = "\
export interface User { a: 1 }
export const User = { b: 1 };
export const Last = { b: 1 };
export type Last = { a: 1 };
export namespace NS { export interface Inner { c: 1 } export const Inner = { d: 1 }; }
export const Alone = 1;
";

/// A name asks for all that it names, the type and the value of one name too,
/// whichever is first, and a position for one of them. So the answer to a name
/// is that to the declaration's own `FILE:NAME`, and all of those at its uses.
#[test]
fn a_name_selects_both_the_type_and_the_value_that_have_it() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/one.ts", ONE_USER),
        (
            "src/use.ts",
            "\
import * as m from \"./one\";
declare const user: m.User;
m.User.b;
declare const last: m.Last;
m.Last.b;
declare const inner: m.NS.Inner;
m.NS.Inner.d;
export { user, last, inner };
",
        ),
    ]));
    let groups = |selection: &[&str]| {
        let answer = document(&service, "--references", selection, 0);
        assert_eq!(answer["outcome"], "complete");
        found_groups(&answer)
    };
    let uses = uses_through_modules(&service, "src/use.ts");
    for name in ["User", "Last", "NS.Inner"] {
        let named = groups(&[&format!("src/use.ts:m.{name}")]);
        assert_eq!(named.len(), 2, "{name}");
        assert_eq!(groups(&[&format!("src/one.ts:{name}")]), named, "{name}");
        let places = &uses[&format!("m.{name}")];
        assert_eq!(places.len(), 2, "{name}");
        let mut used: Vec<Value> = places.iter().flat_map(|at| groups(&["--at", at])).collect();
        assert_eq!(used.len(), 2, "{name}");
        used.sort_by_key(|group| named.iter().position(|named| named == group));
        assert_eq!(used, named, "{name}");
    }
    assert_eq!(groups(&["NS.Inner"]), groups(&["src/one.ts:NS.Inner"]));
}

/// Where a name selects several, each row has what selects all that it stands
/// for: a position for one symbol, and for a type and a value with one name
/// the name in a file, since a position selects one of them.
#[test]
fn what_an_ambiguous_answer_prints_selects_all_that_it_stands_for() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/one.ts", ONE_USER),
        (
            "src/two.ts",
            "\
export const User = { e: 1 };
export type User = { f: 1 };
export namespace NS { export const Inner = 1; }
export const Last = 1;
export const Alone = 2;
export namespace Within { export interface User { g: 1 } }
",
        ),
        (
            "src/three.ts",
            "import * as m from \"./one\";\nexport { m };\nexport type A = [m.User, m.Last, m.NS.Inner];\nexport const a = [m.User, m.Last, m.NS.Inner, m.Alone];\n",
        ),
        (
            "src/four.ts",
            "import * as m from \"./two\";\nexport { m };\nexport type A = m.User;\nexport const a = [m.User, m.Last, m.NS.Inner, m.Alone];\n",
        ),
    ]));
    let groups = |selection: &[&str]| {
        let answer = document(&service, "--references", selection, 0);
        found_groups(&answer)
    };
    for (name, expected) in [
        (
            "m.User",
            // `User` in the second file is a name in `Within` too.
            [
                "  src/one.ts:1:18 (no position on it: src/one.ts:User selects it)",
                "  src/two.ts:1:14 (no position on it: src/four.ts:m.User selects it)",
            ],
        ),
        (
            "m.Last",
            [
                "  src/one.ts:3:14 (no position on it: src/one.ts:Last selects it)",
                "  src/two.ts:4:14 (position only)",
            ],
        ),
        (
            "m.NS.Inner",
            [
                "  src/one.ts:5:40 (no position on it: src/one.ts:NS.Inner selects it)",
                "  src/two.ts:3:36 (position only)",
            ],
        ),
        (
            "NS.Inner",
            [
                "  src/one.ts:5:40 (no position on it: src/one.ts:NS.Inner selects it)",
                "  src/two.ts:3:36 NS.Inner",
            ],
        ),
        (
            "m.Alone",
            [
                "  src/one.ts:6:14 (position only)",
                "  src/two.ts:5:14 (position only)",
            ],
        ),
    ] {
        let text = unselected(&service, "--references", &[name]);
        let mut rows: Vec<&str> = text.lines().skip(1).collect();
        rows.sort_unstable();
        assert_eq!(rows, expected, "{name}");
        let answer = document(&service, "--references", &[name], 1);
        let candidates = answer["candidates"].as_array().unwrap();
        assert_eq!(candidates.len(), 2, "{name}");
        for candidate in candidates {
            let anchor = &candidate["anchor"];
            let named = &candidate["named"]["name"];
            let selection = match anchor.is_null() {
                false => vec![
                    "--at".to_owned(),
                    format!(
                        "{}:{}:{}",
                        anchor["file"].as_str().unwrap(),
                        anchor["line"],
                        anchor["column"]
                    ),
                ],
                true => vec![format!(
                    "{}:{}",
                    named["file"].as_str().unwrap(),
                    named["name"].as_str().unwrap()
                )],
            };
            let selection: Vec<&str> = selection.iter().map(String::as_str).collect();
            let declared = found_groups(&serde_json::json!({"groups": [candidate]}));
            let mut all: Vec<Value> = Vec::new();
            for group in groups(&selection) {
                all.extend(group["declarations"].as_array().unwrap().iter().cloned());
            }
            assert_eq!(Value::Array(all), declared[0]["declarations"], "{name}");
        }
    }
}

/// What a package or a library declares and no file uses has no use to compare
/// with: its declaration alone, and a complete search.
#[test]
fn a_name_that_nothing_uses_is_a_group_without_occurrences() {
    let files = [
        PACKAGES,
        &[("tsconfig.json", STRICT), ("src/use.ts", PACKAGE_USE)],
    ];
    let service = Service::of(Fixture::new(&files.concat()));
    let found = ask(&service, "--references", &["src/use.ts:kit.unused"]);
    assert_eq!(
        (found.code, &*found.stdout),
        (
            0,
            "\
tsconfig.json: `kit.unused` 1 group, 0 occurrences in 0 files; candidates narrowed to src/use.ts; coverage lexical, complete
group 1: unused, declared at node_modules/kit/index.d.ts:16:22
"
        ),
        "{}",
        found.stderr
    );
    let found = ask(&service, "--references", &["src/use.ts:kit.run.bind"]);
    let (first, group) = found.stdout.split_once('\n').unwrap();
    assert!(
        first.contains("`kit.run.bind` 1 group, 0 occurrences in 0 files"),
        "{first}"
    );
    assert!(group.starts_with("group 1: bind, declared at "), "{group}");
    let calls = |selection: &[&str]| {
        let filters = ["--calls", "--no-tests"];
        ask(&service, "--references", &[selection, &filters].concat()).stdout
    };
    let at = position(&service, "src/use.ts", "z.object({ name", "object");
    assert_eq!(
        calls(&["src/use.ts:z.object"]).split_once('\n').unwrap().1,
        calls(&["--at", &at]).split_once('\n').unwrap().1,
    );
}

const ASSIGNED: &str = "\
export function widget() {}
widget.displayName = \"W\";
widget[\"toString\"] = () => \"own\" as const;
export type Component = typeof widget;
export const suite = { widget };
export interface Props { as?: typeof widget; list: { of: Component } }
export type Mixed = typeof widget & { extra: 1 };
export type Either = typeof widget | { displayName: 1 };
export type Generic<T extends typeof widget> = { of: T };
export class Holder { static view = widget; }
export const make = () => widget;
export type Made = ReturnType<typeof make>;
export const arrow = () => {};
arrow.label = 1;
export const typed: () => void = () => {};
export let loose = () => {};
loose.label = 1;
export function outside() {}
export function set() { outside.label = 1; }
export function merged() {}
export namespace merged { export let label: number; }
merged.label = 1;
export function Panel() {}
Panel.displayName = \"P\";
export type Panel = { displayName: 1 };
";

/// TypeScript binds a property that is assigned to a function as an export of
/// that, which this does not. So each way to the function is the same failure,
/// and none says that there is no such member, or gives the one of a library
/// that it hides. What the binder does not take for one is no failure: its
/// `tsc` 7.0.2 says of each `label` below that it does not exist.
#[test]
fn a_property_assigned_to_a_function_is_the_same_failure_by_every_route() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", ASSIGNED),
        (
            "src/b.ts",
            "import * as mod from \"./a\";\nimport { widget, Panel } from \"./a\";\nexport { mod, widget, Panel };\n",
        ),
    ]));
    let place = |line, name| position(&service, "src/a.ts", line, name);
    let shown = place("widget.displayName", "displayName");
    let hides = position(&service, "src/a.ts", "widget[\"toString", "\"toString");
    let label = place("arrow.label", "label");
    for operation in ["--references", "--type"] {
        for (name, at) in [
            ("widget.displayName", &shown),
            ("Component.displayName", &shown),
            ("suite.widget.displayName", &shown),
            ("Props.as.displayName", &shown),
            ("Props.list.of.displayName", &shown),
            ("Mixed.displayName", &shown),
            ("Either.displayName", &shown),
            ("Generic.of.displayName", &shown),
            ("Holder.view.displayName", &shown),
            ("Made.displayName.length", &shown),
            ("src/b.ts:widget.displayName", &shown),
            ("src/b.ts:mod.widget.displayName", &shown),
            ("src/b.ts:mod.suite.widget.displayName", &shown),
            ("widget.toString", &hides),
            ("Component.toString", &hides),
            ("src/b.ts:mod.widget.toString", &hides),
            ("arrow.label", &label),
        ] {
            let text = unselected(&service, operation, &[name]);
            assert_eq!(
                text,
                format!(
                    "{at}: a member that an assignment to a function declares is not supported\n"
                ),
                "{operation} {name}"
            );
            let failed = document(&service, operation, &[name], 1);
            assert_eq!(failed["outcome"], "error", "{failed}");
        }
        for name in ["typed.label", "loose.label", "outside.label"] {
            let text = unselected(&service, operation, &[name]);
            assert!(text.contains(" has no member label\n"), "{name}: {text}");
        }
        // The namespace declares it, and the type that has the function's name,
        // of which the assignment is no use. An export of a namespace may be
        // read as a member, and the two places that are type errors are gaps
        // of a search for one.
        for name in [
            "merged.label",
            "src/b.ts:mod.merged.label",
            "src/b.ts:Panel.displayName",
        ] {
            let found = ask(&service, operation, &[name]);
            assert_eq!(found.stderr, "", "{name}");
            if operation == "--references" && name.ends_with("label") {
                let gap = format!(
                    "gap: error_type: property and applicable index signature are absent (2 places: {}, {})\n",
                    place("loose.label", "label"),
                    place("outside.label", "label"),
                );
                assert!(found.stdout.contains(&gap), "{name}: {}", found.stdout);
                assert_eq!(found.code, 1, "{name}");
            } else {
                assert_eq!(found.code, 0, "{name}: {}", found.stdout);
            }
        }
    }
    let inherited = ask(&service, "--type", &["widget.name"]);
    assert_eq!(inherited.code, 0, "{}", inherited.stderr);
}

const KEYED: &str = "\
export function action() {}
action.toString = () => \"own\" as const;
export type Read = Readonly<typeof action>;
export type Loose = Partial<typeof action>;
export type Picked = Pick<typeof action, \"toString\">;
export type Left = Omit<typeof action, \"length\">;
export const copy = { ...action };
export const frozen = Object.freeze(action);
export const suite = { action };
export const other = { a: 1 };
export function keyed() {}
const key = \"toString\" as const;
keyed[key] = () => \"keyed\" as const;
export const keys = { name: \"valueOf\" } as const;
export const arrow = () => {};
arrow[keys.name] = () => 1;
export function outer() {}
export namespace outer { export function inner() {} export const plain = 1; }
outer.inner.toString = () => \"inner\" as const;
export namespace N { export function first() {} }
export namespace N { first.toString = () => \"first\" as const; }
export namespace ns { export function fn() {} }
ns.fn.toString = () => \"none\" as const;
export const typed: () => void = () => {};
typed.toString = () => \"none\" as const;
export function hidden() {}
{ const hidden = { toString: () => \"none\" }; hidden.toString = () => \"none\"; }
{ hidden.valueOf = () => 1; }
export function guard() {}
guard.toString = (): \"guard\" => \"guard\";
";

const KEYED_USE: &str = "\
import { action, copy, frozen, keyed, arrow, outer, N, ns, typed, hidden, other, guard } from \"./a\";
import type { Read, Loose, Picked, Left } from \"./a\";
declare const read: Read;
declare const loose: Loose;
declare const picked: Picked;
declare const left: Left;
export const own: \"own\"[] = [action.toString(), read.toString(), picked.toString(), left.toString()];
export const may: \"own\" | undefined = loose.toString?.();
export const copied: \"own\"[] = [copy.toString(), frozen.toString()];
export const by: \"keyed\" = keyed.toString();
export const one: number = arrow.valueOf();
export const inner: \"inner\" = outer.inner.toString();
export const first: \"first\" = N.first.toString();
export const block: number = hidden.valueOf();
export const guards: \"guard\" = guard.toString();
export const library: string[] = [ns.fn.toString(), typed.toString(), hidden.toString(), outer.toString()];
other.toString();
";

/// A property that is assigned to a function is the same failure at a use as by
/// its name, though every function inherits one with that name, in what is made
/// of the type of the function too, and whether its key is written or computed.
/// Each use below has the type that its `tsc` 7.0.2 checks: those of what the
/// binder does not take for a declaration (`getInitializerSymbol`), as in a
/// namespace alone, have the member of the library.
#[test]
fn a_property_assigned_to_a_function_hides_the_one_of_the_library() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", KEYED),
        ("src/b.ts", KEYED_USE),
    ]));
    let declared = |line, name| position(&service, "src/a.ts", line, name);
    let own = declared("action.toString", "toString");
    let by_key = declared("keyed[key]", "key");
    let inner = declared("outer.inner.toString", "toString");
    let first = declared("first.toString", "toString");
    for (name, at) in [
        ("action.toString", &own),
        ("read.toString", &own),
        ("Read.toString", &own),
        ("loose.toString", &own),
        ("Loose.toString", &own),
        ("picked.toString", &own),
        ("Picked.toString", &own),
        ("left.toString", &own),
        ("Left.toString", &own),
        ("copy.toString", &own),
        ("frozen.toString", &own),
        ("src/a.ts:suite.action.toString", &own),
        ("keyed.toString", &by_key),
        ("arrow.valueOf", &declared("arrow[keys.name]", "keys.name")),
        ("outer.inner.toString", &inner),
        ("N.first.toString", &first),
        ("hidden.valueOf", &declared("hidden.valueOf", "valueOf")),
        ("guard.toString", &declared("guard.toString", "toString")),
    ] {
        let failure =
            format!("{at}: a member that an assignment to a function declares is not supported\n");
        for operation in ["--references", "--type"] {
            let text = unselected(&service, operation, &[name]);
            assert_eq!(text, failure, "{operation} {name}");
            let is_used = !name.contains(':') && !name.starts_with(char::is_uppercase)
                || name == "N.first.toString";
            if is_used {
                let last = name.rsplit('.').next().unwrap();
                let used = position(&service, "src/b.ts", name, last);
                let text = unselected(&service, operation, &["--at", &used]);
                assert_eq!(text, failure, "{operation} {name} at {used}");
            }
        }
    }
    // The search of the library's member cannot tell whether those are of it.
    for (name, uses) in [
        ("ns.fn.toString", "[ns.fn.toString"),
        ("typed.toString", " typed.toString"),
        ("hidden.toString", " hidden.toString"),
        ("outer.toString", " outer.toString"),
        ("other.toString", "other.toString"),
    ] {
        let at = position(&service, "src/b.ts", uses, "toString");
        let named = document(&service, "--references", &[&format!("src/b.ts:{name}")], 1);
        let used = document(&service, "--references", &["--at", &at], 1);
        assert_eq!(named["outcome"], "partial", "{name}");
        assert_eq!(named["groups"], used["groups"], "{name}");
        assert_eq!(named["coverage"], used["coverage"], "{name}");
        let group = named["groups"][0].to_string();
        assert!(group.contains("lib.es5.d.ts"), "{name}: {group}");
        let (_, place) = at.split_once(':').unwrap();
        let (line, _) = place.split_once(':').unwrap();
        assert!(
            group.contains(&format!("\"line\":{line}}}")),
            "{name}: {group}"
        );
        let gaps = named["coverage"]["gaps"].to_string();
        assert!(
            gaps.contains("expando_semantics_required"),
            "{name}: {gaps}"
        );
        assert_eq!(ask(&service, "--type", &["--at", &at]).code, 0, "{name}");
    }
    let plain = ask(&service, "--references", &["src/b.ts:outer.plain"]);
    assert_eq!(plain.code, 0, "{}", plain.stderr);
}

const SAME_NAMES: &str = "\
export interface Props { \"a-b\": string; label: string; toString(): string }
export function Chip() {}
Chip[\"a-b\"] = 1;
Chip.label = 2;
Chip.toString = () => \"own\";
export const props: Props = { \"a-b\": \"\", label: \"\" };
export const read = [props[\"a-b\"], props.label, props.toString()];
export const own = [Chip[\"a-b\"], Chip.label, Chip.toString()];
";

/// The places of a property that is assigned to a function are of no other
/// member with its name, and the search of such a one says nothing of them: the
/// property has a symbol of its own (the language server of `tsc` 7.0.2 finds
/// these places).
#[test]
fn a_property_assigned_to_a_function_is_no_use_of_another_member() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", SAME_NAMES),
    ]));
    for (member, places) in [
        (
            "a-b",
            &["src/a.ts:1:27", "src/a.ts:6:32", "src/a.ts:7:29"][..],
        ),
        (
            "label",
            &["src/a.ts:1:41", "src/a.ts:6:42", "src/a.ts:7:42"],
        ),
        ("toString", &["src/a.ts:1:56", "src/a.ts:7:55"]),
    ] {
        let answer = document(&service, "--references", &[&format!("Props.{member}")], 0);
        assert_eq!(answer["outcome"], "complete", "{member}: {answer}");
        let groups = answer["groups"].as_array().unwrap();
        assert_eq!(groups.len(), 1, "{member}: {answer}");
        let found: Vec<String> = groups[0]["occurrences"]
            .as_array()
            .unwrap()
            .iter()
            .map(|occurrence| {
                let at = &occurrence["location"];
                let start = &at["start"];
                let file = at["file"].as_str().unwrap();
                format!("{file}:{}:{}", start["line"], start["column"])
            })
            .collect();
        assert_eq!(found, places, "{member}");
    }
}

const COMBINED: &str = "\
export function Button() { return 1; }
Button.label = \"x\";
export const made = Object.assign(Button, { Root: 1 });
export type Both = typeof Button & { own: number };
declare const both: Both;
export const sum: number = made.Root + both.own;
export const label: string = made.label;
";

/// What a function is combined with keeps its members, though the function has
/// an assigned one, which stays a failure by each way to it (`tsc` 7.0.2
/// accepts every use).
#[test]
fn a_member_beside_a_property_assigned_to_a_function_is_found() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", COMBINED),
    ]));
    for (name, line, member, used) in [
        ("made.Root", "{ Root", "Root", "made.Root"),
        ("Both.own", "{ own", "own", "both.own"),
    ] {
        let declared = position(&service, "src/a.ts", line, member);
        let at = position(&service, "src/a.ts", used, member);
        let text = ask(&service, "--references", &[name]);
        let uses = ask(&service, "--references", &["--at", &at]);
        assert_eq!((text.code, uses.code), (0, 0), "{name}: {}", text.stderr);
        let (_, groups) = answered(&text.stdout, &format!("`{name}`"));
        let (_, same) = answered(&uses.stdout, &format!("at {at}:"));
        assert_eq!(groups, same, "{name}");
        let expected = format!("{declared} declaration {member}\n{at} use {member}\n");
        assert!(groups.ends_with(&expected), "{name}: {groups}");
    }
    let assigned = position(&service, "src/a.ts", "Button.label", "label");
    let failure = format!(
        "{assigned}: a member that an assignment to a function declares is not supported\n"
    );
    let at = position(&service, "src/a.ts", "made.label", "label");
    for selection in [&["made.label"][..], &["Both.label"], &["--at", &at]] {
        let text = unselected(&service, "--references", selection);
        assert_eq!(text, failure, "{selection:?}");
    }
}

/// Of a type and a value with one name the type is asked first, and what is
/// said of either is where that is declared.
#[test]
fn an_answer_belongs_to_the_side_of_a_name_that_was_asked() {
    let joined = [&[("tsconfig.json", STRICT)], MERGED].concat();
    let service = Service::of(Fixture::new(&joined));
    let place = |line, name| position(&service, "src/a.ts", line, name);
    let user = place("type User", "User");
    for (name, at, ty) in [
        ("src/b.ts:mod.User", &user, "User"),
        (
            "src/b.ts:mod.User.id",
            &place("{ id: string", "id"),
            "string",
        ),
        (
            "src/b.ts:mod.User.create",
            &place("{ create", "create"),
            "() => { id: number; }",
        ),
        (
            "src/b.ts:mod.Hybrid",
            &place("class Hybrid", "Hybrid"),
            "Hybrid",
        ),
        (
            "src/b.ts:Hybrid.hello",
            &place("{ hello", "hello"),
            "string",
        ),
        (
            "src/b.ts:mod.Hybrid.hello",
            &place("{ hello", "hello"),
            "string",
        ),
        ("src/b.ts:Hybrid.only", &place("only = 4", "only"), "4"),
        ("src/b.ts:Hybrid.own", &place("own = 1", "own"), "number"),
        ("src/b.ts:mod.Data.tag", &place("{ tag: 1", "tag"), "1"),
    ] {
        let answer = ask(&service, "--type", &[name]);
        let expected = format!("TYPE\n{at}\n{ty}\n");
        assert_eq!(answer.stdout, expected, "{name}: {}", answer.stderr);
    }
    // The value is declared first, and an import selects it.
    for name in ["src/b.ts:User.ids", "User.ids"] {
        for operation in ["--references", "--type"] {
            let text = unselected(&service, operation, &[name]);
            let list = format!("tsparse --type --expand --project tsconfig.json --at {user}");
            assert!(
                text.contains(&format!(
                    "the type of User, at {user}, has no member ids\n  see its members with: {list}\n"
                )),
                "{text}"
            );
            let table = follow(&service, &list).stdout;
            assert!(
                table.starts_with(&format!("{user} type User: {{ id: string; }}\n")),
                "{table}"
            );
        }
    }
    let text = unselected(&service, "--references", &["src/b.ts:mod.User.ids"]);
    assert!(
        text.contains(" --expand --project tsconfig.json src/b.ts:mod.User\n"),
        "{text}"
    );
}

/// An `import type` beside a value with its name is a type and a value of one
/// symbol, and has the members of both (`tsc` 7.0.2 accepts every use).
#[test]
fn an_imported_type_beside_a_value_has_the_members_of_both() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/shape.ts", "export interface Shape { a: number }\n"),
        (
            "src/both.ts",
            "import type { Shape as T } from \"./shape\";\nconst T = { v: \"\" };\nexport { T };\n",
        ),
        (
            "src/use.ts",
            "\
import * as both from \"./both\";
import { T } from \"./both\";
export const through = (t: both.T): number => t.a;
export const named = (t: T): number => t.a;
export const values: string[] = [both.T.v, T.v];
",
        ),
    ]));
    let a = position(&service, "src/shape.ts", "{ a", "a");
    let v = position(&service, "src/both.ts", "{ v", "v");
    let of_type = position(&service, "src/use.ts", "=> t.a", "a");
    let of_value = position(&service, "src/use.ts", "both.T.v", "v");
    for head in ["src/use.ts:both.T", "src/use.ts:T", "src/both.ts:T"] {
        for (member, declared, used, ty) in [
            ("a", &a, &of_type, "number"),
            ("v", &v, &of_value, "string"),
        ] {
            let name = format!("{head}.{member}");
            let typed = ask(&service, "--type", &[&name]);
            assert_eq!(typed.stdout, format!("TYPE\n{declared}\n{ty}\n"), "{name}");
            let named = document(&service, "--references", &[&name], 0);
            let at_use = document(&service, "--references", &["--at", used], 0);
            assert_eq!(named["groups"], at_use["groups"], "{name}");
        }
    }
}

/// What a value of the same name is made of says nothing of a miss in the type:
/// one of type `any`, or with an index signature, has every name or none.
#[test]
fn a_miss_is_of_the_side_that_was_asked_first() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export type X = { key: string };
export const X: any = {};
export const Y: Record<string, number> = {};
export type Y = { key: string };
export type Z = { key: string };
export const Z = { branch: { child: 1 } };
export type Any = any;
export const Any = { key: 1 };
",
        ),
        (
            "src/b.ts",
            "import * as m from \"./a\";\nimport { X, Y, Z, Any } from \"./a\";\nexport { m, X, Y, Z, Any };\n",
        ),
    ]));
    let place = |line, name| position(&service, "src/a.ts", line, name);
    let module = position(&service, "src/b.ts", "as m", "m");
    for (name, at) in [
        ("X", place("type X", "X")),
        ("Y", place("type Y", "Y")),
        ("Z", place("type Z", "Z")),
    ] {
        let expand = "see its members with: tsparse --type --expand --project tsconfig.json";
        for operation in ["--references", "--type"] {
            for file in ["", "src/b.ts:"] {
                let text = unselected(&service, operation, &[&format!("{file}{name}.wrong")]);
                let says = format!(
                    "; the type of {name}, at {at}, has no member wrong\n  {expand} --at {at}\n"
                );
                assert!(text.contains(&says), "{file}{name}: {text}");
            }
            let text = unselected(&service, operation, &[&format!("src/b.ts:m.{name}.wrong")]);
            let says = format!(
                "; the type of m.{name}, by m at {module}, has no member wrong\n  {expand} src/b.ts:m.{name}\n"
            );
            assert!(text.contains(&says), "{name}: {text}");
            prints_what_works(&service, operation, &text);
        }
    }
    // The value goes further.
    let text = unselected(&service, "--references", &["src/b.ts:m.Z.branch.wrong"]);
    assert!(
        text.contains("; the type of m.Z.branch, by m at "),
        "{text}"
    );
    let text = unselected(&service, "--references", &["src/b.ts:m.Any.wrong"]);
    assert!(text.contains(" is any"), "{text}");
}

/// A namespace of types alone has members and no type: what it lacks is missing,
/// and the command shows where it is declared.
#[test]
fn a_member_that_a_namespace_lacks_is_a_miss() {
    let joined = [&[("tsconfig.json", STRICT)], MERGED].concat();
    let service = Service::of(Fixture::new(&joined));
    let place = |line, name| position(&service, "src/a.ts", line, name);
    let show = "see its declaration with: tsparse --show --project tsconfig.json --at";
    let types = place("namespace Types", "Types");
    let inner = place("namespace Inner", "Inner");
    let module = position(&service, "src/b.ts", "as mod", "mod");
    let named = position(&service, "src/b.ts", "{ Types", "Types");
    for (name, expected) in [
        (
            "src/b.ts:mod.Types.Missing",
            format!("mod.Types, by mod at {module}, has no member Missing\n  {show} {types}\n"),
        ),
        (
            "src/b.ts:mod.Types.Inner.Missing",
            format!(
                "mod.Types.Inner, by mod at {module}, has no member Missing\n  {show} {inner}\n"
            ),
        ),
        (
            "src/b.ts:Types.Missing",
            format!("Types, at {named}, has no member Missing\n  {show} {types}\n"),
        ),
        (
            "Types.Inner.Missing",
            format!("Types.Inner, at {inner}, has no member Missing\n  {show} {inner}\n"),
        ),
    ] {
        for operation in ["--references", "--type"] {
            let text = unselected(&service, operation, &[name]);
            assert!(text.ends_with(&format!("; {expected}")), "{name}: {text}");
            let missed = document(&service, operation, &[name], 1);
            assert_eq!(missed["outcome"], "not_found");
            assert_eq!(missed["member"]["head"]["namespace"], true);
            prints_what_works(&service, operation, &text);
        }
    }
}

/// Every command in `text`, and the selector of every row, answers when it is
/// given to `operation`, and of a row what it is printed for.
fn prints_what_works(service: &Service, operation: &str, text: &str) {
    for command in commands(text) {
        let next = follow(service, command);
        assert_eq!(next.code, 0, "{command}: {}", next.stderr);
    }
    for (place, says) in rows(text) {
        let selected = |selector: &str| {
            follow(
                service,
                &format!("tsparse {operation} --project tsconfig.json {selector}"),
            )
        };
        // A search has the name in the declaration, which the brackets or the
        // quotes of a key are before.
        let line = &place[..=place.rfind(':').unwrap()];
        let is_it = |answer: &Answer| match operation {
            "--type" => answer.stdout.lines().any(|line| line == place),
            _ => answer.stdout.contains(&format!(" declared at {line}")),
        };
        let Some(rest) = says.strip_prefix("(no position on it: ") else {
            let answer = selected(&format!("--at {place}"));
            assert!(
                answer.code == 0 && is_it(&answer),
                "{place} {says}: {}{}",
                answer.stdout,
                answer.stderr
            );
            continue;
        };
        let selector = rest.strip_suffix(" selects it)").unwrap();
        // A place without a selector says that it does not select it.
        let (selector, selects) = match selector.starts_with("a position on a use of it") {
            true => (format!("--at {place}"), false),
            false => (selector.to_owned(), true),
        };
        let answer = selected(&selector);
        let found = match (operation, selects) {
            // The position is one of the value.
            ("--references", false) => answer.stdout.contains("; coverage member, "),
            _ => answer.code == 0 && is_it(&answer),
        };
        assert_eq!(
            found, selects,
            "{place} {says}: {}{}",
            answer.stdout, answer.stderr
        );
    }
}

const SHAPES: &str = "\
export type Heads = { no: number };
export const obj = { [\"status\"]: true, plain: 1 };
export type Original = { [\"code\"]: \"ok\" };
export class Sides { run() {} static both = 1; both = 1; }
export type Events = { \"user:created\": { timestamp: number }; \"full name\": { first: string } };
export namespace Space { export type Only = 1; }
declare function it(name: string, check: () => void): void;
export function launch() {}
it(\"one\", () => { const client = { launch }; client.launch(); });
it(\"two\", () => { const client = { launch }; client.launch(); });
export const named = { deep: { launch } };
named.deep.launch();
export const keys = { \"a key\": { launch } };
keys[\"a key\"].launch();
";

/// Whatever an answer prints to go on with works in the operation that prints
/// it: for keys that no `FILE:NAME` can hold, for computed names, for shorthand
/// properties and for what no position selects.
#[test]
fn what_a_miss_or_an_ambiguous_answer_prints_works() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", SHAPES),
        (
            "src/b.ts",
            "import * as a from \"./a\";\nexport type Heads = { yes: 1 };\nexport { a };\n",
        ),
    ]));
    let mut kinds = [0; 3];
    for name in [
        &["Heads.status"][..],
        &["Heads.code"],
        &["Heads.plain"],
        &["Heads.both"],
        &["Heads.launch"],
        &["Heads.Only"],
        &["--name", "Events.user:created.id", "src/a.ts"],
        &["--name", "Events.user:created.timestamp.nope"],
        &["--name", "a.Events.full name.nope", "src/b.ts"],
        &["src/b.ts:a.Space.nope"],
        &["src/b.ts:a.nope"],
        &["src/b.ts:Events.nope"],
        &["Space.nope"],
        &["client.launch"],
        &["Sides.both"],
    ] {
        for operation in ["--references", "--type"] {
            let text = unselected(&service, operation, name);
            prints_what_works(&service, operation, &text);
            kinds[0] += commands(&text).len();
            kinds[1] += rows(&text).len();
            kinds[2] += text.matches(" --name ").count();
        }
    }
    // The checks above saw something.
    assert!(kinds.iter().all(|&count| count > 2), "{kinds:?}");
    let text = unselected(&service, "--type", &["Heads.status"]);
    let at = position(&service, "src/a.ts", "[\"status", "[");
    let row = format!("  {at} (position only)\n");
    assert!(text.ends_with(&row), "{text}");
    let text = unselected(&service, "--references", &["client.launch"]);
    assert_eq!(
        text,
        "\
tsconfig.json: `client.launch` matches 2 symbols; each row says what selects it
  src/a.ts:9:36 (no position on it: a position on a use of it, such as x.launch, selects it)
  src/a.ts:10:36 (no position on it: a position on a use of it, such as x.launch, selects it)
"
    );
    // `--show` and a shorthand property name what no `FILE:NAME` can.
    let text = unselected(
        &service,
        "--show",
        &["--name", "Events.user:created", "src/a.ts"],
    );
    let command =
        "tsparse --references --project tsconfig.json --name Events.user:created src/a.ts";
    assert!(text.contains(&format!(" with: {command}\n")), "{text}");
    assert_eq!(follow(&service, command).code, 0);
    let missed = document(
        &service,
        "--show",
        &["--name", "Events.user:created", "src/a.ts"],
        1,
    );
    assert_eq!(missed["head"]["name"], "Events");
}

/// A miss counts members, though those with one selector are one row.
#[test]
fn a_miss_counts_the_members_with_the_name() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", SHAPES),
    ]));
    for (name, count, says) in [
        // `both` and `static both`.
        (
            "Heads.both",
            2,
            "2 declarations have the name both, among them:",
        ),
        // The function and four shorthand properties.
        (
            "Heads.launch",
            5,
            "5 declarations have the name launch, among them:",
        ),
        ("Heads.plain", 1, "1 declaration has the name plain:"),
    ] {
        for operation in ["--references", "--type"] {
            let text = unselected(&service, operation, &[name]);
            assert!(text.contains(&format!("\n  {says}\n")), "{text}");
            let missed = document(&service, operation, &[name], 1);
            assert_eq!(missed["member"]["declaredCount"], count, "{name}");
        }
    }
}

/// `--show` and the searches have one answer to what a name begins with.
#[test]
fn a_name_begins_with_the_same_head_for_a_show_and_a_search() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "export namespace Out { export type In = { deep: 1 }; }\nexport type Lone = 1;\n",
        ),
        (
            "src/b.ts",
            "import { Out as Named } from \"./a\";\nimport { Gone } from \"./gone\";\nexport const used: Named.In | Gone = { deep: 1 };\n",
        ),
    ]));
    for (name, file, head) in [
        ("Out.In.nope", None, Some("Out.In")),
        ("Out.nope", None, Some("Out")),
        // An import is a declaration in the outline of its file.
        ("Named.nope", None, Some("Named")),
        ("Named.nope", Some("src/b.ts"), Some("Named")),
        ("Out.nope", Some("src/b.ts"), None),
        ("Lone.", None, None),
        ("Lone..nope", None, None),
        (".Lone.nope", None, None),
    ] {
        let args = [&["--name", name][..], file.as_slice()].concat();
        let shown = document(&service, "--show", &args, 1);
        let searched = document(&service, "--references", &args, 1);
        let head = head.map_or(Value::Null, Value::from);
        assert_eq!(shown["head"]["name"], head, "{name}: {shown}");
        assert_eq!(
            searched["member"]["head"]["name"], head,
            "{name}: {searched}"
        );
    }
    let text = unselected(&service, "--references", &["--name", "Lone."]);
    assert_eq!(
        text,
        "tsconfig.json: no declaration matches `Lone.`; one of its parts is empty\n"
    );
    let text = unselected(&service, "--references", &["--name", "Lone.", "src/b.ts"]);
    assert!(text.ends_with("; one of its parts is empty\n"), "{text}");
    // An import of a missing module is a head, whose search says what is missing.
    let shown = document(&service, "--show", &["src/b.ts:Gone.nope"], 1);
    assert_eq!(shown["head"]["name"], "Gone");
    let text = unselected(&service, "--references", &["src/b.ts:Gone.nope"]);
    assert!(text.starts_with("src/b.ts:2:"), "{text}");
}

/// A head that cannot be asked is a failure though another one has the member,
/// in whichever file it comes first, and a name in one file asks that alone.
#[test]
fn a_head_that_fails_beside_one_that_has_the_member_is_a_failure() {
    let has = "export type Widget = { displayName: string };\nexport declare const user: Widget;\nuser.displayName;\n";
    let fails = "export function Widget() {}\nWidget.displayName = \"label\";\n";
    for (first, second, good, bad) in [
        (has, fails, "src/a.ts", "src/b.ts"),
        (fails, has, "src/b.ts", "src/a.ts"),
    ] {
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", STRICT),
            ("src/a.ts", first),
            ("src/b.ts", second),
        ]));
        for operation in ["--references", "--type"] {
            for name in [
                "Widget.displayName".to_owned(),
                format!("{bad}:Widget.displayName"),
            ] {
                let text = unselected(&service, operation, &[&name]);
                assert!(text.starts_with(&format!("{bad}:2:8: ")), "{name}: {text}");
            }
        }
        let narrowed = format!("{good}:Widget.displayName");
        let typed = ask(&service, "--type", &[&narrowed]);
        assert_eq!(typed.stdout, format!("TYPE\n{good}:1:24\nstring\n"));
        // The assignment is of the function's own.
        let found = ask(&service, "--references", &[&narrowed]);
        assert_eq!(found.code, 0, "{}", found.stderr);
        let (first, _) = found.stdout.split_once('\n').unwrap();
        assert!(first.ends_with("; coverage member, complete"), "{first}");
        assert!(
            found.stdout.ends_with(&format!(
                "\n{good}:1:24 declaration displayName\n{good}:3:6 use displayName\n"
            )),
            "{}",
            found.stdout
        );
    }
}

/// What a declaration contains is found by that alone, whatever its type has.
#[test]
fn containment_decides_first() {
    let service = project();
    // `Loud` declares its own `run`, and `Base` a static and an instance `both`.
    let own = ask(&service, "--references", &["Loud.run"]);
    let at = position(
        &service,
        "src/types.ts",
        "{ run(): number { return 2",
        "run",
    );
    let declared = ask(&service, "--references", &[&at]);
    assert_eq!(
        answered(&own.stdout, "`Loud.run`"),
        answered(&declared.stdout, &format!("at {at}:"))
    );
    assert_eq!(
        unselected(&service, "--references", &["Base.both"]),
        "\
tsconfig.json: `Base.both` matches 2 symbols; select one with --at FILE:LINE:COLUMN
  src/types.ts:1:90 Base.both
  src/types.ts:1:113 Base.both
"
    );
}

/// The type is the one that the member has through the head, at the position
/// of the member's declaration.
#[test]
fn a_type_is_the_one_the_member_has_through_the_head() {
    let service = project();
    let schema = |line, name| position(&service, "src/schema.ts", line, name);
    let types = |line, name| position(&service, "src/types.ts", line, name);
    let count = schema("promptCount: num", "promptCount");
    let launch = types("api = { launch", "launch");
    for (name, place, expected) in [
        ("Conversation.promptCount", &count, "number"),
        (
            "Conversation.meta",
            &schema("num, meta", "meta"),
            "{ count: number; } | undefined",
        ),
        (
            "Conversation.meta.count",
            &schema("{ count", "count"),
            "number",
        ),
        ("Some.id", &types("{ id", "id"), "number | undefined"),
        ("Sub.run", &types("} run", "run"), "() => number"),
        ("Sub.make", &types("static make", "make"), "() => Sub"),
        (
            "Either.kind",
            &types("{ kind: \"a\"", "kind"),
            "\"a\" | \"b\"",
        ),
        ("api.launch", &launch, "() => void"),
        ("src/use.ts:Talk.promptCount", &count, "number"),
        (
            "src/use.ts:types.launch",
            &types("function launch", "launch"),
            "() => void",
        ),
        ("src/use.ts:T.Few", &types("type Few", "Few"), "Few"),
    ] {
        let answer = ask(&service, "--type", &[name]);
        assert_eq!(answer.stderr, "", "{name}");
        assert_eq!(answer.code, 0, "{name}");
        assert_eq!(
            answer.stdout,
            format!("TYPE\n{place}\n{expected}\n"),
            "{name}"
        );
    }
}

const ONE: &str = "\
export type Props = { size: number; only: string };
export type Conf = { deep: { end: 1 } };
export type Dict = Record<string, number>;
export const loose: any = {};
export let opaque: unknown;
export class Hidden { #secret = 1; peek() { return this.#secret; } }
export class Under extends Hidden {}
export namespace Space { export const one = 1; }
export function comp() {}
comp.displayName = \"c\";
export const inner = { deep: { size: 1 } };
";

const TWO: &str = "\
export type Props = { size: string };
import { Props as Aliased } from \"./one\";
export namespace A { export type Same = Pick<Aliased, \"size\">; }
export namespace B { export type Same = Partial<Aliased>; }
export const use = (a: Aliased, p: Props) => [a.size, p.size, a.only];
";

/// Two files that share names, and heads without the member asked for.
fn misses() -> Service {
    Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/one.ts", ONE),
        ("src/two.ts", TWO),
    ]))
}

/// Different members behind one name are listed by what selects each, and one
/// member through several heads is one answer.
#[test]
fn several_members_are_ambiguous_and_one_through_several_heads_is_not() {
    let service = misses();
    let listed = unselected(&service, "--references", &["Props.size"]);
    assert_eq!(
        listed,
        "\
tsconfig.json: `Props.size` matches 2 symbols; select one with --at FILE:LINE:COLUMN
  src/one.ts:1:23 (position only)
  src/two.ts:1:23 (position only)
"
    );
    for ((place, _), uses) in rows(&listed).into_iter().zip([1, 1]) {
        let found = ask(&service, "--references", &["--at", place]);
        assert_eq!(found.code, 0, "{}", found.stderr);
        let text = found.stdout;
        assert_eq!(text.matches(" use size").count(), uses, "{text}");
    }
    let ambiguous = document(&service, "--references", &["Props.size"], 1);
    assert_eq!(ambiguous["outcome"], "ambiguous");
    assert_eq!(ambiguous["candidates"].as_array().unwrap().len(), 2);
    // One of the two has it, and two have the same one.
    for (name, first) in [
        ("Props.only", "src/one.ts:1:37"),
        ("Same.size", "src/one.ts:1:23"),
    ] {
        let found = ask(&service, "--references", &[name]);
        assert_eq!(found.code, 0, "{name}: {}", found.stderr);
        let group = found.stdout.lines().nth(1).unwrap();
        assert!(group.ends_with(&format!("declared at {first}")), "{group}");
    }
    // The one member has two types, and its position gives the first.
    let listed = unselected(&service, "--type", &["Same.size"]);
    assert_eq!(
        listed,
        "\
tsconfig.json: selection matches 2 type targets; select one with --at FILE:LINE:COLUMN, or as its row says
  src/one.ts:1:23 (position only)
  src/one.ts:1:23 (no position on it: src/two.ts:B.Same.size selects it)
"
    );
    for (selection, ty) in [
        ("src/one.ts:1:23", "number"),
        ("src/two.ts:B.Same.size", "number | undefined"),
    ] {
        assert_eq!(
            ask(&service, "--type", &[selection]).stdout,
            format!("TYPE\nsrc/one.ts:1:23\n{ty}\n")
        );
    }
}

/// A miss names the head and the segment that its type lacks, and what it
/// prints works as printed.
#[test]
fn a_miss_says_which_type_lacks_which_member() {
    let service = misses();
    let list = "see its members with: tsparse --type --expand --project tsconfig.json";
    for (name, expected) in [
        (
            "Conf.nope",
            format!("; the type of Conf, at src/one.ts:2:13, has no member nope\n  {list} --at src/one.ts:2:13\n"),
        ),
        (
            "Conf.deep.only",
            format!(
                "; the type of Conf.deep, by Conf at src/one.ts:2:13, has no member only
  {list} src/one.ts:Conf.deep
  1 declaration has the name only:
  src/one.ts:1:37 (position only)
"
            ),
        ),
        (
            "Props.end",
            format!(
                "; none of the 2 declarations of Props has it: the type of Props, at src/one.ts:1:13, has no member end
  {list} --at src/one.ts:1:13
  1 declaration has the name end:
  src/one.ts:2:30 (position only)
"
            ),
        ),
        // An index signature declares no member.
        (
            "Dict.nope",
            format!(
                "; the type of Dict, at src/one.ts:3:13, has no member nope, but an index signature that a use of nope reads
  {list} --at src/one.ts:3:13
"
            ),
        ),
        (
            "loose.nope",
            "; the type of loose, at src/one.ts:4:14, is any, which has no members to find\n".into(),
        ),
        (
            "opaque.nope",
            "; the type of opaque, at src/one.ts:5:12, is unknown, which has no members to find\n".into(),
        ),
        (
            "Space.nope",
            "; Space, at src/one.ts:8:18, has no member nope
  see its declaration with: tsparse --show --project tsconfig.json --at src/one.ts:8:18
"
            .into(),
        ),
        ("Gone.nope", "; nothing declares `Gone`\n".into()),
        // First those in the file of the head, and then those like it.
        (
            "Under.size",
            format!(
                "; the type of Under, at src/one.ts:7:14, has no member size
  {list} --at src/one.ts:7:14
  3 declarations have the name size:
  src/one.ts:1:23 (position only)
  src/one.ts:11:32 inner.deep.size
  src/two.ts:1:23 (position only)
"
            ),
        ),
    ] {
        for operation in ["--references", "--type"] {
            let text = unselected(&service, operation, &[name]);
            assert_eq!(
                text,
                format!("tsconfig.json: no declaration matches `{name}`{expected}")
            );
            for command in commands(&text) {
                let next = follow(&service, command);
                assert_eq!(next.code, 0, "{command}: {}", next.stderr);
            }
            for (place, _) in rows(&text) {
                let found = ask(&service, operation, &["--at", place]);
                assert_eq!(found.code, 0, "{place}: {}", found.stderr);
            }
            let missed = document(&service, operation, &[name], 1);
            assert_eq!(missed["outcome"], "not_found");
            let argv = missed["next"]["argv"].as_array();
            assert_eq!(argv.is_some(), !commands(&text).is_empty(), "{missed}");
        }
    }
    let missed = document(&service, "--references", &["Conf.deep.only"], 1);
    assert_eq!(
        missed["member"],
        serde_json::json!({
            "head": {
                "name": "Conf",
                "anchor": {"file": "src/one.ts", "line": 2, "column": 13},
                "count": 1,
                "found": "Conf.deep",
                "missing": "only",
                "members": {"name": {"name": "Conf.deep", "file": "src/one.ts"}},
            },
            "declared": [{
                "file": "src/one.ts",
                "selector": null,
                "anchor": {"file": "src/one.ts", "line": 1, "column": 37},
                "search": {"file": "src/one.ts", "line": 1, "column": 37},
            }],
            "declaredCount": 1,
        })
    );
}

/// A name narrowed to a file finds what that imports, and a miss there names the
/// search that finds what another file declares.
#[test]
fn a_miss_in_one_file_names_the_search_without_it() {
    let service = misses();
    let text = unselected(&service, "--references", &["src/one.ts:Same.size"]);
    let command = "tsparse --references --project tsconfig.json --name Same.size";
    assert!(
        text.starts_with(&format!(
            "\
tsconfig.json: no declaration matches `Same.size`; candidates narrowed to src/one.ts; nothing there declares or imports `Same`
  another file declares Same; search without src/one.ts with: {command}
"
        )),
        "{text}"
    );
    assert_eq!(follow(&service, command).code, 0);
    let text = unselected(&service, "--type", &["src/one.ts:Same.size"]);
    assert!(
        text.contains(" with: tsparse --type --project tsconfig.json --name Same.size\n"),
        "{text}"
    );
    // No command where that search does not find the name.
    let asked = "src/two.ts:Conf.deep.nope";
    let text = unselected(&service, "--references", &[asked]);
    let says = "another file declares Conf; a search without src/two.ts finds no Conf.deep.nope";
    assert!(text.contains(&format!("\n  {says} either\n")), "{text}");
    assert!(commands(&text).is_empty(), "{text}");
    let missed = document(&service, "--references", &[asked], 1);
    assert_eq!(missed["member"]["elsewhere"], "Conf");
    assert_eq!(missed["member"]["elsewhereLacks"], true);
    let text = unselected(&service, "--references", &["src/two.ts:Aliased.nope"]);
    assert!(
        text.contains("; the type of Aliased, at src/two.ts:2:19, has no member nope\n"),
        "{text}"
    );
    for command in commands(&text) {
        assert_eq!(follow(&service, command).code, 0, "{command}");
    }
}

/// Where the search of all files fails, nothing says that it finds no such name.
/// It is named as one to ask, and says itself why it fails.
#[test]
fn a_miss_in_one_file_names_the_search_without_it_that_fails() {
    let service = misses();
    let assigned = position(&service, "src/one.ts", "comp.displayName", "displayName");
    for operation in ["--references", "--type"] {
        let asked = "src/two.ts:comp.displayName";
        let text = unselected(&service, operation, &[asked]);
        let command =
            format!("tsparse {operation} --project tsconfig.json --name comp.displayName");
        let search =
            format!("another file declares comp; search without src/two.ts with: {command}");
        assert_eq!(
            text,
            format!(
                "\
tsconfig.json: no declaration matches `comp.displayName`; candidates narrowed to src/two.ts; nothing there declares or imports `comp`
  {search}
"
            )
        );
        let missed = document(&service, operation, &[asked], 1);
        assert_eq!(missed["member"]["elsewhere"], "comp");
        assert_eq!(missed["member"]["elsewhereLacks"], Value::Null);
        let failed = follow(&service, &command);
        assert_eq!(failed.code, 1);
        assert_eq!(
            failed.stderr,
            format!(
                "{assigned}: a member that an assignment to a function declares is not supported\n"
            )
        );
    }
}

/// A private name is found in the class that declares it, where uses of it are.
#[test]
fn a_private_name_is_a_member() {
    let service = misses();
    let by_class = ask(&service, "--references", &["Hidden.#secret"]);
    let inherited = ask(&service, "--references", &["Under.#secret"]);
    assert_eq!(by_class.code, 0, "{}", by_class.stderr);
    assert_eq!(
        answered(&by_class.stdout, "`Hidden.#secret`"),
        answered(&inherited.stdout, "`Under.#secret`")
    );
}

/// What cannot be judged is a located failure, and never a missing member.
#[test]
fn a_type_that_cannot_be_established_is_a_failure() {
    let service = misses();
    for operation in ["--references", "--type"] {
        // TypeScript declares it by the assignment, which this does not.
        let text = unselected(&service, operation, &["comp.displayName"]);
        assert_eq!(
            text,
            "src/one.ts:10:6: a member that an assignment to a function declares is not supported\n"
        );
        let text = unselected(&service, operation, &["comp.other"]);
        assert!(text.contains(" has no member other\n"), "{text}");
    }
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
import { Gone } from \"./gone\";
export interface Child extends Gone { own: 1 }
export type Via = { a: Gone; b: { c: 1 } };
",
        ),
    ]));
    for name in ["Child.other", "Via.a.other", "src/a.ts:Gone.other"] {
        let text = unselected(&service, "--references", &[name]);
        assert!(text.starts_with("src/a.ts:1:"), "{name}: {text}");
        assert!(!text.contains("no member"), "{name}: {text}");
    }
    // What needs no missing module is found, and the search is partial.
    let found = ask(&service, "--references", &["Via.b.c"]);
    assert_eq!(found.code, 1);
    assert!(
        found
            .stdout
            .starts_with("tsconfig.json: `Via.b.c` 1 group, "),
        "{}{}",
        found.stdout,
        found.stderr
    );
}

/// `--show` asks for no type: it names the search that does, and does not say
/// that there is such a member.
#[test]
fn show_names_the_search_for_a_member_of_a_type() {
    let service = misses();
    for (name, head, command) in [
        ("Conf.deep.end", "Conf", "--name Conf.deep.end"),
        ("Conf.nope", "Conf", "--name Conf.nope"),
        ("src/one.ts:Conf.deep", "Conf", "src/one.ts:Conf.deep"),
        (
            "src/two.ts:Aliased.size",
            "Aliased",
            "src/two.ts:Aliased.size",
        ),
    ] {
        let text = unselected(&service, "--show", &[name]);
        let command = format!("tsparse --references --project tsconfig.json {command}");
        let line = format!("`{head}` is declared; ask its type for the rest with: {command}");
        assert!(text.lines().any(|found| found == line), "{text}");
        let missed = document(&service, "--show", &[name], 1);
        assert_eq!(missed["outcome"], "not_found");
        assert_eq!(missed["head"]["name"], head);
        assert_eq!(missed["head"]["next"]["argv"][1], "--references");
        let code = i32::from(name == "Conf.nope");
        assert_eq!(follow(&service, &command).code, code, "{command}");
    }
    let text = unselected(&service, "--show", &["Gone.nope"]);
    assert_eq!(text, "tsconfig.json: no declaration matches `Gone.nope`\n");
}

/// Several selections, filters and JSON give what each gives alone.
#[test]
fn a_member_of_a_type_is_one_of_several_selections() {
    let service = project();
    let several = ask(
        &service,
        "--references",
        &["src/use.ts:Talk.promptCount,Talk.nope,sub"],
    );
    assert_eq!(several.code, 1);
    assert!(
        several
            .stdout
            .contains("`Talk.promptCount` 1 group, 2 occurrences"),
        "{}",
        several.stdout
    );
    assert!(
        several.stdout.contains("has no member nope"),
        "{}",
        several.stdout
    );
    let at = position(&service, "src/use.ts", "api.launch", "launch");
    for filters in [
        &["--calls"][..],
        &["--file", "src/use.ts"],
        &["--no-tests", "--calls"],
    ] {
        let by_name = ask(
            &service,
            "--references",
            &[&["--name", "api.launch"], filters].concat(),
        );
        let by_position = ask(
            &service,
            "--references",
            &[&["--at", &at], filters].concat(),
        );
        assert_eq!(by_name.code, 0, "{}", by_name.stderr);
        assert_eq!(
            answered(&by_name.stdout, "`api.launch`"),
            answered(&by_position.stdout, &format!("at {at}:"))
        );
    }
}

/// No position on a shorthand property selects it, so its name does, where the
/// object has one: what `return { launch }` gives has none.
#[test]
fn a_shorthand_property_is_searched_by_the_name_of_its_object() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export function launch() {}
export function make() { return { launch }; }
export const nested = { deep: { launch } };
nested.deep.launch(); make().launch();
",
        ),
        (
            "src/b.ts",
            "export function lone() {}\nexport const made = (() => ({ lone }))();\n",
        ),
    ]));
    let text = ask(&service, "--references", &["launch"]).stdout;
    let command = "tsparse --references --project tsconfig.json src/a.ts:nested.deep.launch";
    assert!(
        text.contains(&format!(
            "\n  2 shorthand properties declare launch, the first at src/a.ts:2:35; search nested.deep.launch with: {command}\n"
        )),
        "{text}"
    );
    let found = follow(&service, command);
    assert!(
        found
            .stdout
            .ends_with("\nsrc/a.ts:3:33 declaration, use launch\nsrc/a.ts:4:13 use launch\n"),
        "{}{}",
        found.stdout,
        found.stderr
    );
    let found = document(&service, "--references", &["launch"], 0);
    let members = &found["unsearchedMembers"]["selectors"];
    assert_eq!(members[0].get("named"), None);
    assert_eq!(members[1]["named"], "nested.deep.launch");
}

/// A name that a declaration contains selects that, so it is not given for
/// another member.
#[test]
fn a_name_that_containment_decides_is_not_given_for_a_shorthand_property() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export function launch() {}
export namespace Other { export const api: object = { launch() {} }; }
export const api = { launch };
",
        ),
    ]));
    let text = ask(&service, "--references", &["launch"]).stdout;
    assert!(
        text.contains(
            "\n  a shorthand property declares launch at src/a.ts:3:22; a position on a use of it, such as x.launch, searches it\n"
        ),
        "{text}"
    );
}

/// Every name and command is that of the directory asked from, where the names
/// of the project's files are others.
#[test]
fn answers_from_another_directory_print_what_works_there() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export function launch() {}
export const api = { launch };
export const other = { launch };
export type Api = typeof api;
api.launch();
",
        ),
    ]));
    let directory = service.fixture.root.join("src");
    let from = |command: &str| {
        let binary = Path::new(env!("CARGO_BIN_EXE_tsparse")).parent().unwrap();
        let path = format!("{}:{}", binary.display(), std::env::var("PATH").unwrap());
        let mut shell = Command::new("sh");
        shell.current_dir(&directory);
        shell.args(["-c", command]).env("PATH", path);
        shell.env("TSPARSE_SERVICE_DIR", &service.runtime);
        shell.env("TSPARSE_SERVICE_IDLE_SECS", support::service::IDLE_SECS);
        Answer::of(shell.output().unwrap())
    };
    for (asked, code, printed) in [
        ("--references --name launch", 0, "a.ts:api.launch"),
        ("--references --name Api.launch", 0, ""),
        ("--references --name Api.nope", 1, "--expand"),
        ("--references --name Nothing.launch", 1, ""),
        ("--type --name Api.nope", 1, "--expand"),
        ("--type --name Api.launch", 0, ""),
        ("--show --name Api.launch", 1, "--references"),
        ("--show --name Api.launch a.ts", 1, "--references"),
    ] {
        let answer = from(&format!("tsparse {asked} --project ../tsconfig.json"));
        let text = format!("{}{}", answer.stdout, answer.stderr);
        assert_eq!(answer.code, code, "{asked}: {text}");
        assert!(!text.contains("src/a.ts"), "{asked}: {text}");
        let commands = commands(&text);
        assert!(
            printed.is_empty() || commands.iter().any(|command| command.contains(printed)),
            "{asked}: {text}"
        );
        for command in commands {
            let found = from(command);
            // A show that misses in one file also names the show of the same
            // name in every file, and no declaration contains it there either.
            let misses = command.contains("--show") && command.contains("Api.launch");
            assert_eq!(found.code, i32::from(misses), "{command}: {}", found.stderr);
        }
    }
}

const UNIONS: &str = "\
export type Shape = { kind: \"a\"; r: number } | { kind: \"b\"; w: number };
export type Three = { kind: \"a\"; r: number; deep: { end: 1 } } | { kind: \"b\"; r: string } | { kind: \"c\" } | null | undefined;
export type Mixed = { on: 1 } | boolean | { off: 1 };
export interface Row { cell: { value: string } | null; list?: { only: 1 } | { other: 1 } }
export const value: Row = { cell: null };
export function use(shape: Shape, three: Three, mixed: Mixed, row: Row) {
  if (shape.kind === \"a\") shape.r;
  if (three && \"r\" in three) three.r;
  if (three?.kind === \"a\") three.deep.end;
  if (typeof mixed === \"object\" && \"on\" in mixed) mixed.on;
  row.cell?.value;
  if (row.list && \"only\" in row.list) row.list.only;
}
";

/// The member that some alternatives of a union have is what a use has once it
/// is narrowed to them. TypeScript 7.0.2 gives each use below without an error,
/// and none of the members on the union itself.
#[test]
fn a_member_of_some_alternatives_of_a_union_is_found_and_says_of_how_many() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", UNIONS),
    ]));
    for (name, line, member, says, ty) in [
        (
            "Shape.r",
            "shape.r;",
            "r;",
            "`Shape.r` in 1 of 2 alternatives:",
            "number",
        ),
        // null and undefined are no alternatives.
        (
            "Three.r",
            "three.r;",
            "r;",
            "`Three.r` in 2 of 3 alternatives:",
            "string | number",
        ),
        // true and false are one.
        (
            "Mixed.on",
            "mixed.on;",
            "on;",
            "`Mixed.on` in 1 of 3 alternatives:",
            "1",
        ),
        // The segment in the middle says so too.
        (
            "Three.deep.end",
            "three.deep.end;",
            "end;",
            "`Three.deep.end`, `Three.deep` in 1 of 3 alternatives:",
            "1",
        ),
        (
            "Row.list.only",
            "row.list.only;",
            "only;",
            "`Row.list.only` in 1 of 2 alternatives:",
            "1",
        ),
    ] {
        let named = ask(&service, "--references", &[name]);
        assert_eq!(named.code, 0, "{name}: {}", named.stderr);
        let (rest, rows) = answered(&named.stdout, says);
        let at = {
            let (row, text) = UNIONS
                .lines()
                .enumerate()
                .find(|(_, text)| text.contains(line))
                .unwrap();
            let start = text.find(line).unwrap() + line.rfind(member).unwrap();
            format!("src/a.ts:{}:{}", row + 1, start + 1)
        };
        let used = ask(&service, "--references", &["--at", &at]);
        let (used_rest, used_rows) = answered(&used.stdout, &format!("at {at}:"));
        assert_eq!((rest, rows), (used_rest, used_rows), "{name}");
        let typed = ask(&service, "--type", &[name]);
        assert_eq!(typed.code, 0, "{name}: {}", typed.stderr);
        let (header, answer) = typed.stdout.split_once('\n').unwrap();
        assert!(header.starts_with("TYPE — "), "{header}");
        assert!(
            header.ends_with(says.rsplit_once("` ").unwrap().1.trim_end_matches(':')),
            "{name}: {header}"
        );
        assert_eq!(answer.trim_end().rsplit('\n').next(), Some(ty), "{name}");
    }
    let found = document(&service, "--references", &["Three.deep.end"], 0);
    assert_eq!(
        found["alternatives"],
        serde_json::json!([{"name": "Three.deep", "count": 1, "total": 3}])
    );
    let found = document(&service, "--type", &["Shape.r"], 0);
    assert_eq!(
        found["alternatives"],
        serde_json::json!([{"name": "Shape.r", "count": 1, "total": 2}])
    );
    // What every alternative has is the property of the union.
    let every = document(&service, "--references", &["Shape.kind"], 0);
    assert_eq!(every.get("alternatives"), None);
    let missed = unselected(&service, "--references", &["Shape.nope"]);
    assert!(
        missed.contains("the type of Shape, at src/a.ts:1:13, has no member nope"),
        "{missed}"
    );
}

/// The longest head that has the member answers, and a miss is about the
/// longest of all.
#[test]
fn a_shorter_head_is_asked_where_a_longer_one_has_no_such_member() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", UNIONS),
    ]));
    let named = ask(&service, "--references", &["value.cell.value"]);
    assert_eq!(named.code, 0, "{}", named.stderr);
    let row = ask(&service, "--references", &["Row.cell.value"]);
    let (_, rows) = answered(&named.stdout, "`value.cell.value`");
    let (_, of_row) = answered(&row.stdout, "`Row.cell.value`");
    assert_eq!(rows, of_row);
    assert!(rows.contains("src/a.ts:11:13 use value"), "{rows}");
    let typed = ask(&service, "--type", &["value.cell.value"]);
    assert_eq!(typed.stdout, "TYPE\nsrc/a.ts:4:32\nstring\n");
    let missed = unselected(&service, "--references", &["value.cell.nope"]);
    assert!(
        missed.contains("the type of value.cell, at src/a.ts:5:29, is null, which has no members"),
        "{missed}"
    );
    // A head whose type cannot be established ends the search, though a shorter
    // one has the member.
    let broken = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/b.ts",
            "\
export interface Conf { bad: { x: number } }
export const conf: Conf = { bad: missing.value };
",
        ),
    ]));
    let failed = unselected(&broken, "--references", &["conf.bad.x"]);
    assert!(failed.starts_with("src/b.ts:2:"), "{failed}");
}

/// Each count says which part of the name it belongs to.
#[test]
fn each_part_of_a_name_says_how_many_alternatives_have_it() {
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        (
            "src/a.ts",
            "\
export type Item = { cell: { name: string } | { id: number } | { name: boolean } } | { skip: true };
export function read(i: Item) { if (\"cell\" in i && \"name\" in i.cell) return i.cell.name; }
",
        ),
    ]));
    let (own, head) = (
        "`Item.cell.name` in 2 of 3 alternatives",
        "`Item.cell` in 1 of 2 alternatives",
    );
    let found = ask(&service, "--references", &["Item.cell.name"]);
    assert_eq!(found.code, 0, "{}", found.stderr);
    // A search begins with the name that it answers.
    let start = format!("tsconfig.json: {own}, {head}: 3 groups, 3 occurrences in 1 file;");
    assert!(found.stdout.starts_with(&start), "{}", found.stdout);
    let both = format!("{head}, {own}");
    let typed = ask(&service, "--type", &["Item.cell.name"]);
    let head = format!("TYPE — {both}\n");
    assert!(typed.stdout.starts_with(&head), "{}", typed.stdout);
    let table = ask(&service, "--type", &["--expand", "Item.cell.name"]);
    let head = format!("string | boolean — {both}\n");
    assert!(table.stdout.ends_with(&head), "{}", table.stdout);
    // The document has them in the order of the name.
    let found = document(&service, "--type", &["Item.cell.name"], 0);
    assert_eq!(
        found["alternatives"],
        serde_json::json!([
            {"name": "Item.cell", "count": 1, "total": 2},
            {"name": "Item.cell.name", "count": 2, "total": 3},
        ])
    );
}

/// A type without a symbol, such as `{}`, and one whose symbol no declaration
/// has, is asked as any other, wherever a member is looked for.
#[test]
fn a_type_without_a_symbol_does_not_stop_a_search() {
    let source = "\
export type Mapped = { [K in \"left\" | \"right\"]: number };
export type Copy<T> = { [K in keyof T]: T[K] };
export type One = { r: number } | {};
export type Two = { r: number } | object;
export type Three = { r: number } | Mapped;
export type Four<T> = { r: number } | Copy<T>;
export type Five<T> = { r: number } | T;
export type Six = { r: number } | Record<\"home\", number>;
export type Seven = { r: number } | (() => void);
export type Eight = { r: number } | {}[] | [{}];
export type Nine = { r: number } & {};
export type Deep = { inner: {} | { r: number } };
export declare const empty: {};
export declare const some: object;
empty.missing;
some.missing;
empty.toString();
";
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", STRICT),
        ("src/a.ts", source),
    ]));
    for (name, alternatives) in [
        ("One.r", "1 of 2"),
        ("Two.r", "1 of 2"),
        ("Three.r", "1 of 2"),
        ("Four.r", "1 of 2"),
        ("Five.r", "1 of 2"),
        ("Six.r", "1 of 2"),
        ("Seven.r", "1 of 2"),
        ("Eight.r", "1 of 3"),
        ("Nine.r", ""),
        ("Deep.inner.r", "1 of 2"),
    ] {
        let of = name.split('.').next().unwrap();
        let mut lines = source.lines();
        let line = lines.position(|line| line.contains(&format!("type {of}")));
        let line = line.unwrap();
        let column = source.lines().nth(line).unwrap().find("r: number");
        let declared = format!("src/a.ts:{}:{}", line + 1, column.unwrap() + 1);
        let says = match alternatives {
            "" => String::new(),
            count => format!(" — `{name}` in {count} alternatives"),
        };
        let typed = ask(&service, "--type", &[name]);
        assert_eq!(typed.code, 0, "{name}: {}", typed.stderr);
        assert_eq!(typed.stdout, format!("TYPE{says}\n{declared}\nnumber\n"));
        let found = ask(&service, "--references", &[name]);
        assert_eq!(found.code, 0, "{name}: {}", found.stderr);
        let group = format!("group 1: r, declared at {declared}\n");
        assert!(found.stdout.contains(&group), "{}", found.stdout);
        let table = ask(&service, "--type", &["--expand", &format!("src/a.ts:{of}")]);
        assert_eq!(table.code, 0, "{name}: {}", table.stderr);
    }
    // A miss is one, and not a failure of the checker.
    for name in ["empty.missing", "some.missing"] {
        for operation in ["--type", "--references"] {
            let missed = unselected(&service, operation, &[name]);
            assert!(
                missed.contains(" has no member missing\n"),
                "{name}: {missed}"
            );
            let used = position(&service, "src/a.ts", &format!("{name};"), "missing");
            let missed = unselected(&service, operation, &["--at", &used]);
            assert!(
                missed.contains("property and applicable index signature are absent")
                    || missed.contains("no reference symbol"),
                "{name}: {missed}"
            );
        }
    }
    let inherited = ask(&service, "--type", &["empty.toString"]);
    assert!(
        inherited.stdout.ends_with("\n() => string\n"),
        "{}",
        inherited.stdout
    );
}
