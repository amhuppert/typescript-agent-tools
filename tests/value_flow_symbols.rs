//! Well-known runtime symbol identities and public keys.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

#[test]
fn intrinsic_symbol_origin_and_key_transfer() {
    let fixture = support::module_project(&[
        ("tsconfig.json", r#"{"compilerOptions":{"lib":["esnext"]}}"#),
        (
            "app.ts",
            "function payload() {}\nconst key = Symbol.iterator;\nconst box = {[key]: payload};\nconst result = box[Symbol.iterator];\n",
        ),
    ]);
    let project = fixture.load();
    let answer = selected(&project, named("key"), Direction::Sources);
    assert!(
        answer.results.iter().any(|r| r.site.kind == "symbol"),
        "missing well-known symbol origin: {answer:?}"
    );
    let answer = selected(&project, named("result"), Direction::Sources);
    assert!(
        answer.results.iter().any(|r| r.site.kind == "function"),
        "missing symbol-key payload: {answer:?}"
    );
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
}

const LIB: &str = r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022"}}"#;
fn fixture(text: &str) -> support::Fixture {
    support::module_project(&[("tsconfig.json", LIB), ("app.ts", text)])
}
fn payloads(answer: &typescript_parser::value_flow::ValueFlowResult) -> Vec<usize> {
    answer
        .results
        .iter()
        .filter(|r| r.site.kind == "function")
        .map(|r| r.site.location.start.line)
        .collect()
}

#[test]
fn repeated_cross_file_reads_and_aliases_share_one_primitive_identity() {
    let fixture = support::module_project(&[
        ("tsconfig.json", LIB),
        ("other.ts", "export const shared = Symbol.iterator;"),
        (
            "app.ts",
            "import {shared} from './other';\nlet key = shared; key = Symbol.iterator;\nconst result = key;\nfunction payload() {}\nconst box = {[key]: payload}; const read = box[Symbol.iterator];",
        ),
    ]);
    let project = fixture.load();
    let answer = selected(&project, named("result"), Direction::Sources);
    assert_eq!(answer.results.len(), 1, "{answer:?}");
    let symbol = &answer.results[0].site;
    assert_eq!(symbol.kind, "symbol");
    assert_eq!(symbol.name.as_deref(), Some("Symbol.iterator"));
    assert!(
        symbol.location.file.contains("lib.es2015.symbol"),
        "{symbol:?}"
    );
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    let read = selected(&project, named("read"), Direction::Sources);
    assert_eq!(payloads(&read), [4]);
    assert!(read.coverage.unknowns.is_empty(), "{read:?}");
}

#[test]
fn lexical_library_provenance_excludes_shadows_ambient_values_and_constructor_aliases() {
    for (config, text) in [
        (
            support::CONFIG,
            "declare const Symbol: {iterator: symbol}; const result = Symbol.iterator;",
        ),
        (support::CONFIG, "const result = Symbol.iterator;"),
        (
            r#"{"compilerOptions":{"lib":[]}}"#,
            "const result = Symbol.iterator;",
        ),
        (
            r#"{"compilerOptions":{"lib":["es5"]}}"#,
            "const result = Symbol.iterator;",
        ),
        (
            LIB,
            "export {}; const Symbol = {iterator: 'local'}; const result = Symbol.iterator;",
        ),
        (
            LIB,
            "function f(Symbol: any) { const result = Symbol.iterator; } f({iterator: 'local'});",
        ),
        (
            LIB,
            "const constructorAlias = Symbol; const result = constructorAlias.iterator;",
        ),
        (
            LIB,
            "const object = {iterator: 'local'}; const result = object.iterator;",
        ),
        (LIB, "const result = Symbol.metadata;"),
        (LIB, "const result = Symbol();"),
        (LIB, "const result = Symbol.for('x');"),
    ] {
        let fixture = support::module_project(&[("tsconfig.json", config), ("app.ts", text)]);
        let answer = selected(&fixture.load(), named("result"), Direction::Sources);
        assert!(
            !answer.results.iter().any(|r| r.site.kind == "symbol"),
            "{text}: {answer:?}"
        );
        if text.contains("Symbol()") || text.contains("Symbol.for") || text.contains("metadata") {
            assert!(
                answer
                    .coverage
                    .unknowns
                    .iter()
                    .any(|u| u.reason == "external_code"),
                "{answer:?}"
            );
        }
    }
    let fixture = support::module_project(&[
        ("tsconfig.json", LIB),
        ("other.ts", "export const Symbol = {iterator: 'module'};"),
        (
            "app.ts",
            "import {Symbol} from './other'; const result = Symbol.iterator;",
        ),
    ]);
    assert!(
        !selected(&fixture.load(), named("result"), Direction::Sources)
            .results
            .iter()
            .any(|r| r.site.kind == "symbol")
    );
}

#[test]
fn symbol_keys_never_alias_text_or_other_symbols_and_witnesses_keep_identity() {
    let text = "function payload() {}\nfunction other() {}\nconst box = {[Symbol.iterator]: payload, [Symbol.match]: other, 'Symbol.iterator': other, '[Symbol.iterator]': other, '': other, unknown_key: other};\nconst result = box[Symbol.iterator];\n";
    let fixture = fixture(text);
    let project = fixture.load();
    let answer = selected(&project, named("result"), Direction::Sources);
    assert_eq!(payloads(&answer), [1]);
    assert!(
        answer.results[0]
            .path
            .iter()
            .any(|s| s.key.as_deref() == Some("Symbol.iterator")
                && s.key_kind.as_deref() == Some("symbol")),
        "{answer:?}"
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.kind == "field" && r.site.key_kind.as_deref() == Some("symbol")),
        "{sinks:?}"
    );
    for (context, kind) in [
        ("[Symbol.iterator]:", Some("symbol")),
        ("'Symbol.iterator':", None),
    ] {
        let root = selected(
            &project,
            rows::at(
                &fixture,
                "app.ts",
                text,
                context,
                if kind.is_some() { "[" } else { "'" },
            ),
            Direction::Sources,
        );
        assert_eq!(root.root.key.as_deref(), Some("Symbol.iterator"));
        assert_eq!(root.root.key_kind.as_deref(), kind);
        let wire = serde_json::to_value(&root).unwrap();
        assert_eq!(
            serde_json::from_value::<typescript_parser::value_flow::ValueFlowResult>(wire.clone())
                .unwrap(),
            root
        );
        assert_eq!(wire["root"].get("key_kind").is_some(), kind.is_some());
    }
    let interior = selected(
        &project,
        rows::at(&fixture, "app.ts", text, "[Symbol.iterator]:", "iterator"),
        Direction::Sources,
    );
    assert_eq!(interior.results[0].site.kind, "symbol");
}

