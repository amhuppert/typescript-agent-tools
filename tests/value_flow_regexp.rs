//! RegExp literals share ordinary object storage without executing built-ins.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

fn fixture(text: &str) -> support::Fixture {
    support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#,
        ),
        ("app.ts", text),
    ])
}

#[test]
fn own_field_transfers_payload() {
    let f = fixture(
        "const payload = {}; const re = /abc/; re.payload = payload; const result = re.payload;",
    );
    let p = f.load();
    let answer = selected(&p, named("result"), Direction::Sources);
    let payload = selected(&p, named("payload"), Direction::Sources);
    assert_eq!(
        answer.results.iter().map(|r| &r.site).collect::<Vec<_>>(),
        payload.results.iter().map(|r| &r.site).collect::<Vec<_>>(),
        "missing stored payload: {answer:?}"
    );
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
}

fn has_payload(
    p: &typescript_parser::project::Project,
    name: &str,
) -> typescript_parser::value_flow::ValueFlowResult {
    let got = selected(p, named(name), Direction::Sources);
    let payload = selected(p, named("payload"), Direction::Sources);
    assert!(
        got.results
            .iter()
            .any(|r| r.site == payload.results[0].site),
        "{name}: {got:?}"
    );
    got
}

#[test]
fn literal_identity_exact_fields_and_primitive_exclusion() {
    for key in [
        "'item'",
        "'ITEM'",
        "0",
        "1.5",
        "'-1'",
        "'01'",
        "Symbol.iterator",
        "'Symbol.iterator'",
    ] {
        let f = fixture(&format!(
            "const payload = {{}}; const re = /x/; re[{key}] = payload; const result = re[{key}]; const other = re[7]; const identity = (v: any) => v; const alias = identity(re);"
        ));
        let p = f.load();
        let got = has_payload(&p, "result");
        assert!(got.coverage.unknowns.is_empty(), "{key}: {got:?}");
        assert!(
            got.results[0].path.iter().any(|s| s.step == "field_load"),
            "{got:?}"
        );
        assert!(
            selected(&p, named("other"), Direction::Sources)
                .results
                .is_empty()
        );
        let alias = selected(&p, named("alias"), Direction::Sources);
        assert_eq!(alias.results.len(), 1, "{alias:?}");
        assert_eq!(alias.results[0].site.kind, "literal");
        let sinks = selected(&p, named("payload"), Direction::Sinks);
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("result")
                    && r.path.iter().any(|s| s.step == "field_store")),
            "{sinks:?}"
        );
    }
}

#[test]
fn last_index_initial_value_is_stable_computed_storage() {
    let f = fixture(
        "const re = /x/g; const first = re.lastIndex; const second = re.lastIndex; const length = re.length;",
    );
    let p = f.load();
    let first = selected(&p, named("first"), Direction::Sources);
    let second = selected(&p, named("second"), Direction::Sources);
    assert_eq!(first.results.len(), 1, "{first:?}");
    assert_eq!(first.results[0].site, second.results[0].site);
    assert_eq!(first.results[0].site.kind, "computed");
    assert_eq!(first.results[0].site.name.as_deref(), Some("lastIndex"));
    assert_eq!(
        rows::spelled(&f, &first.results[0].site.location),
        "app.ts:1 /x/g"
    );
    assert!(first.coverage.unknowns.is_empty(), "{first:?}");
    assert!(
        selected(&p, named("length"), Direction::Sources)
            .results
            .is_empty()
    );
}

#[test]
fn last_index_stores_do_not_convert_and_keep_initial_candidate() {
    for value in ["payload", "'text'", "Symbol.iterator", "null"] {
        let f = fixture(&format!(
            "const payload = {{valueOf() {{ const wronglyCalled = payload; return 1; }}}}; const re = /x/; re.lastIndex = {value}; const result = re.lastIndex;"
        ));
        let p = f.load();
        let got = selected(&p, named("result"), Direction::Sources);
        assert_eq!(got.results.len(), 2, "{value}: {got:?}");
        assert!(
            got.results.iter().any(|r| r.site.kind == "computed"),
            "{got:?}"
        );
        assert!(got.coverage.unknowns.is_empty(), "{got:?}");
        // This declaration is visible even when its body is unentered; use
        // absence of conversion/escape uncertainty rather than body-local reachability.
        if value == "payload" {
            has_payload(&p, "result");
        }
    }
}

