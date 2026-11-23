//! ArraySetLength uses ordinary property admission and shared ToPrimitive calls.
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
fn functions(answer: &typescript_parser::value_flow::ValueFlowResult) -> Vec<usize> {
    answer
        .results
        .iter()
        .filter(|r| r.site.kind == "function")
        .map(|r| r.site.location.start.line)
        .collect()
}
#[test]
fn admitted_length_writes_transfer_hook_payload_in_both_directions() {
    for store in [
        "arr.length = operand",
        "arr['length'] = operand",
        "arr[key] = operand",
        "arr[unknown] = operand",
        "arr.length ||= operand",
        "arr.length &&= operand",
        "arr.length ??= operand",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst operand: any = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\nconst arr: any = [];\nconst key = 'length';\nlet unknown = true ? 'length' : 'other';\nconst result = {store};\nconst lengthRead = arr.length;\n"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(functions(&got), [1], "{store}: {got:?}");
        let sinks = selected(&p, named("payload"), Direction::Sinks);
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some("got")),
            "{store}: {sinks:?}"
        );
        let read = selected(&p, named("lengthRead"), Direction::Sources);
        assert!(
            read.results.iter().all(|r| r.site.kind == "computed"),
            "{store}: {read:?}"
        );
        let result = selected(&p, named("result"), Direction::Sources);
        assert!(
            result
                .results
                .iter()
                .any(|r| r.site.kind == "object_literal" && r.site.location.start.line == 3),
            "{store}: {result:?}"
        );
    }
}
#[test]
fn plain_length_fields_and_primitive_operands_do_not_enter_hooks() {
    for receiver in ["{}", "[]"] {
        let value = if receiver == "{}" { "operand" } else { "0" };
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst operand = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\nconst arr: any = {receiver};\narr.length = {value};\n"
        ));
        let got = selected(&f.load(), named("got"), Direction::Sources);
        assert!(functions(&got).is_empty(), "{got:?}");
    }
}

#[test]
fn all_conversion_hooks_use_the_operand_receiver_and_computed_hint() {
    let f = fixture(
        "function payload() {}\nfunction wrong() {}\nlet primitive, numeric, string, hint;\nconst operand = {payload, [Symbol.toPrimitive](h) { primitive = this.payload; hint = h; return 0; }, valueOf() { numeric = this.payload; return 0; }, toString() { string = this.payload; return '0'; }};\nconst arr: any = [];\narr.payload = wrong;\narr.length = operand;\n",
    );
    let p = f.load();
    for name in ["primitive", "numeric", "string"] {
        let answer = selected(&p, named(name), Direction::Sources);
        assert_eq!(functions(&answer), [1], "{name}: {answer:?}");
        assert!(
            answer
                .coverage
                .unknowns
                .iter()
                .any(|u| u.reason == "external_code"),
            "{answer:?}"
        );
    }
    let hint = selected(&p, named("hint"), Direction::Sources);
    assert_eq!(hint.results.len(), 1, "{hint:?}");
    assert_eq!(hint.results[0].site.kind, "computed", "{hint:?}");
}

#[test]
fn late_receivers_operands_keys_and_hook_candidates_replay() {
    for setup in [
        "function write(a, v, k) { a[k] = v; } write(arr, operand, 'length');",
        "function write(a) { a.length = box.value; } write(arr); box.value = operand;",
        "function hook() { got = this.payload; return 0; } arr.length = operand; operand.valueOf = hook;",
        "function write(a, v, k) { a[k] = v; } write({}, operand, 'other'); write(arr, operand, 'length');",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst arr: any = [];\nconst box: any = {{}};\nconst operand: any = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\n{setup}\n"
        ));
        let answer = selected(&f.load(), named("got"), Direction::Sources);
        assert_eq!(functions(&answer), [1], "{setup}: {answer:?}");
    }
}

#[test]
fn super_data_stores_use_actual_receiver_not_lookup_owner() {
    for body in [
        "const home = { put(v) { super.length = v; } }; arr.put = home.put; arr.put(operand);",
        "const home = { put(v, k) { super[k] = v; } }; arr.put = home.put; arr.put(operand, true ? 'length' : 'other');",
        "class Base { constructor() { return arr; } } class Child extends Base { constructor(v) { super(); super.length = v; } } new Child(operand);",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst operand = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\nconst arr: any = [];\n{body}\n"
        ));
        let got = selected(&f.load(), named("got"), Direction::Sources);
        assert_eq!(functions(&got), [1], "{body}: {got:?}");
    }
    // An array on the lookup chain does not turn the actual plain object into
    // an array. Its inherited data length creates an ordinary own field.
    let f = fixture(
        "function payload() {}\nlet got;\nconst operand = {payload, valueOf() { got = this.payload; return 0; }};\nfunction C() {} C.prototype = []; const obj = new C(); obj.length = operand; const read = obj.length;\n",
    );
    let p = f.load();
    assert!(functions(&selected(&p, named("got"), Direction::Sources)).is_empty());
    assert!(
        selected(&p, named("read"), Direction::Sources)
            .results
            .iter()
            .any(|r| r.site.kind == "object_literal" && r.site.location.start.line == 3)
    );
}

