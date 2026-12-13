//! ECMA-262 collection construction, keyed storage, iteration and escape.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::{request, spelled};
use typescript_parser::{
    project::Project,
    types::TypeQuery,
    value_flow::{Direction, Outcome, ValueFlowAnswer, ValueFlowResult},
};

struct Program {
    project: Project,
    fixture: support::Fixture,
}

impl Program {
    fn new(body: &str) -> Self {
        let fixture = support::project(&[
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"target":"ESNext","lib":["esnext"],"strict":true}}"#,
            ),
            ("main.ts", &format!("export {{}};\n{body}")),
        ]);
        Self {
            project: fixture.load(),
            fixture,
        }
    }

    fn query(&self, name: &str, direction: Direction) -> Box<ValueFlowResult> {
        let ValueFlowAnswer::Selected(answer) = self
            .project
            .value_flow(request(
                TypeQuery::Name {
                    name: name.into(),
                    file: Some(self.fixture.path("main.ts")),
                },
                direction,
                false,
            ))
            .unwrap()
        else {
            panic!("no selection for {name}")
        };
        answer
    }

    fn sources(&self, name: &str, expected: &[&str]) {
        let answer = self.query(name, Direction::Sources);
        assert_eq!(
            answer.outcome,
            Outcome::Complete,
            "{name}: {:?}",
            answer.coverage.unknowns
        );
        let mut actual: Vec<_> = answer
            .results
            .iter()
            .map(|r| {
                spelled(&self.fixture, &r.site.location)
                    .split_once(' ')
                    .unwrap()
                    .1
                    .to_string()
            })
            .collect();
        actual.sort();
        let mut wanted = expected.to_vec();
        wanted.sort();
        assert_eq!(actual, wanted, "{name}");
    }

    fn sinks(&self, name: &str, destinations: &[&str]) {
        let answer = self.query(name, Direction::Sinks);
        assert_eq!(
            answer.outcome,
            Outcome::Complete,
            "{name}: {:?}",
            answer.coverage.unknowns
        );
        for d in destinations {
            assert!(
                answer
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some(d) || r.site.kind == *d),
                "{name} -> {d}: {:?}",
                answer.results
            );
        }
    }

    fn external_at(&self, name: &str, direction: Direction, boundary: &str) {
        let answer = self.query(name, direction);
        assert_eq!(answer.outcome, Outcome::Partial, "{name} {direction:?}");
        let sites = rows::unknowns(&self.fixture, &answer);
        assert!(
            sites.iter().any(|(reason, site)| reason == "external_code"
                && site
                    .split_once(' ')
                    .is_some_and(|(_, text)| text == boundary)),
            "{name} {direction:?} should reach {boundary}: {sites:?}"
        );
    }

    fn external(&self, name: &str, direction: Direction) {
        let answer = self.query(name, direction);
        assert_eq!(answer.outcome, Outcome::Partial, "{name}");
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{name}: {:?}",
            answer.coverage
        );
    }
}

#[test]
fn map_fields_and_call_boundaries_carry_keys_values_and_the_receiver() {
    let p = Program::new(
        r#"
const key = { keyTag: 1 }, value = { valueTag: 2 };
class Cache {
  entries = new Map();
  put() { return this.entries.set(key, value); }
  read() { return this.entries.get(key); }
}
const cache = new Cache();
function pass(m: Map<any,any>) { return m; }
const chained = pass(cache.put());
const result = cache.read();
for (const [a,b] of chained) { const fromEntry = b; }
"#,
    );
    p.sources("result", &["{ valueTag: 2 }"]);
    p.sources("chained", &["new Map()"]);
    p.sources("fromEntry", &["{ keyTag: 1 }", "{ valueTag: 2 }"]);
    p.sinks("value", &["map_values", "result", "fromEntry"]);
    p.sinks("key", &["map_keys", "fromEntry"]);
}

