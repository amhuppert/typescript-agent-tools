//! Site recovery for unknown markers (design section 6, "Totals"). A
//! located unknown stays at its own node; what flows from it through every
//! slot is the marker of its reason. `--sources` recovers the sites by
//! walking backward from the root over edges that can have carried the
//! marker. These rows pin that recovery at `Project::value_flow`: the sites
//! of each reason a root holds, a site whose edge rejects the reason, and a
//! site reached only through a chain of escape hubs. Answers are unchanged
//! from the representation that carried every unknown as its own value.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{at, origins, selected, unknowns};
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowResult};

const PROGRAM: &str = r#"declare function ext1(): any;
declare function ext2(): any;
declare function ext3(): any;
declare function keep(value: unknown): void;
function* gen() { yield 1; }
let v: any = ext1();
v = ext2();
v = gen();
const w = v;
const other = ext3();
const o = { get g() { let self: any = this; self = ext1(); return self; } };
let r: any = o;
r = ext2();
const got = r.g;
const inner: any = {};
const outer = { a: inner, b: inner };
keep(outer);
const y = inner.k;
"#;

fn sources(context: &str, token: &str) -> (support::Fixture, ValueFlowResult) {
    let fixture = support::module_project(&[("main.ts", PROGRAM)]);
    let query = at(&fixture, "main.ts", PROGRAM, context, token);
    let result = selected(&fixture.load(), query, Direction::Sources);
    // Every reported unknown keeps a witness path from the root.
    for unknown in &result.coverage.unknowns {
        assert!(!unknown.path.is_empty(), "{unknown:?}");
    }
    (fixture, result)
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|&(reason, site)| (reason.to_string(), site.to_string()))
        .collect()
}

#[test]
fn a_root_holding_markers_of_two_reasons_reports_exactly_their_sites() {
    // `w` holds the external-code marker of two calls and the deferral
    // marker of a generator call. `ext3()` reaches another binding only.
    let (fixture, result) = sources("const w = v", "w");
    assert_eq!(result.outcome, Outcome::Partial);
    assert_eq!(origins(&fixture, &result), json!([]));
    assert_eq!(
        unknowns(&fixture, &result),
        pairs(&[
            ("external_code", "main.ts:6 ext1()"),
            ("external_code", "main.ts:7 ext2()"),
            ("unsupported_semantic_form", "main.ts:8 gen()"),
        ]),
        "{result:?}"
    );
}

#[test]
fn a_site_whose_edge_filter_rejects_the_reason_is_not_reported() {
    // The getter's receiver edge selects `o` alone. The receiver slot of
    // `r.g` also holds the external-code marker of `ext2()`, which that
    // edge rejects, so `self` reports `ext1()` (its own assignment) and the
    // read's own boundary (where `o`, and so the getter, escapes), never
    // `ext2()`.
    let (fixture, result) = sources("return self", "self");
    assert_eq!(result.outcome, Outcome::Partial);
    assert_eq!(
        origins(&fixture, &result),
        json!([[
            "object_literal",
            "main.ts:11 { get g() { let self: any = this; self = ext1(); return self; } }"
        ]])
    );
    assert_eq!(
        unknowns(&fixture, &result),
        pairs(&[
            ("external_code", "main.ts:11 ext1()"),
            ("external_code", "main.ts:14 r.g"),
        ]),
        "{result:?}"
    );
}

#[test]
fn a_marker_reached_only_through_a_hub_chain_is_reported_once() {
    // `inner` escapes only as a field of `outer`, twice: its storage is
    // reached from `keep(outer)` through `outer`'s inbound hub and then
    // its own, once per held pair.
    let (fixture, result) = sources("const y = inner.k", "y");
    assert_eq!(result.outcome, Outcome::Partial);
    assert_eq!(origins(&fixture, &result), json!([]));
    assert_eq!(
        unknowns(&fixture, &result),
        pairs(&[("external_code", "main.ts:17 keep(outer)")]),
        "{result:?}"
    );
}

/// Each unknown as reason, line and message.
fn located(result: &ValueFlowResult) -> Vec<(String, usize, String)> {
    result
        .coverage
        .unknowns
        .iter()
        .map(|u| (u.reason.clone(), u.location.start.line, u.message.clone()))
        .collect()
}
/// Each result as kind and line.
fn kinds(result: &ValueFlowResult) -> Vec<(String, usize)> {
    result
        .results
        .iter()
        .map(|r| (r.site.kind.clone(), r.site.location.start.line))
        .collect()
}
fn row(reason: &str, line: usize, message: &str) -> (String, usize, String) {
    (reason.to_string(), line, message.to_string())
}
const CALL: &str = "call may enter external or deferred runtime code; values, writes and callback effects are unknown";
const LOOKUP: &str = "property lookup may reach external code: an escaped or external object, or a Proxy, may receive the receiver, a stored value and the key here";
const ENTRY: &str =
    "exported and not called inside the project; callers outside the project are not examined";

