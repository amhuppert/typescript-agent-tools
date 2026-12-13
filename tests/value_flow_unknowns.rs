//! Part V's boundary table, observed through the same final project requests
//! as the CLI. Each assertion compares the whole set of (reason, source span).
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::{named, selected};
use std::path::Path;
use support::Fixture;
use typescript_parser::project::{Project, ProjectRequest, ProjectResponse};
use typescript_parser::references::Location;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer, ValueFlowResult};

const EXTERNAL: &str = "external_code";
const DEFERRED: &str = "unsupported_semantic_form";
type Site<'a> = (&'a str, &'a str);

struct Program {
    fixture: Fixture,
    project: Project,
}

impl Program {
    fn load(fixture: Fixture) -> Self {
        let project = fixture.load();
        let program = Self { fixture, project };
        let source = program.check("independent", Direction::Sources, &[]);
        let [only] = source.results.as_slice() else {
            panic!("independent sources: {:?}", source.results)
        };
        assert_eq!(only.site.kind, "literal");
        assert!(
            program
                .check("independent", Direction::Sinks, &[])
                .results
                .is_empty()
        );
        program
    }

    fn module(source: &str) -> Self {
        let text = format!("{source}\nconst independent = 42;\n");
        Self::load(support::module_project(&[("main.ts", &text)]))
    }

    fn fixture(name: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/value-flow/unknowns");
        Self::load(Fixture::existing(&root.join(name)))
    }

    /// Resolve each expected spelling to both coordinates. Ambiguous fixture
    /// lines cannot distinguish a read from a same-named declaration.
    #[track_caller]
    fn location(&self, site: &str) -> Location {
        let (coordinate, spelling) = site.split_once(' ').unwrap();
        let (file, line) = coordinate.split_once(':').unwrap();
        let line: usize = line.parse().unwrap();
        let source = std::fs::read_to_string(self.fixture.path(file)).unwrap();
        let text = source.lines().nth(line - 1).unwrap();
        let matches: Vec<_> = text.match_indices(spelling).collect();
        let [(column, _)] = matches.as_slice() else {
            panic!("expected one occurrence of {site:?} on {text:?}");
        };
        let offset: usize = source
            .split_inclusive('\n')
            .take(line - 1)
            .map(str::len)
            .sum();
        let start = offset + column;
        Location {
            file: file.to_owned(),
            start: support::position(&source, start),
            end: support::position(&source, start + spelling.len()),
        }
    }

    #[track_caller]
    fn check(&self, name: &str, direction: Direction, sites: &[Site]) -> ValueFlowResult {
        self.check_selection(named(name), direction, sites)
    }

    #[track_caller]
    fn check_selection(
        &self,
        query: typescript_parser::types::TypeQuery,
        direction: Direction,
        sites: &[Site],
    ) -> ValueFlowResult {
        let result = selected(&self.project, query, direction);
        self.check_coverage(&result, direction, sites);
        result
    }

    #[track_caller]
    fn check_returns(&self, name: &str, direction: Direction, sites: &[Site]) -> ValueFlowResult {
        let request = rows::request(named(name), direction, true);
        let ProjectResponse::ValueFlow(answer) = self
            .project
            .execute(ProjectRequest::ValueFlow(request))
            .unwrap()
        else {
            panic!("expected a value-flow answer for {name}");
        };
        let ValueFlowAnswer::Selected(result) = *answer else {
            panic!("expected a selected return slot for {name}");
        };
        self.check_coverage(&result, direction, sites);
        *result
    }

    #[track_caller]
    fn check_coverage(&self, result: &ValueFlowResult, direction: Direction, sites: &[Site]) {
        let mut actual: Vec<_> = result
            .coverage
            .unknowns
            .iter()
            .map(|u| (u.reason.as_str(), u.location.clone()))
            .collect();
        let mut expected: Vec<_> = sites
            .iter()
            .map(|(reason, at)| (*reason, self.location(at)))
            .collect();
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "{:?} {direction:?}", result.root.name);
        assert_eq!(
            result.outcome,
            if sites.is_empty() {
                Outcome::Complete
            } else {
                Outcome::Partial
            }
        );
        assert_eq!(
            result.coverage.assumptions,
            ["closed_project", "unmodified_builtins", "source_semantics"]
        );
    }

    #[track_caller]
    fn both(&self, name: &str, sources: &[Site], sinks: &[Site]) {
        self.check(name, Direction::Sources, sources);
        self.check(name, Direction::Sinks, sinks);
    }
}

