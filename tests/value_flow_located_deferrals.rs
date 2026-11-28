//! Capability F Part V, V4b: located deferrals. Each family the solver used
//! to raise as a project-wide effect follows its row of the uncertainty
//! design (docs/value-flow-uncertainty-design.md, section 5). V4b-1 moves the
//! solver-side producers: nullish references (row 9), uninitialized keys and
//! receivers (row 10), deletions (row 12), unknown stores (row 13), the
//! `__proto__` setter and literal (rows 14 and 15), external construction
//! (row 24), descriptor, initialization, private and heritage failures (rows
//! 28 to 31), and an object reaching an unsupported unknown (R15). V4b-2
//! moves the facts-side producers other than JSX, decorators, direct `eval`
//! and non-literal `import()`: the interim deferrals of `await`, async
//! functions, patterns, spreads, iteration, `throw` and `catch`, `using`,
//! JSON modules and literal `import()` (rows 2 to 4, 6 to 8, 11, 23, 25),
//! which V4c to V4f make precise (V4c has: rows 2 and 3 are now
//! tests/value_flow_async_modules.rs's, and their cases here hold the
//! precise answers), and the final rows of identifiers,
//! generators, `arguments`, `new.target`, `import.meta`, side-effect imports,
//! unrepresentable names and invalid forms (rows 5, 16, 20 to 22, 26, 27,
//! 31). Every case keeps an unrelated read beside the family, whose answer
//! stays `complete`.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::json;
use typescript_parser::value_flow::{Direction, Outcome};

const LIB: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","strict":true}}"#;
/// The unrelated read every case keeps beside its family.
const UNRELATED: &str = "const other = { p: 2 };\nconst unrelated = other.p;\n";

/// Outcome, origins and sorted unknowns of `--sources` or `--sinks` of the
/// binding `name` in a one-file project `text` with the standard library.
fn flow(
    text: &str,
    name: &str,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named(name), direction);
    let mut reported = unknowns(&fixture, &result);
    reported.sort();
    (result.outcome, origins(&fixture, &result), reported)
}
/// The same for a project of `files`, whose first entry is its
/// `tsconfig.json`.
fn flow_files(
    files: &[(&str, &str)],
    name: &str,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let fixture = support::project(files);
    let project = fixture.load();
    let result = selected(&project, named(name), direction);
    let mut reported = unknowns(&fixture, &result);
    reported.sort();
    (result.outcome, origins(&fixture, &result), reported)
}
fn external(location: &str) -> (String, String) {
    ("external_code".to_string(), location.to_string())
}
fn unsupported(location: &str) -> (String, String) {
    (
        "unsupported_semantic_form".to_string(),
        location.to_string(),
    )
}
/// `unrelated` and `other` stay `complete` in both directions.
fn unrelated_complete(text: &str) {
    let (outcome, found, reported) = flow(text, "unrelated", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "unrelated: {reported:?}");
    assert_eq!(found, serde_json::json!([["literal", spelled_two(text)]]));
    let (outcome, _, reported) = flow(text, "other", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "other: {reported:?}");
}
/// The location of the literal `2` in `UNRELATED`, as `origins` spells it.
fn spelled_two(text: &str) -> String {
    let line = text
        .lines()
        .position(|line| line == "const other = { p: 2 };")
        .expect("unrelated read")
        + 1;
    format!("main.ts:{line} 2")
}

#[test]
fn a_nullish_read_has_no_unknown() {
    // Row 9 (P11): a read or `delete` whose base may be nullish throws a
    // runtime-created TypeError, which is no project value. No unknown
    // exists, so neither the read's value nor any other answer reports one.
    let text = format!(
        "export {{}};\nconst empty = null as {{ x: number }} | null;\nconst v = empty!.x;\ndelete (empty as any).x;\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "v", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([]));
    let (outcome, _, reported) = flow(&text, "empty", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_nullish_read_inside_try_leaves_the_catch_its_own_unknown() {
    // Row 9: the TypeError a nullish read throws is covered by the `catch`
    // binding's own unknown. Row 7 (interim, until V4f): the binding is its
    // own unknown at the `catch` clause, and the nullish read adds nothing,
    // so its value is empty and `complete`.
    let text = "export {};\nfunction lookup(): { x: number } | null { return null; }\ntry {\n  const v = lookup()!.x;\n} catch (error) {\n  const caught = error;\n}\n";
    let (outcome, found, reported) = flow(text, "caught", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(
        reported,
        [unsupported(
            "main.ts:5 catch (error) {\n  const caught = error;\n}"
        )]
    );
    let (outcome, found, reported) = flow(text, "v", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([]));
}

#[test]
fn an_uninitialized_key_is_the_dynamic_key_and_an_uninitialized_receiver_has_no_unknown() {
    // Row 10: an empty key slot is implicit undefined, which ToPropertyKey
    // converts; the read is a dynamic read, a superset that keeps its own
    // built-in member unknown. An empty receiver throws, as row 9.
    let text = format!(
        "export {{}};\nlet key!: string;\nconst o = {{ a: 1 }};\nconst v = (o as any)[key];\nlet recv!: any;\nconst w = recv[0];\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "v", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([["literal", "main.ts:3 1"]]));
    assert_eq!(reported, [external("main.ts:4 (o as any)[key]")]);
    let (outcome, found, reported) = flow(&text, "w", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([]));
    let (outcome, _, reported) = flow(&text, "o", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_delete_on_a_possibly_unknown_receiver_hands_only_its_key_to_a_trap() {
    // Row 12 (P9, P17): a `deleteProperty` trap receives the target and the
    // key, so the key's string and symbol values escape at the `delete`;
    // the result is the computed boolean. A `delete` on a project object
    // hands its key to nobody.
    let text = format!(
        "export {{}};\ndeclare const ext: any;\nconst sym = Symbol.iterator;\nconst word = \"probe\";\ndelete ext[sym];\ndelete ext[word];\nconst local: any = {{ probe: 1 }};\nconst quiet = Symbol.toStringTag;\ndelete local[quiet];\nconst removed = delete ext.thing;\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "sym", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:5 delete ext[sym]")]);
    let (_, _, reported) = flow(&text, "word", Direction::Sinks);
    assert_eq!(reported, [external("main.ts:6 delete ext[word]")]);
    let (outcome, _, reported) = flow(&text, "quiet", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, found, reported) = flow(&text, "removed", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["computed", "main.ts:10 delete ext.thing"]])
    );
    let (outcome, _, reported) = flow(&text, "local", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_store_through_an_unknown_receiver_escapes_its_value_at_the_store_only() {
    // Row 13 (R13): the stored value escapes at the store, and the store
    // relates to no other read. A store on a primitive is unsupported there;
    // one through a callback's parameter, which external code supplies, is
    // external there, not at the call that supplied the parameter.
    let text = format!(
        "export {{}};\nconst s = \"text\";\nconst v = {{ tag: 1 }};\n(s as any).x = v;\ndeclare function reg(cb: (p: any) => void): void;\nconst w = {{ tag: 2 }};\nreg((p) => {{ p.slot = w; }});\nconst read = (s as any).x;\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "v", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:4 (s as any).x = v")]);
    let (outcome, _, reported) = flow(&text, "w", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:7 p.slot = w")]);
    // The read of the primitive's field keeps its own unknown only.
    let (_, found, reported) = flow(&text, "read", Direction::Sources);
    assert_eq!(found, serde_json::json!([]));
    assert!(
        reported
            .iter()
            .all(|(_, location)| location.starts_with("main.ts:8 ")),
        "{reported:?}"
    );
    unrelated_complete(&text);
}

#[test]
fn the_proto_setter_and_literal_store_prototype_links() {
    // Rows 14 and 15 (P15, P32): `o.__proto__ = p`, a dynamic store whose
    // key may be `__proto__`, and `{ __proto__: q }` give the receiver or
    // literal the prototype; lookups follow it, and nothing escapes.
    let text = format!(
        "export {{}};\nconst first = {{ tag: \"p\" }};\nconst o: any = {{}};\no.__proto__ = first;\nconst fromP = o.tag;\nconst second = {{ tag: \"q\" }};\nconst lit: any = {{ __proto__: second }};\nconst fromQ = lit.tag;\nconst k = \"__proto__\";\nconst t: any = {{}};\nconst third = {{ tag: \"u\" }};\nt[k] = third;\nconst fromU = t.tag;\nconst quoted: any = {{ \"__proto__\": third }};\nconst fromQuoted = quoted.tag;\nconst viaO = o.__proto__;\nconst viaLit = lit.__proto__;\nconst viaT = t[k];\n{UNRELATED}"
    );
    for (name, literal) in [
        ("fromP", "main.ts:2 \"p\""),
        ("fromQ", "main.ts:6 \"q\""),
        ("fromU", "main.ts:11 \"u\""),
        ("fromQuoted", "main.ts:11 \"u\""),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
        assert_eq!(found, serde_json::json!([["literal", literal]]), "{name}");
    }
    // Each stored prototype reaches only the getter read of its owner's
    // links, never an escape.
    for (name, destination) in [
        ("first", "main.ts:16 viaO"),
        ("second", "main.ts:17 viaLit"),
        ("third", "main.ts:18 viaT"),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
        assert_eq!(
            found,
            serde_json::json!([["variable", destination]]),
            "{name}"
        );
    }
    for name in ["o", "lit", "t", "quoted"] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
    }
    unrelated_complete(&text);
}

#[test]
fn a_prototype_link_from_an_external_value_sends_the_receiver_out_at_each_lookup() {
    // R8a with row 15: `{ __proto__: ext }` links a project object to an
    // external prototype, which may hold an accessor. A lookup through it
    // sends the receiver, and a store's value, to the operation's unknown,
    // and a load yields that unknown.
    let text = format!(
        "export {{}};\ndeclare const ext: any;\nconst o: any = {{ __proto__: ext }};\nconst r = o.anything;\nconst stored = {{ s: 1 }};\no.other = stored;\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "o", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:4 o.anything"),
            external("main.ts:6 o.other = stored")
        ]
    );
    // `o` escaped at both operations, so its fields are exchanged there.
    let (outcome, _, reported) = flow(&text, "r", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:4 o.anything"),
            external("main.ts:6 o.other = stored")
        ]
    );
    // `ext` may also be `null` or a primitive (row 15), so the store also
    // creates `o`'s own field, storage of the escaped `o`: it reaches both
    // of `o`'s escape sites.
    let (_, _, reported) = flow(&text, "stored", Direction::Sinks);
    assert_eq!(
        reported,
        [
            external("main.ts:4 o.anything"),
            external("main.ts:6 o.other = stored")
        ]
    );
    unrelated_complete(&text);
}

#[test]
fn keys_reach_the_traps_of_a_proxy_prototype_of_a_known_literal() {
    // P28: `{ __proto__: proxy }` on a known literal. The prototype Proxy's
    // `has`, `get` and `set` traps receive the keys used on the literal, so
    // each key escapes at its operation.
    let text = format!(
        "export {{}};\nconst handler = {{}};\nconst proxy = new Proxy({{}}, handler);\nconst lit: any = {{ __proto__: proxy }};\nconst k = Symbol.iterator;\nconst viaIn = k in lit;\nconst viaGet = lit[k];\nlit[k] = 1;\nconst word = \"probe\";\nconst wordIn = word in lit;\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "k", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:6 k in lit"),
            external("main.ts:7 lit[k]"),
            external("main.ts:8 lit[k] = 1")
        ]
    );
    let (_, _, reported) = flow(&text, "word", Direction::Sinks);
    assert_eq!(reported, [external("main.ts:10 word in lit")]);
    unrelated_complete(&text);
}

#[test]
fn an_argument_spread_yields_an_element_inherited_through_a_proto_store() {
    // P30 with row 14: an empty array whose prototype is set to an array
    // holding `payload`, or to an object with a getter at index 0, yields
    // that value to an argument spread.
    let text = format!(
        "export {{}};\nfunction take(first?: unknown) {{ return first; }}\nconst payload = {{ tag: 1 }};\nconst proto = [payload];\nconst holes: any[] = [];\n(holes as any).__proto__ = proto;\nconst got = take(...holes);\nconst late = {{ tag: 2 }};\nconst getter = {{ get 0() {{ return late; }} }};\nconst gaps: any[] = [];\n(gaps as any).__proto__ = getter;\nconst got2 = take(...gaps);\n{UNRELATED}"
    );
    let (_, found, reported) = flow(&text, "got", Direction::Sources);
    assert!(
        found.as_array().unwrap().contains(&serde_json::json!([
            "object_literal",
            "main.ts:3 { tag: 1 }"
        ])),
        "{found} {reported:?}"
    );
    let (_, found, reported) = flow(&text, "got2", Direction::Sources);
    assert!(
        found.as_array().unwrap().contains(&serde_json::json!([
            "object_literal",
            "main.ts:8 { tag: 2 }"
        ])),
        "{found} {reported:?}"
    );
    unrelated_complete(&text);
}

#[test]
fn an_external_construction_is_bounded_to_its_arguments_receiver_and_class() {
    // Row 24: `new Ext(arg)` and `super(…)` to an external base hand out
    // their arguments, the construction receiver and the derived class, and
    // their results take an unknown there. The derived class's methods are
    // then entered by external code with unknown inputs.
    let text = format!(
        "export {{}};\ndeclare class Ext {{ constructor(a?: unknown); }}\nconst arg = {{ a: 1 }};\nconst inst = new Ext(arg);\nconst arg2 = {{ b: 2 }};\nclass Derived extends Ext {{\n  m(x: unknown) {{ return x; }}\n  constructor() {{ super(arg2); }}\n}}\nconst d = new Derived();\nconst local = {{ c: 3 }};\nclass Plain {{ n(y: unknown) {{ return y; }} }}\nconst plain = new Plain();\nconst ny = plain.n(local);\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "arg", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:4 new Ext(arg)")]);
    let (outcome, found, reported) = flow(&text, "inst", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [external("main.ts:4 new Ext(arg)")]);
    let (_, _, reported) = flow(&text, "arg2", Direction::Sinks);
    assert_eq!(reported, [external("main.ts:8 super(arg2)")]);
    let x = {
        let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", &text)]);
        let project = fixture.load();
        let query = at(&fixture, "main.ts", &text, "m(x", "x");
        let result = selected(&project, query, Direction::Sources);
        (result.outcome, unknowns(&fixture, &result))
    };
    assert_eq!(x.0, Outcome::Partial);
    assert_eq!(x.1, [external("main.ts:8 super(arg2)")]);
    let (_, _, reported) = flow(&text, "d", Direction::Sources);
    assert_eq!(reported, [external("main.ts:8 super(arg2)")]);
    // A project class constructed in the project stays complete.
    for (name, direction) in [
        ("ny", Direction::Sources),
        ("local", Direction::Sinks),
        ("plain", Direction::Sources),
    ] {
        let (outcome, _, reported) = flow(&text, name, direction);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
    }
    unrelated_complete(&text);
}

#[test]
fn a_colliding_definition_relates_only_to_its_own_field() {
    // Row 28: colliding descriptors keep every candidate, and one unknown
    // at the definition is exchanged with the colliding `(owner, key)`
    // field only: a read of that field reports it, a read of another field
    // of the same object does not.
    let text = format!(
        "export {{}};\nconst first = {{ f: 1 }};\nconst second = {{ s: 2 }};\nconst key = \"a\";\nconst other2 = \"a\";\nconst dup: any = {{ [key]: first, get [other2]() {{ return second; }}, b: 3 }};\nconst read = dup.a;\nconst fine = dup.b;\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "read", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported
            .iter()
            .any(|(reason, location)| reason == "unsupported_semantic_form"
                && location.starts_with("main.ts:6 ")),
        "{reported:?}"
    );
    let (outcome, found, reported) = flow(&text, "fine", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["literal", "main.ts:6 3"]]));
    unrelated_complete(&text);
}

#[test]
fn a_store_onto_a_colliding_key_reaches_its_field_setter_and_reads() {
    // Row 28 in both directions: a store onto a key whose definitions
    // collided writes the colliding data field (a candidate may be the one
    // present, so Node may read the stored value back) and calls a colliding
    // setter. The stored value's sinks reach the field, the setter's
    // parameter and the read, beside the collision's unknown; the read's
    // sources include it. Object literals, computed keys and static class
    // members alike.
    let text = format!(
        "export {{}};\nconst first = {{ f: 1 }}; const second = {{ s: 2 }}; const third = {{ t: 3 }};\nconst dup: any = {{ get a() {{ return second; }}, a: first }};\ndup.a = third;\nconst read = dup.a;\nconst k = \"b\"; const stored2 = {{ q: 1 }}; let seen: any;\nconst dup2: any = {{ set [k](v: any) {{ seen = v; }}, [k]: first }};\ndup2[k] = stored2;\nconst read2 = dup2[k];\nconst key = \"c\"; const stored3 = {{ r: 1 }};\nclass S {{ static get [key]() {{ return second; }} static [key] = first; }}\n(S as any)[key] = stored3;\nconst read3 = (S as any)[key];\n{UNRELATED}"
    );
    let at_dup = unsupported("main.ts:3 get a() { return second; }");
    let at_a = unsupported("main.ts:3 a: first");
    let (outcome, found, reported) = flow(&text, "third", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([
            [
                "field",
                "main.ts:3 { get a() { return second; }, a: first }"
            ],
            ["variable", "main.ts:5 read"]
        ])
    );
    assert_eq!(reported, [at_a.clone(), at_dup.clone()]);
    let (_, found, reported) = flow(&text, "read", Direction::Sources);
    assert_eq!(
        found,
        serde_json::json!([
            ["object_literal", "main.ts:2 { f: 1 }"],
            ["object_literal", "main.ts:2 { s: 2 }"],
            ["object_literal", "main.ts:2 { t: 3 }"]
        ])
    );
    assert_eq!(reported, [at_a, at_dup]);
    let (outcome, found, _) = flow(&text, "stored2", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    let found = found.as_array().unwrap().clone();
    for destination in [
        serde_json::json!(["variable", "main.ts:6 seen"]),
        serde_json::json!(["variable", "main.ts:7 v"]),
        serde_json::json!(["variable", "main.ts:9 read2"]),
    ] {
        assert!(found.contains(&destination), "{destination} {found:?}");
    }
    let (_, found, _) = flow(&text, "read2", Direction::Sources);
    assert!(
        found
            .as_array()
            .unwrap()
            .contains(&serde_json::json!(["object_literal", "main.ts:6 { q: 1 }"])),
        "{found}"
    );
    let (outcome, found, _) = flow(&text, "stored3", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        found
            .as_array()
            .unwrap()
            .contains(&serde_json::json!(["variable", "main.ts:13 read3"])),
        "{found}"
    );
    let (_, found, _) = flow(&text, "read3", Direction::Sources);
    assert!(
        found.as_array().unwrap().contains(&serde_json::json!([
            "object_literal",
            "main.ts:10 { r: 1 }"
        ])),
        "{found}"
    );
    unrelated_complete(&text);
}

#[test]
fn an_empty_or_primitive_prototype_keeps_stores_on_the_receiver() {
    // Rows 14 and 15: `null` leaves the chain empty and any other primitive
    // changes nothing, so a store still creates the receiver's own field,
    // and a literal whose prototype is not an object keeps Object.prototype
    // and its standard `__proto__` setter. Both directions.
    let text = format!(
        "export {{}};\nconst payload = {{ a: 1 }};\nconst o: any = {{ __proto__: null }};\no.x = payload;\nconst got = o.x;\nconst proto = {{ tag: 2 }};\nconst z: any = {{ __proto__: 0 }};\nz.__proto__ = proto;\nconst viaP = z.tag;\nconst n: any = {{}};\nn.__proto__ = null;\nconst payload2 = {{ b: 3 }};\nn.y = payload2;\nconst got2 = n.y;\n{UNRELATED}"
    );
    for (name, origin) in [
        ("got", "main.ts:2 { a: 1 }"),
        ("got2", "main.ts:12 { b: 3 }"),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
        assert_eq!(
            found,
            serde_json::json!([["object_literal", origin]]),
            "{name}"
        );
    }
    let (outcome, found, reported) = flow(&text, "viaP", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["literal", "main.ts:6 2"]]));
    for (name, destinations) in [
        (
            "payload",
            serde_json::json!([
                ["field", "main.ts:3 { __proto__: null }"],
                ["variable", "main.ts:5 got"]
            ]),
        ),
        (
            "payload2",
            serde_json::json!([["field", "main.ts:10 {}"], ["variable", "main.ts:14 got2"]]),
        ),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name} {reported:?}");
        assert_eq!(found, destinations, "{name}");
    }
    unrelated_complete(&text);
}