/// Owner answer `b574756f`: a conversion hook its own lookup finds on a
/// built-in terminus returns any string, decided by that lookup's site; a
/// built-in function stored on the key is an ordinary unknown hook, any
/// string or symbol. Each key is stored into an array that is then
/// iterated: whether the store may replace the array's `Symbol.iterator`
/// decides the deferral at the spread, which a key of strings only would
/// not have (a string key gives `complete`). Both keys answer as the
/// pre-change binary did, in both directions: the hook call is external
/// with the key as its receiver, so each key also gives what external code
/// may store on it.
const HOOKS: &str = r#"function take(...xs: any[]) { return xs; }
function take2(...xs: any[]) { return xs; }
const stored = { toString: ({}).toString };
const list = [{ v: 1 }];
const extra = { v: 2 };
list[stored as any] = extra;
const first = take(...list)[0];
const direct = {};
const other = [{ v: 3 }];
const more = { v: 4 };
other[direct as any] = more;
const second = take2(...other)[0];
"#;

#[test]
fn a_built_in_hook_on_the_key_or_stored_on_it_answers_in_both_directions() {
    let fixture = support::module_project(&[("main.ts", HOOKS)]);
    let project = fixture.load();
    let query = |context: &str, token: &str| at(&fixture, "main.ts", HOOKS, context, token);
    // (read, stored value, the array's line)
    for (read, value, line) in [
        (("const first", "first"), ("const extra", "extra"), 4),
        (("const second", "second"), ("const more", "more"), 9),
    ] {
        // The spread's `unsupported_semantic_form` unknown is the iterator
        // deferral's, which exists only if the key may be
        // `Symbol.iterator`. R8a's lookup reports at the same location and
        // reason, so every answer reports the precedence winner's message
        // there (ruling `e3cbfeb6`), as at the store's site; before markers
        // the first rule to report won (the deferral's and the hook call's).
        let expected = vec![
            row("external_code", line + 2, LOOKUP),
            row("external_code", line + 3, LOOKUP),
            row("unsupported_semantic_form", line + 3, LOOKUP),
        ];
        let sources = selected(&project, query(read.0, read.1), Direction::Sources);
        assert_eq!(sources.outcome, Outcome::Partial, "{sources:?}");
        assert_eq!(
            kinds(&sources),
            [
                ("object_literal".to_string(), line),
                ("object_literal".to_string(), line + 1),
            ],
            "{sources:?}"
        );
        assert_eq!(located(&sources), expected, "{sources:?}");
        let sinks = selected(&project, query(value.0, value.1), Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Partial, "{sinks:?}");
        let take = if line == 4 { 1 } else { 2 };
        assert_eq!(
            kinds(&sinks),
            [
                ("elements".to_string(), take),
                ("elements".to_string(), line),
                ("field".to_string(), line),
                ("variable".to_string(), line + 3),
            ],
            "{sinks:?}"
        );
        assert_eq!(located(&sinks), expected, "{sinks:?}");
    }
}

/// Ruling `43bb32f2`, point 2: an operand whose prototype is an escaped
/// project object, converted to a primitive, reports the lookup's message
/// at the conversion site, as before markers: the hook lookup's R8a
/// unknown is made before the hook call enters external code, and the two
/// share the site's boundary. One operand per conversion kind: a property
/// key, a template literal, unary `+`, `+ ""` and an array length.
const CONVERSIONS: &str = r#"declare function keep(v: unknown): void;
const proto = {};
keep(proto);
const key: any = { __proto__: proto };
const o: any = {};
o[key] = 1;
const text: any = { __proto__: proto };
const s = `${text}`;
const plus: any = { __proto__: proto };
const n = +plus;
const concat: any = { __proto__: proto };
const c = concat + "";
const size: any = { __proto__: proto };
const a: any[] = [];
a.length = size;
"#;

#[test]
fn a_conversion_of_an_object_with_an_escaped_prototype_keeps_the_lookups_message() {
    let fixture = support::module_project(&[("main.ts", CONVERSIONS)]);
    let project = fixture.load();
    for (operand, site) in [
        ("key", 6),
        ("text", 8),
        ("plus", 10),
        ("concat", 12),
        ("size", 15),
    ] {
        let context = format!("const {operand}");
        let query = at(&fixture, "main.ts", CONVERSIONS, &context, operand);
        let sinks = selected(&project, query, Direction::Sinks);
        assert_eq!(sinks.outcome, Outcome::Partial, "{operand}: {sinks:?}");
        assert_eq!(
            located(&sinks),
            [row("external_code", site, LOOKUP)],
            "{operand}: {sinks:?}"
        );
    }
}