#[test]
fn external_value_reads() {
    let p = Program::fixture("external-reads");
    for (name, read) in [
        ("libraryRead", "main.ts:4 Date"),
        ("secondRead", "main.ts:13 Date"),
        ("declaredRead", "main.ts:5 ambient"),
        ("outsideRead", "main.ts:6 item"),
        ("unresolvedRead", "main.ts:7 missing"),
        ("hostRead", "main.ts:8 import.meta"),
    ] {
        p.both(name, &[(EXTERNAL, read)], &[]);
    }
}

#[test]
fn external_binding_write() {
    let p =
        Program::module("declare let outside: unknown;\nconst written = 1;\noutside = written;");
    p.both("written", &[], &[(EXTERNAL, "main.ts:3 outside = written")]);
}

#[test]
fn external_calls() {
    for (setup, receiver, call) in [
        ("const receiver = JSON;", "JSON", "receiver.parse(input)"),
        (
            "declare const items: string[];\nconst receiver = items;",
            "items",
            "receiver.map(input)",
        ),
        ("const receiver = /x/;", "", "receiver.test(input)"),
    ] {
        let input = if receiver == "items" {
            "function input(x: string) { const element = x; }"
        } else {
            "const input = 'x';"
        };
        let p = Program::module(&format!("{setup}\n{input}\nconst result = {call};"));
        let read_line = setup.lines().count();
        let call = format!("main.ts:{} {call}", read_line + 2);
        let site = [(EXTERNAL, call.as_str())];
        p.both("result", &site, &[]);
        p.both("input", &[], &site);
        let read = format!("main.ts:{read_line} {receiver}");
        let entries = [(EXTERNAL, read.as_str())];
        if receiver.is_empty() {
            p.both("receiver", &[], &site);
        } else {
            // The receiver reaches both the method call and the read of a property
            // on an external value. The latter exchanges with its own read site.
            let member = call.split_once('(').unwrap().0;
            p.both("receiver", &entries, &[site[0], (EXTERNAL, member)]);
        }
        if receiver == "items" {
            p.both("element", &site, &[]);
        }
    }
}

#[test]
fn external_property_read() {
    let source = "declare const host: any;\nconst held = host.value;";
    let p = Program::module(source);
    let read = (EXTERNAL, "main.ts:2 host.value");
    let entries = [(EXTERNAL, "main.ts:2 host"), read];
    let member = rows::at(&p.fixture, "main.ts", source, "host.value", "value");
    p.check_selection(member.clone(), Direction::Sources, &entries);
    p.check_selection(member, Direction::Sinks, &[read]);
    p.both("held", &entries, &[]);
}

#[test]
fn builtin_member_read() {
    let source = "const list = [];\nconst method = list.map;";
    let p = Program::module(source);
    let site = [(EXTERNAL, "main.ts:2 list.map")];
    let member = rows::at(&p.fixture, "main.ts", source, "list.map", "map");
    p.check_selection(member.clone(), Direction::Sources, &site);
    p.check_selection(member, Direction::Sinks, &[]);
    p.both("method", &site, &[]);
}

#[test]
fn external_property_stores() {
    for (setup, store, value) in [
        (
            "declare const req: any; const user = {};",
            "req.user = user",
            "user",
        ),
        ("const map = {};", "globalThis.cache = map", "map"),
        (
            "declare const process: any; const v = 'x';",
            "process.env.KEY = v",
            "v",
        ),
        (
            "declare const module: any; function f() {}",
            "module.exports = f",
            "f",
        ),
        (
            "const builtin = [].constructor.prototype; const kept = 7;",
            "builtin[0] = kept",
            "kept",
        ),
    ] {
        let p = Program::module(&format!(
            "{setup}\n{store};\nconst other = [0]; const read = other[0];"
        ));
        p.check(value, Direction::Sources, &[]);
        let sinks = p.check(
            value,
            Direction::Sinks,
            &[(EXTERNAL, &format!("main.ts:2 {store}"))],
        );
        assert!(sinks.results.is_empty(), "{store}: {:?}", sinks.results);
        p.both("read", &[], &[]);
    }
}