#[test]
fn a_field_initialized_on_an_external_receiver_escapes_at_the_initializer() {
    // Row 29: DefineField on the value an external base constructor returned
    // is a store into an external value: the initial value escapes at the
    // initializer, and nothing else changes.
    let text = format!(
        "export {{}};\ndeclare class Ext {{}}\nconst initial = {{ f: 1 }};\nclass D extends Ext {{ field = initial; }}\nconst d = new D();\nconst dField = (d as any).field;\n{UNRELATED}"
    );
    // Sources: the instance is the external base's value (row 24, at the
    // class declaration for the implicit constructor), so its field is an
    // external read; the initializer gives it nothing.
    let (outcome, found, reported) = flow(&text, "dField", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(
        reported,
        [
            external("main.ts:4 class D extends Ext { field = initial; }"),
            external("main.ts:6 (d as any).field")
        ]
    );
    let (outcome, _, reported) = flow(&text, "initial", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported.contains(&external("main.ts:4 field = initial;")),
        "{reported:?}"
    );
    assert!(
        reported
            .iter()
            .all(|(_, location)| location.starts_with("main.ts:4 ")
                || location.starts_with("main.ts:5 ")),
        "{reported:?}"
    );
    unrelated_complete(&text);
}

#[test]
fn private_failures_are_deferrals_at_their_operation() {
    // Row 30: a private read or write on an object without the brand
    // throws. The read's value takes the unknown at the operation, and the
    // written value escapes into it.
    let text = format!(
        "export {{}};\nclass P {{\n  #x: unknown = {{ v: 1 }};\n  static read(o: any) {{ return o.#x; }}\n  static write(o: any, v: unknown) {{ o.#x = v; }}\n}}\nconst got = P.read({{}});\nconst written = {{ q: 1 }};\nP.write({{}}, written);\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported.contains(&unsupported("main.ts:4 o.#x")),
        "{reported:?}"
    );
    let (outcome, _, reported) = flow(&text, "written", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:5 o.#x = v")]);
    unrelated_complete(&text);
}

#[test]
fn invalid_heritage_is_a_deferral_on_the_class_prototype_links() {
    // Row 31: heritage the model does not admit gives the class's prototype
    // links the unknown, so only lookups through that class reach it.
    let text = format!(
        "export {{}};\nconst notAClass: any = {{ m() {{ return 1; }} }};\nclass H extends notAClass {{ k() {{ return 1; }} }}\nconst viaClass = (H as any).zzz;\nconst own = {{ z: 1 }};\nconst ownRead = own.z;\n{UNRELATED}"
    );
    // Sources: a lookup through the class visits the deferral, an unknown
    // candidate, so the read takes the lookup's unknowns (R8a).
    let (outcome, found, reported) = flow(&text, "viaClass", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(
        reported,
        [
            external("main.ts:4 (H as any).zzz"),
            unsupported("main.ts:4 (H as any).zzz")
        ]
    );
    // Sinks: the heritage value escapes into the deferral at the class.
    let (outcome, _, reported) = flow(&text, "notAClass", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [unsupported(
            "main.ts:3 class H extends notAClass { k() { return 1; } }"
        )]
    );
    let (outcome, _, reported) = flow(&text, "ownRead", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn an_object_reaching_an_unsupported_unknown_escapes_by_the_ordinary_rule() {
    // R15: an array reaching the deferral of an argument spread with an own
    // iterator escapes there, and its storage is exchanged with that
    // unknown. No other answer changes.
    let text = format!(
        "export {{}};\nfunction take(...xs: unknown[]) {{ return xs[0]; }}\nconst payload = {{ p: 1 }};\nconst list: any[] = [payload];\nlist[Symbol.iterator] = () => ({{ next: () => ({{ value: payload, done: false }}) }});\nconst got = take(...list);\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "list", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:6 ...list")]);
    let (_, _, reported) = flow(&text, "payload", Direction::Sinks);
    assert!(
        reported.contains(&unsupported("main.ts:6 ...list")),
        "{reported:?}"
    );
    // Sources: the yields are the deferral's unknown and the array's own
    // element, which the standard iterator may still yield.
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:3 { p: 1 }"]])
    );
    assert_eq!(reported, [unsupported("main.ts:6 ...list")]);
    unrelated_complete(&text);
}

#[test]
fn a_class_constructed_through_an_external_base_escapes_as_new_target() {
    // Row 24: `super(…)` to an external base hands out the class being
    // constructed (`newTarget`), so the class's own `--sinks` reports that
    // construction, for an implicit and an explicit `super`, a class
    // expression, and a subclass that is the actual `newTarget`. An implicit
    // constructor's `super(…)` is located at its class declaration. `Sub`
    // escapes there, so its prototype links are storage external code may
    // replace, and its own implicit `super(…)` may also be external.
    let text = format!(
        "export {{}};\ndeclare class Ext {{ constructor(a?: unknown); }}\nclass Handler extends Ext {{}}\nconst h = new Handler();\nclass Explicit extends Ext {{ constructor() {{ super(); }} }}\nclass Sub extends Explicit {{}}\nconst s = new Sub();\nconst Anon = class extends Ext {{}};\nconst a = new Anon();\n{UNRELATED}"
    );
    for (name, expected) in [
        (
            "Handler",
            vec![external("main.ts:3 class Handler extends Ext {}")],
        ),
        (
            "Sub",
            vec![
                external("main.ts:5 super()"),
                external("main.ts:6 class Sub extends Explicit {}"),
            ],
        ),
        ("Anon", vec![external("main.ts:8 class extends Ext {}")]),
    ] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(reported, expected, "{name}");
    }
    unrelated_complete(&text);
}

#[test]
fn the_standard_getter_yields_a_null_prototype() {
    // Rows 14 and 15: `null` stored as a prototype is a primitive that no
    // prototype link holds, but the standard getter returns it. Here `super`
    // finds the getter through the home's prototype and runs it with the
    // borrowing receiver, whose prototype is `nil`. Both directions.
    let text = format!(
        "export {{}};\nconst nil = null;\nconst home = {{ read() {{ return super.__proto__; }} }};\nconst receiver = {{ __proto__: nil, read: home.read }};\nconst got = receiver.read();\nconst set: any = {{}};\nset.__proto__ = nil;\nconst viaSet = set.__proto__;\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["literal", "main.ts:2 null"]]));
    // Before the setter ran, `set`'s prototype was the built-in one, which
    // the getter reports as an external value at the read.
    let (outcome, found, reported) = flow(&text, "viaSet", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([["literal", "main.ts:2 null"]]));
    assert_eq!(reported, [external("main.ts:8 set.__proto__")]);
    // Flow-insensitively the setter's store may also run once `set`'s chain
    // is already empty, where it defines an own `__proto__` field.
    let (outcome, found, reported) = flow(&text, "nil", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([
            ["return", "main.ts:3 read() { return super.__proto__; }"],
            ["variable", "main.ts:5 got"],
            ["field", "main.ts:6 {}"],
            ["variable", "main.ts:8 viaSet"]
        ])
    );
    unrelated_complete(&text);
}

#[test]
fn constructions_through_an_implicit_constructor_share_the_class_declarations_unknown() {
    // Row 24: an implicit constructor's `super(…)` to an external base is
    // located at the class declaration. Every construction of the class,
    // with or without its own arguments, reports that one site, never
    // another statement's `new`; each argument escapes there.
    let text = format!(
        "export {{}};\ndeclare class Ext {{ constructor(a?: unknown); }}\nclass Imp extends Ext {{ m(x: unknown) {{ return x; }} }}\nconst first = new Imp();\nconst second = new Imp();\nconst arg = {{ a: 1 }};\nconst third = new Imp(arg);\n{UNRELATED}"
    );
    let declaration = external("main.ts:3 class Imp extends Ext { m(x: unknown) { return x; } }");
    for name in ["first", "second", "third"] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, serde_json::json!([]), "{name}");
        assert_eq!(reported, std::slice::from_ref(&declaration), "{name}");
    }
    for (name, direction) in [("arg", Direction::Sinks), ("Imp", Direction::Sinks)] {
        let (outcome, _, reported) = flow(&text, name, direction);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(reported, std::slice::from_ref(&declaration), "{name}");
    }
    unrelated_complete(&text);
}

#[test]
fn a_null_prototype_escapes_with_its_owner() {
    // Rows 14 and 15 with escape closure: external code can read an escaped
    // object's prototype (`Object.getPrototypeOf`), also when it is `null`,
    // so the `null` reaches its owner's escape sites: a literal's prototype,
    // a prototype stored before the owner escaped, and one stored after.
    let text = format!(
        "export {{}};\ndeclare function consume(value: object): void;\nconst nil = null;\nconst box = {{ __proto__: nil }};\nconsume(box);\nconst late = null;\nconst early: any = {{}};\nearly.__proto__ = late;\nconsume(early);\nconst after = null;\nconst escaped: any = {{}};\nconsume(escaped);\nescaped.__proto__ = after;\nconst kept = null;\nconst local: any = {{ __proto__: kept }};\nfunction pass(value: null): null {{ return value; }}\nconst slow = null;\nconst relayed = {{ __proto__: pass(slow) }};\nconsume(relayed);\n{UNRELATED}"
    );
    // A store onto an escaped receiver also keeps its chained lookup unknown
    // at the store (the receiver's prototype may be external there).
    for (name, expected) in [
        ("nil", vec![external("main.ts:5 consume(box)")]),
        // Arrives at the prototype slot only after a call returns it.
        ("slow", vec![external("main.ts:19 consume(relayed)")]),
        (
            "late",
            vec![
                external("main.ts:8 early.__proto__ = late"),
                external("main.ts:9 consume(early)"),
            ],
        ),
        (
            "after",
            vec![
                external("main.ts:12 consume(escaped)"),
                external("main.ts:13 escaped.__proto__ = after"),
            ],
        ),
    ] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(reported, expected, "{name}");
    }
    // A prototype of an object that never escaped reaches no external code.
    let (outcome, _, reported) = flow(&text, "kept", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_null_prototype_read_through_the_getter_escapes_as_a_key() {
    // Rows 14, 15 and 36: the getter yields the `null` prototype, which then
    // keys a lookup on an external object. ToPropertyKey hands the trap
    // `"null"`, so the key's values escape at `ext[key]`, along the getter's
    // path exactly as for the `null` used directly.
    let text = format!(
        "export {{}};\ndeclare const ext: any;\nconst nil = null;\nconst home = {{ read() {{ return super.__proto__; }} }};\nconst receiver = {{ __proto__: nil, read: home.read }};\nconst key: any = receiver.read();\nconst result = ext[key];\nconst direct = null;\nconst viaDirect = ext[direct as any];\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "key", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([["literal", "main.ts:3 null"]]));
    for (name, site) in [
        ("nil", "main.ts:7 ext[key]"),
        ("key", "main.ts:7 ext[key]"),
        ("direct", "main.ts:9 ext[direct as any]"),
    ] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(reported, [external(site)], "{name}");
    }
    unrelated_complete(&text);
}

// V4b-2: facts-side families at their interim treatment (rows 2 to 4, 6 to 8,
// 11, 23, 25), which V4c to V4f replace for their own families only.

#[test]
fn an_await_of_a_plain_object_is_that_object() {
    // Row 2 (V4c, was an interim deferral): PromiseResolve of an object
    // without `then` is that object; nothing escapes.
    let text = format!(
        "export {{}};\nconst box = {{ k: 1 }};\nasync function run() {{ const got = await box; return got; }}\nrun();\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { k: 1 }"]])
    );
    let (outcome, _, reported) = flow(&text, "box", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn an_async_function_is_ordinary_inside_and_its_call_value_is_its_async_result() {
    // Row 3 (V4c, was an interim deferral): the body and parameters are an
    // ordinary function's; the call's value is the function's
    // `async_result`, and returned values reach its resolution slot without
    // escaping.
    let text = format!(
        "export {{}};\nasync function f(x: {{ a: number }}) {{ const seen = x; return seen; }}\nconst arg = {{ a: 1 }};\nconst result = f(arg);\nconst arrow = async (y: unknown) => y;\nconst arrowArg = {{ b: 2 }};\narrow(arrowArg);\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "seen", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:3 { a: 1 }"]])
    );
    let (outcome, found, reported) = flow(&text, "result", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([[
            "async_result",
            "main.ts:2 async function f(x: { a: number }) { const seen = x; return seen; }"
        ]])
    );
    let (outcome, _, reported) = flow(&text, "arg", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, _, reported) = flow(&text, "arrowArg", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn an_array_pattern_iterates_its_value_and_an_object_pattern_reads_its_keys() {
    // Row 4: an object pattern element is a read of its key on the matched
    // value, in a declaration, a parameter and an assignment, also into a
    // member target (V4e). An array pattern iterates its matched value
    // (V4e-2): the empty array yields nothing, so the default applies.
    let text = format!(
        "export {{}};\nconst src = {{ a: {{ n: 1 }} }};\nconst {{ a }} = src;\nconst fromDecl = a;\nfunction take({{ b }}: any) {{ return b; }}\nconst param = {{ b: 2 }};\nconst fromParam = take(param);\nlet target: any;\nconst assigned = {{ c: 3 }};\n({{ c: target }} = assigned);\nconst fromAssign = target;\nconst fallback = {{ d: 4 }};\nconst [first = fallback] = [] as any[];\nconst fromDefault = first;\nconst holder: any = {{ p: 0 }};\nconst piece = {{ e: 5 }};\n({{ e: holder.p }} = piece);\nconst fromMember = holder.p;\n{UNRELATED}"
    );
    for (read, initializer, origin) in [
        (
            "fromDecl",
            "src",
            json!(["object_literal", "main.ts:2 { n: 1 }"]),
        ),
        ("fromParam", "param", json!(["literal", "main.ts:6 2"])),
        ("fromAssign", "assigned", json!(["literal", "main.ts:9 3"])),
    ] {
        let (outcome, found, reported) = flow(&text, read, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{read}: {reported:?}");
        assert_eq!(found, json!([origin]), "{read}");
        let (outcome, _, reported) = flow(&text, initializer, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{initializer}: {reported:?}");
    }
    let (outcome, found, reported) = flow(&text, "fromDefault", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:12 { d: 4 }"]])
    );
    let (outcome, _, reported) = flow(&text, "fallback", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    // A member target is a store of the element's read.
    let (outcome, found, reported) = flow(&text, "fromMember", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["literal", "main.ts:15 0"], ["literal", "main.ts:16 5"]])
    );
    unrelated_complete(&text);
}

#[test]
fn an_array_spread_adds_its_elements_and_an_object_spread_copies_own_properties() {
    // Row 6: an object spread copies the operand's own properties into the
    // literal, which stays its own origin (V4e). An array spread adds what
    // iterating its operand yields to the literal's elements (V4e-2).
    let text = format!(
        "export {{}};\nconst items = [{{ i: 1 }}];\nconst arr = [...items];\nconst fromArray = arr[0];\nconst obj = {{ k: {{ j: 2 }} }};\nconst copy = {{ ...obj }};\nconst fromObject = copy.k;\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "fromArray", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { i: 1 }"]])
    );
    let (outcome, _, reported) = flow(&text, "items", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, found, reported) = flow(&text, "fromObject", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:5 { j: 2 }"]]));
    let (outcome, _, reported) = flow(&text, "obj", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, found, reported) = flow(&text, "copy", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:6 { ...obj }"]])
    );
    unrelated_complete(&text);
}

#[test]
fn for_of_yields_array_elements_other_iteration_is_a_deferral_and_for_in_keys_are_computed() {
    // Row 8: `for … of` over an array yields its elements (V4e-2); the
    // iteration of a value other than an array is a deferral at its site; a
    // `for … in` key is `computed` and hands its object to nothing.
    let text = format!(
        "export {{}};\nconst list = [{{ e: 1 }}];\nlet fromLoop: unknown;\nfor (const item of list) {{ fromLoop = item; }}\nconst keyed = {{ a: 1 }};\nlet fromKey: unknown;\nfor (const key in keyed) {{ fromKey = key; }}\nfunction collect(...values: unknown[]) {{ return values[0]; }}\nconst iterable = {{ m: 1 }};\nconst spreadOut = collect(...(iterable as any));\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "fromLoop", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { e: 1 }"]])
    );
    let (outcome, _, reported) = flow(&text, "list", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    // Iterating a value other than an array is the deferral at the spread.
    let site = "main.ts:10 ...(iterable as any)";
    let (outcome, found, reported) = flow(&text, "spreadOut", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [unsupported(site)]);
    let (outcome, _, reported) = flow(&text, "iterable", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported(site)]);
    let (outcome, found, reported) = flow(&text, "fromKey", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([[
            "computed",
            "main.ts:7 for (const key in keyed) { fromKey = key; }"
        ]])
    );
    let (outcome, _, reported) = flow(&text, "keyed", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_thrown_value_escapes_at_its_throw_and_a_catch_binding_is_its_own_unknown() {
    // Row 7, interim: thrown values escape at the `throw`; the `catch`
    // binding is its own unknown at the clause.
    let text = format!(
        "export {{}};\nconst thrown = {{ t: 1 }};\nlet caught: unknown;\ntry {{ throw thrown; }} catch (error) {{ caught = error; }}\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "thrown", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:4 throw thrown;")]);
    let (outcome, found, reported) = flow(&text, "caught", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(
        reported,
        [unsupported("main.ts:4 catch (error) { caught = error; }")]
    );
    unrelated_complete(&text);
}

#[test]
fn a_using_binding_keeps_its_resource_which_escapes_at_the_declaration() {
    // Row 23, interim: the binding holds the initializer's identity, and the
    // resource escapes at the declaration.
    let text = format!(
        "export {{}};\nconst resource = {{ [Symbol.dispose]() {{}} }};\n{{ using held = resource; const fromUsing = held; }}\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "fromUsing", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { [Symbol.dispose]() {} }"]])
    );
    let (outcome, _, reported) = flow(&text, "resource", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:3 held = resource")]);
    unrelated_complete(&text);
}