#[test]
fn compound_and_update_writeback_never_reconvert_raw_operands_or_hook_results() {
    for op in [
        "arr.length += operand",
        "arr.length -= operand",
        "arr.length *= operand",
        "++arr.length",
        "arr.length++",
        "--arr.length",
        "arr.length--",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst operand = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\nconst arr: any = [payload];\nconst result = {op};\nconst read = arr.length;\nconst element = arr[0];\n"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(
            functions(&got),
            if op.contains("operand") {
                vec![1]
            } else {
                vec![]
            },
            "{op}: {got:?}"
        );
        for name in ["result", "read"] {
            let answer = selected(&p, named(name), Direction::Sources);
            assert_eq!(answer.results.len(), 1, "{op} {name}: {answer:?}");
            assert_eq!(
                answer.results[0].site.kind, "computed",
                "{op} {name}: {answer:?}"
            );
        }
        assert_eq!(
            functions(&selected(&p, named("element"), Direction::Sources)),
            [1]
        );
    }
    let f = fixture(
        "function payload() {}\nconst arr = [payload]; arr.length = 0; const element = arr[0]; const read = arr.length;",
    );
    let p = f.load();
    assert_eq!(
        functions(&selected(&p, named("element"), Direction::Sources)),
        [1]
    );
    assert_eq!(
        selected(&p, named("read"), Direction::Sources).results[0]
            .site
            .kind,
        "computed"
    );
}

#[test]
fn replacement_field_definition_converts_before_retained_descriptor_failure() {
    for field in [
        "length = operand",
        "['length'] = operand",
        "[key] = operand",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst operand = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\nconst arr: any = []; const key = true ? 'length' : 'other';\nclass Base {{ constructor() {{ return arr; }} }}\nclass Child extends Base {{ {field}; }}\nnew Child(); const read = arr.length;\n"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert_eq!(functions(&got), [1], "{field}: {got:?}");
        // V4b (row 28): the nonconfigurable definition's unknown is
        // exchanged with the colliding field only. An exact `length` is
        // rejected, and neither the hook's write nor the computed length
        // read reaches that field. A dynamic key's definition stores
        // `operand` in the unknown-key field, so `operand` escapes into the
        // unknown and its hook's receiver comes from there.
        assert_eq!(
            got.coverage
                .unknowns
                .iter()
                .any(|u| u.message.contains("nonconfigurable array length")),
            field.starts_with("[key]"),
            "{field}: {got:?}"
        );
        let read = selected(&p, named("read"), Direction::Sources);
        assert!(
            read.results.iter().all(|r| r.site.kind == "computed"),
            "{read:?}"
        );
    }
}

#[test]
fn inherited_setters_read_created_slots_and_inactive_entries_do_not_admit_length_conversion() {
    for body in [
        "const proto = { set length(v) { sink = v; } }; function C() {} C.prototype = proto; const arr = new C(); const read = arr.length; arr.length = operand;",
        "function idle(arr) { arr.length = operand; }",
        "class Idle { constructor() { this.length = operand; } }",
        "class Base { constructor() { return []; } } class Idle extends Base { length = operand; }",
        "class Child { length = operand; constructor() { return []; } } new Child();",
        "class Base { constructor() { return []; } } class Child extends Base { accessor length = operand; } new Child();",
        "class Base { constructor() { return []; } } class Child extends Base { #length = operand; } new Child();",
        "function target() {} target.length = operand; target.name = operand;",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got, sink;\nconst operand = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\n{body}\n"
        ));
        let p = f.load();
        let got = selected(&p, named("got"), Direction::Sources);
        assert!(functions(&got).is_empty(), "{body}: {got:?}");
        if body.contains("set length") {
            assert!(
                selected(&p, named("sink"), Direction::Sources)
                    .results
                    .iter()
                    .any(|r| r.site.kind == "object_literal" && r.site.location.start.line == 3)
            );
        }
    }
}

