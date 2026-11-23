//! Capability F Part V, V4e-1: object patterns, object rest and object
//! spread (rows 4 and 6 of docs/value-flow-uncertainty-design.md, section 5;
//! the property-read, object-literal and destructuring rows of
//! docs/flow-design.md Part V).
//!
//! An object pattern element is a property read (ECMA-262 `[[Get]]`, getters
//! invoked) of its key on the matched value, in declarations, parameters and
//! assignments; a default applies only where that read may be `undefined`.
//! Object rest is a new `rest` object holding the matched value's own
//! properties other than the named ones, and object spread copies own
//! properties into the literal (`CopyDataProperties`, getters invoked), as
//! own data, so an own `"__proto__"` key stays a field (P42). Under
//! `source_semantics` the answers are the same at every target, so each case
//! runs at ES2015, which lowers rest and spread to helpers, and at ESNext,
//! and must answer the same. An array pattern nested in an object pattern
//! keeps row 4's interim deferral until V4e's second part. Every program
//! keeps an unrelated read whose answer stays `complete`.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::{Value, json};
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer};

/// The two targets every case runs at: ES2015 lowers object rest and spread
/// to `__rest` and `Object.assign`, ESNext keeps them.
const TARGETS: [&str; 2] = ["ES2015", "ESNext"];
/// The unrelated read every case keeps beside its family.
const UNRELATED: &str = "const other = { p: 2 };\nconst unrelated = other.p;\n";

type Answer = (Outcome, Value, Vec<(String, String)>);