#[test]
fn dynamic_fields_and_late_receivers_use_shared_storage() {
    for program in [
        "re[key] = payload; const result = re.item;",
        "re.item = payload; const result = re[key];",
        "re.lastIndex = payload; const result = re[key];",
        "re[key] = payload; const result = re.lastIndex;",
        "const identity = (v: any) => v; const late = identity(re); late.item = payload; const result = re.item;",
        "const mixed = flag ? re : {}; mixed.item = payload; const result = re.item;",
    ] {
        let f = fixture(&format!(
            "declare const key: string; declare const flag: boolean; const payload = {{}}; const re = /x/; {program}"
        ));
        has_payload(&f.load(), "result");
    }
}

#[test]
fn standard_termini_are_external_and_absent_names_are_quiet() {
    // Independent standard census, not production-table-derived expectations.
    for key in [
        "'constructor'",
        "'exec'",
        "'test'",
        "'compile'",
        "'toString'",
        "'dotAll'",
        "'flags'",
        "'global'",
        "'hasIndices'",
        "'ignoreCase'",
        "'multiline'",
        "'source'",
        "'sticky'",
        "'unicode'",
        "'unicodeSets'",
        "Symbol.match",
        "Symbol.matchAll",
        "Symbol.replace",
        "Symbol.search",
        "Symbol.split",
        "'hasOwnProperty'",
        "'isPrototypeOf'",
        "'propertyIsEnumerable'",
        "'toLocaleString'",
        "'valueOf'",
        "'__proto__'",
        "'__defineGetter__'",
        "'__defineSetter__'",
        "'__lookupGetter__'",
        "'__lookupSetter__'",
        "'absent'",
        "'Symbol.match'",
        "Symbol.iterator",
        "Symbol.toStringTag",
    ] {
        let f = fixture(&format!("const re = /x/; const result = re[{key}];"));
        let got = selected(&f.load(), named("result"), Direction::Sources);
        assert!(got.results.is_empty(), "{key}: {got:?}");
        let absent = [
            "'absent'",
            "'Symbol.match'",
            "Symbol.iterator",
            "Symbol.toStringTag",
        ]
        .contains(&key);
        assert_eq!(got.coverage.unknowns.is_empty(), absent, "{key}: {got:?}");
        assert!(
            got.coverage
                .unknowns
                .iter()
                .all(|u| u.reason == "external_code"),
            "{got:?}"
        );
    }
}

#[test]
fn shadowed_builtins_keep_external_calls_and_escape_payloads() {
    for key in [
        "'exec'",
        "'test'",
        "'compile'",
        "'toString'",
        "Symbol.match",
        "Symbol.matchAll",
        "Symbol.replace",
        "Symbol.search",
        "Symbol.split",
    ] {
        let f = fixture(&format!(
            "const payload = {{}}; const re = /x/; re.stored = payload; re[{key}] = function (v: any) {{ this.received = v; return v; }}; const result = re[{key}](payload); const stored = re.stored; const received = re.received;"
        ));
        let p = f.load();
        for name in ["result", "stored", "received"] {
            let got = has_payload(&p, name);
            assert!(
                got.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code"),
                "{key} {got:?}"
            );
        }
        let sinks = selected(&p, named("payload"), Direction::Sinks);
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.path.iter().any(|s| s.step == "escape")),
            "{sinks:?}"
        );
    }
}

#[test]
fn stored_callbacks_and_late_payloads_escape_transitively() {
    let f = fixture(
        "const payload = {}; const re = /x/; re.exec('x'); re.callback = function (input: any) { return input; }; re.item = payload; const result = re.item; const callback = re.callback;",
    );
    let p = f.load();
    let got = has_payload(&p, "result");
    assert!(
        got.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{got:?}"
    );
    let input = selected(
        &p,
        rows::at(
            &f,
            "app.ts",
            &std::fs::read_to_string(f.path("app.ts")).unwrap(),
            "input: any",
            "input",
        ),
        Direction::Sources,
    );
    assert!(
        input
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{input:?}"
    );
}

