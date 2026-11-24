//! Part V runtime key rules: identity transfers through a singleton string key.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

#[test]
fn singleton_alias_key_transfers_the_stored_origin() {
    let fixture = support::module_project(&[(
        "app.ts",
        "function payload() {}\nconst key = \"item\";\nconst alias = key;\nconst box = { item: payload };\nconst result = box[alias];\n",
    )]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        result
            .results
            .iter()
            .any(|r| r.site.kind == "function" && r.site.location.start.line == 1),
        "missing payload transfer: {result:?}"
    );
}

fn functions(
    fixture: &support::Fixture,
    result: &typescript_parser::value_flow::ValueFlowResult,
) -> Vec<String> {
    result
        .results
        .iter()
        .filter(|r| r.site.kind == "function")
        .map(|r| {
            rows::spelled(fixture, &r.site.location)
                .split("function ")
                .nth(1)
                .unwrap_or("descriptor(")
                .split('(')
                .next()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn singleton_property_values_and_numeric_spelling_use_exact_storage() {
    for (key, member, read) in [
        ("\"item\"", "item", "box[keys.name]"),
        ("0x10", "16", "box[keys.name]"),
        ("\"01\"", "\"01\"", "box[keys.name]"),
        ("\"\"", "\"\"", "box[keys.name]"),
        ("\"*\"", "\"*\"", "box[keys.name]"),
        ("\"\\u0069tem\"", "item", "box[keys.name]"),
        ("\"💡\"", "\"💡\"", "box[keys.name]"),
    ] {
        let text = format!(
            "function payload() {{}}\nconst keys = {{name: {key}}};\nconst box = {{{member}: payload}};\nconst result = {read};\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(
            functions(&fixture, &result),
            ["payload"],
            "{text}: {result:?}"
        );
        assert_eq!(
            result.outcome,
            typescript_parser::value_flow::Outcome::Complete,
            "{result:?}"
        );
    }
}

#[test]
fn second_origin_widens_and_later_public_fields_stay_live() {
    let text = "function first() {}\nfunction second() {}\nfunction third() {}\nlet key = \"a\";\nconst box: any = {a:first};\nconst result = box[key];\nkey = \"b\";\nbox.b = second;\nbox.c = third;\nbox.self = box;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(
        functions(&fixture, &result),
        ["first", "second", "third"],
        "{result:?}"
    );
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{result:?}"
    );
}

#[test]
fn unknown_storage_is_not_any_exact_key_and_known_reads_consult_it() {
    let text = "function payload() {}\nfunction star() {}\nfunction empty() {}\nconst box: any = {'*':star, '':empty};\nconst key = true;\nbox[key] = payload;\nconst result = box.item;\nconst starRead = box['*'];\nconst emptyRead = box[''];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for (name, expected) in [
        ("result", vec!["payload"]),
        ("starRead", vec!["payload", "star"]),
        ("emptyRead", vec!["payload", "empty"]),
    ] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(functions(&fixture, &result), expected, "{name}: {result:?}");
        let payload = result
            .results
            .iter()
            .find(|r| r.site.location.start.line == 1)
            .unwrap();
        assert!(
            payload
                .path
                .iter()
                .any(|s| s.step == "unknown_key_store" && s.key.is_none()),
            "{payload:?}"
        );
        assert!(
            payload
                .path
                .iter()
                .any(|s| s.step == "unknown_key_load" && s.key.is_none()),
            "{payload:?}"
        );
    }
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    let unknown = sinks
        .results
        .iter()
        .find(|r| r.site.role.as_deref() == Some("unknown_key"))
        .expect("unknown-key destination");
    assert_eq!(unknown.site.kind, "field");
    assert_eq!(unknown.site.key, None);
    assert_eq!(unknown.site.owner.as_ref().unwrap().kind, "object_literal");
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| r.site.key.as_deref() == Some("*") || r.site.key.as_deref() == Some("")),
        "{sinks:?}"
    );
}

#[test]
fn numeric_keys_on_arrays_share_elements_but_text_names_stay_distinct() {
    let text = "function element() {}\nfunction text() {}\nconst array: any = [];\nconst number = 0x10;\nconst string = '01';\narray[number] = element;\narray[string] = text;\nconst result = array[0];\nconst named = array['01'];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    assert_eq!(
        functions(
            &fixture,
            &selected(&project, named("result"), Direction::Sources)
        ),
        ["element"]
    );
    assert_eq!(
        functions(
            &fixture,
            &selected(&project, named("named"), Direction::Sources)
        ),
        ["text"]
    );
    let sinks = selected(&project, named("element"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.kind == "elements" && r.site.key.is_none()),
        "{sinks:?}"
    );
}