#[test]
fn constructors_iterate_entries_elements_and_other_collections() {
    let p = Program::new(
        r#"
const k = { keyTag: 1 }, v = { valueTag: 2 };
const pairs = [[k,v]];
const m = new Map(new Map(pairs));
const result = m.get(k);
const s = new Set(new Set([v]));
const chained = s.add(k);
const [first] = chained;
declare const outside: Iterable<object>;
const [opaque] = new Set(outside);
declare const entries: Iterable<[object, object]>;
const opaqueValue = new Map(entries).get(k);
const emptySet=new Set(null); const [absent]=emptySet;
const emptyMap=new Map(void 0); const noValue=emptyMap.get(1);
"#,
    );
    p.sources("result", &["{ keyTag: 1 }", "{ valueTag: 2 }"]);
    p.sources("first", &["{ keyTag: 1 }", "{ valueTag: 2 }"]);
    p.sources("chained", &["new Set(new Set([v]))"]);
    p.sinks("v", &["set_elements", "first"]);
    p.external("opaque", Direction::Sources);
    p.external("opaqueValue", Direction::Sources);
    p.sources("absent", &[]);
    p.sources("noValue", &[]);
}

#[test]
fn every_iteration_consumer_reads_the_collection_or_its_iterator() {
    for (operand, pairs, origins) in [
        ("m", true, vec!["{ keyTag: 1 }", "{ valueTag: 2 }"]),
        (
            "m.entries()",
            true,
            vec!["{ keyTag: 1 }", "{ valueTag: 2 }"],
        ),
        ("m.keys()", false, vec!["{ keyTag: 1 }"]),
        ("m.values()", false, vec!["{ valueTag: 2 }"]),
        ("s", false, vec!["{ valueTag: 2 }"]),
    ] {
        let read = if pairs { "[0]" } else { "" };
        let p = Program::new(&format!(
            r#"
const k={{ keyTag: 1 }}, v={{ valueTag: 2 }};
const m=new Map(); m.set(k,v);
const s=new Set(); s.add(v);
function take(x:any) {{return x;}}
for(const x of {operand}) {{const looped=x{read};}}
const [y]={operand}; const pattern=y{read};
const spread=[...{operand}][0]{read};
const argument=take(...{operand}){read};
"#
        ));
        for root in ["looped", "pattern", "spread", "argument"] {
            p.sources(root, &origins);
        }
        p.sinks(
            if operand == "m.keys()" { "k" } else { "v" },
            &["looped", "pattern", "spread", "argument"],
        );
    }
}

#[test]
fn collection_storage_is_private_to_its_operations() {
    let p = Program::new(
        r#"
const m:any=new Map(), s:any=new Set(), it=m.values();
const k={ keyTag: 1 }, v={ valueTag: 2 }, field={ own: 3 };
m.set(k,v); s.add(v); m.note=field;
const readNote=m.note, missing=m[0], fromSet=s[0], fromIterator=it[0];
const copy={...m}; const copied=copy.note, absent=copy[0];
declare const dynamic:string; const maybeField=m[dynamic];
"#,
    );
    for n in ["readNote", "copied"] {
        p.sources(n, &["{ own: 3 }"]);
    }
    for n in ["missing", "fromSet", "fromIterator", "absent"] {
        p.sources(n, &[]);
    }
    let answer = p.query("maybeField", Direction::Sources);
    assert!(answer.results.iter().all(|r| {
        !["{ keyTag: 1 }", "{ valueTag: 2 }"]
            .iter()
            .any(|s| spelled(&p.fixture, &r.site.location).ends_with(s))
    }));
}

#[test]
fn escape_mutates_contents_and_a_mixed_receiver_keeps_both_branches() {
    let p = Program::new(
        r#"
declare function leak(x:unknown):void;
declare const other:Map<any,any>, either:boolean;
const key={}, v={ value: 2 };
const m=new Map(); m.set(key,v); leak(m);
const after=m.get(key);
const s=new Set([v]); leak(s); const [afterSet]=s;
const local=new Map(); local.set(key,v); const mixed=either?local:other;
const result=mixed.get(key);
"#,
    );
    for n in ["after", "afterSet", "result"] {
        p.external(n, Direction::Sources);
        assert!(
            p.query(n, Direction::Sources)
                .results
                .iter()
                .any(|r| spelled(&p.fixture, &r.site.location).ends_with("{ value: 2 }")),
            "{n}"
        );
    }
    p.external("v", Direction::Sinks);
}