const META: &str = "import.meta is a host object; its value is external";

/// One program of a review finding: its text, the token that carries the
/// shared unknown (`context` names its line), and each direction's
/// expected outcome, results (kind, line) and unknowns (reason, line,
/// column, message).
struct Finding {
    text: &'static str,
    context: &'static str,
    token: &'static str,
    sources: Answer,
    sinks: Answer,
}
type Answer = (
    Outcome,
    &'static [(&'static str, usize)],
    &'static [(&'static str, usize, usize, &'static str)],
);

fn check(name: &str, finding: &Finding) {
    let fixture = support::Fixture::new(&[
        (
            "tsconfig.json",
            r#"{ "compilerOptions": { "noLib": true, "target": "ESNext", "module": "ESNext" }, "files": ["main.ts"] }"#,
        ),
        ("main.ts", finding.text),
    ]);
    let project = fixture.load();
    let query = at(
        &fixture,
        "main.ts",
        finding.text,
        finding.context,
        finding.token,
    );
    for (direction, (outcome, results, unknowns)) in [
        (Direction::Sources, &finding.sources),
        (Direction::Sinks, &finding.sinks),
    ] {
        let result = selected(&project, query.clone(), direction);
        let got: Vec<_> = result
            .coverage
            .unknowns
            .iter()
            .map(|u| {
                (
                    u.reason.as_str(),
                    u.location.start.line,
                    u.location.start.column,
                    u.message.as_str(),
                )
            })
            .collect();
        let expected: Vec<_> = unknowns
            .iter()
            .map(|&(reason, line, column, message)| (reason, line, column, message))
            .collect();
        assert_eq!(result.outcome, *outcome, "{name} {direction:?}: {result:?}");
        let kinds: Vec<_> = kinds(&result);
        let results: Vec<_> = results.iter().map(|&(k, l)| (k.to_string(), l)).collect();
        assert_eq!(kinds, results, "{name} {direction:?}: {result:?}");
        assert_eq!(got, expected, "{name} {direction:?}: {result:?}");
    }
}

/// Rulings `43bb32f2` point 1 and `e3cbfeb6`: a `super` read or store
/// whose home object's prototype or class base holds an external value,
/// selected at the key that carries the shared unknown. Before markers the
/// receiver's unknown and the base's were told apart by identity: two
/// unknowns took R8a's inherited branch, one took the receiver's own
/// branch. One marker cannot tell them apart, so both branches apply, and
/// the location's message is the precedence winner, the inherited lookup's
/// ("property lookup may reach external code"). Pre-change, the read with
/// `import.meta` had no unknown at `super.x` for `--sinks` (both branches
/// add it), and the read with `this` and the stores with `this` and an
/// unrepresentable read reported the receiver branch's message there.
#[test]
fn a_super_read_or_store_through_an_external_base_applies_both_branches() {
    let read = |stored: &'static str| -> &'static str {
        match stored {
            "import.meta" => {
                "let proto: any;\nexport const home = { __proto__: proto, read() { proto = import.meta; const got = super.x; } };\n"
            }
            _ => {
                "let proto: any;\nexport const home = { __proto__: proto, read() { proto = this; const got = super.x; } };\n"
            }
        }
    };
    let findings = [
        (
            "read, import.meta",
            Finding {
                text: read("import.meta"),
                context: "super.x",
                token: "x",
                sources: (
                    Outcome::Partial,
                    &[],
                    &[
                        ("external_code", 2, 41, ENTRY),
                        ("external_code", 2, 83, LOOKUP),
                    ],
                ),
                sinks: (
                    Outcome::Partial,
                    &[("variable", 2)],
                    &[("external_code", 2, 83, LOOKUP)],
                ),
            },
        ),
        (
            "read, this",
            Finding {
                text: read("this"),
                context: "super.x",
                token: "x",
                sources: (
                    Outcome::Partial,
                    &[],
                    &[
                        ("external_code", 2, 41, ENTRY),
                        ("external_code", 2, 76, LOOKUP),
                    ],
                ),
                sinks: (
                    Outcome::Partial,
                    &[("variable", 2)],
                    &[("external_code", 2, 76, LOOKUP)],
                ),
            },
        ),
        (
            "class store, this",
            Finding {
                text: "let base: any = class { static get x() { return 0; } };\nexport class D extends base {\n  static put(v: any) {\n    base = this;\n    super.x = v;\n  }\n}\n",
                context: "super.x",
                token: "x",
                sources: (Outcome::Partial, &[], &[("external_code", 3, 3, ENTRY)]),
                sinks: (Outcome::Partial, &[], &[("external_code", 5, 5, LOOKUP)]),
            },
        ),
        (
            "class store, import.meta",
            Finding {
                text: "let base: any = class { static get x() { return 0; } };\nexport class D extends base {\n  static put(v: any) {\n    base = import.meta;\n    super.x = v;\n  }\n}\n",
                context: "super.x",
                token: "x",
                sources: (Outcome::Partial, &[], &[("external_code", 3, 3, ENTRY)]),
                sinks: (Outcome::Partial, &[], &[("external_code", 5, 5, LOOKUP)]),
            },
        ),
        (
            "store, generator",
            Finding {
                text: "let proto: any;\nfunction* gen() { yield 1; }\nconst payload = { p: 1 };\nexport const home = { __proto__: proto, write() { proto = this; proto = gen(); super.y = payload; } };\n",
                context: "super.y",
                token: "y",
                sources: (Outcome::Complete, &[("object_literal", 3)], &[]),
                sinks: (Outcome::Partial, &[], &[("external_code", 4, 80, LOOKUP)]),
            },
        ),
        (
            "store, arguments",
            Finding {
                text: "let proto: any;\nconst payload = { p: 1 };\nfunction late(): any { return arguments; }\nexport const home = { __proto__: proto, write() { proto = this; proto = late(); super.y = payload; } };\n",
                context: "super.y",
                token: "y",
                sources: (Outcome::Complete, &[("object_literal", 2)], &[]),
                sinks: (Outcome::Partial, &[], &[("external_code", 4, 81, LOOKUP)]),
            },
        ),
        (
            "store, unrepresentable",
            Finding {
                text: "const box: any = { item: 1 };\nlet proto: any;\nconst payload = { p: 1 };\nexport const home = { __proto__: proto, write() { proto = this; proto = box['\\uD800']; super.y = payload; } };\n",
                context: "super.y",
                token: "y",
                sources: (Outcome::Complete, &[("object_literal", 3)], &[]),
                sinks: (Outcome::Partial, &[], &[("external_code", 4, 88, LOOKUP)]),
            },
        ),
    ];
    for (name, finding) in &findings {
        check(name, finding);
    }
}