#[test]
fn symbol_definitions_share_receivers_fields_descriptors_and_backing() {
    for (setup, read) in [
        ("const box = {[key]: payload};", "box[key]"),
        (
            "const box = {[key]() {return this.value;}, value: payload};",
            "box[key]()",
        ),
        (
            "const box = {get [key]() {return this.value;}, value: payload};",
            "box[key]",
        ),
        (
            "const box = {set [key](v: any) {this.value = v;}}; box[key] = payload;",
            "box.value",
        ),
        (
            "class Box {[key] = payload;} const box = new Box();",
            "box[key]",
        ),
        ("class Box {static [key] = payload;}", "Box[key]"),
        (
            "class Box {accessor [key] = payload;} const box = new Box();",
            "box[key]",
        ),
        ("class Box {static accessor [key] = payload;}", "Box[key]"),
        (
            "class Base {[key]() {return this.value;}} class Box extends Base {value = payload;} const box = new Box();",
            "box[key]()",
        ),
        (
            "class Base {get [key]() {return this.value;}} class Box extends Base {value = payload; read() {return super[key];}} const box = new Box();",
            "box.read()",
        ),
        (
            "const replacement = {}; class Base {constructor() {return replacement;}} class Box extends Base {[key] = payload;} new Box();",
            "replacement[key]",
        ),
        ("const box = []; box[key] = payload;", "box[key]"),
    ] {
        let text = format!(
            "function payload() {{}}\nconst key = Symbol.match;\n{setup}\nconst result = {read};"
        );
        let answer = selected(&fixture(&text).load(), named("result"), Direction::Sources);
        assert_eq!(payloads(&answer), [1], "{text}: {answer:?}");
        assert!(answer.coverage.unknowns.is_empty(), "{text}: {answer:?}");
    }
}