#[test]
fn getter_only_stores_are_rejected_but_class_definitions_shadow() {
    for key in [
        "source",
        "flags",
        "global",
        "dotAll",
        "hasIndices",
        "ignoreCase",
        "multiline",
        "sticky",
        "unicode",
        "unicodeSets",
    ] {
        let f = fixture(&format!(
            "const payload = {{}}; const re = /x/; re.{key} = payload; const result = re.{key};"
        ));
        let p = f.load();
        let got = selected(&p, named("result"), Direction::Sources);
        assert!(got.results.is_empty(), "{key}: {got:?}");
        // V4b: the rejected store is a deferral at the store, into which
        // the stored value escapes; the read does not reach it.
        let sinks = selected(&p, named("payload"), Direction::Sinks);
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{sinks:?}"
        );
        let f = fixture(&format!(
            "const payload = {{}}; const re = /x/; class Base {{ constructor() {{ return re; }} }} class Derived extends Base {{ {key} = payload; }} const made = new Derived(); made.{key} = payload; const result = re.{key};"
        ));
        let got = has_payload(&f.load(), "result");
        assert!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{got:?}"
        );
        assert!(
            !got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{got:?}"
        );
    }
}

#[test]
fn constructor_replacements_private_stamps_and_actual_this() {
    for constructor in ["", "constructor() { super(); }"] {
        let f = fixture(&format!(
            "const payload = {{}}; const re = /x/; class Base {{ constructor() {{ return re; }} }} class Derived extends Base {{ {constructor} #item = payload; item = payload; read = function () {{ return this.item; }}; static readPrivate(v: any) {{ return v.#item; }} }} const made = new Derived(); const result = made.read(); const privateResult = Derived.readPrivate(re); const publicResult = re.item; const dynamic = re['#item'];"
        ));
        let p = f.load();
        for name in ["result", "privateResult", "publicResult"] {
            let got = has_payload(&p, name);
            assert!(got.coverage.unknowns.is_empty(), "{name}: {got:?}");
        }
        assert!(
            selected(&p, named("dynamic"), Direction::Sources)
                .results
                .is_empty()
        );
        let this = selected(
            &p,
            rows::at(
                &f,
                "app.ts",
                &std::fs::read_to_string(f.path("app.ts")).unwrap(),
                "this.item",
                "this",
            ),
            Direction::Sources,
        );
        assert!(
            this.results.iter().any(|r| r.site.kind == "literal"),
            "{this:?}"
        );
    }
}

#[test]
fn conversion_updates_and_delete_keep_identity_and_monotone_storage() {
    for expression in [
        "+re",
        "`${re}`",
        "re == 1",
        "re++",
        "++re",
        "re.lastIndex++",
    ] {
        let f = fixture(&format!(
            "const payload = {{}}; const holder = {{}}; let re = /x/; const hook = function () {{ holder.item = payload; return 1; }}; re[Symbol.toPrimitive] = hook; re.valueOf = hook; re.toString = hook; re.lastIndex = re; const calculated = {expression}; const result = holder.item;"
        ));
        let p = f.load();
        has_payload(&p, "result");
        let got = selected(&p, named("calculated"), Direction::Sources);
        assert!(
            got.results.iter().any(|r| r.site.kind == "computed"),
            "{expression}: {got:?}"
        );
        assert!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{got:?}"
        );
    }
    for key in ["item", "lastIndex", "source"] {
        let f = fixture(&format!(
            "const payload = {{}}; const re = /x/; re.item = payload; re.lastIndex = payload; const deleted = delete re.{key}; const result = re.item; const index = re.lastIndex;"
        ));
        let p = f.load();
        has_payload(&p, "result");
        has_payload(&p, "index");
        let got = selected(&p, named("deleted"), Direction::Sources);
        assert_eq!(got.results.len(), 1, "{got:?}");
        assert_eq!(got.results[0].site.kind, "computed");
        assert!(got.coverage.unknowns.is_empty(), "{got:?}");
    }
}