#[test]
fn an_import_of_a_json_module_reads_its_json_module_value() {
    // Row 25 (V4d): a default import of a JSON module is its `json_module`
    // value; a named import reads its property, which yields the value and
    // its unknown-key field, which every store into it reaches. The module
    // adds no unknown.
    const JSON_CONFIG: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler","resolveJsonModule":true,"strict":true},"files":["app.ts"]}"#;
    let app = format!(
        "import data from './data.json';\nimport {{ tag }} from './data.json';\nconst value = data;\nconst named = tag;\nconst stored = {{ s: 1 }};\n(data as any).extra = stored;\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", JSON_CONFIG),
        ("app.ts", app.as_str()),
        ("data.json", "{\"tag\":\"json\"}\n"),
    ];
    let json_value = json!(["json_module", "data.json:1 {\"tag\":\"json\"}"]);
    for (read, expected) in [
        ("value", json!([json_value.clone()])),
        (
            "named",
            json!([["object_literal", "app.ts:5 { s: 1 }"], json_value.clone()]),
        ),
    ] {
        let (outcome, found, reported) = flow_files(&files, read, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{read}: {reported:?}");
        assert_eq!(found, expected, "{read}");
    }
    // A store into the imported value reaches its unknown-key field.
    let (outcome, _, reported) = flow_files(&files, "stored", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, _, reported) = flow_files(&files, "unrelated", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, _, reported) = flow_files(&files, "other", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}

// V4b-2: facts-side families at their final treatment (rows 5, 16, 20 to 22,
// 26, 27, 31).

#[test]
fn an_identifier_without_a_lexical_value_is_an_external_read_at_its_site() {
    // Row 5 (and row 32's rule): an expression identifier with no examined
    // binding, such as `undefined`, `globalThis` or an undeclared name, is
    // an external read with its own unknown; a call through one is external
    // at the call only.
    let text = format!(
        "export {{}};\nconst fromUndefined = undefined;\nconst fromGlobal = globalThis;\nconst passed = {{ q: 1 }};\nundeclaredFunction(passed);\n{UNRELATED}"
    );
    for (read, site) in [
        ("fromUndefined", "main.ts:2 undefined"),
        ("fromGlobal", "main.ts:3 globalThis"),
    ] {
        let (outcome, found, reported) = flow(&text, read, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{read}");
        assert_eq!(found, serde_json::json!([]), "{read}");
        assert_eq!(reported, [external(site)], "{read}");
    }
    let (outcome, _, reported) = flow(&text, "passed", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:5 undeclaredFunction(passed)")]);
    unrelated_complete(&text);
}

#[test]
fn a_generator_call_is_a_deferral_at_the_call_and_yields_escape_at_their_sites() {
    // Row 16: the call binds arguments normally; its value is the deferral
    // unknown at the call; `yield` operands and returns escape at their
    // sites, and a `yield`'s value is its own unknown.
    let text = format!(
        "export {{}};\nfunction* gen(x: {{ g: number }}) {{ const seen = x; const y = yield x; return y; }}\nconst arg = {{ g: 1 }};\nconst it = gen(arg);\nconst ret = {{ r: 1 }};\nfunction* last() {{ return ret; }}\nlast();\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "seen", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:3 { g: 1 }"]])
    );
    for (read, site) in [("it", "main.ts:4 gen(arg)"), ("y", "main.ts:2 yield x")] {
        let (outcome, found, reported) = flow(&text, read, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{read}");
        assert_eq!(found, serde_json::json!([]), "{read}");
        assert_eq!(reported, [unsupported(site)], "{read}");
    }
    for (value, site) in [
        ("arg", "main.ts:2 yield x"),
        ("ret", "main.ts:6 return ret;"),
    ] {
        let (outcome, _, reported) = flow(&text, value, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{value}");
        assert_eq!(reported, [unsupported(site)], "{value}");
    }
    unrelated_complete(&text);
}

#[test]
fn arguments_receives_every_argument_and_escapes_at_its_site() {
    // Row 20: a function's all-arguments target receives every argument at
    // every position; it escapes into the unknown at each `arguments` site,
    // whose value is that unknown. An arrow's `arguments` is its enclosing
    // function's.
    let text = format!(
        "export {{}};\nfunction all(first: unknown) {{ return arguments; }}\nconst passed = {{ p: 1 }};\nconst extra = {{ p: 2 }};\nconst got = all(passed, extra);\nfunction outer() {{ const inner = () => arguments; return inner(); }}\nconst nested = {{ p: 3 }};\nconst throughArrow = outer(nested);\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [unsupported("main.ts:2 arguments")]);
    for value in ["passed", "extra"] {
        let (outcome, _, reported) = flow(&text, value, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{value}");
        assert_eq!(reported, [unsupported("main.ts:2 arguments")], "{value}");
    }
    let (outcome, _, reported) = flow(&text, "nested", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:6 arguments")]);
    let (_, _, reported) = flow(&text, "throughArrow", Direction::Sources);
    assert_eq!(reported, [unsupported("main.ts:6 arguments")]);
    unrelated_complete(&text);
}

#[test]
fn new_target_is_the_constructed_callee_forwarded_through_super() {
    // Row 21 (P22): construction stores the constructed callee, `super(…)`
    // forwards it, an ordinary call stores nothing, and an uncalled export
    // is entered with itself and its entry's unknown.
    let text = format!(
        "export {{}};\nfunction Made(this: any) {{ this.target = new.target; }}\nconst made = new (Made as any)();\nconst fromNew = made.target;\nclass Base {{ seen: unknown; constructor() {{ this.seen = new.target; }} }}\nclass Derived extends Base {{}}\nconst derived = new Derived();\nconst fromSuper = derived.seen;\nfunction Plain() {{ return new.target; }}\nconst called = Plain();\nexport function Exported() {{ const nt = new.target; return nt; }}\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "fromNew", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([[
            "function",
            "main.ts:2 function Made(this: any) { this.target = new.target; }"
        ]])
    );
    let (outcome, found, reported) = flow(&text, "fromSuper", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["class", "main.ts:6 class Derived extends Base {}"]])
    );
    let (outcome, found, reported) = flow(&text, "called", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, serde_json::json!([]));
    let exported = "main.ts:11 export function Exported() { const nt = new.target; return nt; }";
    let (outcome, found, reported) = flow(&text, "nt", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([["function", exported]]));
    assert_eq!(reported, [external(exported)]);
    // Sinks: the constructed class reaches the base constructor's read.
    let (outcome, _, reported) = flow(&text, "Derived", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn import_meta_is_an_external_value_at_its_site() {
    // Row 22: `import.meta` is a host object, an external value at the site.
    let text = format!(
        "export {{}};\nconst meta = import.meta;\nconst into = {{ q: 1 }};\n(import.meta as any).stash = into;\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "meta", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [external("main.ts:2 import.meta")]);
    let (outcome, _, reported) = flow(&text, "into", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [external("main.ts:4 (import.meta as any).stash = into")]
    );
    unrelated_complete(&text);
}

#[test]
fn a_side_effect_import_adds_nothing() {
    // Row 26: an in-universe module's top level is already examined.
    let main = format!("import './side';\n{UNRELATED}");
    let files = [
        ("tsconfig.json", LIB),
        ("main.ts", main.as_str()),
        (
            "side.ts",
            "const local = { z: 1 };\nexport const sideRead = local.z;\n",
        ),
    ];
    for (name, direction) in [
        ("unrelated", Direction::Sources),
        ("other", Direction::Sinks),
        ("sideRead", Direction::Sources),
        ("local", Direction::Sinks),
    ] {
        let (outcome, _, reported) = flow_files(&files, name, direction);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    }
}

#[test]
fn an_unrepresentable_name_relates_only_to_its_own_operation() {
    // Row 27: the key is dynamic; the `unrepresentable_identity` unknown
    // exchanges with the load's value or the stored value only, whether the
    // name is spelled at the operation or arrives as a runtime key.
    let text = format!(
        "export {{}};\nconst o: any = {{}};\nconst stored = \"payload\";\no[\"\\uD800\"] = stored;\nconst got = o[\"\\uD800\"];\nconst k = \"\\uDC00\";\nconst viaKey = o[k];\n{UNRELATED}"
    );
    let unrepresentable =
        |location: &str| ("unrepresentable_identity".to_string(), location.to_string());
    // A primitive: the key may spell any string (row 38), but a primitive
    // stored through the `__proto__` setter changes nothing (row 14).
    let stored = serde_json::json!([["literal", "main.ts:3 \"payload\""]]);
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, stored);
    assert_eq!(
        reported,
        [
            external("main.ts:5 o[\"\\uD800\"]"),
            unrepresentable("main.ts:5 \"\\uD800\"")
        ]
    );
    let (outcome, found, reported) = flow(&text, "viaKey", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, stored);
    assert_eq!(
        reported,
        [external("main.ts:7 o[k]"), unrepresentable("main.ts:7 k")]
    );
    let (outcome, _, reported) = flow(&text, "stored", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unrepresentable("main.ts:4 \"\\uD800\"")]);
    unrelated_complete(&text);
}

#[test]
fn invalid_forms_are_deferrals_at_their_site() {
    // Row 31: a rejected rest parameter or parameter property, a private
    // name without a declaration, `super` outside a method, a TS1358 tagged
    // template, a shorthand initializer outside a pattern and an assignment
    // to a non-reference: each operand escapes into one unknown at the form,
    // whose value is that unknown.
    let text = format!(
        "export {{}};\n// @ts-nocheck\nfunction bad(...rest: any[], last: any) {{ return rest; }}\nconst restArg = {{ r: 1 }};\nconst fromRest = bad(restArg, 2);\nclass Q {{ read(o: any) {{ return o.#missing; }} write(o: any, v: any) {{ o.#missing = v; }} }}\nconst fromPrivate = new Q().read({{}});\nconst written = {{ w: 1 }};\nnew Q().write({{}}, written);\nfunction plain() {{ return super.x; }}\nconst fromSuper = plain();\nconst tagArg = {{ t: 1 }};\nconst tagged = (null as any)?.tag`x${{tagArg}}`;\nconst init = {{ i: 1 }};\nconst shorthand = {{ a = init }};\ndeclare function f(): any;\nconst assignedValue = {{ v: 1 }};\n(f() as any) = assignedValue;\nclass PP {{ constructor(public ...rest: any[]) {{}} }}\nconst ppArg = {{ p: 1 }};\nnew PP(ppArg);\n{UNRELATED}"
    );
    for (read, site) in [
        ("fromRest", "main.ts:3 ...rest: any[]"),
        ("fromPrivate", "main.ts:6 o.#missing"),
        ("fromSuper", "main.ts:10 super"),
        ("tagged", "main.ts:13 (null as any)?.tag`x${tagArg}`"),
    ] {
        let (outcome, found, reported) = flow(&text, read, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{read}");
        assert_eq!(found, serde_json::json!([]), "{read}");
        assert_eq!(reported, [unsupported(site)], "{read}");
    }
    for (value, site) in [
        ("restArg", "main.ts:3 ...rest: any[]"),
        ("written", "main.ts:6 o.#missing = v"),
        ("tagArg", "main.ts:13 (null as any)?.tag`x${tagArg}`"),
        ("init", "main.ts:15 a = init"),
        ("assignedValue", "main.ts:18 (f() as any) = assignedValue"),
        ("ppArg", "main.ts:19 public ...rest: any[]"),
    ] {
        let (outcome, _, reported) = flow(&text, value, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{value}");
        assert_eq!(reported, [unsupported(site)], "{value}");
    }
    let (outcome, found, reported) = flow(&text, "shorthand", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:15 { a = init }"]])
    );
    unrelated_complete(&text);
}

#[test]
fn a_literal_import_outside_the_universe_is_an_external_call() {
    // Row 11 (owner ruling 048f5856): a literal specifier that resolves to
    // no examined module loads external code, an `external_code` unknown at
    // the call into which its arguments escape. One that resolves into the
    // universe is an `async_result` (V4d).
    let main = format!(
        "export {{}};\nconst options = {{ with: {{}} }};\nconst loaded = import(\"pkg\", options);\n{UNRELATED}"
    );
    // `pkg` resolves to a declaration file, outside the examined universe.
    let files = [
        ("tsconfig.json", LIB),
        ("main.ts", main.as_str()),
        (
            "node_modules/pkg/package.json",
            r#"{"name":"pkg","types":"index.d.ts"}"#,
        ),
        (
            "node_modules/pkg/index.d.ts",
            "export declare const e: number;\n",
        ),
    ];
    let (outcome, found, reported) = flow_files(&files, "loaded", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [external("main.ts:3 import(\"pkg\", options)")]);
    let (outcome, _, reported) = flow_files(&files, "options", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:3 import(\"pkg\", options)")]);
    for (name, direction) in [
        ("unrelated", Direction::Sources),
        ("other", Direction::Sinks),
    ] {
        let (outcome, _, reported) = flow_files(&files, name, direction);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    }
    // In the universe (row 11, V4d): a promise used as a value is the
    // import's `async_result`, and the module's namespace escapes nowhere.
    let main = format!("export {{}};\nconst loaded = import(\"./side\");\n{UNRELATED}");
    let files = [
        ("tsconfig.json", LIB),
        ("main.ts", main.as_str()),
        ("side.ts", "export const sideValue = { s: 1 };\n"),
    ];
    let (outcome, found, reported) = flow_files(&files, "loaded", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([["async_result", "main.ts:2 import(\"./side\")"]])
    );
    let (outcome, _, reported) = flow_files(&files, "sideValue", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete_files(&files);
}

// Review round 1 of V4b-2.

/// `flow` for the selected callable's return slot (`--returns`).
fn flow_returns(
    text: &str,
    name: &str,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", text)]);
    let project = fixture.load();
    let typescript_parser::value_flow::ValueFlowAnswer::Selected(result) = project
        .value_flow(request(named(name), direction, true))
        .unwrap()
    else {
        panic!("{name} --returns selects nothing")
    };
    let mut reported = unknowns(&fixture, &result);
    reported.sort();
    (result.outcome, origins(&fixture, &result), reported)
}
/// The kind and spelled location of each `--sinks` destination of `name`.
fn destinations(text: &str, name: &str) -> (Outcome, Vec<(String, String)>) {
    let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", text)]);
    let result = selected(&fixture.load(), named(name), Direction::Sinks);
    let found = result
        .results
        .iter()
        .map(|r| (r.site.kind.clone(), spelled(&fixture, &r.site.location)))
        .collect();
    (result.outcome, found)
}

#[test]
fn a_rest_pattern_receives_every_argument_from_its_position() {
    // Row 4: a rest pattern's input is the rest array, which holds every
    // argument from its position on; the array pattern iterates it (V4e-2),
    // and every name receives every argument (index-insensitive).
    let text = format!(
        "export {{}};\nconst first = {{ f: 1 }};\nconst second = {{ s: 2 }};\nfunction take(...[a, b]: object[]) {{ const seen = b; }}\ntake(first, second);\n{UNRELATED}"
    );
    for value in ["first", "second"] {
        let (outcome, found, reported) = flow(&text, value, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{value}: {reported:?}");
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row[0] == "variable" && row[1] == "main.ts:4 seen"),
            "{value}: {found}"
        );
    }
    let (outcome, found, reported) = flow(&text, "seen", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([
            ["object_literal", "main.ts:2 { f: 1 }"],
            ["object_literal", "main.ts:3 { s: 2 }"]
        ])
    );
    unrelated_complete(&text);
}

#[test]
fn a_generators_return_slot_holds_its_returned_values_which_escape_at_the_return() {
    // Row 16: the call's value is the deferral at the call; the explicit
    // returns stay the selectable return slot, and they escape at the
    // `return`.
    let text = format!(
        "export {{}};\nconst ret = {{ r: 1 }};\nfunction* last() {{ return ret; }}\nlast();\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow_returns(&text, "last", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { r: 1 }"]])
    );
    let (outcome, _, reported) = flow_returns(&text, "last", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:3 return ret;")]);
    unrelated_complete(&text);
}

#[test]
fn a_for_in_pattern_head_is_a_pattern_deferral() {
    // Rows 8 and 4: a `for … in` head that destructures the key is a
    // pattern whose deferral its targets receive and its defaults escape
    // into; an identifier head receives the computed key.
    let text = format!(
        "export {{}};\nconst fallback = {{ f: 1 }};\nlet selected: any;\nfor ({{ constructor: selected = fallback }} in {{ a: 1 }}) {{}}\nconst seen = selected;\n{UNRELATED}"
    );
    let pattern = "main.ts:4 { constructor: selected = fallback }";
    // The default is itself an assignment, so `fallback` may be bound.
    let (outcome, found, reported) = flow(&text, "seen", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "main.ts:2 { f: 1 }"]])
    );
    assert_eq!(reported, [unsupported(pattern)]);
    let (outcome, _, reported) = flow(&text, "fallback", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported(pattern)]);
    unrelated_complete(&text);
}