#[test]
fn mixed_late_keys_receivers_and_unknown_stores_retain_symbol_payloads() {
    for text in [
        "let key = Symbol.match; key = Symbol.iterator; const box = {[key]: payload}; const result = box[Symbol.match];",
        "let key = Symbol.match; key = 'text'; const box = {[key]: payload}; const result = box[Symbol.match];",
        "const key = keyOf(); function keyOf() {return Symbol.match;} const box = {[key]: payload}; const result = box[Symbol.match];",
        "const key = keyOf(); function keyOf() {return Symbol.match;} const box = {get [key]() {return payload;}}; const result = box[Symbol.match];",
        "let key = Symbol.match; key = Symbol.iterator; class Box {accessor [key] = payload;} const box = new Box(); const result = box[Symbol.match];",
        "const box = {}; const result = box[Symbol.match]; box[Symbol.match] = payload;",
        "const box = {}; const result = box[Symbol.match]; const key = true; box[key] = payload;",
        "const box = {[Symbol.match]: payload}; const key = true; const result = box[key];",
        "const box = {get [Symbol.match]() {return payload;}}; const key = true; const result = box[key];",
        "const box = make(); function make() {return {[Symbol.match]: payload};} const result = box[Symbol.match];",
        "let box; const result = box[Symbol.match]; class Box {accessor [Symbol.match] = payload;} box = new Box();",
    ] {
        let text = format!("function payload() {{}}\n{text}");
        let answer = selected(&fixture(&text).load(), named("result"), Direction::Sources);
        // V4p-1, dropped: a getter whose computed key is resolved while
        // solving, after the read visited its owner (removed under the
        // charter's removal rule, `docs/flow-design.md`, Part V).
        let expected: &[usize] = if text.contains("get [key]") {
            &[]
        } else {
            &[1]
        };
        assert_eq!(payloads(&answer), expected, "{text}: {answer:?}");
    }
}

#[test]
fn explicit_builtin_symbol_members_remain_external_and_symbols_are_primitive() {
    for expression in [
        "[][Symbol.iterator]()",
        "[][Symbol.unscopables]",
        "(function f() {})[Symbol.hasInstance]({})",
    ] {
        let text = format!("const result = {expression};");
        let answer = selected(&fixture(&text).load(), named("result"), Direction::Sources);
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{expression}: {answer:?}"
        );
    }
    let answer = selected(
        &fixture("const result = Symbol.iterator.description;").load(),
        named("result"),
        Direction::Sources,
    );
    assert!(
        answer
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{answer:?}"
    );
    let answer = selected(
        &fixture("function C() {return Symbol.iterator;} const result = new C();").load(),
        named("result"),
        Direction::Sources,
    );
    assert!(
        answer.results.iter().any(|r| r.site.kind == "instance"),
        "{answer:?}"
    );
    assert!(
        !answer.results.iter().any(|r| r.site.kind == "symbol"),
        "{answer:?}"
    );
}