#[test]
fn nonconfigurable_definition_and_constructor_admission_stay_boundaries() {
    let f = fixture(
        "const payload = {}; const re = /x/; class Base { constructor() { return re; }} class Derived extends Base { lastIndex = payload; } const made = new Derived(); const result = re.lastIndex;",
    );
    let got = selected(&f.load(), named("result"), Direction::Sources);
    assert!(
        got.coverage
            .unknowns
            .iter()
            .any(|u| u.message.contains("nonconfigurable RegExp lastIndex")),
        "{got:?}"
    );
    let f = fixture("const re = new RegExp('x'); const result = re.lastIndex;");
    let got = selected(&f.load(), named("result"), Direction::Sources);
    assert!(got.results.is_empty(), "{got:?}");
    assert!(
        got.coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{got:?}"
    );
}

#[test]
fn library_direct_service_sources_and_sinks_match() {
    use support::service::Service;
    for body in [
        "re.item = payload; const result = re.item;",
        "const first = {}; function target() {} class Base { constructor() { return target; } } class Derived extends Base { name = first; } new Derived(); target.name = payload; const result = target.name;",
        "const first = {}; const box: any = {}; const proto = { set item(value: any) { box.ready = this; box.seen = value; } }; function C() {} C.prototype = proto; const receiver = new C(); receiver.item = first; box.ready.item = payload; const result = box.seen;",
        "const home = { put(value: any) { super.source = value; } }; re.put = home.put; re.put(payload); const result = re.source;",
        "class Base { constructor() { return re; } } class Derived extends Base { constructor(value: any) { super(); super.source = value; } } const made = new Derived(payload); const result = re.source;",
        "re.item = payload; re.exec('x'); const result = re.item;",
        "const initial = {first: true}; const home = { put(value: any) { super.source = value; } }; re.put = home.put; re.put(initial); re.source = payload; const result = re.source;",
        "const initial = {first: true}; class Base { constructor() { return re; } } class Derived extends Base { constructor(value: any) { super(); super.flags = value; } } const made = new Derived(initial); re.flags = payload; const result = re.flags;",
    ] {
        let text = format!("const payload = {{}}; const re = /x/; {body}");
        let service = Service::modules(&[("app.ts", &text)]);
        let p = service.fixture.load();
        for name in ["payload", "re", "result"] {
            for (direction, flag) in [
                (Direction::Sources, "--sources"),
                (Direction::Sinks, "--sinks"),
            ] {
                let library = selected(&p, named(name), direction);
                let expected = serde_json::to_value(library).unwrap();
                let exit = if expected["outcome"] == "complete" {
                    0
                } else {
                    1
                };
                let output = rows::delivered(
                    &service.both(&["--value-flow", "--name", name, flag, "--json"]),
                    exit,
                );
                let actual: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                for key in ["root", "results", "coverage", "outcome"] {
                    assert_eq!(actual[key], expected[key], "{name} {key}");
                }
            }
        }
    }
}

#[test]
fn private_state_isolated_from_public_dynamic_storage_and_reachable_on_escape() {
    for escaped in [false, true] {
        let f = fixture(&format!(
            "declare const key: string; const payload = {{}}; const other = {{different: true}}; const re = /x/; class Base {{constructor() {{return re;}}}} class Derived extends Base {{ #state = payload; static read(v: any) {{return v.#state;}} }} const made = new Derived(); re[key] = other; {} const result = Derived.read(re);",
            if escaped { "re.test('x');" } else { "" }
        ));
        let p = f.load();
        let got = has_payload(&p, "result");
        let other = selected(&p, named("other"), Direction::Sources);
        assert!(
            !got.results.iter().any(|r| r.site == other.results[0].site),
            "{got:?}"
        );
        if escaped {
            let sinks = selected(&p, named("payload"), Direction::Sinks);
            assert!(
                sinks
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code"),
                "{sinks:?}"
            );
        }
    }
}

#[test]
fn unknown_candidates_and_uncalled_export_finalizers_remain_external() {
    for body in [
        "declare const outside: any; const mixed = flag ? re : outside; mixed.item = payload; const result = mixed.item;",
        "export function entry(v: any) { re.item = v; return re; } re.item = payload; const result = re.item;",
        "re.callback = function (v: any) { re.item = v; }; re.item = payload; declare function outside(v: any): void; outside(re); const result = re.item;",
    ] {
        let f = fixture(&format!(
            "declare const flag: boolean; const payload = {{}}; const re = /x/; {body}"
        ));
        let got = has_payload(&f.load(), "result");
        assert!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{got:?}"
        );
    }
}

