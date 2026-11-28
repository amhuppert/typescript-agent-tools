//! Capability F Part V, V4e-2: array patterns, array rest and array spread,
//! and `for … of` over arrays (rows 4, 6 and 8 of
//! docs/value-flow-uncertainty-design.md, section 5; the destructuring and
//! iteration rows of docs/flow-design.md Part V).
//!
//! Each form reads its operand through the iteration rule spread arguments
//! already use (ECMA-262 `GetIterator`, `IteratorStepValue`): an array
//! literal or a rest array yields its elements, and any other operand keeps
//! that rule's located unknown at the iteration. Elements are
//! index-insensitive: every element of an array pattern receives every
//! element of the array, so positions mix. A rest element is a new `rest`
//! array of the yields; an array spread adds the yields to the literal's
//! elements; a `for … of` head binds or assigns each yield, through a plain
//! binding or a pattern. A default reaches its element unless every
//! iterated value is an array literal, never escaped or resized, that
//! defines that position with a value written there directly. Under
//! `source_semantics` the answers are the same at every target, so each
//! case runs at ES2015, which lowers patterns and `for … of` to index
//! loops, and at ESNext. Every program keeps an unrelated read whose answer
//! stays `complete`.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;

use rows::*;
use serde_json::{Value, json};
use typescript_parser::value_flow::{Direction, Outcome, ValueFlowAnswer};

/// The two targets every case runs at.
const TARGETS: [&str; 2] = ["ES2015", "ESNext"];
/// The unrelated read every case keeps beside its family.
const UNRELATED: &str = "const other = { p: 2 };\nconst unrelated = other.p;\n";

type Answer = (Outcome, Value, Vec<(String, String)>);