#[test]
fn library_direct_service_and_json_roundtrip_preserve_symbol_keys() {
    let service = support::service::Service::modules(&[
        ("tsconfig.json", LIB),
        (
            "app.ts",
            "function payload() {} const box = {[Symbol.match]: payload, 'Symbol.match': payload}; const result = box[Symbol.match];",
        ),
    ]);
    let project = service.fixture.load();
    for (name, direction, flag) in [
        ("result", Direction::Sources, "--sources"),
        ("payload", Direction::Sinks, "--sinks"),
    ] {
        let answer = selected(&project, named(name), direction);
        let output = service.both(&["--value-flow", "--name", name, flag, "--json"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let library = serde_json::to_value(answer).unwrap();
        for key in ["root", "results", "coverage", "outcome"] {
            assert_eq!(json[key], library[key]);
        }
        let output = service.both(&["--value-flow", "--name", name, flag]);
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("[Symbol.match]"), "{text}");
        if name == "payload" {
            assert!(text.contains("\"Symbol.match\""), "{text}");
        }
    }
}

#[test]
fn closed_standard_inventory_has_distinct_origins_without_effects() {
    // ECMA-262 2026 table, independent of the host Node's symbol inventory.
    let names = [
        "asyncDispose",
        "asyncIterator",
        "dispose",
        "hasInstance",
        "isConcatSpreadable",
        "iterator",
        "match",
        "matchAll",
        "replace",
        "search",
        "species",
        "split",
        "toPrimitive",
        "toStringTag",
        "unscopables",
    ];
    let text = format!(
        "let result = Symbol.{};\n{}",
        names[0],
        names[1..]
            .iter()
            .map(|name| format!("result = Symbol.{name};\n"))
            .collect::<String>()
    );
    let answer = selected(&fixture(&text).load(), named("result"), Direction::Sources);
    let actual: Vec<_> = answer
        .results
        .iter()
        .map(|r| {
            assert_eq!(r.site.kind, "symbol");
            r.site.name.clone().unwrap()
        })
        .collect();
    assert_eq!(actual, names.map(|name| format!("Symbol.{name}")));
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    for config in [
        r#"{"compilerOptions":{"lib":["es2015.symbol"]}}"#,
        support::CONFIG,
    ] {
        let fixture = support::module_project(&[
            ("tsconfig.json", config),
            ("app.ts", "const result = Symbol.iterator;"),
        ]);
        let answer = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(
            answer.results.iter().any(|r| r.site.kind == "symbol"),
            !config.contains("noLib"),
            "{answer:?}"
        );
    }
}

#[test]
fn symbol_declaration_roots_do_not_initialize_or_invoke_and_returns_stays_callable() {
    use typescript_parser::value_flow::ValueFlowAnswer;
    let text = "function payload() {}\nclass Unused { [Symbol.match] = payload; }\nconst box = { [Symbol.iterator]() {return payload;}, get [Symbol.match]() {return payload;}};";
    let fixture = fixture(text);
    let project = fixture.load();
    let unused = selected(
        &project,
        rows::at(&fixture, "app.ts", text, "[Symbol.match] =", "["),
        Direction::Sources,
    );
    assert!(unused.results.is_empty(), "{unused:?}");
    assert!(unused.coverage.unknowns.is_empty(), "{unused:?}");
    for context in ["[Symbol.iterator]()", "[Symbol.match]()"] {
        let query = rows::at(&fixture, "app.ts", text, context, "[");
        let root = selected(&project, query.clone(), Direction::Sources);
        assert_eq!(root.root.key_kind.as_deref(), Some("symbol"));
        let ValueFlowAnswer::Selected(answer) = project
            .value_flow(rows::request(query, Direction::Sources, true))
            .unwrap()
        else {
            panic!("callable root")
        };
        assert_eq!(payloads(&answer), [1], "{answer:?}");
    }
}

#[test]
fn literal_element_reads_of_the_intrinsic_use_the_existing_key_spelling_owner() {
    for read in ["Symbol[\"iterator\"]", "Symbol[`iterator`]"] {
        let answer = selected(
            &fixture(&format!("const result = {read};")).load(),
            named("result"),
            Direction::Sources,
        );
        assert!(
            answer
                .results
                .iter()
                .any(|r| r.site.kind == "symbol"
                    && r.site.name.as_deref() == Some("Symbol.iterator")),
            "{read}: {answer:?}"
        );
        assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
    }
}

#[test]
fn array_symbol_storage_is_named_and_replacement_objects_do_not_gain_prototype_accessors() {
    let text = "function payload() {}\nfunction element() {}\nconst box = [element]; box[Symbol.match] = payload; const result = box[0];";
    let fixture = fixture(text);
    let project = fixture.load();
    assert_eq!(
        payloads(&selected(&project, named("result"), Direction::Sources)),
        [2]
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks.results.iter().any(|r| r.site.kind == "field"
            && r.site.key_kind.as_deref() == Some("symbol")
            && r.site
                .owner
                .as_ref()
                .is_some_and(|o| o.kind == "array_literal")),
        "{sinks:?}"
    );
    assert!(
        !sinks.results.iter().any(|r| r.site.kind == "elements"),
        "{sinks:?}"
    );
    let text = "function payload() {} const replacement = {}; class Base {constructor() {return replacement;}} class Box extends Base {accessor [Symbol.match] = payload;} new Box(); const result = replacement[Symbol.match];";
    let fixture = support::module_project(&[("tsconfig.json", LIB), ("app.ts", text)]);
    let answer = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(answer.results.is_empty(), "{answer:?}");
    assert!(answer.coverage.unknowns.is_empty(), "{answer:?}");
}

#[test]
fn authored_runtime_fixture_payloads_have_no_unexplained_effects() {
    let fixture = support::Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/value-flow/symbols"),
    );
    let project = fixture.load();
    for name in [
        "data",
        "text",
        "method",
        "getter",
        "inherited",
        "staticField",
        "automatic",
        "unknownStore",
    ] {
        let answer = selected(&project, named(name), Direction::Sources);
        assert!(answer.coverage.unknowns.is_empty(), "{name}: {answer:?}");
        assert_eq!(
            answer
                .results
                .iter()
                .filter(|r| r.site.kind == "object_literal")
                .count(),
            1,
            "{name}: {answer:?}"
        );
    }
}