fn config(target: &str) -> String {
    format!(
        r#"{{"compilerOptions":{{"lib":["esnext"],"target":"{target}","module":"esnext","moduleResolution":"bundler","resolveJsonModule":true,"strict":true,"jsx":"react","jsxFactory":"h"}}}}"#
    )
}
/// Outcome, origins and sorted unknowns of `--sources` or `--sinks` of the
/// binding `name` in `main.ts` of the project `files` (beside its
/// configuration), at both targets, which must agree.
fn query_files(files: &[(&str, &str)], file: &str, name: &str, direction: Direction) -> Answer {
    let answers: Vec<Answer> = TARGETS
        .iter()
        .map(|target| {
            let configuration = config(target);
            let mut all = vec![("tsconfig.json", configuration.as_str())];
            all.extend_from_slice(files);
            let fixture = support::project(&all);
            let project = fixture.load();
            let query = typescript_parser::types::TypeQuery::Name {
                name: name.into(),
                file: Some(fixture.path(file)),
            };
            let ValueFlowAnswer::Selected(result) = project
                .value_flow(request(query, direction, false))
                .unwrap()
            else {
                panic!("{name} selects nothing at {target}")
            };
            assert!(
                result
                    .coverage
                    .assumptions
                    .iter()
                    .any(|assumption| assumption == "source_semantics"),
                "{target}: {name} lists source_semantics"
            );
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            (result.outcome, origins(&fixture, &result), reported)
        })
        .collect();
    assert_eq!(
        answers[0], answers[1],
        "{name} {direction:?}: ES2015 and ESNext differ"
    );
    answers.into_iter().next().expect("one target")
}
fn flow(text: &str, name: &str, direction: Direction) -> Answer {
    query_files(&[("main.ts", text)], "main.ts", name, direction)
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
/// The 1-based line of the first line of `text` equal to `line`.
fn line(text: &str, line: &str) -> usize {
    text.lines()
        .position(|candidate| candidate == line)
        .unwrap_or_else(|| panic!("{line:?}"))
        + 1
}
/// `[kind, "main.ts:LINE SPAN"]` for the first `span` on the line `of`.
fn site(text: &str, kind: &str, of: &str, span: &str) -> Value {
    assert!(of.contains(span), "{span:?} in {of:?}");
    json!([kind, format!("main.ts:{} {span}", line(text, of))])
}
/// `--sources` of `name`: `complete` with exactly `expected`.
fn complete_sources(text: &str, name: &str, expected: Value) {
    let (outcome, found, reported) = flow(text, name, Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    assert_eq!(found, expected, "{name}");
}
/// `--sinks` of `name`: `complete`, reaching (at least) the bindings
/// `reached`, each spelled as its declaration's name.
fn complete_sinks(text: &str, name: &str, reached: &[&str]) {
    let (outcome, found, reported) = flow(text, name, Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
    for binding in reached {
        assert!(
            reaches(&found, binding),
            "{name} reaches {binding}: {found}"
        );
    }
}
/// Whether the sinks `found` include the binding declared as `binding`.
fn reaches(found: &Value, binding: &str) -> bool {
    found.as_array().unwrap().iter().any(|row| {
        row[0] == "variable"
            && row[1]
                .as_str()
                .unwrap()
                .split_once(' ')
                .is_some_and(|(_, spelled)| spelled == binding)
    })
}
/// `unrelated` and `other` stay `complete` in both directions.
fn unrelated_complete(text: &str) {
    complete_sources(
        text,
        "unrelated",
        json!([site(text, "literal", "const other = { p: 2 };", "2")]),
    );
    complete_sinks(text, "other", &[]);
}

const ELEMENTS: &str = "export {};\nconst shortValue = { short: 1 };\nconst renamedValue = { renamed: 1 };\nconst nestedValue = { nested: 1 };\nconst keyedValue = { keyed: 1 };\nconst quotedValue = { quoted: 1 };\nconst key = \"k\";\nconst source = { s: shortValue, r: renamedValue, n: { inner: nestedValue }, k: keyedValue, \"quoted key\": quotedValue };\nconst { s } = source;\nconst fromShort = s;\nconst { r: renamed } = source;\nconst fromRenamed = renamed;\nconst { n: { inner } } = source;\nconst fromNested = inner;\nconst { [key]: viaKey } = source;\nconst fromKey = viaKey;\nconst { \"quoted key\": quoted } = source;\nconst fromQuoted = quoted;\nconst pValue = { p: 1 };\nconst rValue = { r: 1 };\nfunction take({ p, q: { r } }: any) {\n  const gotP = p;\n  const gotR = r;\n}\ntake({ p: pValue, q: { r: rValue } });\nlet x: any;\nlet y: any;\nlet z: any;\nconst holder: any = { slot: 0 };\nconst xValue = { x: 1 };\nconst yValue = { y: 1 };\nconst zValue = { z: 1 };\nconst mValue = { m: 1 };\n({ x, renamedY: y, deep: { z }, member: holder.slot } = { x: xValue, renamedY: yValue, deep: { z: zValue }, member: mValue });\nconst fromX = x;\nconst fromY = y;\nconst fromZ = z;\nconst fromMember = holder.slot;\n";

#[test]
fn an_object_pattern_element_is_a_read_of_its_key_in_declarations_parameters_and_assignments() {
    // Shorthand, renamed, nested, computed and quoted keys in a declaration;
    // a parameter pattern with a nested element; an assignment pattern with
    // shorthand, renamed, nested and member targets. Each element reads its
    // key on the matched value, so every name holds exactly the stored
    // literal, and each literal reaches its name.
    let text = format!("{ELEMENTS}{UNRELATED}");
    let text = text.as_str();
    let literal = |declaration: &str, span: &str| site(text, "object_literal", declaration, span);
    for (name, declaration, span) in [
        (
            "fromShort",
            "const shortValue = { short: 1 };",
            "{ short: 1 }",
        ),
        (
            "fromRenamed",
            "const renamedValue = { renamed: 1 };",
            "{ renamed: 1 }",
        ),
        (
            "fromNested",
            "const nestedValue = { nested: 1 };",
            "{ nested: 1 }",
        ),
        (
            "fromKey",
            "const keyedValue = { keyed: 1 };",
            "{ keyed: 1 }",
        ),
        (
            "fromQuoted",
            "const quotedValue = { quoted: 1 };",
            "{ quoted: 1 }",
        ),
        ("gotP", "const pValue = { p: 1 };", "{ p: 1 }"),
        ("gotR", "const rValue = { r: 1 };", "{ r: 1 }"),
        ("fromX", "const xValue = { x: 1 };", "{ x: 1 }"),
        ("fromY", "const yValue = { y: 1 };", "{ y: 1 }"),
        ("fromZ", "const zValue = { z: 1 };", "{ z: 1 }"),
    ] {
        complete_sources(text, name, json!([literal(declaration, span)]));
    }
    // A member target is a store into the field the later read loads.
    complete_sources(
        text,
        "fromMember",
        json!([
            site(text, "literal", "const holder: any = { slot: 0 };", "0"),
            literal("const mValue = { m: 1 };", "{ m: 1 }"),
        ]),
    );
    for (name, reached) in [
        ("shortValue", "fromShort"),
        ("renamedValue", "fromRenamed"),
        ("nestedValue", "fromNested"),
        ("keyedValue", "fromKey"),
        ("quotedValue", "fromQuoted"),
        ("pValue", "gotP"),
        ("rValue", "gotR"),
        ("xValue", "fromX"),
        ("yValue", "fromY"),
        ("zValue", "fromZ"),
        ("mValue", "fromMember"),
    ] {
        complete_sinks(text, name, &[reached]);
    }
    // A key the pattern does not name is not read.
    let (_, found, _) = flow(text, "renamedValue", Direction::Sinks);
    assert!(!reaches(&found, "fromShort"), "{found}");
    unrelated_complete(text);
}

const GETTERS: &str = "export {};\nconst gotten = { got: 1 };\nlet seen: any;\nconst withGetter = { get g() { seen = this; return gotten; } };\nconst { g } = withGetter;\nconst fromGetter = g;\nconst fromThis = seen;\nconst inheritedValue = { inherited: 1 };\nclass Box { get v() { return inheritedValue; } }\nconst { v } = new Box();\nconst fromInherited = v;\n";

#[test]
fn a_pattern_read_invokes_a_getter_with_the_matched_value_as_receiver() {
    // `[[Get]]` calls an own getter with the matched value as `this`, and an
    // inherited one found on the prototype chain.
    let text = format!("{GETTERS}{UNRELATED}");
    let text = text.as_str();
    complete_sources(
        text,
        "fromGetter",
        json!([site(
            text,
            "object_literal",
            "const gotten = { got: 1 };",
            "{ got: 1 }"
        )]),
    );
    complete_sources(
        text,
        "fromThis",
        json!([site(
            text,
            "object_literal",
            "const withGetter = { get g() { seen = this; return gotten; } };",
            "{ get g() { seen = this; return gotten; } }"
        )]),
    );
    complete_sources(
        text,
        "fromInherited",
        json!([site(
            text,
            "object_literal",
            "const inheritedValue = { inherited: 1 };",
            "{ inherited: 1 }"
        )]),
    );
    complete_sinks(text, "gotten", &["fromGetter"]);
    complete_sinks(text, "inheritedValue", &["fromInherited"]);
    unrelated_complete(text);
}

const DEFAULTS: &str = "export {};\nconst fallback = { fallbackPayload: 1 };\nconst unused = { unusedPayload: 1 };\nconst present = { a: { present: 1 } };\nconst { missing = fallback } = present;\nconst fromMissing = missing;\nconst { a: kept = unused } = present;\nconst fromKept = kept;\nconst lateFallback = { lateFallbackPayload: 1 };\nconst late: any = {};\nconst { later = lateFallback } = late;\nlate.later = { stored: 1 };\nconst fromLater = later;\nconst dDefault = { dDefaultPayload: 1 };\nconst eDefault = { eDefaultPayload: 1 };\nfunction withDefault({ d = dDefault }: any) {\n  const gotD = d;\n}\nwithDefault({});\nfunction given({ e = eDefault }: any) {\n  const gotE = e;\n}\ngiven({ e: { given: 1 } });\nlet w: any;\nlet t: any;\nconst wDefault = { wDefaultPayload: 1 };\nconst tDefault = { tDefaultPayload: 1 };\n({ w = wDefault } = {});\n({ held: t = tDefault } = { held: { held: 1 } });\nconst fromW = w;\nconst fromT = t;\nconst deepDefault = { deepDefaultPayload: 1 };\nconst { outer: { deep } = { deep: deepDefault } } = {};\nconst fromDeep = deep;\n";

#[test]
fn a_default_applies_only_where_the_read_may_be_undefined() {
    // A missing key, a key stored only later in source order (flow
    // insensitive) and an empty argument may read `undefined`: the default
    // applies. A key the matched literal itself defines with a literal value
    // is never `undefined`: the default does not apply. A default of a
    // nested pattern is the nested pattern's matched value.
    let text = format!("{DEFAULTS}{UNRELATED}");
    let text = text.as_str();
    let literal = |declaration: &str, span: &str| site(text, "object_literal", declaration, span);
    complete_sources(
        text,
        "fromMissing",
        json!([literal(
            "const fallback = { fallbackPayload: 1 };",
            "{ fallbackPayload: 1 }"
        )]),
    );
    complete_sources(
        text,
        "fromKept",
        json!([literal(
            "const present = { a: { present: 1 } };",
            "{ present: 1 }"
        )]),
    );
    complete_sources(
        text,
        "fromLater",
        json!([
            literal(
                "const lateFallback = { lateFallbackPayload: 1 };",
                "{ lateFallbackPayload: 1 }"
            ),
            literal("late.later = { stored: 1 };", "{ stored: 1 }"),
        ]),
    );
    complete_sources(
        text,
        "gotD",
        json!([literal(
            "const dDefault = { dDefaultPayload: 1 };",
            "{ dDefaultPayload: 1 }"
        )]),
    );
    complete_sources(
        text,
        "gotE",
        json!([literal("given({ e: { given: 1 } });", "{ given: 1 }")]),
    );
    complete_sources(
        text,
        "fromW",
        json!([literal(
            "const wDefault = { wDefaultPayload: 1 };",
            "{ wDefaultPayload: 1 }"
        )]),
    );
    complete_sources(
        text,
        "fromT",
        json!([literal(
            "({ held: t = tDefault } = { held: { held: 1 } });",
            "{ held: 1 }"
        )]),
    );
    complete_sources(
        text,
        "fromDeep",
        json!([literal(
            "const deepDefault = { deepDefaultPayload: 1 };",
            "{ deepDefaultPayload: 1 }"
        )]),
    );
    for (name, reached) in [
        ("fallback", "fromMissing"),
        ("lateFallback", "fromLater"),
        ("dDefault", "gotD"),
        ("wDefault", "fromW"),
        ("deepDefault", "fromDeep"),
    ] {
        complete_sinks(text, name, &[reached]);
    }
    // A default that does not apply reaches no name.
    for (name, unreached) in [
        ("unused", "fromKept"),
        ("eDefault", "gotE"),
        ("tDefault", "fromT"),
    ] {
        let (outcome, found, reported) = flow(text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert!(!reaches(&found, unreached), "{name}: {found}");
    }
    unrelated_complete(text);
}

const REST: &str = "export {};\nconst keptValue = { kept: 1 };\nconst secretValue = { secret: 1 };\nconst rested = { secret: secretValue, kept: keptValue };\nconst { secret, ...rest } = rested;\nconst viaRest = rest.kept;\nconst noSecret = rest.secret;\nconst restObject = rest;\nconst fromSecret = secret;\nconst lazyValue = { lazy: 1 };\nconst lazySource = { get lazy() { return lazyValue; } };\nconst { ...lazyCopy } = lazySource;\nconst viaLazy = lazyCopy.lazy;\nconst inheritedValue = { inherited: 1 };\nconst base = { inheritedKey: inheritedValue };\nconst child = { __proto__: base, own: 1 };\nconst { ...ownOnly } = child;\nconst noInherited = ownOnly.inheritedKey;\nconst bValue = { b: 1 };\nfunction restParameter({ a1, ...others }: any) {\n  const gotB = others.b1;\n}\nrestParameter({ a1: 1, b1: bValue });\nlet a2: any;\nlet restTarget: any;\nconst cValue = { c: 1 };\n({ a2, ...restTarget } = { a2: 1, c2: cValue });\nconst viaAssignedRest = restTarget.c2;\n";

#[test]
fn object_rest_is_a_new_object_with_the_own_properties_the_pattern_does_not_name() {
    // `CopyDataProperties` with the named keys excluded: the rest object is
    // its own `rest` origin; it holds the other own properties, a getter's
    // value (invoked at the rest), and no inherited property. The same in a
    // parameter and in an assignment.
    let text = format!("{REST}{UNRELATED}");
    let text = text.as_str();
    let literal = |declaration: &str, span: &str| site(text, "object_literal", declaration, span);
    complete_sources(
        text,
        "viaRest",
        json!([literal("const keptValue = { kept: 1 };", "{ kept: 1 }")]),
    );
    complete_sources(text, "noSecret", json!([]));
    complete_sources(
        text,
        "restObject",
        json!([site(
            text,
            "rest",
            "const { secret, ...rest } = rested;",
            "...rest"
        )]),
    );
    complete_sources(
        text,
        "fromSecret",
        json!([literal(
            "const secretValue = { secret: 1 };",
            "{ secret: 1 }"
        )]),
    );
    complete_sources(
        text,
        "viaLazy",
        json!([literal("const lazyValue = { lazy: 1 };", "{ lazy: 1 }")]),
    );
    complete_sources(text, "noInherited", json!([]));
    complete_sources(
        text,
        "gotB",
        json!([literal("const bValue = { b: 1 };", "{ b: 1 }")]),
    );
    complete_sources(
        text,
        "viaAssignedRest",
        json!([literal("const cValue = { c: 1 };", "{ c: 1 }")]),
    );
    complete_sinks(text, "keptValue", &["viaRest"]);
    complete_sinks(text, "lazyValue", &["viaLazy"]);
    complete_sinks(text, "bValue", &["gotB"]);
    complete_sinks(text, "cValue", &["viaAssignedRest"]);
    // The named key is not copied into the rest object.
    let (outcome, found, reported) = flow(text, "secretValue", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(reaches(&found, "fromSecret"), "{found}");
    assert!(!reaches(&found, "noSecret"), "{found}");
    unrelated_complete(text);
}

const SPREAD: &str = "export {};\nconst proto = { inherited: 1 };\nconst ownValue = { own: 1 };\nconst source = { own: ownValue, [\"__proto__\"]: proto };\nconst copy = { ...source };\nconst viaProto = copy.inherited;\nconst viaOwn = copy.own;\nconst lazyValue = { lazy: 1 };\nlet seen: any;\nconst lazySource = { get lazy() { seen = this; return lazyValue; } };\nconst lazyCopy = { ...lazySource };\nconst viaLazy = lazyCopy.lazy;\nconst fromThis = seen;\nconst element = { elementPayload: 1 };\nconst items = [element];\nconst fromItems = { ...items };\nconst viaIndex = fromItems[0];\nconst addedValue = { added: 1 };\nconst growing: any = {};\nconst grown = { ...growing };\ngrowing.added = addedValue;\nconst viaAdded = grown.added;\n";

#[test]
fn object_spread_copies_own_properties_as_data_so_an_own_proto_key_stays_a_field() {
    // P42 under `source_semantics`: `{ ...source }` defines own data
    // properties, so the own `"__proto__"` key of `source` is a field of the
    // copy and the copy still inherits from `Object.prototype`, not from
    // `proto`. A getter is invoked with the source as `this`; an array's
    // elements are copied under their indices; a property stored later in
    // source order is copied (flow insensitive).
    let text = format!("{SPREAD}{UNRELATED}");
    let text = text.as_str();
    let literal = |declaration: &str, span: &str| site(text, "object_literal", declaration, span);
    complete_sources(text, "viaProto", json!([]));
    complete_sources(
        text,
        "viaOwn",
        json!([literal("const ownValue = { own: 1 };", "{ own: 1 }")]),
    );
    complete_sources(
        text,
        "viaLazy",
        json!([literal("const lazyValue = { lazy: 1 };", "{ lazy: 1 }")]),
    );
    complete_sources(
        text,
        "fromThis",
        json!([literal(
            "const lazySource = { get lazy() { seen = this; return lazyValue; } };",
            "{ get lazy() { seen = this; return lazyValue; } }"
        )]),
    );
    complete_sources(
        text,
        "viaIndex",
        json!([literal(
            "const element = { elementPayload: 1 };",
            "{ elementPayload: 1 }"
        )]),
    );
    complete_sources(
        text,
        "viaAdded",
        json!([literal("const addedValue = { added: 1 };", "{ added: 1 }")]),
    );
    complete_sinks(text, "ownValue", &["viaOwn"]);
    complete_sinks(text, "lazyValue", &["viaLazy"]);
    complete_sinks(text, "element", &["viaIndex"]);
    complete_sinks(text, "addedValue", &["viaAdded"]);
    // `proto` is only the copied field's value: nothing reads it as a
    // prototype.
    let (outcome, found, reported) = flow(text, "proto", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(!reaches(&found, "viaProto"), "{found}");
    unrelated_complete(text);
}

const ESCAPED: &str = "export {};\ndeclare function retain(value: unknown): void;\nconst escapedValue = { e: 1 };\nconst escaped = { e: escapedValue };\nretain(escaped);\nconst escapedCopy = { ...escaped };\nconst fromEscaped = escapedCopy.e;\nconst addedExternally = escapedCopy.added;\nconst { e: viaPattern, ...escapedRest } = escaped;\nconst fromEscapedRest = escapedRest.added;\nconst keptValue = { kept: 1 };\nconst kept = { k: keptValue };\nconst keptCopy = { ...kept };\nconst fromKept = keptCopy.k;\n";

#[test]
fn p39_a_spread_or_rest_of_an_escaped_object_may_hold_what_external_code_stored() {
    // P39: external code that holds an escaped object may store under any
    // key, so a copy of it, by spread or by rest, may hold that code's
    // values: the external unknown at the escape, beside the copied field.
    // A copy of an object that never escaped stays `complete`.
    let text = format!("{ESCAPED}{UNRELATED}");
    let text = text.as_str();
    let escape = external(&format!(
        "main.ts:{} retain(escaped)",
        line(text, "retain(escaped);")
    ));
    let escaped_value = site(
        text,
        "object_literal",
        "const escapedValue = { e: 1 };",
        "{ e: 1 }",
    );
    for (name, expected) in [
        ("fromEscaped", json!([escaped_value.clone()])),
        ("viaPattern", json!([escaped_value])),
        ("addedExternally", json!([])),
        ("fromEscapedRest", json!([])),
    ] {
        let (outcome, found, reported) = flow(text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, expected, "{name}");
        assert_eq!(reported, std::slice::from_ref(&escape), "{name}");
    }
    // Forward: the escaped object's field reaches the spread's and the
    // pattern's reads, and both objects report the escape.
    for name in ["escapedValue", "escaped"] {
        let (outcome, found, reported) = flow(text, name, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(reported, std::slice::from_ref(&escape), "{name}");
        if name == "escapedValue" {
            for reached in ["fromEscaped", "viaPattern"] {
                assert!(
                    reaches(&found, reached),
                    "{name} reaches {reached}: {found}"
                );
            }
        }
    }
    complete_sources(
        text,
        "fromKept",
        json!([site(
            text,
            "object_literal",
            "const keptValue = { kept: 1 };",
            "{ kept: 1 }"
        )]),
    );
    complete_sinks(text, "keptValue", &["fromKept"]);
    unrelated_complete(text);
}

const JSON_COPY: &str = "import data from \"./data.json\";\nconst payload = { tag: \"payload\" };\n(data as any).then = (resolve: any) => resolve(payload);\nconst copy = { ...data };\nconst { ...rested } = data;\nconst plain = { k: 1 };\nconst plainCopy = { ...plain };\nasync function run() {\n  const observed = await copy;\n  const viaRest = await rested;\n  const gotPlain = await plainCopy;\n}\nrun();\nexport {};\n";

#[test]
fn a_copy_of_a_json_value_may_hold_any_key_a_resolution_reads() {
    // Row 25 with row 6: a JSON value's reads, under any key, yield the
    // value and its unknown-key field, and a store gives it the field. A
    // spread or rest copy of it may therefore hold `then` (here the stored
    // one), so awaiting the copy is thenable resolution's deferral at the
    // `await` (rows 2 and 3). A copy of a plain object without `then`
    // resolves to itself.
    let files = [("main.ts", JSON_COPY), ("data.json", "{}\n")];
    for (name, site) in [
        ("observed", "main.ts:9 await copy"),
        ("viaRest", "main.ts:10 await rested"),
    ] {
        let (outcome, found, reported) = query_files(&files, "main.ts", name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([]), "{name}");
        assert_eq!(reported, [unsupported(site)], "{name}");
    }
    let (outcome, found, reported) = query_files(&files, "main.ts", "gotPlain", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "main.ts:7 { ...plain }"]]));
    // The copied `then` escapes at the deferral, so the `resolve` it is
    // called with is external code, where `payload` escapes.
    let (outcome, _, reported) = query_files(&files, "main.ts", "payload", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [external("main.ts:3 resolve(payload)")]);
}

const NESTED_ARRAY: &str = "export {};\nconst listed = { l: 1 };\nconst plainValue = { plain: 1 };\nconst holder = { list: [listed], plain: plainValue };\nconst { list: [firstOfList], plain } = holder;\nconst fromList = firstOfList;\nconst fromPlain = plain;\n";

#[test]
fn an_array_pattern_inside_an_object_pattern_keeps_its_interim_deferral() {
    // Row 4 (interim, until V4e's second part): the array pattern's matched
    // value, the object pattern's read of `list`, escapes into one unknown
    // at the array pattern, which its names receive. The object pattern's
    // other element is its read, `complete`.
    let text = format!("{NESTED_ARRAY}{UNRELATED}");
    let text = text.as_str();
    let deferral = unsupported(&format!(
        "main.ts:{} [firstOfList]",
        line(text, "const { list: [firstOfList], plain } = holder;")
    ));
    let (outcome, found, reported) = flow(text, "fromList", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(reported, std::slice::from_ref(&deferral));
    let (outcome, _, reported) = flow(text, "listed", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(reported, [deferral]);
    complete_sources(
        text,
        "fromPlain",
        json!([site(
            text,
            "object_literal",
            "const plainValue = { plain: 1 };",
            "{ plain: 1 }"
        )]),
    );
    complete_sinks(text, "plainValue", &["fromPlain"]);
    unrelated_complete(text);
}

const JSX_GLOBAL: &str = "declare global { namespace JSX { interface IntrinsicElements { [name: string]: any } type Element = any; } }\nexport {};\n";
const FACTORY: &str = "export function h(tag: unknown, props: any, ...children: unknown[]) {\n  const fromSpread = props?.e;\n  const fromData = props?.data;\n  return { made: 1 };\n}\n";
const APP: &str = "import { h } from \"./h\";\nconst Panel = (p: any) => null;\nconst eValue = { e: 1 };\nconst extra = { e: eValue };\nconst rows = { r: 1 };\nconst el = <Panel {...extra} data={rows} />;\nconst other = { p: 2 };\nconst unrelated = other.p;\n";

#[test]
fn a_jsx_spread_attribute_copies_its_operand_into_the_props_object() {
    // Row 1 with row 6: the classic transform's props object receives a
    // spread attribute's own properties, as object spread does, beside the
    // other attributes; the in-universe factory reads both.
    let files = [
        ("h.ts", FACTORY),
        ("app.tsx", APP),
        ("jsx.d.ts", JSX_GLOBAL),
    ];
    let (outcome, found, reported) = query_files(&files, "h.ts", "fromSpread", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "app.tsx:3 { e: 1 }"]]));
    let (outcome, found, reported) = query_files(&files, "h.ts", "fromData", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([["object_literal", "app.tsx:5 { r: 1 }"]]));
    let (outcome, found, reported) = query_files(&files, "app.tsx", "eValue", Direction::Sinks);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(
        found
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row[0] == "variable" && row[1] == "h.ts:2 fromSpread"),
        "{found}"
    );
    let (outcome, _, reported) = query_files(&files, "app.tsx", "unrelated", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
}