fn config(target: &str) -> String {
    format!(
        r#"{{"compilerOptions":{{"lib":["esnext"],"target":"{target}","module":"esnext","moduleResolution":"bundler","resolveJsonModule":true,"strict":true}}}}"#
    )
}
/// Outcome, origins and sorted unknowns of `--sources` or `--sinks` of the
/// selection `select` makes in the project `files` (beside its
/// configuration), at both targets, which must agree.
fn query_with(
    files: &[(&str, &str)],
    label: &str,
    select: &dyn Fn(&support::Fixture) -> typescript_parser::types::TypeQuery,
    direction: Direction,
) -> Answer {
    let answers: Vec<Answer> = TARGETS
        .iter()
        .map(|target| {
            let configuration = config(target);
            let mut all = vec![("tsconfig.json", configuration.as_str())];
            all.extend_from_slice(files);
            let fixture = support::project(&all);
            let project = fixture.load();
            let ValueFlowAnswer::Selected(result) = project
                .value_flow(request(select(&fixture), direction, false))
                .unwrap()
            else {
                panic!("{label} selects nothing at {target}")
            };
            let mut reported = unknowns(&fixture, &result);
            reported.sort();
            (result.outcome, origins(&fixture, &result), reported)
        })
        .collect();
    assert_eq!(
        answers[0], answers[1],
        "{label} {direction:?}: ES2015 and ESNext differ"
    );
    answers.into_iter().next().expect("one target")
}
/// `query_with` for the binding `name` in `file`.
fn query_files(files: &[(&str, &str)], file: &str, name: &str, direction: Direction) -> Answer {
    query_with(
        files,
        name,
        &|fixture| typescript_parser::types::TypeQuery::Name {
            name: name.into(),
            file: Some(fixture.path(file)),
        },
        direction,
    )
}
/// `query_with` for the token `token` in the first `context` of `main.ts`
/// (`--at`).
fn flow_at(text: &str, context: &str, token: &str, direction: Direction) -> Answer {
    let start = text.find(context).unwrap_or_else(|| panic!("{context:?}"));
    let offset = start + context.find(token).unwrap_or_else(|| panic!("{token:?}"));
    query_with(
        &[("main.ts", text)],
        &format!("{token} in {context}"),
        &|fixture| typescript_parser::types::TypeQuery::At {
            file: fixture.path("main.ts"),
            position: support::position(text, offset),
        },
        direction,
    )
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
/// `main.ts:LINE SPAN` for `span` on the line `of`.
fn at(text: &str, of: &str, span: &str) -> String {
    // A span over several lines starts on the line `of`.
    let first = span.lines().next().unwrap_or(span);
    assert!(of.contains(first), "{span:?} in {of:?}");
    format!("main.ts:{} {span}", line(text, of))
}
/// `[kind, "main.ts:LINE SPAN"]` for `span` on the line `of`.
fn site(text: &str, kind: &str, of: &str, span: &str) -> Value {
    json!([kind, at(text, of, span)])
}
/// The object literal declared on the line `const NAME = { tag: \"NAME\" };`.
fn object(text: &str, name: &str) -> Value {
    let span = format!("{{ tag: \"{name}\" }}");
    site(
        text,
        "object_literal",
        &format!("const {name} = {span};"),
        &span,
    )
}
/// `--sources` of `name`: `complete` with exactly `expected`.
fn complete_sources(text: &str, name: &str, expected: Value) {
    let (outcome, found, reported) = flow(text, name, Direction::Sources);
    assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?} {found}");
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

const FORMS: &str = "export {};\nconst first = { tag: \"first\" };\nconst second = { tag: \"second\" };\nconst pair = [first, second];\nconst [a, b] = pair;\nconst fromA = a;\nconst fromB = b;\nconst pv = { tag: \"pv\" };\nfunction take([p]: any[]) {\n  const gotP = p;\n}\ntake([pv]);\nconst qv = { tag: \"qv\" };\nconst arrow = ([q]: any[]) => {\n  const gotQ = q;\n};\narrow([qv]);\nlet x: any;\nconst holder: any = { slot: 0 };\nconst xv = { tag: \"xv\" };\nconst mv = { tag: \"mv\" };\n[x, holder.slot] = [xv, mv];\nconst fromX = x;\nconst fromMember = holder.slot;\nconst ov = { tag: \"ov\" };\n[{ o: holder.other }] = [{ o: ov }];\nconst fromOther = holder.other;\nconst pv2 = { tag: \"pv2\" };\n({ o: holder.plain } = { o: pv2 });\nconst fromPlain = holder.plain;\nconst state = { items: [0] };\n[...state.items] = [1];\nconst fromItems = state.items;\nlet touched: any;\nconst box = {\n  get items() {\n    touched = this;\n    return [0];\n  },\n  set items(v: any) {},\n};\n[...box.items] = [2];\nconst fromTouched = touched;\n";

#[test]
fn an_array_pattern_element_receives_the_iterated_elements_in_declarations_parameters_and_assignments()
 {
    // A declaration, a function and an arrow parameter, and an assignment
    // with a member target. Each element receives every element of the
    // array (index-insensitive), so `a` and `b` both hold `first` and
    // `second`; a member target is a store the later read loads.
    let text = format!("{FORMS}{UNRELATED}");
    let text = text.as_str();
    for name in ["fromA", "fromB"] {
        complete_sources(
            text,
            name,
            json!([object(text, "first"), object(text, "second")]),
        );
    }
    complete_sources(text, "gotP", json!([object(text, "pv")]));
    complete_sources(text, "gotQ", json!([object(text, "qv")]));
    complete_sources(
        text,
        "fromX",
        json!([object(text, "xv"), object(text, "mv")]),
    );
    complete_sources(
        text,
        "fromMember",
        json!([
            site(text, "literal", "const holder: any = { slot: 0 };", "0"),
            object(text, "xv"),
            object(text, "mv"),
        ]),
    );
    // Selecting a member target answers what is assigned to it, as for a
    // `=` target (V3b): the array pattern's yields, or the read of an
    // object pattern nested in an array pattern.
    for (context, token, expected, reached) in [
        (
            "[x, holder.slot] = [xv, mv];",
            "slot",
            json!([object(text, "xv"), object(text, "mv")]),
            "fromMember",
        ),
        (
            "[{ o: holder.other }] = [{ o: ov }];",
            "other",
            json!([object(text, "ov")]),
            "fromOther",
        ),
        (
            "[...state.items] = [1];",
            "items",
            json!([site(
                text,
                "rest",
                "[...state.items] = [1];",
                "...state.items"
            )]),
            "fromItems",
        ),
    ] {
        let (outcome, found, reported) = flow_at(text, context, token, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{token}: {reported:?}");
        assert_eq!(found, expected, "{token}");
        let (outcome, found, reported) = flow_at(text, context, token, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{token}: {reported:?}");
        assert!(reaches(&found, reached), "{token}: {found}");
    }
    // A member target of an array pattern is written only: an array rest's
    // member, whose `SpreadElement` parent TypeScript `accessKind` reads,
    // neither loads its old value nor calls its getter.
    complete_sources(text, "fromTouched", json!([]));
    // Outside the forms V4e-2 models, a plain object pattern's member
    // target keeps V4e-1's answer: its selection holds nothing, while the
    // later read sees the store (recorded for a later increment).
    let (outcome, found, _) = flow_at(
        text,
        "({ o: holder.plain } = { o: pv2 });",
        "plain",
        Direction::Sources,
    );
    assert_eq!((outcome, found), (Outcome::Complete, json!([])));
    complete_sources(text, "fromPlain", json!([object(text, "pv2")]));
    complete_sinks(text, "first", &["fromA", "fromB"]);
    complete_sinks(text, "second", &["fromA", "fromB"]);
    complete_sinks(text, "pv", &["gotP"]);
    complete_sinks(text, "qv", &["gotQ"]);
    complete_sinks(text, "xv", &["fromX", "fromMember"]);
    complete_sinks(text, "mv", &["fromX", "fromMember"]);
    unrelated_complete(text);
}

const NESTING: &str = "export {};\nconst hv = { tag: \"hv\" };\nconst [, holed] = [hv];\nconst fromHole = holed;\nconst iv = { tag: \"iv\" };\nconst [[inner]] = [[iv]];\nconst fromInner = inner;\nconst idv = { tag: \"idv\" };\nconst [{ id }] = [{ id: idv }];\nconst fromId = id;\nconst lv = { tag: \"lv\" };\nconst { list: [listed] } = { list: [lv] };\nconst fromListed = listed;\nconst av = { tag: \"av\" };\nconst kv = { tag: \"kv\" };\nlet ax: any;\nlet oy: any;\n[[ax]] = [[av]];\n[{ k: oy }] = [{ k: kv }];\nconst fromAx = ax;\nconst fromOy = oy;\nconst wv = { tag: \"wv\" };\nlet wrapped: any;\n({ w: [wrapped] } = { w: [wv] });\nconst fromWrapped = wrapped;\n";

#[test]
fn holes_bind_nothing_and_nested_array_and_object_patterns_destructure_each_yield() {
    // A hole binds nothing. A nested array pattern iterates each yield, a
    // nested object pattern reads its key on each yield, and an array
    // pattern nested in an object pattern iterates that pattern's read, in
    // declarations and in assignments.
    let text = format!("{NESTING}{UNRELATED}");
    let text = text.as_str();
    for (name, value) in [
        ("fromHole", "hv"),
        ("fromInner", "iv"),
        ("fromId", "idv"),
        ("fromListed", "lv"),
        ("fromAx", "av"),
        ("fromOy", "kv"),
        ("fromWrapped", "wv"),
    ] {
        complete_sources(text, name, json!([object(text, value)]));
    }
    for (value, name) in [
        ("hv", "fromHole"),
        ("iv", "fromInner"),
        ("idv", "fromId"),
        ("lv", "fromListed"),
        ("av", "fromAx"),
        ("kv", "fromOy"),
        ("wv", "fromWrapped"),
    ] {
        complete_sinks(text, value, &[name]);
    }
    unrelated_complete(text);
}

const DEFAULTS: &str = "export {};\ndeclare const outsideText: string;\nconst fallback = { tag: \"fallback\" };\nconst [missing = fallback] = [];\nconst fromMissing = missing;\nconst unused = { tag: \"unused\" };\nconst [kept = unused] = [{ kept: 1 }];\nconst fromKept = kept;\nconst sd = { tag: \"sd\" };\nconst shortList = [{ short: 1 }];\nconst [s0, s1 = sd] = shortList;\nconst fromS1 = s1;\nconst ud = { tag: \"ud\" };\nconst [k0, k1 = ud] = [{ k0: 1 }, { k1: 1 }];\nconst fromK1 = k1;\nconst pd = { tag: \"pd\" };\nfunction withDefault([d = pd]: any[]) {\n  const gotD = d;\n}\nwithDefault([]);\nconst gd = { tag: \"gd\" };\nfunction given([e = gd]: any[]) {\n  const gotE = e;\n}\ngiven([{ given: 1 }]);\nlet w: any;\nconst wd = { tag: \"wd\" };\n[w = wd] = [];\nconst fromW = w;\nconst vd = { tag: \"vd\" };\nconst fromVariable = { tag: \"fromVariable\" };\nconst [viaVariable = vd] = [fromVariable];\nconst fromViaVariable = viaVariable;\nconst ld = { tag: \"ld\" };\nconst resized = [{ resized: 1 }];\nresized.length = 0;\nconst [afterResize = ld] = resized;\nconst fromResize = afterResize;\nconst cd = { tag: \"cd\" };\nconst called = [{ called: 1 }];\ncalled.pop();\nconst [afterPop = cd] = called;\nconst fromPop = afterPop;\nconst nd = { tag: \"nd\" };\nconst [[deep = nd]] = [[]];\nconst fromDeep = deep;\nconst more: string[] = [];\nconst [command = \"help\"] = [\"run\", ...more];\nconst fromCommand = command;\nconst hd = { tag: \"hd\" };\nconst [holeFirst = hd] = [{ h: 1 }, , { h: 3 }];\nconst fromHoleFirst = holeFirst;\nconst pastd = { tag: \"pastd\" };\nconst [, pastSpread = pastd] = [{ p: 0 }, ...more];\nconst fromPastSpread = pastSpread;\nconst later: string[] = [outsideText];\nconst [first2 = \"help2\"] = [\"run2\", ...later];\nconst fromFirst2 = first2;\nconst sd2 = { tag: \"sd2\" };\nconst restored: any[] = [{ restored: 1 }];\nrestored[0] = fromVariable;\nconst [afterStore = sd2] = restored;\nconst fromAfterStore = afterStore;\n";

#[test]
fn a_default_applies_unless_every_iterated_array_defines_its_position() {
    // `[]`, a literal shorter than the position, an empty argument, an
    // empty assignment source, a resized array and an array a built-in
    // method may shorten all leave the position `undefined`: the default
    // applies. A literal that defines the position with a value written
    // there directly never gives `undefined`: the default does not apply.
    // A value read from a variable may be `undefined` for all the analysis
    // knows, so its default applies, as an object pattern's does.
    let text = format!("{DEFAULTS}{UNRELATED}");
    let text = text.as_str();
    let kept = site(
        text,
        "object_literal",
        "const [kept = unused] = [{ kept: 1 }];",
        "{ kept: 1 }",
    );
    complete_sources(text, "fromMissing", json!([object(text, "fallback")]));
    complete_sources(text, "fromKept", json!([kept]));
    complete_sources(
        text,
        "fromS1",
        json!([
            object(text, "sd"),
            site(
                text,
                "object_literal",
                "const shortList = [{ short: 1 }];",
                "{ short: 1 }"
            ),
        ]),
    );
    complete_sources(
        text,
        "fromK1",
        json!([
            site(
                text,
                "object_literal",
                "const [k0, k1 = ud] = [{ k0: 1 }, { k1: 1 }];",
                "{ k0: 1 }"
            ),
            site(
                text,
                "object_literal",
                "const [k0, k1 = ud] = [{ k0: 1 }, { k1: 1 }];",
                "{ k1: 1 }"
            ),
        ]),
    );
    complete_sources(text, "gotD", json!([object(text, "pd")]));
    complete_sources(
        text,
        "gotE",
        json!([site(
            text,
            "object_literal",
            "given([{ given: 1 }]);",
            "{ given: 1 }"
        )]),
    );
    complete_sources(text, "fromW", json!([object(text, "wd")]));
    complete_sources(
        text,
        "fromViaVariable",
        json!([object(text, "vd"), object(text, "fromVariable")]),
    );
    complete_sources(text, "fromDeep", json!([object(text, "nd")]));
    // A resized or shortened array: the default applies beside the element.
    for (name, default, array, span) in [
        (
            "fromResize",
            "ld",
            "const resized = [{ resized: 1 }];",
            "{ resized: 1 }",
        ),
        (
            "fromPop",
            "cd",
            "const called = [{ called: 1 }];",
            "{ called: 1 }",
        ),
    ] {
        let (_, found, _) = flow(text, name, Direction::Sources);
        let rows = found.as_array().unwrap();
        assert!(rows.contains(&object(text, default)), "{name}: {found}");
        assert!(
            rows.contains(&site(text, "object_literal", array, span)),
            "{name}: {found}"
        );
    }
    // The guaranteed prefix before a later spread or hole defines its
    // positions; a position at or past the spread, or one a later store
    // may write from a value read from a variable, takes the default.
    complete_sources(
        text,
        "fromCommand",
        json!([site(
            text,
            "literal",
            "const [command = \"help\"] = [\"run\", ...more];",
            "\"run\""
        )]),
    );
    // An unknown a later spread yields cannot reach the guaranteed first
    // position: the default stays out, the unknown stays in (positions mix).
    let (outcome, found, reported) = flow(text, "fromFirst2", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    assert_eq!(
        found,
        json!([site(
            text,
            "literal",
            "const [first2 = \"help2\"] = [\"run2\", ...later];",
            "\"run2\""
        )])
    );
    assert!(
        reported
            .iter()
            .any(|(reason, location)| reason == "external_code"
                && location
                    == &at(
                        text,
                        "const later: string[] = [outsideText];",
                        "outsideText"
                    )),
        "{reported:?}"
    );
    complete_sources(
        text,
        "fromHoleFirst",
        json!([
            site(
                text,
                "object_literal",
                "const [holeFirst = hd] = [{ h: 1 }, , { h: 3 }];",
                "{ h: 1 }"
            ),
            site(
                text,
                "object_literal",
                "const [holeFirst = hd] = [{ h: 1 }, , { h: 3 }];",
                "{ h: 3 }"
            ),
        ]),
    );
    complete_sources(
        text,
        "fromPastSpread",
        json!([
            object(text, "pastd"),
            site(
                text,
                "object_literal",
                "const [, pastSpread = pastd] = [{ p: 0 }, ...more];",
                "{ p: 0 }"
            ),
        ]),
    );
    complete_sources(
        text,
        "fromAfterStore",
        json!([
            object(text, "fromVariable"),
            object(text, "sd2"),
            site(
                text,
                "object_literal",
                "const restored: any[] = [{ restored: 1 }];",
                "{ restored: 1 }"
            ),
        ]),
    );
    complete_sinks(text, "fallback", &["fromMissing"]);
    complete_sinks(text, "pd", &["gotD"]);
    complete_sinks(text, "wd", &["fromW"]);
    complete_sinks(text, "nd", &["fromDeep"]);
    for unapplied in ["unused", "ud", "gd"] {
        let (outcome, found, _) = flow(text, unapplied, Direction::Sinks);
        assert_eq!(outcome, Outcome::Complete, "{unapplied}");
        for binding in ["fromKept", "fromK1", "gotE"] {
            assert!(!reaches(&found, binding), "{unapplied}: {found}");
        }
    }
    unrelated_complete(text);
}

const REST: &str = "export {};\nconst h1 = { tag: \"h1\" };\nconst t1 = { tag: \"t1\" };\nconst [head, ...tail] = [h1, t1];\nconst fromHead = head;\nconst fromTail = tail;\nconst tailItem = tail[0];\nconst pa = { tag: \"pa\" };\nfunction gather([...all]: any[]) {\n  const gotAll = all[0];\n}\ngather([pa]);\nconst rv = { tag: \"rv\" };\nlet r: any;\n[...r] = [rv];\nconst fromR = r[0];\nconst nv = { tag: \"nv\" };\nconst [...[nestedRest]] = [nv];\nconst fromNestedRest = nestedRest;\n";

#[test]
fn an_array_rest_element_is_a_new_array_of_the_iterated_elements() {
    // `...tail` is a new `rest` array at the element; its elements are the
    // yields (index-insensitive, so the head's too). In a parameter, an
    // assignment (`[...r] = …`) and with a nested pattern as its target.
    let text = format!("{REST}{UNRELATED}");
    let text = text.as_str();
    let pattern = "const [head, ...tail] = [h1, t1];";
    complete_sources(
        text,
        "fromHead",
        json!([object(text, "h1"), object(text, "t1")]),
    );
    complete_sources(
        text,
        "fromTail",
        json!([site(text, "rest", pattern, "...tail")]),
    );
    complete_sources(
        text,
        "tailItem",
        json!([object(text, "h1"), object(text, "t1")]),
    );
    complete_sources(text, "gotAll", json!([object(text, "pa")]));
    complete_sources(text, "fromR", json!([object(text, "rv")]));
    complete_sources(text, "fromNestedRest", json!([object(text, "nv")]));
    complete_sinks(text, "t1", &["fromHead", "tailItem"]);
    complete_sinks(text, "pa", &["gotAll"]);
    complete_sinks(text, "rv", &["fromR"]);
    complete_sinks(text, "nv", &["fromNestedRest"]);
    unrelated_complete(text);
}

const SPREAD: &str = "export {};\nconst sa = { tag: \"sa\" };\nconst sb = { tag: \"sb\" };\nconst sy = { tag: \"sy\" };\nconst xs = [sa];\nconst ys = [sb];\nconst merged = [...xs, ...ys, sy];\nconst fromMerged = merged[1];\nconst [m0] = [...xs];\nconst fromM0 = m0;\nconst so = { tag: \"so\" };\nfunction spreadRest(...args: any[]) {\n  const copied = [...args];\n  return copied[0];\n}\nconst fromRestSpread = spreadRest(so);\n";

#[test]
fn an_array_spread_adds_the_iterated_elements_to_the_literal() {
    // `[...a, ...b, y]`: the new array's elements are the yields of each
    // spread beside the ordinary element; a spread of a rest array too.
    let text = format!("{SPREAD}{UNRELATED}");
    let text = text.as_str();
    complete_sources(
        text,
        "fromMerged",
        json!([object(text, "sa"), object(text, "sb"), object(text, "sy")]),
    );
    complete_sources(text, "fromM0", json!([object(text, "sa")]));
    complete_sources(text, "fromRestSpread", json!([object(text, "so")]));
    complete_sinks(text, "sa", &["fromMerged", "fromM0"]);
    complete_sinks(text, "sb", &["fromMerged"]);
    complete_sinks(text, "so", &["fromRestSpread"]);
    unrelated_complete(text);
}

const FOR_OF: &str = "export {};\nconst iv = { tag: \"iv\" };\nconst items = [iv];\nfor (const item of items) {\n  const gotItem = item;\n}\nfor (var v of items) {\n  const gotV = v;\n}\nconst idv = { tag: \"idv\" };\nconst rows = [{ id: idv }];\nfor (const { id } of rows) {\n  const gotId = id;\n}\nconst kv = { tag: \"kv\" };\nconst vv = { tag: \"vv\" };\nconst pairs = [[kv, vv]];\nfor (const [key, value] of pairs) {\n  const gotKey = key;\n  const gotValue = value;\n}\nlet target: any;\nfor (target of items) {\n}\nconst fromTarget = target;\nconst holder: any = {};\nfor (holder.slot of items) {\n}\nconst fromSlot = holder.slot;\nlet ak: any;\nlet oid: any;\nfor ([ak] of pairs) {\n}\nfor ({ id: oid } of rows) {\n}\nconst fromAk = ak;\nconst fromOid = oid;\nconst av = { tag: \"av\" };\nfunction loop(...args: any[]) {\n  for (const arg of args) {\n    const gotArg = arg;\n  }\n}\nloop(av);\n";

#[test]
fn for_of_over_an_array_binds_each_element_through_a_plain_object_or_array_head() {
    // `for … of` over an array literal or a rest array: a `const` and a
    // `var` binding, an object pattern and an array pattern in the head, and
    // assignment heads to a name, a member, an array and an object pattern.
    let text = format!("{FOR_OF}{UNRELATED}");
    let text = text.as_str();
    for name in ["gotItem", "gotV", "fromTarget"] {
        complete_sources(text, name, json!([object(text, "iv")]));
    }
    complete_sources(text, "fromSlot", json!([object(text, "iv")]));
    for name in ["gotId", "fromOid"] {
        complete_sources(text, name, json!([object(text, "idv")]));
    }
    for name in ["gotKey", "gotValue", "fromAk"] {
        complete_sources(text, name, json!([object(text, "kv"), object(text, "vv")]));
    }
    complete_sources(text, "gotArg", json!([object(text, "av")]));
    // A member head's own selection answers what each iteration assigns.
    let (outcome, found, reported) = flow_at(
        text,
        "for (holder.slot of items) {",
        "slot",
        Direction::Sources,
    );
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert_eq!(found, json!([object(text, "iv")]));
    let (outcome, found, reported) = flow_at(
        text,
        "for (holder.slot of items) {",
        "slot",
        Direction::Sinks,
    );
    assert_eq!(outcome, Outcome::Complete, "{reported:?}");
    assert!(reaches(&found, "fromSlot"), "{found}");
    complete_sinks(text, "iv", &["gotItem", "gotV", "fromTarget", "fromSlot"]);
    complete_sinks(text, "idv", &["gotId", "fromOid"]);
    complete_sinks(text, "vv", &["gotKey", "gotValue", "fromAk"]);
    complete_sinks(text, "av", &["gotArg"]);
    unrelated_complete(text);
}

const SHAPES: &str = "export {};\nconst i1 = { tag: \"i1\" };\nconst i2 = { tag: \"i2\" };\nconst list = [i1, i2];\nconst [firstItem, ...others] = list;\nconst fromFirst = firstItem;\nconst fromOthers = others[0];\nconst ka = { tag: \"ka\" };\nconst va = { tag: \"va\" };\nconst entries = [[ka, va]];\nfor (const [key, value] of entries) {\n  const entryValue = value;\n}\nconst rowId = { tag: \"rowId\" };\nconst table = [{ id: rowId, name: 1 }];\nfor (const { id } of table) {\n  const rowValue = id;\n}\nconst ca = { tag: \"ca\" };\nconst cb = { tag: \"cb\" };\nconst left = [ca];\nconst right = [cb];\nconst joined = [...left, ...right];\nconst fromJoined = joined[0];\nconst lv = { tag: \"lv\" };\nconst rv = { tag: \"rv\" };\nfunction split() {\n  return [lv, rv] as const;\n}\nconst [low, high] = split();\nconst fromLow = low;\nconst fromHigh = high;\n";

#[test]
fn the_corpus_common_shapes_answer_complete() {
    // `const [first, ...others] = items`, `for (const [key, value] of
    // pairs)`, `for (const { id } of rows)`, `[...a, ...b]` and a tuple a
    // function returns, destructured by its caller (positions mix).
    let text = format!("{SHAPES}{UNRELATED}");
    let text = text.as_str();
    for name in ["fromFirst", "fromOthers"] {
        complete_sources(text, name, json!([object(text, "i1"), object(text, "i2")]));
    }
    complete_sources(
        text,
        "entryValue",
        json!([object(text, "ka"), object(text, "va")]),
    );
    complete_sources(text, "rowValue", json!([object(text, "rowId")]));
    complete_sources(
        text,
        "fromJoined",
        json!([object(text, "ca"), object(text, "cb")]),
    );
    for name in ["fromLow", "fromHigh"] {
        complete_sources(text, name, json!([object(text, "lv"), object(text, "rv")]));
    }
    complete_sinks(text, "i2", &["fromFirst", "fromOthers"]);
    complete_sinks(text, "va", &["entryValue"]);
    complete_sinks(text, "rowId", &["rowValue"]);
    complete_sinks(text, "cb", &["fromJoined"]);
    complete_sinks(text, "rv", &["fromLow", "fromHigh"]);
    unrelated_complete(text);
}

const OPERANDS: &str = "export {};\ndeclare const outside: any[];\nconst [fromOutside] = outside;\nconst gotOutside = fromOutside;\nconst mk = { tag: \"mk\" };\nconst mapped = new Map([[mk, 1]]);\nfor (const [mapKey] of mapped) {\n  const gotMapKey = mapKey;\n}\nfor (const ch of \"ab\") {\n  const gotCh = ch;\n}\nconst yv = { tag: \"yv\" };\nconst iterable = {\n  [Symbol.iterator]() {\n    return [yv][Symbol.iterator]();\n  },\n};\nconst [fromIterable] = iterable;\nconst gotIterable = fromIterable;\nconst sv = { tag: \"sv\" };\nconst spreadIterable = [...iterable, sv];\nconst gotSpread = spreadIterable[0];\n";

#[test]
fn an_operand_that_is_not_an_array_keeps_the_iteration_rules_located_unknown() {
    // The iteration rule's treatment of any other operand is unchanged: an
    // external value, a `Map`, a string and an object with a project
    // iterator each make the iteration a located unknown there, which the
    // yields receive and the operand escapes into. An array spread beside
    // such a spread keeps its ordinary element.
    let text = format!("{OPERANDS}{UNRELATED}");
    let text = text.as_str();
    let (outcome, found, reported) = flow(text, "gotOutside", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(
        reported.contains(&external(&at(
            text,
            "const [fromOutside] = outside;",
            "[fromOutside]"
        ))),
        "{reported:?}"
    );
    // `--sinks` of the external value reaches the iteration it escapes into.
    let (outcome, _, reported) = flow(text, "outside", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial);
    assert!(
        reported.contains(&external(&at(
            text,
            "const [fromOutside] = outside;",
            "[fromOutside]"
        ))),
        "{reported:?}"
    );
    let (outcome, found, reported) = flow(text, "gotMapKey", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(!reported.is_empty(), "{reported:?}");
    let (outcome, _, reported) = flow(text, "mk", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    let (outcome, found, reported) = flow(text, "gotCh", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(
        reported,
        [unsupported(&at(
            text,
            "for (const ch of \"ab\") {",
            "for (const ch of \"ab\") {\n  const gotCh = ch;\n}"
        ))]
    );
    let (outcome, found, reported) = flow(text, "gotIterable", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(
        reported.contains(&unsupported(&at(
            text,
            "const [fromIterable] = iterable;",
            "[fromIterable]"
        ))),
        "{reported:?}"
    );
    let (outcome, found, reported) = flow(text, "gotSpread", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([object(text, "sv")]));
    assert!(
        reported.contains(&unsupported(&at(
            text,
            "const spreadIterable = [...iterable, sv];",
            "...iterable"
        ))),
        "{reported:?}"
    );
    let (outcome, _, reported) = flow(text, "iterable", Direction::Sinks);
    assert_eq!(outcome, Outcome::Partial, "{reported:?}");
    unrelated_complete(text);
}

const OUT_OF_SCOPE: &str = "export {};\nconst av = { tag: \"av\" };\nasync function awaited() {\n  for await (const got of [av]) {\n    const gotAwaited = got;\n  }\n}\nawaited();\nconst gv = { tag: \"gv\" };\nfunction* generate() {\n  yield gv;\n}\nfor (const generated of generate()) {\n  const gotGenerated = generated;\n}\nconst source = { key: 1 };\nfor (const name in source) {\n  const gotName = name;\n}\ntry {\n  JSON.parse(\"\");\n} catch ([caught]) {\n  const gotCaught = caught;\n}\n";

#[test]
fn out_of_scope_iterations_keep_their_deferrals() {
    // `for await`, a generator's iteration, `for … in` and a `catch`
    // head's pattern keep today's treatment: the deferral at the `for await`
    // statement, the generator call's deferral, `computed` keys, and row
    // 4's interim deferral at the `catch` pattern.
    let text = format!("{OUT_OF_SCOPE}{UNRELATED}");
    let text = text.as_str();
    let (outcome, found, reported) = flow(text, "gotAwaited", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(
        reported,
        [unsupported(&at(
            text,
            "  for await (const got of [av]) {",
            "for await (const got of [av]) {\n    const gotAwaited = got;\n  }"
        ))]
    );
    let (outcome, found, reported) = flow(text, "gotGenerated", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert_eq!(
        reported,
        [unsupported(&at(
            text,
            "for (const generated of generate()) {",
            "for (const generated of generate()) {\n  const gotGenerated = generated;\n}"
        ))]
    );
    let (outcome, found, _) = flow(text, "gotName", Direction::Sources);
    assert_eq!(outcome, Outcome::Complete);
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found[0][0], "computed", "{found}");
    let (outcome, found, reported) = flow(text, "gotCaught", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(
        reported.contains(&unsupported(&at(text, "} catch ([caught]) {", "[caught]"))),
        "{reported:?}"
    );
    unrelated_complete(text);
}

const JSON_ITERATION: &str = "import data from \"./data.json\";\nfor (const item of data.items) {\n  const gotItem = item;\n}\nconst [firstItem] = data.items;\nconst gotFirst = firstItem;\nconst copied = [...data.items];\nconst gotCopied = copied[0];\nexport {};\n";

#[test]
fn iterating_a_json_value_yields_the_value_as_a_spread_argument_does() {
    // Falls out of the iteration rule (row 25 with row 8): a JSON value
    // yields itself and its unknown-key field, so `for … of`, an array
    // pattern and an array spread over a JSON array give the JSON value.
    // Until V4e-2 each kept its interim deferral (V4d, "left for later").
    let files = [
        ("main.ts", JSON_ITERATION),
        ("data.json", "{\"items\":[{\"n\":1}]}\n"),
    ];
    let value = json!([["json_module", "data.json:1 {\"items\":[{\"n\":1}]}"]]);
    for name in ["gotItem", "gotFirst", "gotCopied"] {
        let (outcome, found, reported) = query_files(&files, "main.ts", name, Direction::Sources);
        assert_eq!(outcome, Outcome::Complete, "{name}: {reported:?}");
        assert_eq!(found, value, "{name}");
    }
}

const ESCAPED: &str = "export {};\ndeclare function keep(v: unknown): void;\nconst ev = { tag: \"ev\" };\nconst escapedList = [ev];\nkeep(escapedList);\nfor (const fromEscaped of escapedList) {\n  const gotEscaped = fromEscaped;\n}\nconst [patterned] = escapedList;\nconst gotPatterned = patterned;\n";

#[test]
fn an_escaped_array_keeps_its_elements_beside_the_iterations_deferral() {
    // Rows 6 and 8 (P18): external code may install an iterator on an
    // escaped array, so its `Symbol.iterator` lookup finds the escape's
    // unknown: the iteration is a deferral, which the yields receive beside
    // the array's own elements.
    let text = format!("{ESCAPED}{UNRELATED}");
    let text = text.as_str();
    for (name, site) in [
        (
            "gotEscaped",
            at(
                text,
                "for (const fromEscaped of escapedList) {",
                "for (const fromEscaped of escapedList) {\n  const gotEscaped = fromEscaped;\n}",
            ),
        ),
        (
            "gotPatterned",
            at(text, "const [patterned] = escapedList;", "[patterned]"),
        ),
    ] {
        let (outcome, found, reported) = flow(text, name, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{name}");
        assert_eq!(found, json!([object(text, "ev")]), "{name}");
        assert!(
            reported.iter().any(|(_, location)| location == &site),
            "{name}: {reported:?}"
        );
    }
    unrelated_complete(text);
}

const UNDEFINED: &str = "export {};\nconst vd = { tag: \"vd\" };\nconst [value = vd] = [void 0];\nconst fromValue = value;\nconst md = { tag: \"md\" };\nconst mx = { tag: \"mx\" };\nconst [mixed = md] = [void 0, mx];\nconst fromMixed = mixed;\nconst kd = { tag: \"kd\" };\nconst [{ key = kd }] = [{ key: void 0 }];\nconst fromKey = key;\nconst [plain] = [void 0];\nconst fromPlain = plain;\nconst od = { tag: \"od\" };\nconst { only = od } = { only: void 0 };\nconst fromOnly = only;\nconst input: { ids: number[] | undefined } = { ids: void 0 };\nconst { ids: [id] = [7] } = input;\nconst fromNestedId = id;\nlet assignedId: any;\n({ ids: [assignedId] = [8] } = input);\nconst fromAssignedId = assignedId;\nfunction firstId([pid]: number[] = [5]) {\n  return pid;\n}\nconst fromParam = firstId(void 0);\nfunction nestedParam([[nid]]: number[][] = [[6]]) {\n  return nid;\n}\nconst fromNestedParam = nestedParam(void 0);\n";

#[test]
fn an_undefined_element_or_key_takes_its_default_instead() {
    // ECMA-262 `IteratorBindingInitialization` and
    // `KeyedBindingInitialization`: an element or key whose value is
    // `undefined` binds its default, never the `undefined` itself, whatever
    // the position (`Filter::Defined`), also an object pattern's key under
    // an array pattern. Without a default it binds the `undefined`. A plain
    // object pattern, outside the forms V4e-2 models, keeps V4e-1's answer,
    // the `undefined` beside the default (recorded for a later increment).
    let text = format!("{UNDEFINED}{UNRELATED}");
    let text = text.as_str();
    complete_sources(text, "fromValue", json!([object(text, "vd")]));
    complete_sources(
        text,
        "fromMixed",
        json!([object(text, "md"), object(text, "mx")]),
    );
    complete_sources(text, "fromKey", json!([object(text, "kd")]));
    // A defaulted parameter whose pattern is an array pattern: an
    // `undefined` argument takes the default, and GetIterator of it would
    // throw, so the pattern iterates only the default, also when nested.
    for (name, of, span) in [
        (
            "fromParam",
            "function firstId([pid]: number[] = [5]) {",
            "5",
        ),
        (
            "fromNestedParam",
            "function nestedParam([[nid]]: number[][] = [[6]]) {",
            "6",
        ),
    ] {
        complete_sources(text, name, json!([site(text, "literal", of, span)]));
    }
    // A defaulted key whose target is an array pattern: the pattern
    // iterates the default, never the `undefined` it replaces, in a
    // declaration and an assignment.
    complete_sources(
        text,
        "fromNestedId",
        json!([site(
            text,
            "literal",
            "const { ids: [id] = [7] } = input;",
            "7"
        )]),
    );
    complete_sources(
        text,
        "fromAssignedId",
        json!([site(
            text,
            "literal",
            "({ ids: [assignedId] = [8] } = input);",
            "8"
        )]),
    );
    complete_sources(
        text,
        "fromOnly",
        json!([
            object(text, "od"),
            site(
                text,
                "computed",
                "const { only = od } = { only: void 0 };",
                "void 0"
            ),
        ]),
    );
    complete_sources(
        text,
        "fromPlain",
        json!([site(
            text,
            "computed",
            "const [plain] = [void 0];",
            "void 0"
        )]),
    );
    unrelated_complete(text);
}

const USING_LOOPS: &str = "export {};\nconst res = {\n  [Symbol.dispose]() {\n    const disposed = this;\n  },\n};\nconst pool = [res];\nfor (using handle of pool) {\n}\nconst ares = {\n  async [Symbol.asyncDispose]() {\n    const adisposed = this;\n  },\n};\nasync function disposeAll() {\n  for (await using held of [ares]) {\n  }\n}\ndisposeAll();\n";

#[test]
fn a_using_head_of_a_for_of_keeps_the_using_deferral() {
    // Row 23 (out of scope, interim): a `using` or `await using` loop head's
    // resource, each value the array yields, escapes into the declaration's
    // deferral, as a `using` initializer does; its disposal is not run.
    let text = format!("{USING_LOOPS}{UNRELATED}");
    let text = text.as_str();
    for (resource, disposed, declaration, name) in [
        ("res", "disposed", "for (using handle of pool) {", "handle"),
        (
            "ares",
            "adisposed",
            "  for (await using held of [ares]) {",
            "held",
        ),
    ] {
        let deferral = unsupported(&at(text, declaration, name));
        let (outcome, _, reported) = flow(text, resource, Direction::Sinks);
        assert_eq!(outcome, Outcome::Partial, "{resource}");
        assert!(reported.contains(&deferral), "{resource}: {reported:?}");
        let (outcome, _, reported) = flow(text, disposed, Direction::Sources);
        assert_eq!(outcome, Outcome::Partial, "{disposed}: {reported:?}");
    }
    unrelated_complete(text);
}

const AMBIENT_DEFAULTS: &str = "export {};\ndeclare const token: string;\nconst [selected = \"fallback\"] = [token];\nconst result = selected;\nconst [{ k = \"kd\" }] = [{ k: token }];\nconst fromK = k;\nfunction first(xs?: number[]) {\n  const [id] = xs!;\n  return id;\n}\nconst fromUndefined = first(void 0);\nfunction firstD([inner = 9]: number[] = [7]) {\n  return inner;\n}\nconst fromInner = firstD(void 0);\n";

#[test]
fn defaults_keep_every_real_flow_and_only_a_default_replaces_undefined() {
    // Review round 5. An ambient value read into a defaulted element, or
    // into a defaulted key of an object pattern in an array pattern, reaches
    // the binding and its readers (`--sinks` of the ambient binding). A
    // pattern with no default in front keeps the iteration's located
    // unknown for an `undefined` operand (`xs!` erases to `xs`). Behind a
    // defaulted parameter, the inner element's default does not count the
    // `undefined` argument the parameter's default replaces.
    let text = format!("{AMBIENT_DEFAULTS}{UNRELATED}");
    let text = text.as_str();
    let (_, found, _) = flow(text, "token", Direction::Sinks);
    for binding in ["selected", "result", "k", "fromK"] {
        assert!(reaches(&found, binding), "token reaches {binding}: {found}");
    }
    let (outcome, found, reported) = flow(text, "fromUndefined", Direction::Sources);
    assert_eq!(outcome, Outcome::Partial);
    assert_eq!(found, json!([]));
    assert!(
        reported.contains(&unsupported(&at(text, "  const [id] = xs!;", "[id]"))),
        "{reported:?}"
    );
    complete_sources(
        text,
        "fromInner",
        json!([site(
            text,
            "literal",
            "function firstD([inner = 9]: number[] = [7]) {",
            "7"
        )]),
    );
    unrelated_complete(text);
}