#[test]
fn replacement_library_module_export_is_not_the_global_intrinsic() {
    let fixture = support::module_project(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"libReplacement":true,"lib":["es5","dom"]},"files":["app.ts"]}"#,
        ),
        (
            "node_modules/@typescript/lib-dom/package.json",
            r#"{"types":"index.d.ts"}"#,
        ),
        (
            "node_modules/@typescript/lib-dom/index.d.ts",
            "declare module \"fake\" { export const Symbol: { iterator: string }; }",
        ),
        (
            "app.ts",
            "import {Symbol} from 'fake'; const result = Symbol.iterator;",
        ),
    ]);
    let answer = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        !answer.results.iter().any(|r| r.site.kind == "symbol"),
        "{answer:?}"
    );
    assert!(!answer.coverage.unknowns.is_empty(), "{answer:?}");
}

#[test]
fn intrinsic_receiver_remains_a_selectable_external_value() {
    let text = "const key = Symbol.iterator;";
    let fixture = fixture(text);
    let project = fixture.load();
    let receiver = selected(
        &project,
        rows::at(&fixture, "app.ts", text, "Symbol.iterator", "Symbol"),
        Direction::Sources,
    );
    assert!(!receiver.coverage.unknowns.is_empty(), "{receiver:?}");
    let key = selected(&project, named("key"), Direction::Sources);
    assert_eq!(key.results.len(), 1, "{key:?}");
    assert_eq!(key.results[0].site.kind, "symbol");
    assert!(key.coverage.unknowns.is_empty(), "{key:?}");
}

#[test]
fn configured_library_global_scope_is_distinct_from_nested_scopes() {
    for (library, source, admitted) in [
        (
            "declare var Symbol: {iterator: symbol};",
            "const result = Symbol.iterator;",
            true,
        ),
        (
            "export {}; declare global { var Symbol: {iterator: symbol}; }",
            "const result = Symbol.iterator;",
            true,
        ),
        (
            "declare namespace Other { const Symbol: {iterator: symbol}; }",
            "import Symbol = Other.Symbol; const result = Symbol.iterator;",
            false,
        ),
        (
            "declare var Symbol: {iterator: symbol}; declare module \"fake\" { export const Symbol: {iterator: string}; }",
            "import {Symbol} from 'fake'; const result = Symbol.iterator;",
            false,
        ),
    ] {
        let fixture = support::module_project(&[
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"libReplacement":true,"lib":["es5","dom"]},"files":["app.ts"]}"#,
            ),
            (
                "node_modules/@typescript/lib-dom/package.json",
                r#"{"types":"index.d.ts"}"#,
            ),
            ("node_modules/@typescript/lib-dom/index.d.ts", library),
            ("app.ts", source),
        ]);
        let answer = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(
            answer.results.iter().any(|r| r.site.kind == "symbol"),
            admitted,
            "{library}: {answer:?}"
        );
        assert_eq!(
            answer.coverage.unknowns.is_empty(),
            admitted,
            "{library}: {answer:?}"
        );
    }
}