#[test]
fn library_direct_service_sources_and_sinks_match() {
    use support::service::Service;
    for body in [
        "arr.length = operand;",
        "function write(a, v, k) { a[k] = v; } write(arr, operand, 'length');",
        "const home = { put(v) { super.length = v; } }; arr.put = home.put; arr.put(operand);",
    ] {
        let text = format!(
            "const payload = {{}}; const holder: any = {{}}; const operand = {{payload, valueOf() {{ holder.got = this.payload; return 0; }} }}; const arr: any = [payload]; {body} const result = holder.got;"
        );
        let service = Service::modules(&[("app.ts", &text)]);
        let p = service.fixture.load();
        for name in ["payload", "result"] {
            for (direction, flag) in [
                (Direction::Sources, "--sources"),
                (Direction::Sinks, "--sinks"),
            ] {
                let expected = serde_json::to_value(selected(&p, named(name), direction)).unwrap();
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
                    assert_eq!(actual[key], expected[key], "{body} {name} {key}");
                }
            }
        }
    }
}

#[test]
fn primitive_variants_and_non_length_keys_invoke_no_hooks() {
    for value in [
        "0",
        "'0'",
        "false",
        "null",
        "undefined",
        "1n",
        "Symbol.iterator",
        "1 + 1",
    ] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst hook = function() {{ got = this.payload; return 0; }};\nconst arr: any = []; arr.payload = payload; arr.valueOf = hook; arr.toString = hook; arr[Symbol.toPrimitive] = hook;\narr.length = {value};\n"
        ));
        let got = selected(&f.load(), named("got"), Direction::Sources);
        assert!(functions(&got).is_empty(), "{value}: {got:?}");
    }
    for key in ["'Length'", "'lengthx'", "Symbol.iterator", "0"] {
        let f = fixture(&format!(
            "function payload() {{}}\nlet got;\nconst operand = {{payload, valueOf() {{ got = this.payload; return 0; }}}};\nconst arr: any = []; arr[{key}] = operand;\n"
        ));
        let got = selected(&f.load(), named("got"), Direction::Sources);
        assert!(functions(&got).is_empty(), "{key}: {got:?}");
    }
}

#[test]
fn late_hook_and_inherited_setter_are_distinct_dispatch_branches() {
    let f = fixture(
        "function payload() {}\nlet got;\nconst operand: any = {payload}; const arr: any = [];\narr.length = operand;\nfunction hook() { got = this.payload; return 0; }\noperand.valueOf = hook;\n",
    );
    let got = selected(&f.load(), named("got"), Direction::Sources);
    assert_eq!(functions(&got), [1], "{got:?}");

    // Super's lookup setter consumes the unconverted RHS, even with an array
    // as the actual receiver. A read-created field must not bypass that setter.
    let f = fixture(
        "function payload() {}\nlet got, sink;\nconst operand = {payload, valueOf() { got = this.payload; return 0; }};\nconst arr: any = [];\nclass Base { constructor() { return arr; } set length(v) { sink = v; } }\nclass Child extends Base { constructor() { super(); const read = super.length; super.length = operand; } }\nnew Child();\n",
    );
    let p = f.load();
    assert!(functions(&selected(&p, named("got"), Direction::Sources)).is_empty());
    let sink = selected(&p, named("sink"), Direction::Sources);
    assert!(
        sink.results
            .iter()
            .any(|r| r.site.kind == "object_literal" && r.site.location.start.line == 3),
        "{sink:?}"
    );
}

#[test]
fn mixed_receivers_keep_plain_storage_and_array_length_computed() {
    let f = fixture(
        "function payload() {}\nlet got;\nconst operand = {payload, valueOf() { got = this.payload; return 0; }};\nconst plain: any = {}; const arr: any = []; const mixed = true ? plain : arr; mixed.length = operand;\nconst plainRead = plain.length; const arrayRead = arr.length;\n",
    );
    let p = f.load();
    assert_eq!(
        functions(&selected(&p, named("got"), Direction::Sources)),
        [1]
    );
    let plain = selected(&p, named("plainRead"), Direction::Sources);
    assert!(
        plain
            .results
            .iter()
            .any(|r| r.site.kind == "object_literal" && r.site.location.start.line == 3),
        "{plain:?}"
    );
    let array = selected(&p, named("arrayRead"), Direction::Sources);
    assert_eq!(array.results.len(), 1, "{array:?}");
    assert_eq!(array.results[0].site.kind, "computed");
}

#[test]
fn conversion_external_alternatives_escape_operand_owned_callbacks() {
    let text = "function callback(value) { const observed = value; }\nconst operand = {callback, valueOf() { return 0; }}; const arr: any = []; arr.length = operand;\n";
    let f = fixture(text);
    let got = selected(
        &f.load(),
        rows::at(&f, "app.ts", text, "function callback(value)", "value"),
        Direction::Sources,
    );
    assert!(got.coverage.unknowns.iter().any(|u| u.reason == "external_code" && u.path.iter().any(|step| step.step == "escape")), "{got:?}");
}