#[test]
fn regexp_prototype_candidates_keep_inherited_storage_and_actual_receiver() {
    let f = fixture(
        "const payload = {}; const re = /x/; re.item = payload; re.read = function () { return this.item; }; function C() {} C.prototype = re; const made = new C(); const result = made.read(); const index = made.lastIndex; made.own = payload; const absent = re.own;",
    );
    let p = f.load();
    has_payload(&p, "result");
    let index = selected(&p, named("index"), Direction::Sources);
    assert_eq!(index.results.len(), 1, "{index:?}");
    assert_eq!(index.results[0].site.kind, "computed");
    assert!(index.coverage.unknowns.is_empty(), "{index:?}");
    assert!(
        selected(&p, named("absent"), Direction::Sources)
            .results
            .is_empty()
    );
}

#[test]
fn super_data_stores_check_receiver_own_descriptors_not_inherited_accessors() {
    for key in [
        "source",
        "flags",
        "global",
        "dotAll",
        "hasIndices",
        "ignoreCase",
        "multiline",
        "sticky",
        "unicode",
        "unicodeSets",
    ] {
        for body in [
            format!(
                "const home = {{ put(value: any) {{ super.{key} = value; }} }}; re.put = home.put; re.put(payload);"
            ),
            format!(
                "class Base {{ constructor() {{ return re; }} }} class Derived extends Base {{ constructor(value: any) {{ super(); super.{key} = value; }} }} const made = new Derived(payload);"
            ),
        ] {
            let f = fixture(&format!(
                "const payload = {{}}; const re: any = /x/; {body} const result = re.{key};"
            ));
            let p = f.load();
            let got = has_payload(&p, "result");
            assert!(
                got.results
                    .iter()
                    .any(|r| r.path.iter().any(|s| s.step == "field_store")),
                "{got:?}"
            );
            assert!(
                got.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code"),
                "{got:?}"
            );
            assert!(
                !got.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "unsupported_semantic_form"),
                "{got:?}"
            );
            let sinks = selected(&p, named("payload"), Direction::Sinks);
            assert!(
                sinks
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some("result")),
                "{sinks:?}"
            );
        }
    }
}

#[test]
fn super_created_own_data_accepts_distinct_continuation_stores() {
    for key in [
        "source",
        "flags",
        "global",
        "dotAll",
        "hasIndices",
        "ignoreCase",
        "multiline",
        "sticky",
        "unicode",
        "unicodeSets",
    ] {
        for create in [
            format!(
                "const home = {{ put(value: any) {{ super.{key} = value; }} }}; re.put = home.put; re.put(initial);"
            ),
            format!(
                "class Base {{ constructor() {{ return re; }} }} class Derived extends Base {{ constructor(value: any) {{ super(); super.{key} = value; }} }} const made = new Derived(initial);"
            ),
            format!(
                "const home = {{ put(value: any) {{ super.{key} = value; }} }}; re.put = home.put; export function initialize() {{ re.put(initial); }}"
            ),
        ] {
            let f = fixture(&format!(
                "const initial = {{first: true}}; const payload = {{second: true}}; const re: any = /x/; const before = re.{key}; {create} const late = (value: any) => value; late(re)['{key}'] = payload; const result = re.{key};"
            ));
            let p = f.load();
            // V4p-1, dropped: the continuation store `late(re)[key] =
            // payload` ran before the `super` store gave `re` its own data
            // under the key, which admits it; it does not run again (the
            // own-data cutoff of a store that changes after it ran, adopted
            // assumption 2).
            let got = selected(&p, named("result"), Direction::Sources);
            let payload = selected(&p, named("payload"), Direction::Sources);
            assert!(
                !got.results
                    .iter()
                    .any(|r| r.site == payload.results[0].site),
                "{got:?}"
            );
            let initial = selected(&p, named("initial"), Direction::Sources);
            assert!(
                got.results
                    .iter()
                    .any(|r| r.site == initial.results[0].site),
                "{got:?}"
            );
            assert!(
                got.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code"),
                "{got:?}"
            );
            assert!(
                !got.coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "unsupported_semantic_form"),
                "{got:?}"
            );
        }
    }
}