#[test]
fn runtime_method_and_inherited_accessors_keep_actual_receivers() {
    let text = "function payload() {}\nclass Base { get item() { return this.value; } set item(v: any) { this.value = v; } method() { return this.value; } }\nclass Derived extends Base { read() { const key = 'item'; return super[key]; } write(v: any) { const key = 'item'; super[key] = v; } }\nconst box = new Derived();\nbox.write(payload);\nconst key = 'method';\nconst result = box[key]();\nconst inherited = box.read();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["result", "inherited"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            functions(&fixture, &result),
            ["payload"],
            "{name}: {result:?}"
        );
    }
}

#[test]
fn dynamic_getters_and_setters_transfer_without_exposing_descriptor_functions() {
    let text = "function payload() {}\nconst box: any = {get item() { return this.value; }, set item(v: any) { this.value = v; }};\nconst key = true;\nbox[key] = payload;\nconst result = box[key];\nconst exact = box.value;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["result", "exact"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(functions(&fixture, &result), ["payload"], "{result:?}");
    }
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("v")),
        "setter argument missing: {sinks:?}"
    );
}

#[test]
fn dynamic_auto_accessor_reads_use_redirectors_without_exposing_hidden_slots() {
    let text = "function payload() {}\nclass Box { accessor item: any = payload; }\nconst box = new Box();\nconst key = true;\nconst result = box[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(functions(&fixture, &result), ["payload"], "{result:?}");
    assert!(
        result.results[0]
            .path
            .iter()
            .any(|s| s.step == "field_load" && s.key.as_deref() == Some("item")),
        "{result:?}"
    );
    assert!(
        !result.results.iter().any(|r| r.site.kind == "prototype"),
        "{result:?}"
    );
}

#[test]
fn uninitialized_and_object_keys_keep_explicit_boundaries() {
    for key in ["let key: any;", "const key = {};", "const key = /x/;"] {
        let text = format!(
            "function payload() {{}}\n{key}\nconst box = {{item:payload}};\nconst result = box[key];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(
            functions(&fixture, &result),
            ["payload"],
            "{text}: {result:?}"
        );
        // V4b (row 10): an uninitialized key is the dynamic key, whose read
        // keeps its own built-in member unknown, as an object key's does.
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{result:?}"
        );
    }
}

#[test]
fn unrepresentable_literal_aliases_are_dynamic_and_located() {
    for key in ["'\\uD800'", "'\\uDC00'"] {
        let text = format!(
            "function payload() {{}}\nconst key = {key};\nconst box = {{item:payload}};\nconst result = box[key];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(functions(&fixture, &result), ["payload"], "{result:?}");
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unrepresentable_identity"),
            "{result:?}"
        );
    }
}