/// Ruling `e3cbfeb6`, review round 2: an argument whose call is dispatched
/// late (an empty key settles at `finish_keys`) holds an object with an
/// external prototype and an external value. The read `p.x` reaches one
/// boundary from R8a's lookup and from the external read; its message is
/// the precedence winner, as before markers, whichever runs first.
#[test]
fn a_late_dispatched_reads_shared_unknown_keeps_the_precedence_message() {
    check(
        "replayed argument",
        &Finding {
            text: "const proto = import.meta;\nlet arg: any = { __proto__: proto };\narg = import.meta;\nlet key: any;\nconst table: any = { undefined: (p: any) => { const got = p.x; } };\nconst run = table[key];\nrun(arg);\nexport {};\n",
            context: "p.x",
            token: "x",
            sources: (
                Outcome::Partial,
                &[],
                &[
                    ("external_code", 3, 7, META),
                    ("external_code", 5, 59, LOOKUP),
                    ("external_code", 7, 1, CALL),
                ],
            ),
            sinks: (
                Outcome::Partial,
                &[("variable", 5)],
                &[("external_code", 5, 59, LOOKUP)],
            ),
        },
    );
}

/// Review round 3, ruling `e3cbfeb6`: a dynamic read whose key settles late
/// reaches one built-in terminus from a primitive receiver ("built-in
/// prototype member") and from an object ("dynamic property read may reach
/// a built-in prototype member"). The read reports the precedence winner
/// whichever receiver arrives first; the two programs differ only in that
/// order.
#[test]
fn a_dynamic_reads_built_in_terminus_reports_the_winner_in_either_arrival_order() {
    const DYNAMIC: &str = "dynamic property read may reach a built-in prototype member; external code is not examined";
    for text in [
        "let r: any = 1;\nr = {};\nlet k: any;\nconst got = r[k];\n",
        "let r: any = {};\nr = 1;\nlet k: any;\nconst got = r[k];\n",
    ] {
        let fixture = support::module_project(&[("main.ts", text)]);
        let project = fixture.load();
        let query = at(&fixture, "main.ts", text, "const got", "got");
        let result = selected(&project, query, Direction::Sources);
        let at_read: Vec<_> = result
            .coverage
            .unknowns
            .iter()
            .filter(|u| u.location.start.line == 4)
            .map(|u| (u.reason.as_str(), u.message.as_str()))
            .collect();
        assert_eq!(at_read, [("external_code", DYNAMIC)], "{text}: {result:?}");
    }
}