#[test]
fn read_slots_and_other_receivers_do_not_define_own_data() {
    for extra in [
        "const before = re.source;",
        "const other = /y/; const home = { put(v: any) { super.source = v; } }; other.put = home.put; other.put({});",
    ] {
        let f = fixture(&format!(
            "const payload = {{}}; const re: any = /x/; {extra} re.source = payload; const result = re.source;"
        ));
        let p = f.load();
        let got = selected(&p, named("result"), Direction::Sources);
        assert!(got.results.is_empty(), "{got:?}");
        // V4b: the rejected store is a deferral into which `payload` escapes.
        let sinks = selected(&p, named("payload"), Direction::Sinks);
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"),
            "{sinks:?}"
        );
    }
}

#[test]
fn candidate_own_data_preserves_setter_exposed_continuations() {
    let f = fixture(
        "const first = {tag: 'first'}; const payload = {tag: 'payload'}; const box: any = {}; const proto = { set item(value: any) { box.ready = this; box.seen = value; } }; function C() {} C.prototype = proto; const receiver = new C(); receiver.item = first; box.ready.item = payload; const result = box.seen;",
    );
    let p = f.load();
    let got = has_payload(&p, "result");
    let payload = selected(&p, named("payload"), Direction::Sources);
    assert!(
        got.results.iter().any(|r| r.site == payload.results[0].site
            && r.path.iter().any(|s| s.step == "setter")),
        "{got:?}"
    );
    let sinks = selected(&p, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("result")),
        "{sinks:?}"
    );
}

#[test]
fn function_replacement_special_writes_keep_their_boundary() {
    for key in ["name", "length"] {
        let f = fixture(&format!(
            "const first = {{}}; const payload = {{}}; function target() {{}} class Base {{ constructor() {{ return target; }} }} class Derived extends Base {{ {key} = first; }} new Derived(); target.{key} = payload; const result = target.{key};"
        ));
        let p = f.load();
        let got = selected(&p, named("result"), Direction::Sources);
        assert!(
            got.results.iter().any(|r| r.site.kind == "computed"),
            "{got:?}"
        );
        // V4b: the special write is a deferral at the store, into which the
        // stored value escapes.
        let sinks = selected(&p, named("payload"), Direction::Sinks);
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"
                    && u.message.contains("function name/length")),
            "missing retained function-property write boundary for {key}: {sinks:?}"
        );
    }
}

#[test]
fn a_spread_copies_the_initial_last_index_of_a_regexp_literal() {
    // RegExpAlloc defines the own data property `lastIndex`, which
    // CopyDataProperties copies (it copies own properties; the analysis does
    // not test enumerability). V4p-1's copies follow own properties only, so
    // the allocation's own `lastIndex` must count as one.
    let f = fixture("const copy = { .../x/g };\nconst got = copy.lastIndex;");
    let got = selected(&f.load(), named("got"), Direction::Sources);
    assert_eq!(
        got.outcome,
        typescript_parser::value_flow::Outcome::Complete,
        "{got:?}"
    );
    assert!(
        got.results
            .iter()
            .any(|r| r.site.kind == "computed" && r.site.role.as_deref() == Some("initial_value")),
        "{got:?}"
    );
}

#[test]
fn a_dynamic_store_meets_a_special_write_a_later_read_names() {
    // The dynamic store runs before the read of `flags`, which reaches the
    // RegExp only through a later dynamic import; the store's walk still
    // takes `flags`, a getter-only accessor of `RegExp.prototype`, as it did
    // before V4p-1 (`Solver::complete_walks`).
    let f = support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"esnext","moduleResolution":"bundler"}}"#,
        ),
        ("pattern.ts", "export const re = /x/g;\n"),
        (
            "app.ts",
            "import { re } from \"./pattern\";\nconst target: any = re;\nlet key = \"tag\";\nkey = \"label\";\nconst payload = 1;\ntarget[key] = payload;\nasync function inspect() { const mod = await import(\"./pattern\"); const flags = mod.re.flags; }\ninspect();\n",
        ),
    ]);
    let sinks = selected(&f.load(), named("payload"), Direction::Sinks);
    assert!(
        sinks
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unsupported_semantic_form" && u.location.start.line == 6),
        "{sinks:?}"
    );
}