#[test]
fn declaration_roots_project_unknown_stores_without_execution() {
    for (setup, target, root) in [
        ("const box: any = {item: initial};", "box", "box.item"),
        (
            "class Box { item: any = initial; } const box = new Box();",
            "box",
            "Box.item",
        ),
        (
            "class Box { accessor item: any = initial; } const box = new Box();",
            "box",
            "Box.item",
        ),
    ] {
        let text = format!(
            "function initial() {{}}\nfunction payload() {{}}\n{setup}\nconst key = true;\n{target}[key] = payload;\nconst read = box.item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named(root), Direction::Sources);
        assert_eq!(
            functions(&fixture, &result),
            ["initial", "payload"],
            "{root}: {result:?}"
        );
    }
}

#[test]
fn direct_service_and_library_deliver_unknown_storage_and_witnesses() {
    // The key `true` cannot spell `__proto__` (design row 38), so the store
    // reaches no setter and both answers are complete (exit 0).
    let text = "function payload() {}\nconst key = true;\nconst box: any = {};\nbox[key] = payload;\nconst result = box.item;\n";
    let service = support::service::Service::modules(&[("app.ts", text)]);
    for (name, flag, direction) in [
        ("result", "--sources", Direction::Sources),
        ("payload", "--sinks", Direction::Sinks),
    ] {
        let args = ["--value-flow", "--name", name, flag];
        let output = service.both(&[&args[..], &["--json"]].concat());
        let actual: serde_json::Value =
            serde_json::from_slice(&rows::delivered(&output, 0).stdout).unwrap();
        let expected = serde_json::to_value(
            service
                .fixture
                .load()
                .value_flow(rows::request(named(name), direction, false))
                .unwrap(),
        )
        .unwrap();
        for key in ["outcome", "root", "results", "coverage"] {
            assert_eq!(actual[key], expected[key], "{key}");
        }
        let text = String::from_utf8(rows::delivered(&service.both(&args), 0).stdout).unwrap();
        assert!(text.contains("unknown_key_store"), "{text}");
        if direction == Direction::Sinks {
            assert!(
                text.contains("field unknown_key of object_literal"),
                "{text}"
            );
        }
    }
}

#[test]
fn nonentity_expressions_are_dynamic_without_constant_evaluation() {
    for expression in ["'item' + ''", "('item')", "-1", "true", "1n"] {
        let text = format!(
            "function first() {{}}\nfunction second() {{}}\nconst box = {{item:first, other:second}};\nconst result = box[{expression}];\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(
            functions(&fixture, &result),
            ["first", "second"],
            "{expression}: {result:?}"
        );
    }
}

#[test]
fn dynamic_array_stores_feed_elements_and_exact_special_names_keep_their_owner() {
    for key in ["'__proto__'", "'constructor'", "'length'", "'name'"] {
        let text = format!(
            "function payload() {{}}\nconst key = {key};\nconst box = {{[{key}]:payload}};\nconst result = box[key];\n"
        );
        // Object-literal __proto__ definitions deliberately remain staged.
        if key == "'__proto__'" {
            continue;
        }
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(functions(&fixture, &result), ["payload"], "{result:?}");
    }
    let text = "function payload() {}\nconst array: any = [];\nconst key = true;\narray[key] = payload;\nconst result = array[42];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(functions(&fixture, &result), ["payload"], "{result:?}");
}

#[test]
fn late_keys_receivers_and_prototype_links_keep_operations_live() {
    let text = "function payload() {}\nfunction keyOf() { return 'item'; }\nfunction ctorOf() { return Base; }\nfunction receiver(v: any) { return v; }\nfunction read(box: any, key: any) { const found = box[key]; return found; }\nfunction Base() {}\nBase.prototype.item = payload;\nconst ctor = ctorOf();\nconst box = new ctor();\nconst key = keyOf();\nconst result = read(receiver(box), key);\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(functions(&fixture, &result), ["payload"], "{result:?}");
}

#[test]
fn widening_keeps_pending_auto_accessor_backing_accesses_valid() {
    let text = "function payload() {}\nfunction base() { return Base; }\nfunction other() { return 'other'; }\nclass Base { constructor() { return Derived.prototype; } }\nclass Derived extends base() { accessor item = payload; }\nnew Derived();\nlet key = 'item';\nconst result = Derived.prototype[key];\nkey = other();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        functions(&fixture, &result).contains(&"payload".to_owned()),
        "{result:?}"
    );
}

#[test]
fn backing_on_a_replacement_without_its_descriptor_is_not_public_data() {
    let text = "function payload() {}\nconst replacement = {};\nclass Base { constructor() { return replacement; } }\nclass Derived extends Base { accessor item = payload; }\nconst box = new Derived();\nconst key = true;\nconst result = replacement[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        functions(&fixture, &result).is_empty(),
        "hidden backing leaked as public data: {result:?}"
    );
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code"),
        "{result:?}"
    );
}

#[test]
fn external_and_deferred_dynamic_stores_keep_effects_and_callback_escapes() {
    // Either receiver: the callback escapes at the store on line 5.
    for (receiver, reason, line) in [
        ("([] as any).__proto__", "external_code", 5),
        ("'primitive'", "unsupported_semantic_form", 5),
    ] {
        let text = format!(
            "declare const external: any;\nfunction callback(input: any) {{ const received = input; }}\nconst key = true;\nconst box: any = {receiver};\nbox[key] = callback;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        let result = selected(&project, named("received"), Direction::Sources);
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == reason && u.location.start.line == line),
            "{result:?}"
        );
        let sinks = selected(&project, named("callback"), Direction::Sinks);
        assert!(
            sinks
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == reason && u.location.start.line == line),
            "{sinks:?}"
        );
    }
}