#[test]
fn external_construction() {
    let p = Program::module("declare class Ext {}\nconst arg = 1;\nconst result = new Ext(arg);");
    let site = [(EXTERNAL, "main.ts:3 new Ext(arg)")];
    p.both("arg", &[], &site);
    p.both("result", &site, &[]);

    let p = Program::module(
        "declare class Ext { constructor(m: string); }\nclass Failure extends Ext {}\nconst text = 'boom';\nconst failure = new Failure(text);",
    );
    let implicit = [(EXTERNAL, "main.ts:2 class Failure extends Ext {}")];
    p.both("text", &[], &implicit);
    p.both("failure", &implicit, &[]);
    p.both("Failure", &[], &implicit);

    let source = "class Failure extends Error {\n  constructor(message: string) { super(message); const self = this; }\n}\nconst text = 'bad';\nconst failure = new Failure(text);\nconst independent = 42;\nexport {};";
    let p = Program::load(Fixture::new(&[
        ("tsconfig.json", r#"{"compilerOptions":{"lib":["es2022"]}}"#),
        ("main.ts", source),
    ]));
    let explicit = [(EXTERNAL, "main.ts:2 super(message)")];
    p.both("text", &[], &explicit);
    p.both("Failure", &[], &explicit);
    let message = rows::at(&p.fixture, "main.ts", source, "message: string", "message");
    p.check_selection(message, Direction::Sinks, &explicit);

    // The construction receiver escapes at super. Error can give that
    // instance back, so post-super this also keeps it as a concrete source.
    let allocation = rows::at(&p.fixture, "main.ts", source, "new Failure(text)", "new");
    let created = p.check_selection(allocation.clone(), Direction::Sources, &explicit);
    let instance = serde_json::json!([["instance", "main.ts:5 new Failure(text)"]]);
    assert_eq!(rows::origins(&p.fixture, &created), instance);
    let escaped = p.check_selection(allocation, Direction::Sinks, &explicit);
    assert_eq!(
        rows::origins(&p.fixture, &escaped),
        serde_json::json!([["variable", "main.ts:5 failure"]])
    );
    let receiver = rows::at(&p.fixture, "main.ts", source, "self = this", "this");
    let post_super = p.check_selection(receiver.clone(), Direction::Sources, &explicit);
    assert_eq!(rows::origins(&p.fixture, &post_super), instance);
    p.check_selection(receiver, Direction::Sinks, &[]);
    p.both("self", &explicit, &[]);
}

#[test]
fn external_base() {
    let p = Program::module(
        "declare class EventEmitter {}\nclass Bus extends EventEmitter { constructor() { super(); } handle(x: unknown) { const seen = x; } }\nconst bus = new Bus();\nconst missing = bus.missing;",
    );
    let base = (EXTERNAL, "main.ts:2 super()");
    p.both("seen", &[base], &[]);
    p.both("missing", &[base, (EXTERNAL, "main.ts:4 bus.missing")], &[]);
}

#[test]
fn escaped_storage() {
    let mut source = String::from(
        "declare function register(o: unknown): void;\nconst inner = { count: 3 };\nconst settings = { retry: inner };\nregister(settings);\n",
    );
    for i in 0..32 {
        source.push_str(&format!("register({i});\n"));
    }
    source.push_str("const policy = settings.retry;");
    let p = Program::module(&source);
    let site = [(EXTERNAL, "main.ts:4 register(settings)")];
    let result = p.check("policy", Direction::Sources, &site);
    assert_eq!(
        rows::origins(&p.fixture, &result),
        serde_json::json!([["object_literal", "main.ts:2 { count: 3 }"]])
    );
    p.check("policy", Direction::Sinks, &[]);
    p.both("inner", &[], &site);
}

#[test]
fn escaped_function_and_retained_callback() {
    let source = "declare function retain(f: Function): void; declare function invoke(): void;\nlet saved: unknown; const returned = 7;\nfunction callback(input: unknown) { saved = input; return returned; }\nretain(callback);\ninvoke();";
    let p = Program::module(source);
    let site = [(EXTERNAL, "main.ts:4 retain(callback)")];
    let input = rows::at(&p.fixture, "main.ts", source, "input: unknown", "input");
    p.check_selection(input.clone(), Direction::Sources, &site);
    p.check_selection(input, Direction::Sinks, &[]);
    p.both("saved", &site, &[]);
    p.both("returned", &[], &site);
}

#[test]
fn uncalled_exports() {
    for (source, declaration) in [
        (
            "export const handlers = { run(input: unknown) { const seen = input; } };",
            "run(input: unknown) { const seen = input; }",
        ),
        (
            "function run(input: unknown) { const seen = input; }\nexport const handlers = [run];",
            "function run(input: unknown) { const seen = input; }",
        ),
    ] {
        let p = Program::module(source);
        p.both(
            "seen",
            &[(EXTERNAL, &format!("main.ts:1 {declaration}"))],
            &[],
        );
    }

    let get = "export async function GET(req: Request) { const seen = req; return body; }";
    let p = Program::module(&format!("const body = 200;\n{get}"));
    let at = format!("main.ts:2 {get}");
    let site = [(EXTERNAL, at.as_str())];
    p.both("seen", &site, &[]);
    p.both("body", &[], &site);
    p.check_returns("GET", Direction::Sinks, &site);
    let resolution = p.check_returns("GET", Direction::Sources, &[]);
    assert_eq!(
        rows::origins(&p.fixture, &resolution),
        serde_json::json!([["literal", "main.ts:1 200"]])
    );

    let handler = "export function handler(req: unknown) { const seen = req; const made = { ok: true }; return made; }";
    let p = Program::module(handler);
    let declaration = format!("main.ts:1 {handler}");
    let site = [(EXTERNAL, declaration.as_str())];
    p.both("seen", &site, &[]);
    p.both("made", &[], &site);
}

#[test]
fn unconstructed_exported_class() {
    let class = "export class Handler { constructor(req: unknown) { const initial = req; } run(input: unknown) { const seen = input; const self = this; } }";
    let p = Program::module(class);
    let location = format!("main.ts:1 {class}");
    p.both("initial", &[(EXTERNAL, &location)], &[]);
    let method = [(
        EXTERNAL,
        "main.ts:1 run(input: unknown) { const seen = input; const self = this; }",
    )];
    p.both("seen", &method, &[]);
    p.both("self", &method, &[]);
}

#[test]
fn internally_called_export() {
    let p = Program::module(
        "export function get(x: number) { const seen = x; return x; }\nconst got = get(1);",
    );
    p.both("seen", &[], &[]);
    let a = p.check("got", Direction::Sources, &[]);
    assert_eq!(
        rows::origins(&p.fixture, &a),
        serde_json::json!([["literal", "main.ts:2 1"]])
    );
}

#[test]
fn escaped_prototype_lookup() {
    let p = Program::module(
        "declare function inspect(x: unknown): void;\nclass A {}\ninspect(new A());\nconst second = new A();\nconst read = second.x;",
    );
    p.both("second", &[], &[(EXTERNAL, "main.ts:5 second.x")]);
    p.both(
        "read",
        &[
            (EXTERNAL, "main.ts:3 inspect(new A())"),
            (EXTERNAL, "main.ts:5 second.x"),
        ],
        &[],
    );

    let p = Program::module(
        "declare function inspect(x: unknown): void;\nclass A {}\ninspect(new A());\nconst second = new A();\nconst stored = { v: 1 };\nsecond.x = stored;",
    );
    let store = (EXTERNAL, "main.ts:6 second.x = stored");
    p.both("second", &[], &[store]);
    p.both(
        "stored",
        &[],
        &[(EXTERNAL, "main.ts:3 inspect(new A())"), store],
    );
}

#[test]
fn proxy_trap_key() {
    let p =
        Program::module("declare const host: any;\nconst key = 'x';\nconst result = key in host;");
    p.both("key", &[], &[(EXTERNAL, "main.ts:3 key in host")]);
    p.both("result", &[], &[]);

    for operation in ["host[key]", "host[key] = 1", "delete host[key]"] {
        let p = Program::module(&format!(
            "declare const host: any;\nconst key = 'x';\n{operation};"
        ));
        p.both("key", &[], &[(EXTERNAL, &format!("main.ts:3 {operation}"))]);
    }
}

#[test]
fn script_globals() {
    let p = Program::fixture("scripts");
    let shared = [(EXTERNAL, "main.ts:1 shared")];
    p.both("shared", &shared, &shared);
    p.both("fixed", &[], &[(EXTERNAL, "main.ts:2 fixed")]);
}

#[test]
fn catch_entry() {
    let p =
        Program::module("const thrown = 7;\ntry { throw thrown; } catch (e) { const seen = e; }");
    let site = [(EXTERNAL, "main.ts:2 catch (e) { const seen = e; }")];
    let a = p.check("seen", Direction::Sources, &site);
    assert_eq!(
        rows::origins(&p.fixture, &a),
        serde_json::json!([["literal", "main.ts:1 7"]])
    );
    p.check("seen", Direction::Sinks, &[]);
    p.both("thrown", &[], &[]);

    let p = Program::module("try { JSON.parse('bad'); } catch (e) { const seen = e; }");
    let site = [(EXTERNAL, "main.ts:1 catch (e) { const seen = e; }")];
    assert!(
        p.check("seen", Direction::Sources, &site)
            .results
            .is_empty()
    );
    p.check("seen", Direction::Sinks, &[]);
}

#[test]
fn external_thrown_slots() {
    let p = Program::module(
        "const detail = 1; const payload = { detail };\nasync function fail() { throw payload; }\nasync function relay() { await fail(); }\ntry { await relay(); } catch (e) { const caught = e; }\nconst read = payload.detail;",
    );
    let origin = [(EXTERNAL, "main.ts:1 { detail }")];
    p.both(
        "payload",
        &[],
        &[(
            EXTERNAL,
            "main.ts:2 async function fail() { throw payload; }",
        )],
    );
    // Catching the payload after awaiting relay proves the rejection reached
    // both async functions. The sinks walk reports one reachable exit.
    let caught_at = [(EXTERNAL, "main.ts:4 catch (e) { const caught = e; }")];
    let caught = p.check("caught", Direction::Sources, &caught_at);
    assert_eq!(
        rows::origins(&p.fixture, &caught),
        serde_json::json!([["object_literal", "main.ts:1 { detail }"]])
    );
    p.check("caught", Direction::Sinks, &[]);
    p.both("read", &origin, &[]);
    p.both("detail", &[], &origin);

    let p = Program::module(
        "const payload = 1;\nasync function* records() { throw payload; }\nconst iterator = records();",
    );
    let call = (DEFERRED, "main.ts:3 records()");
    p.both(
        "payload",
        &[],
        &[
            call,
            (
                EXTERNAL,
                "main.ts:2 async function* records() { throw payload; }",
            ),
        ],
    );
    p.both("iterator", &[call], &[]);

    for (declaration, invoke) in [
        ("export function fail() { throw payload; }", ""),
        (
            "function fail() { throw payload; }",
            "declare function retain(f: Function): void; retain(fail);",
        ),
    ] {
        let p = Program::module(&format!("const payload = 1;\n{declaration}\n{invoke}"));
        p.both(
            "payload",
            &[],
            &[(EXTERNAL, &format!("main.ts:2 {declaration}"))],
        );
    }
    let source = "export {}; const payload = 1; throw payload; const independent = 42;";
    let p = Program::load(support::project(&[("main.ts", source)]));
    p.both(
        "payload",
        &[],
        &[(EXTERNAL, &format!("main.ts:1 {source}"))],
    );
}

#[test]
fn promise_resolution() {
    for (body, entry) in [
        ("const result = await promise;", "main.ts:3 await promise"),
        (
            "async function relay() { return promise; } const result = await relay();",
            "main.ts:3 return promise;",
        ),
    ] {
        let p = Program::module(&format!(
            "declare function get(): Promise<number>;\nconst promise = get();\n{body}"
        ));
        p.both(
            "promise",
            &[(EXTERNAL, "main.ts:2 get()")],
            &[(EXTERNAL, entry)],
        );
        p.both("result", &[(EXTERNAL, entry)], &[]);
    }
}

#[test]
fn unsupported_iteration() {
    let statement = "for (const element of iterable) { const seen = element; }";
    for (setup, reason, entry) in [
        ("const iterable = {};", DEFERRED, None),
        ("const iterable = 'text';", DEFERRED, None),
        (
            "declare const host: any;\nconst iterable = host;",
            EXTERNAL,
            Some((EXTERNAL, "main.ts:2 host")),
        ),
    ] {
        let p = Program::module(&format!("{setup}\n{statement}"));
        let at = format!("main.ts:{} {statement}", setup.lines().count() + 1);
        let site = [(reason, at.as_str())];
        p.both("iterable", entry.as_slice(), &site);
        p.both("seen", &site, &[]);
    }

    // toSorted hands the local array to an unsummarized method (`sort` until
    // V4h-3 summarized it). Its element still flows to the target alongside
    // an external iterator lookup.
    let p = Program::module(&format!(
        "const iterable = ['file'];\niterable.toSorted();\n{statement}"
    ));
    let loop_site = format!("main.ts:3 {statement}");
    let sites = [
        (EXTERNAL, "main.ts:2 iterable.toSorted()"),
        (EXTERNAL, loop_site.as_str()),
    ];
    p.both("iterable", &[], &sites);
    let seen = p.check("seen", Direction::Sources, &sites);
    assert_eq!(
        rows::origins(&p.fixture, &seen),
        serde_json::json!([["literal", "main.ts:1 'file'"]])
    );
    p.check("seen", Direction::Sinks, &[]);

    let p = Program::module(
        "declare function useState(i: object): [object, Function];\nconst pair = useState({});\nconst [state, setState] = pair;\nconst seen = state;",
    );
    let pattern = [(EXTERNAL, "main.ts:3 [state, setState]")];
    p.both("pair", &[(EXTERNAL, "main.ts:2 useState({})")], &pattern);
    p.both("seen", &pattern, &[]);

    let p = Program::module(
        "declare const external: object[];\nconst held = external;\nconst copy = [...held];\nconst first = copy[0];",
    );
    let spread = [(EXTERNAL, "main.ts:3 ...held")];
    p.both("held", &[(EXTERNAL, "main.ts:2 external")], &spread);
    p.both("first", &spread, &[]);

    let source = "declare const external: object[];\nconst held = external;\nfunction take(item: unknown) {}\ntake(...held);";
    let p = Program::module(source);
    let call_spread = [(EXTERNAL, "main.ts:4 ...held")];
    p.check(
        "held",
        Direction::Sources,
        &[(EXTERNAL, "main.ts:2 external")],
    );
    let operand = p.check("held", Direction::Sinks, &call_spread);
    assert!(operand.results.is_empty());
    let item = rows::at(&p.fixture, "main.ts", source, "item: unknown", "item");
    let sources = p.check_selection(item.clone(), Direction::Sources, &call_spread);
    assert!(sources.results.is_empty());
    p.check_selection(item, Direction::Sinks, &[]);

    let p = Program::module("function* gen() {}\nfor (const v of gen()) { const seen = v; }");
    let iteration = [(
        DEFERRED,
        "main.ts:2 for (const v of gen()) { const seen = v; }",
    )];
    p.both("seen", &iteration, &[]);
}

#[test]
fn generator_and_yield() {
    let p = Program::module(
        "const input = 1;\nfunction* g() { const resumed = yield input; }\nconst it = g();",
    );
    let site = [(DEFERRED, "main.ts:2 yield input")];
    p.both("input", &[], &site);
    p.both("resumed", &site, &[]);
    p.both("it", &[(DEFERRED, "main.ts:3 g()")], &[]);

    let source = "function* records() {}\nfunction* relay() { const delegated = yield* records(); }\nconst it = relay();";
    let p = Program::module(source);
    let site = [(DEFERRED, "main.ts:2 yield* records()")];
    let operand = rows::at(&p.fixture, "main.ts", source, "yield* records()", ")");
    p.check_selection(
        operand.clone(),
        Direction::Sources,
        &[(DEFERRED, "main.ts:2 records()")],
    );
    p.check_selection(operand, Direction::Sinks, &site);
    p.both("delegated", &site, &[]);
    p.both("it", &[(DEFERRED, "main.ts:3 relay()")], &[]);
}

#[test]
fn decorator_domain() {
    let p = Program::module("function track() {}\n@track class C {}\nconst binding = C;");
    let site = [(DEFERRED, "main.ts:2 @track")];
    p.both("track", &[], &site);
    p.both("binding", &site, &[]);
}

#[test]
fn arguments_expression() {
    let p = Program::module(
        "const input = 1;\nfunction all() { return arguments; }\nconst result = all(input);",
    );
    let site = [(DEFERRED, "main.ts:2 arguments")];
    p.both("input", &[], &site);
    p.both("result", &site, &[]);
}

#[test]
fn dynamic_import() {
    let p = Program::module(
        "export const published = {};\nconst spec = './runtime';\nconst result = await import(spec);",
    );
    let site = [(EXTERNAL, "main.ts:3 import(spec)")];
    p.both("published", &[], &[]);
    let a = p.check("result", Direction::Sources, &site);
    assert_eq!(
        rows::origins(&p.fixture, &a),
        serde_json::json!([["namespace", "main.ts:1 "]])
    );
    p.check("result", Direction::Sinks, &[]);
    p.both("spec", &[], &[]);

    let p = Program::module(
        "export const published = {};\nconst spec = './runtime';\nconst pending = import(spec);",
    );
    let site = [(EXTERNAL, "main.ts:3 import(spec)")];
    p.both("pending", &site, &[]);
    p.both("published", &[], &site);

    let p = Program::fixture("external-reads");
    let literal = [(EXTERNAL, r#"main.ts:11 import("node:path", options)"#)];
    assert!(
        p.check("pending", Direction::Sources, &literal)
            .results
            .is_empty()
    );
    p.check("pending", Direction::Sinks, &[]);
    p.both("options", &[], &literal);
    p.both(
        "pathModule",
        &[(EXTERNAL, r#"main.ts:12 import("node:path")"#)],
        &[],
    );
}

#[test]
fn using_resource() {
    for decl in ["using", "await using"] {
        let p = Program::module(&format!(
            "const resource = {{}};\n{{ {decl} handle = resource; const seen = handle; }}"
        ));
        let site = [(DEFERRED, "main.ts:2 handle = resource")];
        p.both("resource", &[], &site);
        let a = p.check("seen", Direction::Sources, &[]);
        assert_eq!(
            rows::origins(&p.fixture, &a),
            serde_json::json!([["object_literal", "main.ts:1 {}"]])
        );
        p.check("seen", Direction::Sinks, &[]);
    }
}

#[test]
fn for_await() {
    let p = Program::module(
        "const items = [1];\nfor await (const item of items) { const seen = item; }",
    );
    let site = [(
        DEFERRED,
        "main.ts:2 for await (const item of items) { const seen = item; }",
    )];
    p.both("items", &[], &site);
    p.both("seen", &site, &[]);
}

#[test]
fn jsx_external_factory() {
    let p = Program::fixture("jsx");
    let site = [(EXTERNAL, "view.tsx:2 <panel data={rows} />")];
    p.both("rows", &[], &site);
    p.both("view", &site, &[]);

    let element = [(EXTERNAL, "view.tsx:7 <Title data={data}>{child}</Title>")];
    for operand in ["Title", "data", "child"] {
        p.both(operand, &[], &element);
    }
    p.both("componentView", &element, &[]);
    p.both("seen", &element, &[]);

    let fragment = [(EXTERNAL, "view.tsx:10 <>{heading}{detail}</>")];
    for child in ["heading", "detail"] {
        p.check(child, Direction::Sources, &[]);
        let sinks = p.check(child, Direction::Sinks, &fragment);
        assert_eq!(
            rows::origins(&p.fixture, &sinks),
            serde_json::json!([["elements", "view.tsx:10 {heading}{detail}"]])
        );
    }

    let keyed = [(EXTERNAL, "view.tsx:12 <panel key={toastId} />")];
    p.check("toastId", Direction::Sources, &[]);
    let escaped_key = p.check("toastId", Direction::Sinks, &keyed);
    // The automatic runtime receives key directly. Putting it in props
    // would add a concrete field destination.
    assert!(escaped_key.results.is_empty());
    for (result, site) in [("group", fragment), ("keyed", keyed)] {
        assert!(
            p.check(result, Direction::Sources, &site)
                .results
                .is_empty()
        );
        assert!(p.check(result, Direction::Sinks, &[]).results.is_empty());
    }
}

#[test]
fn unrepresentable_property_name() {
    let p = Program::module(
        "const target = {}; const stored = 123;\ntarget[\"\\uD800\"] = stored;\nconst read = target[\"\\uDC00\"];",
    );
    let reason = "unrepresentable_identity";
    p.both("stored", &[], &[(reason, "main.ts:2 \"\\uD800\"")]);
    p.both(
        "read",
        &[
            (EXTERNAL, "main.ts:3 target[\"\\uDC00\"]"),
            (reason, "main.ts:3 \"\\uDC00\""),
        ],
        &[],
    );
}

#[test]
fn too_many_values() {
    let mut source = String::from("function take(input: number) {\nconst seen = input; }\n");
    for i in 0..=256 {
        source.push_str(&format!("take({i});\n"));
    }
    let p = Program::module(&source);
    let site = [("too_many_values", "main.ts:1 input")];
    for argument in ["0", "256"] {
        let root = rows::at(
            &p.fixture,
            "main.ts",
            &source,
            &format!("take({argument})"),
            argument,
        );
        p.check_selection(root.clone(), Direction::Sources, &[]);
        let sinks = p.check_selection(root, Direction::Sinks, &site);
        if argument == "256" {
            assert!(sinks.results.is_empty());
        } else {
            let downstream = p.location("main.ts:2 seen");
            assert!(sinks.results.iter().any(|r| r.site.location == downstream));
        }
    }
    let seen = p.check("seen", Direction::Sources, &site);
    let expected: Vec<_> = (0..256)
        .map(|i| p.location(&format!("main.ts:{} {i}", 3 + i)))
        .collect();
    let actual: Vec<_> = seen
        .results
        .iter()
        .map(|r| {
            assert_eq!(r.site.kind, "literal");
            r.site.location.clone()
        })
        .collect();
    assert_eq!(actual, expected);
    p.check("seen", Direction::Sinks, &[]);
}

#[test]
fn types_are_not_identity() {
    let source = "interface Host { id: number } class RunHost { id = 0; }\nconst local = new RunHost();\nconst h = JSON.parse('null') as Host;";
    let p = Program::module(source);
    let parse = [(EXTERNAL, "main.ts:3 JSON.parse('null')")];
    assert!(p.check("h", Direction::Sources, &parse).results.is_empty());
    p.check("h", Direction::Sinks, &[]);
    let allocation = rows::at(&p.fixture, "main.ts", source, "new RunHost()", ")");
    let sinks = p.check_selection(allocation, Direction::Sinks, &[]);
    assert_eq!(
        rows::origins(&p.fixture, &sinks),
        serde_json::json!([["variable", "main.ts:2 local"]])
    );
    let sinks = p.check("local", Direction::Sinks, &[]);
    assert!(sinks.results.is_empty());
}

#[test]
fn no_path_versus_unknown() {
    let p = Program::module("const token = 1;\nconst logger = { secret: 2 };\nconst held = token;");
    let a = p.check("token", Direction::Sinks, &[]);
    assert_eq!(
        rows::origins(&p.fixture, &a),
        serde_json::json!([["variable", "main.ts:3 held"]])
    );
    let p = Program::module(
        "declare function send(value: unknown): void;\nconst token = 1; const logger = { secret: 2 };\nsend(token);",
    );
    let a = p.check(
        "token",
        Direction::Sinks,
        &[(EXTERNAL, "main.ts:3 send(token)")],
    );
    assert!(a.results.is_empty());
}

#[test]
fn unrelated_calls_leave_field_read_complete() {
    let mut source = String::from(
        "declare function ext(x: number): unknown;\nexport const o = { a: 1, b: 2 };\n",
    );
    for i in 0..250 {
        source.push_str(&format!("ext({i}); export const v{i} = o.a;\n"));
    }
    let p = Program::module(&source);
    let a = p.check("v249", Direction::Sources, &[]);
    assert_eq!(
        rows::origins(&p.fixture, &a),
        serde_json::json!([["literal", "main.ts:2 1"]])
    );
    p.check("v249", Direction::Sinks, &[]);
}