#[test]
fn an_invalid_private_access_escapes_its_receiver() {
    // Row 31: the deferral rule escapes the access's evaluated receiver too.
    let text = format!(
        "export {{}};\nconst receiver = {{ r: 1 }};\nconst tested = {{ t: 1 }};\nclass Q {{ read(o: any) {{ return o.#missing; }} test(o: any) {{ return #missing in o; }} }}\nnew Q().read(receiver);\nnew Q().test(tested);\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow(&text, "receiver", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:4 o.#missing")]);
    let (outcome, _, reported) = flow(&text, "tested", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported.len(), 1, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_write_to_an_identifier_without_a_binding_escapes_at_the_write() {
    // Rows 5 and 32: a write to a name with no examined binding escapes the
    // stored value at its own site, and a function stored there is entered
    // with unknown inputs.
    let text = format!(
        "export {{}};\nconst payload = {{ p: 1 }};\n// @ts-ignore\nleaked = payload;\nconst logical = {{ l: 1 }};\n// @ts-ignore\nleakedLogical ||= logical;\n// @ts-ignore\nleakedFn = (x: any) => {{ const entered = x; }};\n{UNRELATED}"
    );
    for (value, site) in [
        ("payload", "main.ts:4 leaked"),
        ("logical", "main.ts:7 leakedLogical"),
    ] {
        let (outcome, _, reported) = flow(&text, value, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{value}");
        assert_eq!(reported, [external(site)], "{value}");
    }
    let (outcome, _, reported) = flow(&text, "entered", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:9 leakedFn")]);
    unrelated_complete(&text);
}

#[test]
fn new_target_is_a_sinks_destination_of_the_constructed_callee() {
    // Row 21 (P22): the constructed class or function reaches every
    // `new.target` read of its construction, also through `super(…)`, and
    // an uncalled export reaches its own.
    let text = format!(
        "export {{}};\nfunction Made(this: any) {{ this.target = new.target; }}\nconst made = new (Made as any)();\nconst fromNew = made.target;\nclass Base {{ seen: unknown; constructor() {{ this.seen = new.target; }} }}\nclass Derived extends Base {{}}\nconst derived = new Derived();\nconst fromSuper = derived.seen;\nexport function Exported() {{ const nt = new.target; return nt; }}\n{UNRELATED}"
    );
    for (name, read) in [
        ("Made", "main.ts:4 fromNew"),
        ("Derived", "main.ts:8 fromSuper"),
        ("Exported", "main.ts:9 nt"),
    ] {
        let (_, found) = destinations(&text, name);
        assert!(
            found.contains(&("variable".to_string(), read.to_string())),
            "{name}: {found:?}"
        );
    }
    unrelated_complete(&text);
}

#[test]
fn a_rejected_rest_parameter_property_writes_its_deferral() {
    // Row 31: TypeScript rejects a rest parameter property (TS1317) but
    // emits its assignment; the deferral's written target, the field,
    // receives the unknown, and the argument escapes.
    let text = format!(
        "export {{}};\nconst payload = {{ p: 1 }};\nclass C {{ constructor(public ...rest: unknown[]) {{}} }}\nconst c = new C(payload);\nconst viaC = c.rest;\n{UNRELATED}"
    );
    let site = "main.ts:3 public ...rest: unknown[]";
    let (outcome, found, reported) = flow(&text, "viaC", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [unsupported(site)]);
    let (outcome, _, reported) = flow(&text, "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported(site)]);
    unrelated_complete(&text);
}

// Review round 2 of V4b-2.

#[test]
fn every_exported_alias_of_a_constructor_reaches_its_new_target() {
    // Row 21: each export through which external code may construct the
    // function is a holder of its `new.target`, including a field of an
    // exported container.
    let text = format!(
        "export {{}};\nfunction Made() {{ const nt = new.target; return nt; }}\nexport const A = Made;\nexport const B = Made;\nexport const holder = {{ C: Made }};\n{UNRELATED}"
    );
    for name in ["A", "B", "Made"] {
        let (_, found) = destinations(&text, name);
        assert!(
            found.contains(&("variable".to_string(), "main.ts:2 nt".to_string())),
            "{name}: {found:?}"
        );
    }
    unrelated_complete(&text);
}

#[test]
fn a_rejected_rest_parameter_property_follows_the_class_field_semantics() {
    // Row 31 under each emit: with native define semantics an own field is
    // defined before the assignment, so an inherited getter-only accessor
    // does not reject it; without, the assignment is a [[Set]]. Either way
    // the payload escapes at the parameter.
    let program = "export {};\nconst payload = { p: 1 };\nclass Base { get rest(): any { return 0; } }\nclass C extends Base { constructor(public ...rest: unknown[]) { super(); } }\nconst got = new C(payload).rest;\nclass D { constructor(public ...rest: unknown[]) {} }\nconst viaD = new D(payload).rest;\n";
    let site = unsupported("main.ts:4 public ...rest: unknown[]");
    for (define, got_reports) in [(true, true), (false, false)] {
        let config = format!(
            r#"{{"compilerOptions":{{"lib":["esnext"],"target":"ES2022","strict":true,"useDefineForClassFields":{define}}}}}"#
        );
        let files = [("tsconfig.json", config.as_str()), ("main.ts", program)];
        let (_, _, reported) = flow_files(&files, "got", Direction::Sources);
        assert_eq!(
            reported.contains(&site),
            got_reports,
            "{define}: {reported:?}"
        );
        let (outcome, _, reported) = flow_files(&files, "viaD", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{define}");
        assert_eq!(
            reported,
            [unsupported("main.ts:6 public ...rest: unknown[]")],
            "{define}"
        );
        let (_, _, reported) = flow_files(&files, "payload", Direction::Sinks);
        assert!(reported.contains(&site), "{define}: {reported:?}");
    }
}

#[test]
fn each_generator_return_escapes_at_its_own_return() {
    // Row 16: a returned value escapes at its own `return` only; the return
    // slot holds every returned value and its `--sinks` reach every return.
    let text = format!(
        "export {{}};\nconst ret = {{ r: 1 }};\nconst alt = {{ o: 1 }};\nfunction* last(c: any) {{ if (c) return ret; return alt; }}\nlast(1);\n{UNRELATED}"
    );
    let (_, _, reported) = flow(&text, "alt", Direction::Sinks);
    assert_eq!(reported, [unsupported("main.ts:4 return alt;")]);
    let (_, _, reported) = flow(&text, "ret", Direction::Sinks);
    assert_eq!(reported, [unsupported("main.ts:4 return ret;")]);
    let (outcome, found, _) = flow_returns(&text, "last", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete);
    assert_eq!(
        found,
        serde_json::json!([
            ["object_literal", "main.ts:2 { r: 1 }"],
            ["object_literal", "main.ts:3 { o: 1 }"]
        ])
    );
    let (outcome, _, reported) = flow_returns(&text, "last", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            unsupported("main.ts:4 return alt;"),
            unsupported("main.ts:4 return ret;")
        ]
    );
    unrelated_complete(&text);
}

// Review round 3 of V4b-2.

/// `--sinks` destinations of the selection at `token` inside `context`.
fn sinks_at(text: &str, context: &str, token: &str) -> Vec<(String, String)> {
    let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", text)]);
    let result = selected(
        &fixture.load(),
        at(&fixture, "main.ts", text, context, token),
        Direction::Sinks,
    );
    result
        .results
        .iter()
        .map(|r| (r.site.kind.clone(), spelled(&fixture, &r.site.location)))
        .collect()
}

#[test]
fn a_computed_field_projection_reaches_the_new_target_of_its_constructor() {
    // Row 21: a constructor held in an exported object's computed field may
    // be constructed outside; `--sinks` of the field, selected at `[`,
    // reaches its `new.target`.
    let text = format!(
        "export {{}};\nconst key = \"Ctor\";\nfunction Made() {{ const observed = new.target; }}\nexport const box = {{ [key]: Made }};\n{UNRELATED}"
    );
    let found = sinks_at(&text, "[key]", "[");
    assert!(
        found.contains(&("variable".to_string(), "main.ts:3 observed".to_string())),
        "{found:?}"
    );
    unrelated_complete(&text);
}

#[test]
fn a_field_projected_beside_unknown_key_storage_reaches_the_new_target_of_its_constructor() {
    // Row 21: `k` holds two spellings, so `box[k] = {}` is a dynamic store
    // into `box`'s unknown-key storage, and selecting `Ctor` projects that
    // storage beside the exact field. The projection reaches the
    // constructor's `new.target`.
    let text = format!(
        "export {{}};\nfunction Made() {{ const observed = new.target; }}\nexport const box: any = {{ Ctor: Made }};\nlet k = \"x\";\nk = \"y\";\nbox[k] = {{}};\n{UNRELATED}"
    );
    let found = sinks_at(&text, "Ctor: Made", "Ctor");
    assert!(
        found.contains(&("variable".to_string(), "main.ts:2 observed".to_string())),
        "{found:?}"
    );
    unrelated_complete(&text);
}

// V4b-3: JSX (row 1). Each element is the call TypeScript's JSX transform
// emits for its file (`jsxtransforms/jsx.go`): the factory is an ordinary
// callee, read as the emit names it. The argument layouts below are the
// pinned compiler's emit for each state (`.cc/temp/v4b3/emit`, and the
// `jsx-*` oracle fixtures).

/// The JSX namespace the checker needs, global for the classic factory.
const JSX_GLOBAL: &str = "declare global { namespace JSX { interface IntrinsicElements { [name: string]: any } type Element = any; } }\nexport {};\n";
/// The JSX namespace an automatic runtime outside the project declares.
const JSX_RUNTIME_TYPES: &str = "export namespace JSX { export type IntrinsicElements = Record<string, any>; export type Element = unknown; }\n";

/// A JSX project: compiler options `options` beside the common ones, the
/// program `roots`, and `files`.
fn jsx_fixture(options: &str, roots: &[&str], files: &[(&str, &str)]) -> support::Fixture {
    let roots = roots
        .iter()
        .map(|root| format!("\"{root}\""))
        .collect::<Vec<_>>()
        .join(",");
    let config = format!(
        r#"{{"compilerOptions":{{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler","strict":true{options}}},"files":[{roots}]}}"#
    );
    let mut all = vec![("tsconfig.json", config.as_str())];
    all.extend_from_slice(files);
    support::project(&all)
}
/// Outcome, origins or destinations, and sorted unknowns of `name`.
fn jsx_flow(
    fixture: &support::Fixture,
    project: &typescript_parser::project::Project,
    name: &str,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let result = selected(project, named(name), direction);
    let mut reported = unknowns(fixture, &result);
    reported.sort();
    (result.outcome, origins(fixture, &result), reported)
}
/// `name`'s `--sources` are exactly `expected`, `complete`.
fn jsx_sources(
    fixture: &support::Fixture,
    project: &typescript_parser::project::Project,
    name: &str,
    expected: serde_json::Value,
) {
    let (outcome, found, reported) = jsx_flow(fixture, project, name, Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?} {found}");
    assert_eq!(found, expected, "{name}");
}
/// `name`'s `--sinks` are `complete` and include each of `expected`.
fn jsx_sinks_include(
    fixture: &support::Fixture,
    project: &typescript_parser::project::Project,
    name: &str,
    expected: &[(&str, &str)],
) {
    let (outcome, found, reported) = jsx_flow(fixture, project, name, Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?} {found}");
    for (kind, location) in expected {
        assert!(
            found
                .as_array()
                .unwrap()
                .contains(&serde_json::json!([kind, location])),
            "{name}: {kind} {location} in {found}"
        );
    }
}
/// `name` receives nothing from `file`: no origin, and no unknown located
/// there. An exported function nothing in the project calls is still
/// entered by external code, so its own unknowns may remain.
fn jsx_receives_nothing_from(
    fixture: &support::Fixture,
    project: &typescript_parser::project::Project,
    name: &str,
    file: &str,
) {
    let (_, found, reported) = jsx_flow(fixture, project, name, Direction::Sources);
    assert_eq!(found, serde_json::json!([]), "{name}");
    assert!(
        reported
            .iter()
            .all(|(_, location)| !location.starts_with(&format!("{file}:"))),
        "{name}: {reported:?}"
    );
}
/// `unrelated` and `other` of `UNRELATED` in a JSX project stay `complete`.
fn jsx_unrelated_complete(
    fixture: &support::Fixture,
    project: &typescript_parser::project::Project,
) {
    let (outcome, _, reported) = jsx_flow(fixture, project, "unrelated", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "unrelated: {reported:?}");
    let (outcome, _, reported) = jsx_flow(fixture, project, "other", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "other: {reported:?}");
}

/// A classic factory recording what each argument position receives.
const CLASSIC_FACTORY: &str = "export function h(tag: unknown, props: any, ...children: unknown[]) {\n  const factoryTag = tag;\n  const factoryProps = props;\n  const data = props?.data;\n  const flattened = props?.flat;\n  const first = children[0];\n  return { made: 1 };\n}\nexport const Frag = { frag: 1 };\n";

#[test]
fn classic_jsx_with_a_project_factory_calls_it_with_the_emitted_arguments() {
    // P35: `jsx: react` with `jsxFactory: "h"` emits `h(Panel, { data: rows })`;
    // an intrinsic tag is its name, a string; a fragment is
    // `h(Frag, null, child)` through `jsxFragmentFactory`; an inline
    // object-literal spread is flattened into the props object.
    let app = format!(
        "import {{ h, Frag }} from \"./h\";\nconst Panel = (p: {{ data?: unknown; flat?: unknown }}) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\nconst child = {{ c: 1 }};\nconst frag = <>{{child}}</>;\nconst intrinsic = <div id={{rows}} />;\nconst inline = {{ i: 1 }};\nconst flat = <Panel {{...{{ flat: inline }}}} />;\n{UNRELATED}"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"h","jsxFragmentFactory":"Frag""#,
        &["app.tsx", "h.ts", "jsx.d.ts"],
        &[
            ("app.tsx", &app),
            ("h.ts", CLASSIC_FACTORY),
            ("jsx.d.ts", JSX_GLOBAL),
        ],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "factoryTag",
        serde_json::json!([
            [
                "function",
                "app.tsx:2 (p: { data?: unknown; flat?: unknown }) => null"
            ],
            ["computed", "app.tsx:7 div"],
            ["object_literal", "h.ts:9 { frag: 1 }"]
        ]),
    );
    jsx_sources(
        &fixture,
        &project,
        "factoryProps",
        serde_json::json!([
            ["object_literal", "app.tsx:4 data={rows}"],
            ["literal", "app.tsx:6 <>"],
            ["object_literal", "app.tsx:7 id={rows}"],
            ["object_literal", "app.tsx:9 {...{ flat: inline }}"]
        ]),
    );
    jsx_sources(
        &fixture,
        &project,
        "data",
        serde_json::json!([["object_literal", "app.tsx:3 { r: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "flattened",
        serde_json::json!([["object_literal", "app.tsx:8 { i: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "first",
        serde_json::json!([["object_literal", "app.tsx:5 { c: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["object_literal", "h.ts:7 { made: 1 }"]]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "rows",
        &[
            ("variable", "h.ts:4 data"),
            ("field", "app.tsx:4 data={rows}"),
        ],
    );
    jsx_sinks_include(&fixture, &project, "child", &[("variable", "h.ts:6 first")]);
    jsx_unrelated_complete(&fixture, &project);
}

/// Two namespaces with distinct factories and fragments, and a plain `h`.
const NAMESPACES: &str = "export const R = {\n  createElement(tag: unknown, props: unknown, ...children: unknown[]) { const rTag = tag; const rChild = children[0]; return { fromR: 1 }; },\n  Fragment: { rFragment: 1 },\n};\nexport const React = {\n  createElement(tag: unknown, props: unknown, ...children: unknown[]) { const reactTag = tag; return { fromReact: 1 }; },\n  Fragment: { reactFragment: 1 },\n};\nexport function h(tag: unknown, props: unknown, ...children: unknown[]) { const hTag = tag; return { fromH: 1 }; }\n";

#[test]
fn classic_jsx_reads_the_react_namespace_and_a_jsx_pragma_per_file() {
    // P40: under `reactNamespace: "R"` an element is `R.createElement(...)`
    // and a default fragment `R.createElement(R.Fragment, null, 1)`, never
    // `React.Fragment`. A file with an `@jsx h` pragma calls `h` instead.
    let app = format!(
        "import {{ R, React }} from \"./r\";\nconst Panel = () => null;\nconst el = <Panel />;\nconst child = {{ c: 1 }};\nconst frag = <>{{child}}</>;\n{UNRELATED}"
    );
    let pragma = "/** @jsx h */\nimport { h } from \"./r\";\nconst Other = () => null;\nexport const viaPragma = <Other />;\n";
    let fixture = jsx_fixture(
        r#","jsx":"react","reactNamespace":"R""#,
        &["app.tsx", "pragma.tsx", "r.ts", "jsx.d.ts"],
        &[
            ("app.tsx", &app),
            ("pragma.tsx", pragma),
            ("r.ts", NAMESPACES),
            ("jsx.d.ts", JSX_GLOBAL),
        ],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "rTag",
        serde_json::json!([
            ["function", "app.tsx:2 () => null"],
            ["object_literal", "r.ts:3 { rFragment: 1 }"]
        ]),
    );
    jsx_sources(
        &fixture,
        &project,
        "rChild",
        serde_json::json!([["object_literal", "app.tsx:4 { c: 1 }"]]),
    );
    jsx_receives_nothing_from(&fixture, &project, "reactTag", "app.tsx");
    jsx_sources(
        &fixture,
        &project,
        "hTag",
        serde_json::json!([["function", "pragma.tsx:3 () => null"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["object_literal", "r.ts:2 { fromR: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "viaPragma",
        serde_json::json!([["object_literal", "r.ts:9 { fromH: 1 }"]]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "child",
        &[("variable", "r.ts:2 rChild")],
    );
    jsx_unrelated_complete(&fixture, &project);
}

/// A project automatic runtime and its base module, mapped by `paths`. They
/// declare no `JSX` namespace: a type-only namespace in a `.ts` file is a
/// module form outside this candidate, and loading needs no JSX types.
const RUNTIME: &str = "export function jsx(type: unknown, props: any, key?: unknown) { const runtimeType = type; const runtimeData = props.data; const runtimeChildren = props.children; const runtimeKey = key; return { fromJsx: 1 }; }\nexport function jsxs(type: unknown, props: any, key?: unknown) { const staticChildren = props.children; const staticKey = key; return { fromJsxs: 1 }; }\nexport const Fragment = { runtimeFragment: 1 };\n";
const DEV_RUNTIME: &str = "export function jsxDEV(type: unknown, props: any, key: unknown, isStatic: unknown, source: unknown, self: unknown) { const devData = props.data; const devKey = key; const devStatic = isStatic; const devSource = source; return { fromDev: 1 }; }\nexport const Fragment = { devFragment: 1 };\n";
const BASE: &str = "export function createElement(type: unknown, props: any, child?: unknown) { const fallbackProps = props; const third = child; return { fromCreate: 1 }; }\n";
const PATHS: &str = r#","paths":{"projrt":["./rt-index.ts"],"projrt/jsx-runtime":["./rt-jsx-runtime.ts"],"projrt/jsx-dev-runtime":["./rt-jsx-dev-runtime.ts"]}"#;

fn runtime_files(app: &str) -> Vec<(&'static str, String)> {
    vec![
        ("app.tsx", app.to_string()),
        ("rt-jsx-runtime.ts", RUNTIME.to_string()),
        ("rt-jsx-dev-runtime.ts", DEV_RUNTIME.to_string()),
        ("rt-index.ts", BASE.to_string()),
    ]
}
const RUNTIME_ROOTS: &[&str] = &[
    "app.tsx",
    "rt-jsx-runtime.ts",
    "rt-jsx-dev-runtime.ts",
    "rt-index.ts",
];

#[test]
fn react_jsx_with_a_project_import_source_calls_its_runtime() {
    // P36 and P40: `jsx: react-jsx` with `jsxImportSource: "projrt"` imports
    // `jsx`, `jsxs` and `Fragment` from `projrt/jsx-runtime`: children go in
    // the `children` property (several in one array), `key` is the third
    // argument, and a key after a spread falls back to `createElement` from
    // `projrt` itself with classic placement, the child third.
    let app = format!(
        "const Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\nconst a = {{ a: 1 }};\nconst b = {{ b: 1 }};\nconst keyValue = {{ k: 1 }};\nconst keyed = <Panel key={{keyValue}}>{{a}}{{b}}</Panel>;\nconst spread = {{ s: 1 }};\nconst payload = {{ p: 1 }};\nconst fallback = <Panel {{...spread}} key=\"k\">{{payload}}</Panel>;\nconst only = {{ only: 1 }};\nconst frag = <>{{only}}</>;\n{UNRELATED}"
    );
    let files = runtime_files(&app);
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    let fixture = jsx_fixture(
        &format!(r#","jsx":"react-jsx","jsxImportSource":"projrt"{PATHS}"#),
        RUNTIME_ROOTS,
        &files,
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "runtimeData",
        serde_json::json!([["object_literal", "app.tsx:2 { r: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "runtimeType",
        serde_json::json!([
            ["function", "app.tsx:1 (p: any) => null"],
            [
                "object_literal",
                "rt-jsx-runtime.ts:3 { runtimeFragment: 1 }"
            ]
        ]),
    );
    jsx_sources(
        &fixture,
        &project,
        "runtimeChildren",
        serde_json::json!([["object_literal", "app.tsx:11 { only: 1 }"]]),
    );
    jsx_sources(&fixture, &project, "runtimeKey", serde_json::json!([]));
    jsx_sources(
        &fixture,
        &project,
        "staticChildren",
        serde_json::json!([["array_literal", "app.tsx:7 {a}{b}"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "staticKey",
        serde_json::json!([["object_literal", "app.tsx:6 { k: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "third",
        serde_json::json!([["object_literal", "app.tsx:9 { p: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "fallbackProps",
        serde_json::json!([["object_literal", "app.tsx:10 {...spread} key=\"k\""]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["object_literal", "rt-jsx-runtime.ts:1 { fromJsx: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "keyed",
        serde_json::json!([["object_literal", "rt-jsx-runtime.ts:2 { fromJsxs: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "fallback",
        serde_json::json!([["object_literal", "rt-index.ts:1 { fromCreate: 1 }"]]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "rows",
        &[("variable", "rt-jsx-runtime.ts:1 runtimeData")],
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "payload",
        &[("variable", "rt-index.ts:1 third")],
    );
    // The spread attribute copies `spread`'s own properties into the props
    // object (row 6, V4e); `spread` itself goes nowhere.
    let (outcome, _, reported) = jsx_flow(&fixture, &project, "spread", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn a_classic_runtime_pragma_with_a_jsx_pragma_overrides_react_jsx() {
    // P40: under `jsx: react-jsx`, a file with `@jsxRuntime classic` and
    // `@jsx h` emits `h(Panel, { data: rows })`.
    let app = format!(
        "/**\n * @jsxRuntime classic\n * @jsx h\n */\nimport {{ h }} from \"./h\";\nconst Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\n{UNRELATED}"
    );
    let mut files = runtime_files(&app);
    files.push(("h.ts", CLASSIC_FACTORY.to_string()));
    files.push(("jsx.d.ts", JSX_GLOBAL.to_string()));
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    let mut roots = RUNTIME_ROOTS.to_vec();
    roots.extend(["h.ts", "jsx.d.ts"]);
    let fixture = jsx_fixture(
        &format!(r#","jsx":"react-jsx","jsxImportSource":"projrt"{PATHS}"#),
        &roots,
        &files,
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "data",
        serde_json::json!([["object_literal", "app.tsx:7 { r: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["object_literal", "h.ts:7 { made: 1 }"]]),
    );
    jsx_receives_nothing_from(&fixture, &project, "runtimeData", "app.tsx");
    jsx_sinks_include(&fixture, &project, "rows", &[("variable", "h.ts:4 data")]);
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn an_import_source_pragma_or_option_forces_the_automatic_runtime_under_react() {
    // P40: under `jsx: react`, an `@jsxImportSource` pragma and a
    // `jsxImportSource` option each make a file's elements `_jsx(...)` calls
    // of the base's `jsx-runtime`.
    let app = format!(
        "/** @jsxImportSource projrt */\nconst Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\n{UNRELATED}export {{}};\n"
    );
    for (options, app) in [
        (format!(r#","jsx":"react"{PATHS}"#), app.clone()),
        (
            format!(r#","jsx":"react","jsxImportSource":"projrt"{PATHS}"#),
            app.replacen("/** @jsxImportSource projrt */", "// option", 1),
        ),
    ] {
        let files = runtime_files(&app);
        let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        let fixture = jsx_fixture(&options, RUNTIME_ROOTS, &files);
        let project = fixture.load();
        jsx_sources(
            &fixture,
            &project,
            "runtimeData",
            serde_json::json!([["object_literal", "app.tsx:3 { r: 1 }"]]),
        );
        jsx_sources(
            &fixture,
            &project,
            "el",
            serde_json::json!([["object_literal", "rt-jsx-runtime.ts:1 { fromJsx: 1 }"]]),
        );
        jsx_sinks_include(
            &fixture,
            &project,
            "rows",
            &[("variable", "rt-jsx-runtime.ts:1 runtimeData")],
        );
        jsx_unrelated_complete(&fixture, &project);
    }
}

#[test]
fn react_jsxdev_calls_jsx_dev_with_its_development_arguments() {
    // `jsx: react-jsxdev` imports `jsxDEV` from `projrt/jsx-dev-runtime`:
    // `_jsxDEV(Panel, { data: rows }, void 0, false, { fileName, lineNumber,
    // columnNumber }, this)`.
    let app = format!(
        "const Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\n{UNRELATED}"
    );
    let files = runtime_files(&app);
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    let fixture = jsx_fixture(
        &format!(r#","jsx":"react-jsxdev","jsxImportSource":"projrt"{PATHS}"#),
        RUNTIME_ROOTS,
        &files,
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "devData",
        serde_json::json!([["object_literal", "app.tsx:2 { r: 1 }"]]),
    );
    jsx_sources(&fixture, &project, "devKey", serde_json::json!([]));
    jsx_sources(
        &fixture,
        &project,
        "devStatic",
        serde_json::json!([["computed", "app.tsx:3 <Panel data={rows} />"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "devSource",
        serde_json::json!([["object_literal", "app.tsx:3 <Panel data={rows} />"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["object_literal", "rt-jsx-dev-runtime.ts:1 { fromDev: 1 }"]]),
    );
    jsx_receives_nothing_from(&fixture, &project, "runtimeData", "app.tsx");
    jsx_sinks_include(
        &fixture,
        &project,
        "rows",
        &[("variable", "rt-jsx-dev-runtime.ts:1 devData")],
    );
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn react_jsx_with_a_node_modules_runtime_is_one_external_call_at_the_element() {
    // The corpus's state: `react-jsx` with a runtime outside the project.
    // Each element is an external call: its tag, props (with the values
    // stored in them), key and children escape at the element, and its
    // value is an unknown there.
    let app = format!(
        "const Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nfunction handler(event: unknown) {{ const seen = event; }}\nconst el = <Panel data={{rows}} onClick={{handler}} />;\nconst child = {{ c: 1 }};\nconst nested = <div>{{child}}</div>;\n{UNRELATED}"
    );
    let runtime = format!(
        "export declare function jsx(type: unknown, props: unknown, key?: unknown): unknown;\nexport declare function jsxs(type: unknown, props: unknown, key?: unknown): unknown;\nexport declare const Fragment: unique symbol;\n{JSX_RUNTIME_TYPES}"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react-jsx","jsxImportSource":"ext""#,
        &["app.tsx"],
        &[
            ("app.tsx", &app),
            ("node_modules/ext/jsx-runtime.d.ts", &runtime),
        ],
    );
    let project = fixture.load();
    let element = "app.tsx:4 <Panel data={rows} onClick={handler} />";
    for (name, direction, site) in [
        ("rows", Direction::Sinks, element),
        ("el", Direction::Sources, element),
        ("seen", Direction::Sources, element),
        ("child", Direction::Sinks, "app.tsx:6 <div>{child}</div>"),
        ("nested", Direction::Sources, "app.tsx:6 <div>{child}</div>"),
    ] {
        let (outcome, _, reported) = jsx_flow(&fixture, &project, name, direction);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert!(!reported.is_empty(), "{name}");
        assert!(
            reported.iter().all(|unknown| *unknown == external(site)),
            "{name}: {reported:?}"
        );
    }
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn without_the_jsx_transform_an_element_is_an_external_construct() {
    // `GetJSXTransformEnabled` is false for `jsx` unset, `preserve` and
    // `react-native`: a later toolchain runs the element, so its operands
    // escape at the element and its value is an `external_code` unknown.
    let app = format!(
        "const Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\nconst child = {{ c: 1 }};\nconst frag = <>{{child}}</>;\n{UNRELATED}export {{}};\n"
    );
    for options in ["", r#","jsx":"preserve""#, r#","jsx":"react-native""#] {
        let fixture = jsx_fixture(
            options,
            &["app.tsx", "jsx.d.ts"],
            &[("app.tsx", &app), ("jsx.d.ts", JSX_GLOBAL)],
        );
        let project = fixture.load();
        for (name, direction, site) in [
            ("rows", Direction::Sinks, "app.tsx:3 <Panel data={rows} />"),
            ("el", Direction::Sources, "app.tsx:3 <Panel data={rows} />"),
            ("child", Direction::Sinks, "app.tsx:5 <>{child}</>"),
            ("frag", Direction::Sources, "app.tsx:5 <>{child}</>"),
        ] {
            let (outcome, found, reported) = jsx_flow(&fixture, &project, name, direction);
            assert_eq!(outcome, Outcome::Partial, "{options} {name}");
            assert_eq!(reported, [external(site)], "{options} {name}: {found}");
        }
        jsx_unrelated_complete(&fixture, &project);
    }
}

#[test]
fn a_jsx_spread_attribute_has_the_same_answer_at_every_target() {
    // Rows 1 and 39 (`source_semantics`): below ES2018 TypeScript builds the
    // props object with `Object.assign`, which is down-leveling; at every
    // target the spread attribute is the object spread of row 6 (V4e): the
    // props object receives the operand's own properties, so the factory's
    // read of `data` is `complete`, and the operand itself goes nowhere.
    let app = format!(
        "import {{ h }} from \"./h\";\nconst Panel = (p: any) => null;\nconst extra = {{ e: 1 }};\nconst rows = {{ r: 1 }};\nconst el = <Panel {{...extra}} data={{rows}} />;\n{UNRELATED}"
    );
    let mut answers = Vec::new();
    let mut projects = Vec::new();
    for target in ["ES2015", "ES2021", "ESNext"] {
        let fixture = jsx_fixture(
            &format!(r#","jsx":"react","jsxFactory":"h","target":"{target}""#),
            &["app.tsx", "h.ts", "jsx.d.ts"],
            &[
                ("app.tsx", &app),
                ("h.ts", CLASSIC_FACTORY),
                ("jsx.d.ts", JSX_GLOBAL),
            ],
        );
        let project = fixture.load();
        let mut answer = Vec::new();
        for (name, direction) in [("data", Direction::Sources), ("extra", Direction::Sinks)] {
            let result = selected(&project, named(name), direction);
            assert!(
                result
                    .coverage
                    .assumptions
                    .iter()
                    .any(|assumption| assumption == "source_semantics"),
                "{target} {name}"
            );
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            answer.push((result.outcome, origins(&fixture, &result), reported));
        }
        answers.push(answer);
        projects.push((fixture, project));
    }
    assert_eq!(
        answers[0][0],
        (
            Outcome::Complete,
            serde_json::json!([["object_literal", "app.tsx:4 { r: 1 }"]]),
            vec![]
        )
    );
    assert_eq!(answers[0][1].0, Outcome::Complete);
    assert_eq!(answers[0][1].2, vec![]);
    assert_eq!(answers[0], answers[1]);
    assert_eq!(answers[0], answers[2]);
    for (fixture, project) in &projects {
        jsx_unrelated_complete(fixture, project);
    }
}

// V4b-3 review round 1.

#[test]
fn a_jsx_proto_attribute_sets_the_props_objects_prototype() {
    // `transformJsxAttributeToObjectLiteralElement` emits `{ __proto__: proto }`
    // (`getAttributeName` keeps the identifier), the prototype setter of row
    // 15: `props.x` reads `proto`'s field.
    let app = format!(
        "function h(_tag: any, props: any) {{ return props.x; }}\nconst payload = {{ tag: \"payload\" }};\nconst proto = {{ x: payload }};\nconst element = <div __proto__={{proto}} />;\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"h","target":"ESNext""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "element",
        serde_json::json!([["object_literal", "app.tsx:2 { tag: \"payload\" }"]]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "payload",
        &[("variable", "app.tsx:4 element")],
    );
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn a_bare_at_sign_does_not_hide_a_later_jsx_pragma() {
    // `extractPragmas` skips an `@` with no name, so `@ @jsx h` selects `h`;
    // a named `@token` consumes its line, so `x@y @jsx h` leaves `jsxFactory`.
    let bare = format!(
        "/** @ @jsx h */\nfunction h(_tag: any, _props: any) {{ return {{ fromH: 1 }}; }}\nfunction g(_tag: any, _props: any) {{ return {{ fromG: 1 }}; }}\nconst element = <div />;\n{UNRELATED}export {{}};\n"
    );
    let named = "/** x@y @jsx h */\nfunction h(_tag: any, _props: any) { return { fromH: 2 }; }\nfunction g(_tag: any, _props: any) { return { fromG: 2 }; }\nexport const hidden = <div />;\n";
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"g""#,
        &["app.tsx", "named.tsx", "jsx.d.ts"],
        &[
            ("app.tsx", &bare),
            ("named.tsx", named),
            ("jsx.d.ts", JSX_GLOBAL),
        ],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "element",
        serde_json::json!([["object_literal", "app.tsx:2 { fromH: 1 }"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "hidden",
        serde_json::json!([["object_literal", "named.tsx:3 { fromG: 2 }"]]),
    );
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn a_factory_head_that_is_a_keyword_means_that_keyword_at_the_element() {
    // The emit prints the factory's head as written: `this.h(...)` reads the
    // element's `this`, `super.h(...)` the home's base with that receiver,
    // `null` the literal; another reserved word emits invalid code, a
    // deferral at the element.
    let this_app = format!(
        "const rows = {{ r: 1 }};\nconst Panel = (p: any) => null;\nclass View {{\n  h(type: unknown, props: any, ...children: unknown[]) {{ const got = props; const gotThis = this; return {{ fromThis: 1 }}; }}\n  render() {{ return <Panel data={{rows}} />; }}\n}}\nconst view = new View();\nconst viewed = view.render();\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"this.h""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &this_app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "got",
        serde_json::json!([["object_literal", "app.tsx:5 data={rows}"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "gotThis",
        serde_json::json!([["instance", "app.tsx:7 new View()"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "viewed",
        serde_json::json!([["object_literal", "app.tsx:4 { fromThis: 1 }"]]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "rows",
        &[("field", "app.tsx:5 data={rows}")],
    );
    jsx_unrelated_complete(&fixture, &project);

    let super_app = format!(
        "const rows = {{ r: 1 }};\nconst Panel = (p: any) => null;\nclass Base {{ h(type: unknown, props: any) {{ const gotSuper = props; return {{ fromSuper: 1 }}; }} }}\nclass Derived extends Base {{ render() {{ return <Panel data={{rows}} />; }} }}\nconst derived = new Derived().render();\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"super.h""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &super_app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "gotSuper",
        serde_json::json!([["object_literal", "app.tsx:4 data={rows}"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "derived",
        serde_json::json!([["object_literal", "app.tsx:3 { fromSuper: 1 }"]]),
    );
    jsx_unrelated_complete(&fixture, &project);

    // A `null` fragment factory passes the literal: `h(null, null, kid)`.
    let null_app = format!(
        "function h(type: unknown, props: unknown, ...children: unknown[]) {{ const nullTag = type; return {{ made: 1 }}; }}\nconst kid = {{ k: 1 }};\nconst frag = <>{{kid}}</>;\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"h","jsxFragmentFactory":"null""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &null_app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "nullTag",
        serde_json::json!([["literal", "app.tsx:3 <>{kid}</>"]]),
    );
    jsx_unrelated_complete(&fixture, &project);

    // `new.h(...)` is not JavaScript: the element is a deferral.
    let invalid_app = format!(
        "const rows = {{ r: 1 }};\nconst Panel = (p: any) => null;\nconst el = <Panel data={{rows}} />;\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"new.h""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &invalid_app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    let site = "app.tsx:3 <Panel data={rows} />";
    for (name, direction) in [("el", Direction::Sources), ("rows", Direction::Sinks)] {
        let (outcome, _, reported) = jsx_flow(&fixture, &project, name, direction);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(reported, [unsupported(site)], "{name}");
    }
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn the_factory_and_runtime_receive_the_receiver_the_emit_passes() {
    // `R.createElement(...)` is a method call on `R`; `jsxDEV`'s `self` is
    // the element's `this`, here a method's receiver.
    let app = format!(
        "const R = {{\n  createElement(type: unknown, props: unknown) {{ const rThis = this; return {{ fromR: 1 }}; }},\n  Fragment: {{ f: 1 }},\n}};\nconst Panel = (p: any) => null;\nconst el = <Panel />;\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","reactNamespace":"R""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "rThis",
        serde_json::json!([[
            "object_literal",
            "app.tsx:1 {\n  createElement(type: unknown, props: unknown) { const rThis = this; return { fromR: 1 }; },\n  Fragment: { f: 1 },\n}"
        ]]),
    );
    jsx_unrelated_complete(&fixture, &project);

    let dev = "export function jsxDEV(type: unknown, props: unknown, key: unknown, isStatic: unknown, source: unknown, self: unknown) { const devSelf = self; return { fromDev: 1 }; }\nexport const Fragment = { f: 1 };\n";
    let app = format!(
        "const Panel = (p: any) => null;\nclass Host {{ render() {{ return <Panel />; }} }}\nconst rendered = new Host().render();\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        &format!(r#","jsx":"react-jsxdev","jsxImportSource":"projrt"{PATHS}"#),
        &["app.tsx", "rt-jsx-dev-runtime.ts"],
        &[("app.tsx", &app), ("rt-jsx-dev-runtime.ts", dev)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "devSelf",
        serde_json::json!([["instance", "app.tsx:3 new Host()"]]),
    );
    jsx_unrelated_complete(&fixture, &project);
}

// V4b-3 review round 2.

#[test]
fn a_pragma_name_is_lowercased_as_the_compiler_lowercases_it() {
    // `extractPragmas` lowercases a name with Go's simple mapping, so
    // `@jsxİmportSource` (U+0130) is `@jsximportsource`: the file uses the
    // automatic runtime, not the configured classic factory.
    let app = format!(
        "/** @jsx\u{130}mportSource projrt */\nconst Panel = (p: any) => null;\nconst rows = {{ r: 1 }};\nconst el = <Panel data={{rows}} />;\n{UNRELATED}export {{}};\n"
    );
    let mut files = runtime_files(&app);
    files.push(("h.ts", CLASSIC_FACTORY.to_string()));
    files.push(("jsx.d.ts", JSX_GLOBAL.to_string()));
    let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
    let mut roots = RUNTIME_ROOTS.to_vec();
    roots.extend(["h.ts", "jsx.d.ts"]);
    let fixture = jsx_fixture(
        &format!(r#","jsx":"react","jsxFactory":"h"{PATHS}"#),
        &roots,
        &files,
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["object_literal", "rt-jsx-runtime.ts:1 { fromJsx: 1 }"]]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "rows",
        &[("variable", "rt-jsx-runtime.ts:1 runtimeData")],
    );
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn bare_super_new_target_and_import_meta_heads_are_their_emitted_calls() {
    // A bare `super` factory emits `super(…)`, the base construction; a
    // `new.target.h` factory reads the constructed class's `h`; an
    // `import.meta` fragment factory passes that host object as the tag of a
    // project factory's call.
    let pragma = format!(
        "/** @jsx super */\nconst payload = {{ p: 1 }};\nconst control = {{ c: 1 }};\nclass Base {{\n  constructor(_tag: unknown, props: any) {{\n    const seen = props.data;\n  }}\n}}\nclass Derived extends Base {{\n  constructor() {{ return <div data={{payload}} />; }}\n}}\nnew Base(\"div\", {{ data: control }});\nnew Derived();\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","target":"ESNext""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &pragma), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "seen",
        serde_json::json!([
            ["object_literal", "app.tsx:2 { p: 1 }"],
            ["object_literal", "app.tsx:3 { c: 1 }"]
        ]),
    );
    jsx_sinks_include(
        &fixture,
        &project,
        "payload",
        &[("variable", "app.tsx:6 seen")],
    );
    jsx_unrelated_complete(&fixture, &project);

    let option = format!(
        "const rows = {{ r: 1 }};\nconst Panel = (p: any) => null;\nclass Base {{ constructor(type: unknown, props: any) {{ const gotBase = props; }} }}\nclass View extends Base {{ constructor() {{ <Panel data={{rows}} />; }} }}\nconst el = new View();\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"super""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &option), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "gotBase",
        serde_json::json!([["object_literal", "app.tsx:4 data={rows}"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "el",
        serde_json::json!([["instance", "app.tsx:5 new View()"]]),
    );
    jsx_unrelated_complete(&fixture, &project);

    let target = format!(
        "const rows = {{ r: 1 }};\nconst Panel = (p: any) => null;\nclass View {{\n  static h(type: unknown, props: any) {{ const got = props; return {{ made: 1 }}; }}\n  el: unknown;\n  constructor() {{ this.el = <Panel data={{rows}} />; }}\n}}\nconst view = new View();\nconst built = view.el;\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"new.target.h""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &target), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "got",
        serde_json::json!([["object_literal", "app.tsx:6 data={rows}"]]),
    );
    jsx_sources(
        &fixture,
        &project,
        "built",
        serde_json::json!([["object_literal", "app.tsx:4 { made: 1 }"]]),
    );
    jsx_unrelated_complete(&fixture, &project);

    let meta = format!(
        "function h(type: unknown, props: unknown, ...children: unknown[]) {{ const metaTag = type; const metaChild = children[0]; return {{ made: 1 }}; }}\nconst kid = {{ k: 1 }};\nconst frag = <>{{kid}}</>;\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"h","jsxFragmentFactory":"import.meta""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &meta), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    jsx_sources(
        &fixture,
        &project,
        "metaChild",
        serde_json::json!([["object_literal", "app.tsx:2 { k: 1 }"]]),
    );
    let (outcome, found, reported) = jsx_flow(&fixture, &project, "metaTag", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, serde_json::json!([]));
    assert_eq!(reported, [external("app.tsx:3 <>{kid}</>")]);
    jsx_sources(
        &fixture,
        &project,
        "frag",
        serde_json::json!([["object_literal", "app.tsx:1 { made: 1 }"]]),
    );
    jsx_unrelated_complete(&fixture, &project);
}

// V4b-3 review round 3.

#[test]
fn an_arguments_factory_head_is_the_enclosing_functions_arguments_object() {
    // `jsxFragmentFactory: "arguments"` emits `h(arguments, null)`: the
    // enclosing function's arguments object (row 20), into which its
    // arguments escape at the fragment, so `h` can call them.
    let app = format!(
        "const payload = {{ p: 1 }};\nconst control = {{ c: 1 }};\nfunction sink(value: unknown) {{ const seen = value; }}\nfunction h(tag: any) {{ tag[0](payload); }}\nfunction make(_arg: unknown) {{ return <></>; }}\nmake(sink);\nsink(control);\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"h","jsxFragmentFactory":"arguments""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    let fragment = unsupported("app.tsx:5 <></>");
    let (outcome, found, reported) = jsx_flow(&fixture, &project, "seen", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        serde_json::json!([["object_literal", "app.tsx:2 { c: 1 }"]])
    );
    assert_eq!(reported, std::slice::from_ref(&fragment));
    let (outcome, _, reported) = jsx_flow(&fixture, &project, "sink", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [fragment]);
    // `h` calls what the arguments object holds: an external call there.
    let (outcome, _, reported) = jsx_flow(&fixture, &project, "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("app.tsx:4 tag[0](payload)")]);
    jsx_unrelated_complete(&fixture, &project);
}

#[test]
fn an_eval_import_or_return_factory_takes_its_constructs_local_treatment() {
    // A bare `eval` factory emits a direct eval, a bare `import` a dynamic
    // `import(…)` and `return` a return of the last argument (owner ruling
    // `451c350d`). V4b-4: the element is that construct, its tag, props and
    // children the arguments. `eval` reaches the environment of the element
    // (row 19); `import` resolves to the summary namespace, which escapes at
    // the element (row 18); `return` hands its operands out at the element,
    // and the enclosing function returns its unknown.
    let eval_app = "const payload = { p: 1 };\nlet seen: unknown = { control: 1 };\nconst Code: any = \"seen = payload\";\nfunction run() { <Code />; }\nrun();\nconst got = seen;\nexport {};\n";
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"eval""#,
        &["app.tsx", "jsx.d.ts", "side.ts"],
        &[
            ("app.tsx", eval_app),
            ("jsx.d.ts", JSX_GLOBAL),
            ("side.ts", SIDE),
        ],
    );
    let project = fixture.load();
    let element = unsupported("app.tsx:4 <Code />");
    let (outcome, found, reported) = jsx_flow(&fixture, &project, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([["object_literal", "app.tsx:2 { control: 1 }"]])
    );
    assert_eq!(reported, std::slice::from_ref(&element));
    let (outcome, _, reported) = jsx_flow(&fixture, &project, "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [element]);
    jsx_unrelated_complete(&fixture, &project);

    let import_app = format!(
        "const Mod: any = \"./m.js\";\nconst payload = {{ p: 1 }};\nconst ns: any = await <Mod unused={{0}} />;\nns.sink(payload);\n{UNRELATED}export {{}};\n"
    );
    let module = "export function sink(x: unknown) { const sunk = x; }\nsink({ local: 1 });\n";
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"import""#,
        &["app.tsx", "jsx.d.ts", "m.ts"],
        &[
            ("app.tsx", &import_app),
            ("jsx.d.ts", JSX_GLOBAL),
            ("m.ts", module),
        ],
    );
    let project = fixture.load();
    let element = external("app.tsx:3 <Mod unused={0} />");
    let (outcome, found, reported) = jsx_flow(&fixture, &project, "sunk", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([["object_literal", "m.ts:2 { local: 1 }"]]));
    assert_eq!(reported, [element]);
    let (outcome, _, reported) = jsx_flow(&fixture, &project, "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("app.tsx:4 ns.sink(payload)")]);
    jsx_unrelated_complete(&fixture, &project);

    let return_app = format!(
        "const rows = {{ r: 1 }};\nconst Panel = (p: any) => null;\nfunction withProps(): any {{ <Panel data={{rows}} />; }}\nconst r1 = withProps();\n{UNRELATED}export {{}};\n"
    );
    let fixture = jsx_fixture(
        r#","jsx":"react","jsxFactory":"return""#,
        &["app.tsx", "jsx.d.ts"],
        &[("app.tsx", &return_app), ("jsx.d.ts", JSX_GLOBAL)],
    );
    let project = fixture.load();
    let element = unsupported("app.tsx:3 <Panel data={rows} />");
    let (outcome, found, reported) = jsx_flow(&fixture, &project, "r1", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&element));
    let (outcome, _, reported) = jsx_flow(&fixture, &project, "rows", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [element]);
    jsx_unrelated_complete(&fixture, &project);
}

// V4b-4: decorators (row 17), direct `eval` (row 19), `import()` (rows 11
// and 18), namespace imports and exported expressions, and the JSX factories
// that emit them. No source construct starts the effect envelope any more.

/// ES modules with `import()` and top-level `await`.
const MODULES: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler","strict":true}}"#;
/// A second module whose unrelated read no other file's construct reaches.
const SIDE: &str = "export {};\nconst other = { p: 2 };\nconst unrelated = other.p;\n";

/// `flow_files` for the expression at `token` inside the first `context` of
/// `file`.
fn flow_files_at(
    files: &[(&str, &str)],
    file: &str,
    context: &str,
    token: &str,
    direction: Direction,
) -> (Outcome, serde_json::Value, Vec<(String, String)>) {
    let fixture = support::project(files);
    let project = fixture.load();
    let text = files
        .iter()
        .find(|(name, _)| *name == file)
        .map(|(_, text)| *text)
        .unwrap();
    let result = selected(
        &project,
        at(&fixture, file, text, context, token),
        direction,
    );
    let mut reported = unknowns(&fixture, &result);
    reported.sort();
    (result.outcome, origins(&fixture, &result), reported)
}
/// `unrelated` and `other` stay `complete` in a project of `files`.
fn unrelated_complete_files(files: &[(&str, &str)]) {
    for (name, direction) in [
        ("unrelated", Direction::Sources),
        ("other", Direction::Sinks),
    ] {
        let (outcome, _, reported) = flow_files(files, name, direction);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    }
}

#[test]
fn a_decorated_class_is_one_domain_at_its_first_decorator() {
    // Row 17 (P26): the class body is modeled. At the first decorator escape
    // every decorator value, the class, its prototype, every construction's
    // receiver (an `addInitializer` callback receives each instance) and
    // each decorated member's initial value; the class binding receives the
    // unknown. An undecorated class beside it stays complete.
    let text = format!(
        "export {{}};\nfunction track(_value: undefined, context: ClassFieldDecoratorContext) {{\n  context.addInitializer(function (this: unknown) {{ const seen = this; }});\n}}\nconst init = {{ initial: 1 }};\nclass Widget {{\n  @track field = init;\n  plain = {{ plain: 1 }};\n  method(x: unknown) {{ const got = x; return got; }}\n}}\nconst made = new Widget();\nconst read = made.field;\nconst readPlain = made.plain;\nmade.method({{ arg: 1 }});\nconst W = Widget;\nclass Plain {{ n(y: unknown) {{ const ny = y; return ny; }} }}\nnew Plain().n({{ local: 1 }});\n{UNRELATED}"
    );
    let domain = unsupported("main.ts:7 @track");
    // The instance escapes at the decorator, so its fields and methods are
    // external storage; the class binding receives the domain's unknown, so
    // `new Widget()` may construct a replacement (row 24) and the lookups
    // through the escaped prototype are R8a's.
    for (name, origin) in [
        (
            "read",
            json!([["object_literal", "main.ts:5 { initial: 1 }"]]),
        ),
        (
            "readPlain",
            json!([["object_literal", "main.ts:8 { plain: 1 }"]]),
        ),
        ("got", json!([["object_literal", "main.ts:14 { arg: 1 }"]])),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, origin, "{name}");
        assert!(reported.contains(&domain), "{name}: {reported:?}");
        assert!(
            reported.contains(&external("main.ts:11 new Widget()")),
            "{name}: {reported:?}"
        );
    }
    let (outcome, found, reported) = flow(&text, "W", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    let class = "main.ts:6 class Widget {\n  @track field = init;\n  plain = { plain: 1 };\n  method(x: unknown) { const got = x; return got; }\n}";
    assert_eq!(found, json!([["class", class]]));
    assert_eq!(reported, std::slice::from_ref(&domain));
    // The callback escapes at the external `addInitializer` call, which
    // supplies each instance as its `this`.
    let (outcome, found, reported) = flow(&text, "seen", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(
        reported,
        [external(
            "main.ts:3 context.addInitializer(function (this: unknown) { const seen = this; })"
        )]
    );
    let (outcome, _, reported) = flow(&text, "track", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, std::slice::from_ref(&domain));
    // The decorated initial value and the class reach the domain; the
    // value is also instance storage, and the class is also the callee of
    // a construction that may be external.
    for name in ["init", "Widget"] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert!(reported.contains(&domain), "{name}: {reported:?}");
    }
    let (outcome, found, reported) = flow(&text, "ny", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([["object_literal", "main.ts:17 { local: 1 }"]])
    );
    unrelated_complete(&text);
}

#[test]
fn emit_decorator_metadata_hands_out_the_classes_it_serializes() {
    // Row 17 (P33): with `experimentalDecorators` and
    // `emitDecoratorMetadata`, the metadata of a decorated declaration reads
    // the classes its parameter, property and return types name, and
    // external code may construct them. A class only an undecorated
    // declaration names stays complete; without the option nothing escapes.
    let text = format!(
        "export {{}};\nclass Dep {{ constructor(v?: unknown) {{ const depGot = v; }} }}\nclass Payload {{ constructor(z?: unknown) {{ const payloadGot = z; }} }}\nclass Quiet {{ constructor(w?: unknown) {{ const quietGot = w; }} }}\nfunction Injectable(): ClassDecorator {{ return () => {{}}; }}\nfunction Route(): MethodDecorator {{ return () => {{}}; }}\n@Injectable()\nclass Service {{ constructor(private dep: Dep) {{}} }}\nclass Api {{ @Route() handle(body: Payload): void {{}} skip(q: Quiet) {{ return q; }} }}\nnew Quiet({{ q: 1 }});\n{UNRELATED}"
    );
    let legacy = |metadata: bool| {
        format!(
            r#"{{"compilerOptions":{{"lib":["esnext"],"target":"ES2022","strict":true,"experimentalDecorators":true,"emitDecoratorMetadata":{metadata}}}}}"#
        )
    };
    let config = legacy(true);
    let files = [
        ("tsconfig.json", config.as_str()),
        ("main.ts", text.as_str()),
    ];
    for (name, decorator) in [
        ("depGot", "main.ts:7 @Injectable()"),
        ("payloadGot", "main.ts:9 @Route()"),
    ] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [unsupported(decorator)], "{name}");
    }
    let (outcome, _, reported) = flow_files(&files, "Dep", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [unsupported("main.ts:7 @Injectable()")]);
    let (outcome, found, reported) = flow_files(&files, "quietGot", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:10 { q: 1 }"]]));
    unrelated_complete_files(&files);
    // Without the metadata no type reference is read.
    let config = legacy(false);
    let files = [
        ("tsconfig.json", config.as_str()),
        ("main.ts", text.as_str()),
    ];
    for name in ["depGot", "payloadGot"] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, json!([]), "{name}");
    }
    let (outcome, _, reported) = flow_files(&files, "Dep", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete_files(&files);
}

#[test]
fn direct_eval_reaches_the_environment_of_its_call_and_no_sibling_scope() {
    // Row 19 (P21): a direct eval may read and write every binding visible
    // at the call, and reads its this-container's `this`, arguments and
    // `new.target`, and the home object for `super`. Each scope holding an
    // eval has environment hubs, so a sibling scope's bindings are not in
    // its domain, and another module is untouched.
    let main = "export {};\nlet target: unknown = { initial: 1 };\nconst cfg = { a: 1 };\nclass Base { m(p: unknown) { const fromSuper = p; return fromSuper; } }\nclass Host extends Base {\n  run(_first: unknown) {\n    return eval(\"target = this; arguments[1]; super.m(1); cfg.a = 2\");\n  }\n}\nclass Made { constructor() { eval(\"new.target\"); } }\nfunction callRun() { const host = new Host(); const extra = { e: 1 }; host.run({ first: 1 }, extra); }\nfunction build() { class Sub extends Made {} new Sub(); }\nfunction quiet() { const q = { q: 1 }; const quietRead = q; return quietRead; }\ncallRun(); build(); quiet();\nconst read = target;\nconst readA = cfg.a;\n";
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main),
        ("side.ts", SIDE),
    ];
    let run = unsupported("main.ts:7 eval(\"target = this; arguments[1]; super.m(1); cfg.a = 2\")");
    let made = unsupported("main.ts:10 eval(\"new.target\")");
    // Writes to an enclosing binding, and to a field of an object it holds.
    let (outcome, found, reported) = flow_files(&files, "read", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([["object_literal", "main.ts:2 { initial: 1 }"]])
    );
    // Sorted as text: line 10 before line 7.
    assert_eq!(reported, [made.clone(), run.clone()]);
    let (outcome, found, reported) = flow_files(&files, "readA", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([["literal", "main.ts:3 1"]]));
    assert_eq!(reported, [made.clone(), run.clone()]);
    // `this` through a method call, and an unnamed extra argument through
    // `arguments`: both reach `run`'s eval and not `Made`'s, as `callRun` is
    // a sibling scope of both. Either eval may also replace the class
    // binding `Host`, so `new Host()` may construct an external value whose
    // `run` is external code (rows 24 and 33).
    let call = external("main.ts:11 host.run({ first: 1 }, extra)");
    let (outcome, _, reported) = flow_files(&files, "host", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [external("main.ts:11 host.run"), call.clone(), run.clone()]
    );
    let (outcome, _, reported) = flow_files(&files, "extra", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [call, run.clone()]);
    // `new.target` of the base constructor is the derived class. The evals
    // may replace `Made`, so `Sub`'s implicit `super(…)` may be external.
    let (outcome, _, reported) = flow_files(&files, "Sub", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        reported,
        [
            external("main.ts:12 class Sub extends Made {}"),
            made.clone()
        ]
    );
    // `super.m(…)`: the home object's base methods are entered.
    let (outcome, found, reported) = flow_files(&files, "fromSuper", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(reported.contains(&run), "{reported:?}");
    // A sibling scope's binding and another module stay complete.
    let (outcome, found, reported) = flow_files(&files, "quietRead", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:13 { q: 1 }"]]));
    unrelated_complete_files(&files);
}

const MODULE_A: &str = "export function fa(x: unknown) { const gotA = x; return gotA; }\nexport const shared = { fromA: 1 };\n";
const MODULE_B: &str = "export const shared = { fromB: 1 };\nexport const onlyB = { b: 1 };\n";
const THENABLE: &str = "export const payload = { tp: 1 };\nexport function then(resolve: (value: unknown) => void) { resolve({ thenValue: 1 }); }\n";

#[test]
fn a_non_literal_import_resolves_to_the_summary_namespace() {
    // Row 18: the resolution of `import(spec)` is one summary namespace,
    // whose field `k` holds export `k` of every module that exports no
    // `then`, beside the call's own unknown. A read of a name receives only
    // the modules exporting it. A module exporting `then` may be assimilated,
    // so it escapes at that export instead. Search names each module
    // namespace the summary stands for.
    let main = format!(
        "export {{}};\ndeclare const spec: string;\nasync function load() {{\n  const ns = await import(spec);\n  const viaShared = ns.shared;\n  const viaOnlyB = ns.onlyB;\n  const viaPayload = ns.payload;\n  const fa = ns.fa;\n  fa({{ through: 1 }});\n}}\nload();\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_A),
        ("b.ts", MODULE_B),
        ("thenable.ts", THENABLE),
    ];
    let call = external("main.ts:4 import(spec)");
    // A read of the resolution also reads the call's external value, an
    // unknown at the read (Part V, a read of an external value).
    for (name, read, expected) in [
        (
            "viaOnlyB",
            Some("main.ts:6 ns.onlyB"),
            json!([["object_literal", "b.ts:2 { b: 1 }"]]),
        ),
        (
            "viaShared",
            Some("main.ts:5 ns.shared"),
            json!([
                ["object_literal", "a.ts:2 { fromA: 1 }"],
                ["object_literal", "b.ts:1 { fromB: 1 }"]
            ]),
        ),
        ("viaPayload", Some("main.ts:7 ns.payload"), json!([])),
        // Every module without a `then` export, `main.ts` itself included.
        (
            "ns",
            None,
            json!([
                ["namespace", "a.ts:1 "],
                ["namespace", "b.ts:1 "],
                ["namespace", "main.ts:1 "]
            ]),
        ),
    ] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, expected, "{name}");
        let mut expected = vec![call.clone()];
        expected.extend(read.map(external));
        assert_eq!(reported, expected, "{name}");
    }
    // A project export reached through the summary is an ordinary callee.
    // The read `ns.fa` also reads the call's external value, which the read
    // exchanges with its own unknown (a read of an external value), so `fa`
    // is also entered there. (A method call `ns.fa(…)` would hand `ns` to
    // the possibly external callee as its receiver, and every export with
    // it.)
    let (outcome, found, reported) = flow_files(&files, "gotA", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([["object_literal", "main.ts:9 { through: 1 }"]])
    );
    assert_eq!(reported, [external("main.ts:8 ns.fa")]);
    // The export reaches the read of its own name only, which exchanges it
    // with the read's unknown.
    let (outcome, found, reported) =
        flow_files_at(&files, "b.ts", "onlyB", "onlyB", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:6 ns.onlyB")]);
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[1] == "main.ts:6 viaOnlyB"),
        "{found}"
    );
    // The module exporting `then` escapes at that export, every export with it.
    let (outcome, _, reported) = flow_files_at(
        &files,
        "thenable.ts",
        "payload",
        "payload",
        Direction::Sinks,
    );
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("thenable.ts:2 then")]);
    unrelated_complete_files(&files);
    // A promise used as a value: the summary escapes at the call.
    let main = format!(
        "export {{}};\ndeclare const spec: string;\nconst pending = import(spec);\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_A),
    ];
    let call = external("main.ts:3 import(spec)");
    let (outcome, found, reported) = flow_files(&files, "pending", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&call));
    let (outcome, _, reported) =
        flow_files_at(&files, "a.ts", "shared", "shared", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, std::slice::from_ref(&call));
    unrelated_complete_files(&files);
}

const MODULE_F: &str = "export function f(x: unknown) { const got = x; return got; }\nexport const k = { kay: 1 };\nf({ direct: 1 });\n";

#[test]
fn a_literal_import_of_a_project_module_is_its_namespace() {
    // Row 11 (V4d): an awaited `import("./a")` of a module in the universe
    // is that module's namespace, so `m.f(…)` enters `f`. The promise is the
    // import's `async_result` wherever it is used; a module exporting `then`
    // is a deferral at the import (P20).
    let main = format!(
        "export {{}};\nconst m = await import(\"./a\");\nm.f({{ through: 1 }});\nconst kk = m.k;\nconst t = await import(\"./thenable\");\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_F),
        ("thenable.ts", THENABLE),
    ];
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([
            ["object_literal", "a.ts:3 { direct: 1 }"],
            ["object_literal", "main.ts:3 { through: 1 }"]
        ])
    );
    for (name, expected) in [
        ("m", json!([["namespace", "a.ts:1 "]])),
        ("kk", json!([["object_literal", "a.ts:2 { kay: 1 }"]])),
    ] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    // Thenable resolution of a namespace exporting `then` is a deferral at
    // the import (P20, V4d), which the promise's resolution holds.
    let thenable = unsupported("main.ts:5 import(\"./thenable\")");
    let (outcome, found, reported) = flow_files(&files, "t", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&thenable));
    let (outcome, _, reported) = flow_files_at(
        &files,
        "thenable.ts",
        "payload",
        "payload",
        Direction::Sinks,
    );
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [thenable]);
    unrelated_complete_files(&files);
    // V4b-2's smallest program, with the promise used as a value: the
    // import's `async_result` (row 11, V4d); `f` keeps its own call only.
    let main = format!("export {{}};\nconst pending = import(\"./a\");\n{UNRELATED}");
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_F),
    ];
    let (outcome, found, reported) = flow_files(&files, "pending", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([["async_result", "main.ts:2 import(\"./a\")"]])
    );
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "a.ts:3 { direct: 1 }"]]));
    unrelated_complete_files(&files);
}

#[test]
fn a_namespace_import_binds_the_module_namespace() {
    // A namespace import, a re-exported `export * as`, and an
    // `import = require` alias denote the module namespace object, whose
    // fields are the module's exports (V4d's row, implemented here).
    let main = format!(
        "import * as m from \"./a\";\nimport {{ reNs }} from \"./re\";\nm.f({{ through: 1 }});\nreNs.f({{ again: 1 }});\nconst kk = m.k;\nconst whole = m;\nconst viaRe = reNs;\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_F),
        ("re.ts", "export * as reNs from \"./a\";\n"),
    ];
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([
            ["object_literal", "a.ts:3 { direct: 1 }"],
            ["object_literal", "main.ts:3 { through: 1 }"],
            ["object_literal", "main.ts:4 { again: 1 }"]
        ])
    );
    for (name, expected) in [
        ("kk", json!([["object_literal", "a.ts:2 { kay: 1 }"]])),
        ("whole", json!([["namespace", "a.ts:1 "]])),
        ("viaRe", json!([["namespace", "a.ts:1 "]])),
    ] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    let (outcome, found, reported) = flow_files_at(&files, "a.ts", "k = ", "k", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[1] == "main.ts:5 kk"),
        "{found}"
    );
    unrelated_complete_files(&files);
    // CommonJS: `import = require` of a module.
    let commonjs = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"commonjs","strict":true}}"#;
    let main = format!("import m = require(\"./a\");\nm.f({{ through: 1 }});\n{UNRELATED}");
    let files = [
        ("tsconfig.json", commonjs),
        ("main.ts", main.as_str()),
        ("a.ts", MODULE_F),
    ];
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([
            ["object_literal", "a.ts:3 { direct: 1 }"],
            ["object_literal", "main.ts:2 { through: 1 }"]
        ])
    );
    unrelated_complete_files(&files);
}

#[test]
fn an_exported_expression_reaches_its_importers() {
    // `export default e` and `export = e` export the expression's value:
    // importers' bindings receive it, as an identifier export already did.
    let lib = "const payload = { def: 1 };\nexport default (payload as object);\n";
    let main = format!(
        "import d from \"./lib\";\nimport alias from \"./named\";\nconst dd = d;\nconst da = alias;\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("lib.ts", lib),
        (
            "named.ts",
            "const named = { named: 1 };\nexport default named;\n",
        ),
    ];
    for (name, expected) in [
        ("dd", json!([["object_literal", "lib.ts:1 { def: 1 }"]])),
        ("da", json!([["object_literal", "named.ts:1 { named: 1 }"]])),
    ] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    let (outcome, found, reported) =
        flow_files_at(&files, "lib.ts", "payload =", "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[1] == "main.ts:3 dd"),
        "{found}"
    );
    unrelated_complete_files(&files);
    let commonjs = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"commonjs","strict":true}}"#;
    let cjs = "const eq = { eq: 1 };\nexport = { eq };\n";
    let main =
        format!("import c = require(\"./cjs\");\nconst cc = c;\nconst ce = c.eq;\n{UNRELATED}");
    let files = [
        ("tsconfig.json", commonjs),
        ("main.ts", main.as_str()),
        ("cjs.ts", cjs),
    ];
    for (name, expected) in [
        ("cc", json!([["object_literal", "cjs.ts:2 { eq }"]])),
        ("ce", json!([["object_literal", "cjs.ts:1 { eq: 1 }"]])),
    ] {
        let (outcome, found, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    unrelated_complete_files(&files);
}

#[test]
fn a_non_instantiated_namespace_emits_nothing() {
    // `module_instance_state`: a namespace holding only types emits no
    // code, so it adds no unknown anywhere.
    let text = format!(
        "export namespace JSX {{ export type T = 1; }}\nnamespace Local {{ export interface I {{}} }}\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "unrelated", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["literal", "main.ts:3 2"]]));
    let (outcome, _, reported) = flow(&text, "other", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}

#[test]
fn every_family_moved_in_v4b_leaves_unrelated_reads_complete() {
    // Every family V4b moves, each in its own file of one project with
    // nothing unsupported: an unrelated read in each file stays `complete`
    // in both directions, so no construct relates to unrelated code. In the
    // files with a direct eval the read sits in a sibling scope, outside the
    // eval's environment.
    let families: &[(&str, &str)] = &[
        (
            "nullish.ts",
            "const empty = null as { x: number } | null;\nconst v = empty!.x;\ndelete (empty as any).x;\n",
        ),
        (
            "deletion.ts",
            "declare const ext: any;\ndelete ext[Symbol.iterator];\n",
        ),
        (
            "keys.ts",
            "let key!: string;\nconst o = { a: 1 };\nconst v = (o as any)[key];\nlet recv!: any;\nconst w = recv[0];\n",
        ),
        (
            "stores.ts",
            "declare function reg(cb: (p: any) => void): void;\nreg((p) => { p.slot = { s: 1 }; });\n",
        ),
        (
            "proto.ts",
            "const p = { m: 1 };\nconst o: any = {};\no.__proto__ = p;\nconst lit = { __proto__: p };\n",
        ),
        (
            "construction.ts",
            "declare class Ext { constructor(a?: unknown); }\nnew Ext({ a: 1 });\nclass D extends Ext {}\nnew D();\n",
        ),
        (
            "collision.ts",
            "const c = { get k() { return 1; }, k: 2 };\nconst ck = c.k;\n",
        ),
        (
            "private.ts",
            "class P { #x = 1; static read(o: any) { return o.#x; } }\nP.read({});\n",
        ),
        ("heritage.ts", "class H extends (null as any) {}\n"),
        (
            "async.ts",
            "async function af(x: any) { const w = await x; return w; }\naf({ a: 1 });\n",
        ),
        (
            "patterns.ts",
            "const { pa } = { pa: { p: 1 } } as any;\nconst sp = [...[{ s: 1 }]];\nconst os = { ...{ k: 1 } };\nfor (const it of [{ f: 1 }]) {}\nfor (const key in { z: 1 }) {}\n",
        ),
        (
            "exceptions.ts",
            "try { throw { e: 1 }; } catch (error) { const caught = error; }\n{ using res = { [Symbol.dispose]() {} }; }\n",
        ),
        (
            "json.ts",
            "import data from \"./data.json\";\nconst d = data;\n",
        ),
        (
            "generators.ts",
            "function* gen(g: any) { yield g; }\ngen({ g: 1 });\nfunction args() { return arguments; }\nargs({ u: 1 });\nfunction Nt(this: any) { this.t = new.target; }\nnew (Nt as any)();\nconst meta = import.meta;\nconst un = undefined;\nconst missing = (globalThis as any).nowhere;\n",
        ),
        ("side-effect.ts", "import \"./nullish\";\n"),
        (
            "invalid.ts",
            "const uo: any = {};\nuo[\"\\uD800\"] = { n: 1 };\nfunction bad(...r: any[], last: any) { return r; }\nbad({ b: 1 }, 2);\n",
        ),
        ("outside.ts", "const loaded = import(\"pkg\");\n"),
        (
            "jsx.tsx",
            "import { h } from \"./h\";\nconst Panel = (p: unknown) => null;\nexport const e = <Panel a={{ a: 1 }}><span /></Panel>;\n",
        ),
        (
            "jsx-eval.tsx",
            "/** @jsx eval */\nfunction run() { const Code: any = \"1\"; <Code />; }\nrun();\n",
        ),
        (
            "jsx-import.tsx",
            "/** @jsx import */\nconst Mod: any = \"./m.js\";\nconst element = <Mod />;\n",
        ),
        (
            "jsx-return.tsx",
            "/** @jsx return */\nconst Panel = (p: any) => null;\nfunction withProps(): any { <Panel data={{ d: 1 }} />; }\nwithProps();\n",
        ),
        (
            "decorators.ts",
            "function track(_v: undefined, _c: ClassFieldDecoratorContext) {}\nclass W { @track field = { f: 1 }; }\nnew W();\n",
        ),
        (
            "eval.ts",
            "function run(x: unknown) { return eval(\"x\"); }\nrun({ r: 1 });\n",
        ),
        (
            "dynamic.ts",
            "declare const spec: string;\nconst pending = import(spec);\nasync function load() { const ns = await import(spec); return ns.x; }\nload();\n",
        ),
        (
            "literal-import.ts",
            "const m = await import(\"./proto\");\nconst p2 = import(\"./construction\");\n",
        ),
        (
            "namespace-import.ts",
            "import * as ns from \"./keys\";\nconst whole = ns;\n",
        ),
        (
            "export-default.ts",
            "export default { d: 1 };\nexport const e = { e: 1 };\n",
        ),
        (
            "default-import.ts",
            "import d from \"./export-default\";\nconst dd = d;\n",
        ),
        (
            "namespace-declaration.ts",
            "export namespace Types { export type T = 1; }\n",
        ),
        (
            "enums.ts",
            "enum E { A = 1, B = A + 1 }\nconst readE = E.B;\nconst enum CE { X }\nconst readCE = CE.X;\n",
        ),
        (
            "namespaces.ts",
            "namespace N { export const n = { n: 1 }; namespace Hidden { export const h = 1; } }\nfunction f() {}\nnamespace f { export const x = 1; }\nconst readN = N.n;\n",
        ),
        (
            "external-field.ts",
            "declare class Ext { constructor(); }\nclass Derived extends Ext { field = { f: 1 }; }\nnew Derived();\n",
        ),
        (
            "attributes.ts",
            "import { e } from \"./export-default\" with { kind: \"x\" };\nconst ea = e;\n",
        ),
        (
            "accessors.ts",
            "class Acc { get g(this: Acc) { return 1; } set s(this: Acc, v: unknown) {} set p({ x }: any) {} }\nconst bad: any = { get b(q: any) { return q; }, set n() {} };\nnew Acc().s = 1;\nbad.n = 2;\n",
        ),
        ("export-equals.ts", "const eq = { q: 1 };\nexport = eq;\n"),
        (
            "equals-import.ts",
            "import eqv = require(\"./export-equals\");\nconst eqr = eqv;\n",
        ),
        (
            "index-signature.ts",
            "class Bag { [key: string]: unknown; static [key: number]: unknown; }\nnew Bag();\n",
        ),
    ];
    let mut texts = Vec::new();
    for (index, (file, body)) in families.iter().enumerate() {
        // An eval's environment is its whole scope chain: the read goes in
        // a sibling function there.
        let read = format!(
            "const other{index} = {{ p: {index} }};\nconst unrelated{index} = other{index}.p;\n"
        );
        let read = if body.contains("eval") {
            format!(
                "function quiet{index}() {{\n{read}return unrelated{index};\n}}\nquiet{index}();\n"
            )
        } else {
            read
        };
        texts.push((*file, format!("{body}{read}export {{}};\n")));
    }
    let config = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler","strict":true,"resolveJsonModule":true,"jsx":"react","jsxFactory":"h"}}"#;
    let mut files: Vec<(&str, &str)> = vec![
        ("tsconfig.json", config),
        ("data.json", "{ \"j\": 1 }"),
        (
            "h.ts",
            "export function h(type: unknown, props: unknown, ...children: unknown[]) { return children; }\n",
        ),
        ("jsx.d.ts", JSX_GLOBAL),
        (
            "node_modules/pkg/package.json",
            r#"{"name":"pkg","types":"index.d.ts"}"#,
        ),
        (
            "node_modules/pkg/index.d.ts",
            "export declare const e: number;\n",
        ),
    ];
    files.extend(texts.iter().map(|(file, text)| (*file, text.as_str())));
    let fixture = support::project(&files);
    let project = fixture.load();
    for (index, (file, _)) in families.iter().enumerate() {
        let result = selected(
            &project,
            named(&format!("unrelated{index}")),
            Direction::Sources,
        );
        assert_eq!(
            result.outcome,
            Outcome::Complete,
            "{file}: {:?}",
            unknowns(&fixture, &result)
        );
        assert_eq!(result.results.len(), 1, "{file}");
        assert_eq!(result.results[0].site.kind, "literal", "{file}");
        let result = selected(&project, named(&format!("other{index}")), Direction::Sinks);
        assert_eq!(
            result.outcome,
            Outcome::Complete,
            "{file}: {:?}",
            unknowns(&fixture, &result)
        );
    }
}

// Interim (until V4d), a treatment beyond design section 5 (owner ruling
// 283b7741): an enum or instantiated namespace declaration is a deferral
// whose unknown its binding holds, and every value it hands out escapes
// there; its statements and expressions are still modeled.

#[test]
fn an_enum_or_namespace_declaration_is_one_object_its_binding_holds() {
    // V4d (`runtimesyntax.go` enum and namespace emit; owner answer
    // 283b7741's interim deferral removed): the binding holds one object at
    // the declaration, whose fields are the enum's members and the
    // namespace's exports; the body is modeled and its exports' values stay
    // where the project puts them. A `const` enum's read is its member's
    // value, as inlining gives it.
    let text = format!(
        "export {{}};\nconst seed = {{ seed: 1 }};\nenum E {{ A = 1, B = A + 1 }}\nconst readE = E;\nnamespace N {{\n  export const exported = {{ ex: 1 }};\n  const local = {{ lo: 1 }};\n  const inner = local;\n  export function use(x: unknown) {{ const got = x; return got; }}\n  use(seed);\n}}\nconst readN = N.exported;\nconst initial = {{ i: 1 }};\nconst enum CE {{ X = 1 }}\nconst readCE = CE.X;\n{UNRELATED}"
    );
    for (name, expected) in [
        (
            "readE",
            json!([["namespace", "main.ts:3 enum E { A = 1, B = A + 1 }"]]),
        ),
        (
            "exported",
            json!([["object_literal", "main.ts:6 { ex: 1 }"]]),
        ),
        ("got", json!([["object_literal", "main.ts:2 { seed: 1 }"]])),
        ("inner", json!([["object_literal", "main.ts:7 { lo: 1 }"]])),
        ("readN", json!([["object_literal", "main.ts:6 { ex: 1 }"]])),
        ("readCE", json!([["literal", "main.ts:14 1"]])),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    for name in ["exported", "local"] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    }
    unrelated_complete(&text);
}

#[test]
fn merged_and_nested_namespaces_are_one_object_and_fields_of_their_parent() {
    // V4d: a namespace merging with a function makes its members fields of
    // the function's object; the declarations of a merged namespace share
    // one object, at the first. A nested exported namespace is a field of
    // its parent; a non-exported one is a local binding only. A dotted
    // `namespace A.B` exports `B` from `A`.
    let text = format!(
        "export {{}};\nfunction f() {{ const ret = {{ r: 1 }}; return ret; }}\nnamespace f {{ export const fx = 1; }}\nnamespace M {{ export const a = {{ a: 1 }}; }}\nnamespace M {{ export const b = {{ b: 1 }}; }}\nconst readM = M;\nnamespace Outer {{\n  export namespace Inner {{ export const deep = {{ d: 1 }}; }}\n  namespace Hidden {{ export const h = {{ hv: 1 }}; }}\n  const viaHidden = Hidden.h;\n}}\nnamespace A.B {{ export const ab = {{ abv: 1 }}; }}\nconst readFx = f.fx;\nconst readB = M.b;\nconst readDeep = Outer.Inner.deep;\nconst readAb = A.B.ab;\n{UNRELATED}"
    );
    let fixture = support::project(&[("tsconfig.json", LIB), ("main.ts", &text)]);
    let project = fixture.load();
    let query = at(&fixture, "main.ts", &text, "function f()", "f()");
    let result = selected(&project, query, Direction::Sinks);
    assert_eq!(result.outcome, Outcome::Complete, "{result:?}");
    for (name, expected) in [
        (
            "readM",
            json!([[
                "namespace",
                "main.ts:4 namespace M { export const a = { a: 1 }; }"
            ]]),
        ),
        ("readFx", json!([["literal", "main.ts:3 1"]])),
        ("readB", json!([["object_literal", "main.ts:5 { b: 1 }"]])),
        ("h", json!([["object_literal", "main.ts:9 { hv: 1 }"]])),
        (
            "viaHidden",
            json!([["object_literal", "main.ts:9 { hv: 1 }"]]),
        ),
        (
            "readDeep",
            json!([["object_literal", "main.ts:8 { d: 1 }"]]),
        ),
        (
            "readAb",
            json!([["object_literal", "main.ts:12 { abv: 1 }"]]),
        ),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    for name in ["ret", "deep", "ab"] {
        let (outcome, _, reported) = flow(&text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    }
    unrelated_complete(&text);
}

#[test]
fn merged_namespace_declarations_in_several_scripts_are_one_script_global_object() {
    // Scripts share the global namespace `G` (V4d): one object, at the first
    // declaration, which the script-global binding holds beside its unknown
    // at the declaration (other scripts may replace it, R4). Its exports are
    // the object's fields, so they escape with it. Ambient enums and
    // namespaces are external, and add no unknown at their declaration.
    let files = [
        ("tsconfig.json", LIB),
        ("a.ts", "namespace G { export const ga = { va: 1 }; }\n"),
        (
            "b.ts",
            "namespace G { export const gb = { vb: 1 }; }\nconst readG = G;\n",
        ),
        (
            "main.ts",
            "export {};\ndeclare enum DE { Y }\ndeclare namespace DN { const z: number; }\nconst readDE = DE.Y;\nconst readDN = DN.z;\nconst other = { p: 2 };\nconst unrelated = other.p;\n",
        ),
    ];
    let shared = external("a.ts:1 G");
    let (outcome, found, reported) = flow_files(&files, "readG", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([[
            "namespace",
            "a.ts:1 namespace G { export const ga = { va: 1 }; }"
        ]])
    );
    assert_eq!(reported, std::slice::from_ref(&shared));
    for name in ["ga", "gb"] {
        let (outcome, _, reported) = flow_files(&files, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert!(reported.contains(&shared), "{name}: {reported:?}");
    }
    for name in ["readDE", "readDN"] {
        let (outcome, _, reported) = flow_files(&files, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert!(
            reported
                .iter()
                .all(|(reason, location)| reason == "external_code"
                    && (location.starts_with("main.ts:4 ") || location.starts_with("main.ts:5 "))),
            "{name}: {reported:?}"
        );
    }
    unrelated_complete_files(&files);
}

#[test]
fn import_attributes_relate_nothing() {
    // The catch-all inventory's last kind (owner ruling 283b7741): the
    // attributes of a static import or re-export are a deferral at the
    // clause, into which their string values escape; it binds nothing, so
    // the import and the unrelated read stay complete in both directions.
    let main = format!(
        "import {{ shared }} from \"./lib\" with {{ kind: \"x\" }};\nexport {{ shared as again }} from \"./lib\" with {{ kind: \"y\" }};\nconst got = shared;\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("lib.ts", "export const shared = { s: 1 };\n"),
    ];
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "lib.ts:1 { s: 1 }"]]));
    let (outcome, _, reported) = flow_files(&files, "shared", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete_files(&files);
}

#[test]
fn a_summary_namespace_holds_an_anonymous_default_no_import_names() {
    // Row 18: the summary namespace holds every module's exports, including
    // an anonymous `export default e` that no static import reads (its
    // binder symbol is anchored at `default`, with no indexed occurrence).
    // Found by the corpus diagnostic, where it failed the whole request.
    let main = format!(
        "export {{}};\ndeclare const spec: string;\nconst ns = await import(spec);\nconst viaDefault = ns.default;\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        (
            "handler.ts",
            "function wrap(x: unknown) { return x; }\nexport default wrap({ handled: 1 });\n",
        ),
    ];
    let (outcome, found, reported) = flow_files(&files, "viaDefault", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([["object_literal", "handler.ts:2 { handled: 1 }"]])
    );
    assert_eq!(
        reported,
        [
            external("main.ts:3 import(spec)"),
            external("main.ts:4 ns.default")
        ]
    );
    unrelated_complete_files(&files);
}

// V4b-4 review round 1.

#[test]
fn a_decorated_accessors_metadata_names_its_paired_accessors_types() {
    // Row 17 (`typeserializer.go` `getAccessorTypeNode`,
    // `getParametersOfDecoratedDeclaration`): a decorated getter's metadata
    // takes its type from the getter or its paired setter, so the class
    // the undecorated setter's parameter names escapes at the decorator.
    let text = format!(
        "export {{}};\nclass Dep {{ constructor(x: unknown) {{ const got = x; }} }}\nfunction decorate(..._a: unknown[]) {{}}\nclass Host {{ static payload = {{ through: 1 }}; @decorate get value(): any {{ return undefined; }} set value(v: Dep) {{}} }}\nnew Dep({{ direct: 1 }});\n{UNRELATED}"
    );
    let config = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","strict":true,"experimentalDecorators":true,"emitDecoratorMetadata":true}}"#;
    let files = [("tsconfig.json", config), ("main.ts", text.as_str())];
    let domain = unsupported("main.ts:4 @decorate");
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([["object_literal", "main.ts:5 { direct: 1 }"]])
    );
    assert!(reported.contains(&domain), "{reported:?}");
    let (outcome, _, reported) = flow_files(&files, "Dep", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(reported.contains(&domain), "{reported:?}");
    unrelated_complete_files(&files);
    // Accessors pair by property name (`GetPropertyNameForPropertyNameNode`),
    // not spelling: `value` and `"value"` are one pair; a dynamic name pairs
    // with nothing.
    let text = format!(
        "export {{}};\nclass Dep {{ constructor(x: unknown) {{ const got = x; }} }}\nclass Other {{ constructor(y: unknown) {{ const otherGot = y; }} }}\nfunction decorate(..._a: unknown[]) {{}}\ndeclare const key: string;\nclass Host {{ @decorate get value(): any {{ return undefined; }} set \"value\"(v: Dep) {{}} set [key](w: Other) {{}} }}\nnew Dep({{ direct: 1 }});\nnew Other({{ alt: 1 }});\n{UNRELATED}"
    );
    let files = [("tsconfig.json", config), ("main.ts", text.as_str())];
    let domain = unsupported("main.ts:6 @decorate");
    let (outcome, _, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert!(reported.contains(&domain), "{reported:?}");
    let (outcome, _, reported) = flow_files(&files, "Dep", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(reported.contains(&domain), "{reported:?}");
    let (outcome, found, reported) = flow_files(&files, "otherGot", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:8 { alt: 1 }"]]));
    unrelated_complete_files(&files);
}

const NESTED_LIB: &str = "export function f(x: unknown) { const got = x; return got; }\nf({ direct: 1 });\nexport const held = { held: 1 };\n";

#[test]
fn a_namespace_reached_through_another_namespace_is_built() {
    // A module namespace held by another module's export (`export * as`,
    // or an imported namespace re-exported) is the namespace object of that
    // module however it is reached: through a namespace import, an awaited
    // literal `import()`, or after the outer namespace escapes.
    for (re, main) in [
        (
            "export * as inner from \"./lib\";\n",
            "import * as re from \"./re\";\nre.inner.f({ through: 1 });\nexport const r = re.inner.held;\n",
        ),
        (
            "import * as ns from \"./lib\";\nexport { ns as inner };\n",
            "import * as re from \"./re\";\nre.inner.f({ through: 1 });\nexport const r = re.inner.held;\n",
        ),
        (
            "export * as inner from \"./lib\";\n",
            "const re = await import(\"./re\");\nre.inner.f({ through: 1 });\nexport const r = re.inner.held;\n",
        ),
    ] {
        let main = format!("{main}{UNRELATED}");
        let files = [
            ("tsconfig.json", MODULES),
            ("main.ts", main.as_str()),
            ("re.ts", re),
            ("lib.ts", NESTED_LIB),
        ];
        let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{re}{main}: {reported:?}");
        assert_eq!(
            found,
            json!([
                ["object_literal", "lib.ts:2 { direct: 1 }"],
                ["object_literal", "main.ts:2 { through: 1 }"]
            ]),
            "{re}{main}"
        );
        let (outcome, found, reported) =
            flow_files_at(&files, "lib.ts", "held =", "held", Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{re}{main}: {reported:?}");
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row[1] == "main.ts:3 r"),
            "{re}{main}: {found}"
        );
        unrelated_complete_files(&files);
    }
    // The outer namespace passed to external code hands out the inner one.
    let main = format!(
        "import * as re from \"./re\";\ndeclare function outside(x: unknown): void;\noutside(re);\n{UNRELATED}"
    );
    let files = [
        ("tsconfig.json", MODULES),
        ("main.ts", main.as_str()),
        ("re.ts", "export * as inner from \"./lib\";\n"),
        ("lib.ts", NESTED_LIB),
    ];
    let call = external("main.ts:3 outside(re)");
    let (outcome, _, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert!(reported.contains(&call), "{reported:?}");
    let (outcome, _, reported) =
        flow_files_at(&files, "lib.ts", "held =", "held", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(reported.contains(&call), "{reported:?}");
    unrelated_complete_files(&files);
}

#[test]
fn a_dynamic_import_of_an_export_equals_module_resolves_to_its_namespace_and_value() {
    // Row 11 and row 40 (V4d): an awaited literal `import()` of an `export
    // =` module resolves to its namespace, whose `default` is the exported
    // value, and to that value, as the binder types it with its synthetic
    // default, so the call through it reaches the exported function's
    // parameter. Interop's fresh wrapper is outside `source_semantics`.
    let commonjs = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"commonjs","strict":true}}"#;
    let main = format!(
        "async function run() {{ const m = await import(\"./eq\"); m.foo({{ viaDynamic: 1 }}); }}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("tsconfig.json", commonjs),
        ("main.ts", main.as_str()),
        (
            "eq.ts",
            "const api = { foo(x: unknown) { const got = x; return got; } };\napi.foo({ directEq: 1 });\nexport = api;\n",
        ),
    ];
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(
        found,
        json!([
            ["object_literal", "eq.ts:2 { directEq: 1 }"],
            ["object_literal", "main.ts:1 { viaDynamic: 1 }"]
        ])
    );
    unrelated_complete_files(&files);
    // A non-literal `import()` may load it too: the summary namespace does
    // not stand for it, and its value escapes at the exported value's
    // declaration (`export = api` is an alias of `api`; row 18, unchanged).
    let main = format!(
        "declare const spec: string;\nasync function run() {{ const m = await import(spec); m.foo({{ viaSummary: 1 }}); }}\nrun();\n{UNRELATED}export {{}};\n"
    );
    let files = [
        ("tsconfig.json", commonjs),
        ("main.ts", main.as_str()),
        (
            "eq.ts",
            "const api = { foo(x: unknown) { const got = x; return got; } };\napi.foo({ directEq: 1 });\nexport = api;\n",
        ),
    ];
    let (outcome, found, reported) = flow_files(&files, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(
        found,
        json!([["object_literal", "eq.ts:2 { directEq: 1 }"]])
    );
    assert!(reported.contains(&external("eq.ts:1 api")), "{reported:?}");
    unrelated_complete_files(&files);
}

#[test]
fn a_class_index_signature_is_erased() {
    // `typeeraser.go` drops index signatures, static and readonly ones too:
    // they emit nothing and add nothing.
    for signature in [
        "[key: string]: unknown;",
        "static [key: string]: unknown;",
        "readonly [key: number]: unknown;",
    ] {
        let text = format!("export class Bag {{ {signature} }}\n{UNRELATED}");
        let (outcome, _, reported) = flow(&text, "unrelated", Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{signature}: {reported:?}");
        let (outcome, _, reported) = flow(&text, "other", Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{signature}: {reported:?}");
    }
}

#[test]
fn an_accessor_with_an_explicit_this_parameter_is_an_ordinary_accessor() {
    // Admission correction (owner answer e1888e02): `typeeraser.go` erases
    // an explicit `this` parameter, so a getter with only that parameter, or
    // a setter with it and one value parameter, is an ordinary accessor; a
    // setter whose one parameter is a destructuring pattern is one too,
    // whose pattern reads the stored value (row 4, V4e). None reaches the
    // catch-all.
    let text = format!(
        "export {{}};\nconst gotValue = {{ got: 1 }};\nclass Box {{ get g(this: Box): object {{ return gotValue; }} set s(this: Box, v: unknown) {{ const sv = v; }} set p({{ inner }}: any) {{ const pi = inner; }} }}\nconst box = new Box();\nconst read = box.g;\nconst stored = {{ kept: 1 }};\nbox.s = stored;\nconst patterned = {{ shaped: 1 }};\nbox.p = patterned;\nconst o2 = {{ get h(this: unknown) {{ return {{ h: 1 }}; }} }};\nconst readH = o2.h;\n{UNRELATED}"
    );
    for (name, expected) in [
        ("read", json!([["object_literal", "main.ts:2 { got: 1 }"]])),
        ("sv", json!([["object_literal", "main.ts:6 { kept: 1 }"]])),
        ("readH", json!([["object_literal", "main.ts:10 { h: 1 }"]])),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    // The getter's return reaches the read; the stored value reaches the
    // `this`-parameter setter's value parameter.
    for (name, destination) in [("gotValue", "main.ts:5 read"), ("stored", "main.ts:3 v")] {
        let (outcome, found) = destinations(&text, name);
        assert_eq!(outcome, Outcome::Complete, "{name}: {found:?}");
        assert!(
            found.iter().any(|(_, location)| location == destination),
            "{name}: {found:?}"
        );
    }
    // A pattern setter's stored value is its pattern's matched value, which
    // has no `inner`.
    let (outcome, _, reported) = flow(&text, "patterned", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    let (outcome, found, reported) = flow(&text, "pi", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([]));
    unrelated_complete(&text);
}

#[test]
fn an_accessor_typescript_rejects_is_a_deferral_at_its_member() {
    // Row 31 (owner answer e1888e02): a getter with parameters (TS1054), a
    // setter without exactly one (TS1049), or with an optional (TS1051) or
    // rest (TS1053) one is a syntax error in the emitted code. It is one
    // unknown at the member exchanged with its (owner, key) field, as a
    // collision's is (row 28), into which the accessor function escapes.
    for member in [
        "get item(unexpected: any) { return { got: 1 }; }",
        "set item() {}",
        "set item(a: any, b: any) {}",
        "set item(value?: any) {}",
        "set item(...value: any[]) {}",
    ] {
        let text = format!(
            "export {{}};\nconst stored = {{ kept: 1 }};\nconst box: any = {{ {member} }};\nconst read = box.item;\nbox.item = stored;\n{UNRELATED}"
        );
        let site = unsupported(&format!("main.ts:3 {member}"));
        let (outcome, found, reported) = flow(&text, "read", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{member}");
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row[0] != "function"),
            "{member}: {found}"
        );
        assert!(reported.contains(&site), "{member}: {reported:?}");
        let (outcome, _, reported) = flow(&text, "stored", Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{member}");
        assert!(reported.contains(&site), "{member}: {reported:?}");
        unrelated_complete(&text);
    }
}

#[test]
fn an_enum_member_with_a_computed_name_is_a_field_of_its_enum() {
    // A computed member name, which TypeScript requires to be a literal, is
    // spelled as an object literal's (V4d): `["C"]` is the field `C`.
    let text = format!(
        "export {{}};\nconst init = {{ i: 1 }};\nenum En {{ A, B = \"b\", [\"C\"] = 3 }}\nconst readEn = En;\nconst readC = En.C;\n{UNRELATED}"
    );
    for (name, expected) in [
        (
            "readEn",
            json!([[
                "namespace",
                "main.ts:3 enum En { A, B = \"b\", [\"C\"] = 3 }"
            ]]),
        ),
        ("readC", json!([["literal", "main.ts:3 3"]])),
    ] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, expected, "{name}");
    }
    unrelated_complete(&text);
}

// V4b-5: the `source_semantics` matrix (rows 39 and 40).

/// The constructs TypeScript lowers for an older target, each beside the
/// unrelated read: an object spread whose source has an own `"__proto__"`
/// key (P42), object rest (P43), an awaited own `then` (P42), a private
/// element (P45) and a `useDefineForClassFields` field over an inherited
/// setter (P45).
const LOWERED: &str = "export {};\nconst proto = { inherited: 1 };\nconst source = { own: 1, [\"__proto__\"]: proto };\nconst copy = { ...source };\nconst viaProto = copy.inherited;\nconst rested = { secret: 1, kept: { k: 1 } };\nconst { secret, ...rest } = rested;\nconst thenable = { then(resolve: (v: unknown) => void) { resolve({ resolved: 1 }); } };\nasync function run() { const awaited = await thenable; return awaited; }\nrun();\nclass Box { #value = { held: 1 }; read() { return this.#value; } }\nconst unboxed = new Box().read();\nlet setterSaw: unknown;\nclass Base { set item(v: unknown) { setterSaw = v; } }\nconst fieldValue = { field: 1 };\nclass Derived extends Base { item = fieldValue; }\nconst derived = new Derived();\nconst other = { p: 2 };\nconst unrelated = other.p;\n";
/// A JSX spread attribute (P41) beside the unrelated read.
const LOWERED_JSX: &str = "import { h } from \"./h\";\nconst Panel = (p: any) => null;\nconst extra = { e: 1 };\nconst rows = { r: 1 };\nconst el = <Panel {...extra} data={rows} />;\nconst other = { p: 2 };\nconst unrelated = other.p;\n";

#[test]
fn lowered_constructs_answer_by_their_source_rows_at_every_target_and_helper_setting() {
    // Row 39: each construct is modeled by its ECMAScript row at every
    // target, and emitted helpers are not modeled, so neither the target,
    // a module's own `Object` (P41, P47), `noEmitHelpers` with a project
    // helper (P43) nor `importHelpers` changes an answer. No lowering is
    // implemented. Shadowing declarations are appended, so locations agree.
    let shadow_object = "const Object = { assign(target: unknown, ...sources: unknown[]) { return { assigned: 1 }; } };\n";
    let project_helpers = "function __rest(s: unknown, e: unknown) { return { helper: 1 }; }\nfunction __assign(...sources: unknown[]) { return { helper: 2 }; }\n";
    let variants: [(&str, &str, &str); 6] = [
        ("ES2015", "", ""),
        ("ES2021", "", ""),
        ("ESNext", "", ""),
        ("ES2015", "", shadow_object),
        ("ES2015", r#","noEmitHelpers":true"#, project_helpers),
        ("ES2015", r#","importHelpers":true"#, ""),
    ];
    let queries: [(&str, &str, Direction); 13] = [
        ("main.ts", "viaProto", Direction::Sources),
        ("main.ts", "source", Direction::Sinks),
        ("main.ts", "proto", Direction::Sinks),
        ("main.ts", "rest", Direction::Sources),
        ("main.ts", "rested", Direction::Sinks),
        ("main.ts", "awaited", Direction::Sources),
        ("main.ts", "unboxed", Direction::Sources),
        ("main.ts", "setterSaw", Direction::Sources),
        ("main.ts", "unrelated", Direction::Sources),
        ("main.ts", "other", Direction::Sinks),
        ("h.ts", "data", Direction::Sources),
        ("app.tsx", "extra", Direction::Sinks),
        ("app.tsx", "unrelated", Direction::Sources),
    ];
    let mut answers = Vec::new();
    for (target, options, appended) in variants {
        let main = format!("{LOWERED}{appended}");
        let app = format!("{LOWERED_JSX}{appended}");
        let config = format!(
            r#"{{"compilerOptions":{{"lib":["esnext"],"target":"{target}","module":"esnext","moduleResolution":"bundler","strict":true,"useDefineForClassFields":true,"jsx":"react","jsxFactory":"h"{options}}},"files":["main.ts","app.tsx","h.ts","jsx.d.ts"]}}"#
        );
        let fixture = support::project(&[
            ("tsconfig.json", &config),
            ("main.ts", &main),
            ("app.tsx", &app),
            ("h.ts", CLASSIC_FACTORY),
            ("jsx.d.ts", JSX_GLOBAL),
        ]);
        let project = fixture.load();
        let mut answer = Vec::new();
        for (file, name, direction) in queries {
            let query = typescript_parser::types::TypeQuery::Name {
                name: name.into(),
                file: Some(fixture.path(file)),
            };
            let result = selected(&project, query, direction);
            assert!(
                result
                    .coverage
                    .assumptions
                    .iter()
                    .any(|assumption| assumption == "source_semantics"),
                "{target}{options}: {name} lists source_semantics"
            );
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            answer.push((
                format!("{file} {name}"),
                result.outcome,
                origins(&fixture, &result),
                reported,
            ));
        }
        answers.push((format!("{target}{options} {}", appended.len()), answer));
    }
    // The stated answers, from rows 2 (PromiseResolve of a plain thenable is
    // a deferral, V4c), 4 and 6 (V4e), the private-element row and the
    // define semantics of class fields.
    let awaited = unsupported("main.ts:9 await thenable");
    let expected = vec![
        // The own `"__proto__"` key is a field of `source`, which the spread
        // copies as own data (`CopyDataProperties`): `copy` does not inherit
        // from `proto`.
        ("main.ts viaProto", Outcome::Complete, json!([]), vec![]),
        ("main.ts source", Outcome::Complete, json!([]), vec![]),
        // `proto` is the value of `source`'s own `"__proto__"` field, and of
        // the copy's field of that key.
        (
            "main.ts proto",
            Outcome::Complete,
            json!([
                ["field", "main.ts:3 { own: 1, [\"__proto__\"]: proto }"],
                ["field", "main.ts:4 { ...source }"]
            ]),
            vec![],
        ),
        // Object rest is a new `rest` object (P43).
        (
            "main.ts rest",
            Outcome::Complete,
            json!([["rest", "main.ts:7 ...rest"]]),
            vec![],
        ),
        ("main.ts rested", Outcome::Complete, json!([]), vec![]),
        (
            "main.ts awaited",
            Outcome::Partial,
            json!([]),
            vec![awaited],
        ),
        (
            "main.ts unboxed",
            Outcome::Complete,
            json!([["object_literal", "main.ts:11 { held: 1 }"]]),
            vec![],
        ),
        // A defined field replaces the inherited setter, which never runs.
        ("main.ts setterSaw", Outcome::Complete, json!([]), vec![]),
        (
            "main.ts unrelated",
            Outcome::Complete,
            json!([["literal", "main.ts:18 2"]]),
            vec![],
        ),
        ("main.ts other", Outcome::Complete, json!([]), vec![]),
        // The spread attribute copies `extra`'s own properties (P41).
        (
            "h.ts data",
            Outcome::Complete,
            json!([["object_literal", "app.tsx:4 { r: 1 }"]]),
            vec![],
        ),
        ("app.tsx extra", Outcome::Complete, json!([]), vec![]),
        (
            "app.tsx unrelated",
            Outcome::Complete,
            json!([["literal", "app.tsx:6 2"]]),
            vec![],
        ),
    ];
    let expected: Vec<_> = expected
        .into_iter()
        .map(|(name, outcome, found, reported)| (name.to_string(), outcome, found, reported))
        .collect();
    for (variant, answer) in &answers {
        // P42: `copy` does not inherit from `proto`, so `viaProto` has no
        // origin at all, in particular not `proto`'s literal `1`.
        assert!(
            answer[0].2.as_array().is_some_and(|found| found.is_empty()),
            "{variant} viaProto: {:?}",
            answer[0]
        );
        for (got, want) in answer.iter().zip(&expected) {
            assert_eq!(got.0, want.0);
            assert_eq!(got.1, want.1, "{variant} {}: {got:?}", got.0);
            assert_eq!(got.3, want.3, "{variant} {}: {got:?}", got.0);
            assert_eq!(got.2, want.2, "{variant} {}: {got:?}", got.0);
        }
        assert_eq!(answer, &answers[0].1, "{variant}");
    }
}

// V4b-5 (owner ruling): a private identifier where TypeScript rejects it
// (`checkGrammarPrivateIdentifierExpression`,
// `checkGrammarObjectLiteralExpression`, `checkEnumMember`) is row 31's
// invalid form. V4b-4's inventory missed it; it started the envelope.

#[test]
fn a_private_name_in_an_expression_is_a_deferral_whose_value_is_its_unknown() {
    // The bare `#x` is the expression's value: an unknown at the identifier.
    let text = format!(
        "export {{}};\nconst payload = {{ p: 1 }};\nclass C {{ #x = 1; m(flag: boolean) {{ return flag ? payload : #x; }} }}\nconst picked = new C().m(true);\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "picked", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:2 { p: 1 }"]]));
    assert_eq!(reported, [unsupported("main.ts:3 #x")]);
    // The unknown receives nothing: `payload` reaches `picked` only.
    let (outcome, _, reported) = flow(&text, "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn a_private_name_of_an_object_literal_member_defers_the_member() {
    // The deferral is at the name: the member's value escapes, the object
    // holds the unknown under any key, and no field is keyed by `#p`.
    let text = format!(
        "export {{}};\nconst secret = {{ v: 1 }};\nconst bag = {{ #p: secret, extra: 2 }};\nconst got = (bag as any)[\"#p\"];\nconst viaExtra = bag.extra;\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(found, json!([]), "no field `#p`");
    assert_eq!(reported, [unsupported("main.ts:3 #p")]);
    let (outcome, found, reported) = flow(&text, "viaExtra", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(found, json!([["literal", "main.ts:3 2"]]));
    assert_eq!(reported, [unsupported("main.ts:3 #p")]);
    let (outcome, found, reported) = flow(&text, "secret", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(found, json!([]), "secret is no field's value");
    assert_eq!(reported, [unsupported("main.ts:3 #p")]);
    unrelated_complete(&text);
}

#[test]
fn a_private_name_of_an_object_literal_method_defers_the_method() {
    // The method escapes into the deferral at its name; no private
    // definition is attempted.
    let text = format!(
        "export {{}};\nconst secret = {{ v: 1 }};\nconst bag = {{ #m() {{ return secret; }} }};\nconst got = (bag as any)[\"#m\"];\n{UNRELATED}"
    );
    let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(found, json!([]));
    assert_eq!(reported, [unsupported("main.ts:3 #m")]);
    let (outcome, _, reported) = flow(&text, "secret", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(reported, [unsupported("main.ts:3 #m")]);
    unrelated_complete(&text);
}

#[test]
fn a_private_property_name_in_a_pattern_is_a_deferral_at_the_name() {
    // Row 31 (V4e): a private name is no pattern key. The element is a
    // deferral at the name, into which the matched value escapes and which
    // the element's target receives.
    let text = format!(
        "export {{}};\nconst source = {{ s: 1 }};\nconst {{ #r: bound }} = source as any;\nconst other2 = {{ t: 1 }};\nlet assigned: any;\n({{ #r: assigned }} = other2 as any);\n{UNRELATED}"
    );
    for (name, direction, site) in [
        ("bound", Direction::Sources, "main.ts:3 #r"),
        ("source", Direction::Sinks, "main.ts:3 #r"),
        ("assigned", Direction::Sources, "main.ts:6 #r"),
        ("other2", Direction::Sinks, "main.ts:6 #r"),
    ] {
        let (outcome, found, reported) = flow(&text, name, direction);
        assert_eq!(outcome, Outcome::Partial, "{name}: {reported:?}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [unsupported(site)], "{name}");
    }
    unrelated_complete(&text);
}

#[test]
fn a_private_enum_member_name_is_a_deferral_at_the_name() {
    // Row 31 (`checkEnumMember`, V4d): a private name is no enum member
    // name. The member is a deferral at the name, into which its value and
    // the enum object, the emit's store target, escape; the other members
    // keep their fields.
    let text = format!("export {{}};\nenum E {{ #q = 2, B }}\nconst viaE = E.B;\n{UNRELATED}");
    let site = unsupported("main.ts:2 #q");
    let (outcome, found, reported) = flow(&text, "viaE", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(found, json!([["computed", "main.ts:2 B"]]));
    assert_eq!(reported, std::slice::from_ref(&site));
    let (_, _, reported) = flow(&text, "E", Direction::Sinks);
    assert!(reported.contains(&site), "{reported:?}");
    unrelated_complete(&text);
}

#[test]
fn an_element_access_keyed_by_a_private_name_is_deferred_at_the_name() {
    // Round two: `o[#s]` is no private access (`syntax::private_placement`):
    // the access is deferred at `#s`, whose unknown is its value and into
    // which the receiver escapes. A store's value escapes there, a call's
    // callee is the unknown, and an optional chain is the same access.
    let text = format!(
        "export {{}};\nconst payload = {{ p: 1 }};\nconst stored = {{ s: 1 }};\nclass C {{ #s: any = payload; #m() {{ return payload; }} static read(o: C) {{ return o[#s]; }} static chain(o: C) {{ return o?.[#s]; }} static write(o: C, v: any) {{ o[#s] = v; }} static invoke(o: C) {{ return o[#m](); }} static valid(o: C) {{ return o.#s; }} }}\nconst viaElement = C.read(new C());\nconst viaChain = C.chain(new C());\nC.write(new C(), stored);\nconst viaCall = C.invoke(new C());\nconst viaValid = C.valid(new C());\n{UNRELATED}"
    );
    for (name, site) in [("viaElement", "main.ts:4 #s"), ("viaChain", "main.ts:4 #s")] {
        let (outcome, found, reported) = flow(&text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}: {reported:?}");
        assert_eq!(found, json!([]), "{name}: the private field is not read");
        assert!(
            reported.contains(&unsupported(site)),
            "{name}: {reported:?}"
        );
    }
    // The call's callee is the unknown at `#m`, so the call is external at
    // its site (row 33); the private method is not called through it.
    let (outcome, found, reported) = flow(&text, "viaCall", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert!(
        reported.contains(&external("main.ts:4 o[#m]()")),
        "{reported:?}"
    );
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row[1] != "main.ts:2 { p: 1 }"),
        "{found}"
    );
    // The stored value escapes at `#s` and never reaches the private field,
    // which the valid access reads: only `payload`.
    let (outcome, found, reported) = flow(&text, "stored", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert!(
        reported.contains(&unsupported("main.ts:4 #s")),
        "{reported:?}"
    );
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row[1] != "main.ts:9 viaValid"),
        "{found}"
    );
    let (_, found, _) = flow(&text, "viaValid", Direction::Sources);
    assert_eq!(found, json!([["object_literal", "main.ts:2 { p: 1 }"]]));
    unrelated_complete(&text);
}

#[test]
fn a_private_name_of_an_object_literal_accessor_defers_the_accessor() {
    // Ruling 1 names accessor functions: a getter's or setter's function
    // escapes into the deferral at its name, and no accessor is defined, so
    // a read of the key `"#g"` sees only what the program stores there.
    for accessor in [
        "get #g() { return fromGetter; }",
        "set #g(v: any) { sink = v; }",
    ] {
        let text = format!(
            "export {{}};\nconst fromGetter = {{ g: 1 }};\nlet sink: any;\nconst bag = {{ {accessor}, extra: 2 }};\nconst stored = {{ s: 1 }};\n(bag as any)[\"#g\"] = stored;\nconst got = (bag as any)[\"#g\"];\nconst viaExtra = bag.extra;\n{UNRELATED}"
        );
        let site = "main.ts:4 #g";
        let (outcome, found, reported) = flow(&text, "got", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{accessor}: {reported:?}");
        assert_eq!(
            found,
            json!([["object_literal", "main.ts:5 { s: 1 }"]]),
            "{accessor}: the stored field, never the getter"
        );
        assert_eq!(reported, [unsupported(site)], "{accessor}");
        let (outcome, found, reported) = flow(&text, "viaExtra", Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{accessor}: {reported:?}");
        assert_eq!(found, json!([["literal", "main.ts:4 2"]]), "{accessor}");
        // The store does not run the setter: `sink` never holds `stored`.
        let (_, found, _) = flow(&text, "stored", Direction::Sinks);
        assert!(
            found
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row[0] != "variable" || !row[1].as_str().unwrap().contains("sink")),
            "{accessor}: {found}"
        );
        unrelated_complete(&text);
    }
}

// V4b-5 round five (owner ruling 5): an object-literal method, getter or
// setter in an assignment target, which TypeScript rejects
// (`checkObjectLiteralDestructuringPropertyAssignment`), is a deferral at
// the member. Its function is modeled, the function and its computed name's
// value escape there, and it binds and defines nothing.

#[test]
fn a_method_or_accessor_in_an_assignment_target_is_a_deferral_at_the_member() {
    let members = [
        ("method", "[key]() { return payload; }"),
        ("getter", "get [key]() { return payload; }"),
        ("setter", "set [key](v: any) { sunk = payload; }"),
    ];
    let targets = [
        ("plain", "({ M } = o);"),
        ("nested", "({ a: { M } } = o);"),
        ("array-nested", "[{ M }] = [o];"),
        ("spread", "({ ...{ M } } = o);"),
        ("parenthesized", "(({ M })) = o;"),
        ("defaulted", "({ a: { M } = {} } = o);"),
        ("for-of head", "for ({ M } of [o]) {}"),
        ("for-in head", "for ({ M } in o) {}"),
        ("compound", "({ M } += o);"),
        ("logical", "({ M } ||= o);"),
        ("update", "({ M })++;"),
    ];
    for (kind, member) in members {
        for (position, target) in targets {
            let statement = target.replace('M', member);
            let text = format!(
                "export {{}};\nconst payload = {{ p: 1 }};\nconst key = {{ k: 1 }};\nlet o: any = {{}};\nlet sunk: any;\n{statement}\n{UNRELATED}"
            );
            let site = unsupported(&format!("main.ts:6 {member}"));
            // The computed name's value escapes at the member.
            let (outcome, _, reported) = flow(&text, "key", Direction::Sinks);
            assert_eq!(outcome, Outcome::Partial, "{kind} {position}: {reported:?}");
            assert!(reported.contains(&site), "{kind} {position}: {reported:?}");
            // A modeled object pattern's matched value escapes there too
            // (V4e): `o` itself where it is the member's pattern's value.
            if matches!(position, "plain" | "parenthesized") {
                let (outcome, _, reported) = flow(&text, "o", Direction::Sinks);
                assert_eq!(outcome, Outcome::Partial, "{kind} {position}: {reported:?}");
                assert_eq!(reported, std::slice::from_ref(&site), "{kind} {position}");
            }
            // The function's body is modeled: a method's or getter's return
            // leaves through the escaped function at the member, and a
            // setter's body writes `sunk`.
            if kind == "setter" {
                let (_, found, _) = flow(&text, "sunk", Direction::Sources);
                assert_eq!(
                    found,
                    json!([["object_literal", "main.ts:2 { p: 1 }"]]),
                    "{kind} {position}"
                );
            } else {
                let (outcome, _, reported) = flow(&text, "payload", Direction::Sinks);
                assert_eq!(outcome, Outcome::Partial, "{kind} {position}: {reported:?}");
                assert!(reported.contains(&site), "{kind} {position}: {reported:?}");
            }
            unrelated_complete(&text);
        }
    }
}

#[test]
fn jsdoc_type_syntax_in_a_typescript_annotation_is_erased() {
    // V4b-5 round five, from the upstream corpus inventory
    // (`parseInvalidNullableTypes.ts`, `parseInvalidNonNullableTypes.ts`,
    // `decoratorMetadata-jsdoc.ts`): TypeScript parses `T?`, `?T`, `T!` and
    // `!T` in a type position as JSDoc type nodes, and its type eraser
    // removes the annotation that holds them, so they add nothing.
    for annotation in ["string?", "?string", "string!", "!string"] {
        let text = format!(
            "export {{}};\nconst payload = {{ p: 1 }};\nfunction pass(a: {annotation}) {{ return a; }}\nconst passed = pass(payload as any);\n{UNRELATED}"
        );
        let (outcome, found, reported) = flow(&text, "passed", Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{annotation}: {reported:?}");
        assert_eq!(
            found,
            json!([["object_literal", "main.ts:2 { p: 1 }"]]),
            "{annotation}"
        );
        unrelated_complete(&text);
    }
    // A decorated field's JSDoc-typed annotation, under emitDecoratorMetadata.
    let config = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","strict":true,"experimentalDecorators":true,"emitDecoratorMetadata":true}}"#;
    let text = format!(
        "export {{}};\nfunction decorator(..._args: unknown[]) {{}}\nclass X {{ @decorator a?: string?; @decorator b?: string!; }}\nconst made = new X();\n{UNRELATED}"
    );
    let (outcome, _, reported) = flow_files(
        &[("tsconfig.json", config), ("main.ts", &text)],
        "made",
        Direction::Sources,
    );
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    let (outcome, found, reported) = flow_files(
        &[("tsconfig.json", config), ("main.ts", &text)],
        "unrelated",
        Direction::Sources,
    );
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["literal", "main.ts:5 2"]]));
}