#[test]
fn static_super_and_exact_special_keys_use_shared_property_rules() {
    let text = "function payload() {}\nclass Base { static value = payload; static get item() { return this.value; } }\nclass Derived extends Base { static read() { const key = 'item'; return super[key]; } ['__proto__'] = payload; }\nconst result = Derived.read();\nconst box = new Derived();\nconst key = '__proto__';\nconst special = box[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    for name in ["result", "special"] {
        let result = selected(&project, named(name), Direction::Sources);
        assert_eq!(
            functions(&fixture, &result),
            ["payload"],
            "{name}: {result:?}"
        );
    }
}

#[test]
fn dynamic_reads_include_language_created_public_values() {
    for setup in ["const box = [];", "function box() {}", "class box {}"] {
        let text = format!("{setup}\nconst key = true;\nconst result = box[key];\n");
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert_eq!(
            result
                .results
                .iter()
                .filter(|r| r.site.kind == "computed" && r.site.location.start.line == 3)
                .count(),
            1,
            "one computed origin per producing read site: {result:?}"
        );
    }
}

#[test]
fn distinct_literal_origins_with_the_same_spelling_still_widen() {
    let text = "function first() {}\nfunction second() {}\nfunction later() { return 'item'; }\nlet key = 'item';\nconst box = {item:first, other:second};\nconst result = box[key];\nkey = later();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert_eq!(functions(&fixture, &result), ["first", "second"]);
    assert!(
        result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "external_code" && u.location.start.line == 6),
        "{result:?}"
    );
}

#[test]
fn an_uninitialized_receiver_throws_and_adds_no_unknown() {
    // V4b (row 10): an empty receiver is implicit undefined, and the read
    // throws a runtime TypeError, as for a nullish base (row 9).
    let text = "let box: any;\nconst key = 'item';\nconst result = box[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(result.results.is_empty(), "{result:?}");
    assert_eq!(
        result.outcome,
        typescript_parser::value_flow::Outcome::Complete,
        "{result:?}"
    );
}

#[test]
fn function_object_key_stores_retain_exact_owner_and_witness() {
    let text = "function payload() {}\nfunction box() {}\nconst key = 'item';\nbox[key] = payload;\nconst result = box.item;\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let project = fixture.load();
    let result = selected(&project, named("result"), Direction::Sources);
    assert_eq!(functions(&fixture, &result), ["payload"]);
    assert_eq!(
        result.outcome,
        typescript_parser::value_flow::Outcome::Complete
    );
    let sinks = selected(&project, named("payload"), Direction::Sinks);
    assert!(
        sinks.results.iter().any(|r| {
            r.site.key.as_deref() == Some("item")
                && r.site.owner.as_ref().is_some_and(|o| o.kind == "function")
                && r.path
                    .iter()
                    .any(|s| s.step == "field_store" && s.key.as_deref() == Some("item"))
        }),
        "{sinks:?}"
    );
}

#[test]
fn later_definitions_replace_language_created_properties_on_actual_receivers() {
    for key in ["'name'", "true"] {
        let text = format!(
            "function payload() {{}}\nclass Replacement {{}}\nclass Base {{ constructor() {{ return Replacement; }} }}\nclass Derived extends Base {{ name = payload; }}\nconst key = {key};\nconst result = Replacement[key];\nconst exact = Replacement.name;\nnew Derived();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for name in ["result", "exact"] {
            let result = selected(&project, named(name), Direction::Sources);
            assert!(
                functions(&fixture, &result).contains(&"payload".to_owned()),
                "{key} {name}: {result:?}"
            );
        }
    }
}

#[test]
fn an_uninitialized_super_lookup_base_throws_and_adds_no_unknown() {
    // V4b (row 10): an empty super lookup base throws, as an empty receiver.
    let text = "let Base: any;\nclass Derived extends Base { static read() { const key = 'item'; return super[key]; } }\nconst result = Derived.read();\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        !result
            .coverage
            .unknowns
            .iter()
            .any(|u| u.reason == "unsupported_semantic_form"),
        "{result:?}"
    );
}