#[test]
fn external_for_each_calls_exchange_stored_contents_at_the_call() {
    let call = "collection.forEach(value => { const inner = value; })";
    for (kind, store) in [
        ("Map", "collection.set(key, stored)"),
        ("Set", "collection.add(stored)"),
    ] {
        let program = Program::new(&format!(
            "const key = {{}}, stored = {{}}; const collection = new {kind}(); {store}; {call};"
        ));
        program.external_at("inner", Direction::Sources, call);
        program.external_at("stored", Direction::Sinks, call);
        if kind == "Map" {
            program.external_at("key", Direction::Sinks, call);
        }
    }
}

#[test]
fn external_set_iterator_calls_exchange_stored_elements_at_the_call() {
    for method in ["keys", "values", "entries"] {
        let call = format!("s.{method}()");
        let statement = format!("for (const x of {call}) {{ const inner = x; }}");
        let program = Program::new(&format!(
            "const stored = {{}}; const s = new Set(); s.add(stored); {statement}"
        ));
        program.external_at("inner", Direction::Sources, &statement);
        program.external_at("stored", Direction::Sinks, &call);
    }
}

#[test]
fn membership_deletion_clear_and_size_do_not_let_arguments_escape() {
    for (kind, put) in [("Set", "s.add(k)"), ("Map", "s.set(k,k)")] {
        let p = Program::new(&format!(
            "const k={{}}; const s=new {kind}(); {put}; const has=s.has(k); const size=s.size; const deleted=s.delete(k); const cleared=s.clear();"
        ));
        for (name, expr) in [
            ("has", "s.has(k)"),
            ("size", "s.size"),
            ("deleted", "s.delete(k)"),
        ] {
            p.sources(name, &[expr]);
            assert_eq!(
                p.query(name, Direction::Sources).results[0].site.kind,
                "computed"
            );
        }
        p.sources("cleared", &[]);
        p.sinks("k", &[]);
    }
}

#[test]
fn unsummarized_calls_and_unconstructed_receivers_still_reach_external_code() {
    for body in [
        "const result=new Map().forEach(() => {});",
        "const result=new Set().forEach(() => {});",
        "const result=new Set().keys();",
        "const result=new Set().values();",
        "const result=new Set().entries();",
        "declare const m:Map<any,any>; const result=m.get(0);",
        "const result=new WeakMap().get({});",
        "const result=new WeakSet().has({});",
        "class Derived extends Map {} const result=new Derived().get(0);",
        "declare const Map:any; const result=new Map().get(0);",
        "const C=Map; const result=new C().get(0);",
        "const result=new Set().union(new Set());",
        "const result=new Map().entries().next();",
        "const result=new Map().values().map(x=>x);",
        "const result=Map.groupBy([],()=>0);",
        "const m=new Map(); const result=m.get;",
        // V4h-3 summarizes `Array.from` of a project Set; `Array.of` stays
        // external.
        "const result=Array.of(new Set());",
        "const result=Object.fromEntries(new Map());",
        "const result=Object.entries(new Map());",
        "const result=Object.assign({},new Map());",
        "const result=Promise.all(new Set());",
        "const result=JSON.stringify(new Set());",
        "const result=structuredClone(new Set());",
    ] {
        Program::new(body).external("result", Direction::Sources);
    }
}

#[test]
fn map_value_storage_obeys_the_existing_slot_limit() {
    for count in [255, 256, 257] {
        let mut body = String::from("const m = new Map();\n");
        for i in 0..count {
            body.push_str(&format!("m.set(0, {{ item: {i} }});\n"));
        }
        body.push_str("const got = m.get(0);");
        let p = Program::new(&body);
        let answer = p.query("got", Direction::Sources);
        if count <= 256 {
            assert_eq!(answer.outcome, Outcome::Complete);
            assert_eq!(answer.results.len(), count);
        } else {
            assert_eq!(answer.outcome, Outcome::Partial);
            assert!(
                answer
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "too_many_values"
                        && spelled(&p.fixture, &u.location).ends_with("new Map()"))
            );
        }
    }
}