#[test]
fn dynamic_prototype_replacements_reach_construction_and_heritage() {
    for store in [
        "Base[(\"prototype\")] = replacement;",
        "function install(target: any, value: any) { target[(\"prototype\")] = value; } install(Base, replacement);",
    ] {
        let text = format!(
            "function payload() {{}}\nfunction Base() {{}}\nconst replacement = {{ item: payload }};\n{store}\nconst prototypeRead = Base.prototype;\nconst direct = Base.prototype.item;\nconst constructed = new Base().item;\nclass Derived extends Base {{ read() {{ return super.item; }} }}\nconst inherited = new Derived().item;\nconst viaSuper = new Derived().read();\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let project = fixture.load();
        for name in ["direct", "constructed", "inherited", "viaSuper"] {
            let result = selected(&project, named(name), Direction::Sources);
            assert_eq!(
                functions(&fixture, &result),
                ["payload"],
                "{name}: {result:?}"
            );
            assert!(
                result.results[0]
                    .path
                    .iter()
                    .any(|s| s.step == "field_load" && s.key.as_deref() == Some("item")),
                "{result:?}"
            );
            let sinks = selected(&project, named("payload"), Direction::Sinks);
            assert!(
                sinks
                    .results
                    .iter()
                    .any(|r| r.site.name.as_deref() == Some(name)),
                "missing {name} destination: {sinks:?}"
            );
        }
        let prototypes = selected(&project, named("prototypeRead"), Direction::Sources);
        let replacement = prototypes
            .results
            .iter()
            .find(|r| r.site.kind == "object_literal")
            .expect("replacement prototype");
        assert_eq!(replacement.site.location.start.line, 3);
        assert!(
            replacement
                .path
                .iter()
                .any(|s| s.step == "unknown_key_load" && s.key.is_none()),
            "{replacement:?}"
        );
        let sinks = selected(&project, named("replacement"), Direction::Sinks);
        let unknown = sinks
            .results
            .iter()
            .find(|r| r.site.role.as_deref() == Some("unknown_key"))
            .expect("unknown prototype store");
        assert_eq!(unknown.site.key, None);
        assert_eq!(unknown.site.owner.as_ref().unwrap().kind, "function");
        assert_eq!(unknown.site.owner.as_ref().unwrap().location.start.line, 2);
        assert!(
            unknown
                .path
                .iter()
                .any(|s| s.step == "unknown_key_store" && s.key.is_none()),
            "{unknown:?}"
        );
    }
}

#[test]
fn dynamic_primitive_prototypes_remain_filtered_and_invalid_heritage_is_explicit() {
    for value in ["null", "1", "'bad'"] {
        let text = format!(
            "function Base() {{}}\nfunction later() {{ return {value}; }}\nBase[(\"prototype\")] = later();\nclass Derived extends Base {{}}\nconst result = new Derived().item;\n"
        );
        let fixture = support::module_project(&[("app.ts", &text)]);
        let result = selected(&fixture.load(), named("result"), Direction::Sources);
        assert!(
            result.results.is_empty(),
            "primitive became a prototype value: {result:?}"
        );
        // V4b (row 31): the invalid prototype is a deferral that `Derived`'s
        // prototype links receive. The read's lookup visits it as an unknown
        // candidate, which R8a reports at the read, under its reason.
        assert!(
            result
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "unsupported_semantic_form"
                    && (u.message.contains("heritage requires") && u.location.start.line == 4
                        || u.message
                            .contains("property lookup may reach external code")
                            && u.location.start.line == 5)),
            "missing invalid prototype boundary: {result:?}"
        );
    }
}

#[test]
fn a_dynamic_read_whose_key_cannot_spell_proto_skips_an_own_proto_field() {
    // `{ __proto__ }` shorthand defines an own data field `__proto__`; the
    // key takes only "left" and "right", so the read does not reach it.
    let text = "const __proto__ = { hidden: true };\nconst bag: Record<string, unknown> = { __proto__, left: 1, right: 2 };\nlet key = \"left\";\nkey = \"right\";\nconst result = bag[key];\n";
    let fixture = support::module_project(&[("app.ts", text)]);
    let result = selected(&fixture.load(), named("result"), Direction::Sources);
    assert!(
        !result
            .results
            .iter()
            .any(|r| r.site.kind == "object_literal"),
        "{result:?}"
    );
}
