//! Equal key sets must retain the native origin chosen by each actual query.
mod support;

use support::{Fixture, position};
use typescript_parser::types::{
    TypeAnswer, TypeNodeData, TypeOutcome, TypeQuery, TypeQuestion, TypeRef, TypeRequest,
};

const SOURCE: &str = include_str!("../fixtures/types/native-keyof-origin-identity/cases.ts");

fn check_origin(marker: &str, expected: &str) {
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/types/native-keyof-origin-identity"),
    );
    for profile in ["strict", "loose", "nocheck"] {
        let project = fixture.load_config(&format!("{profile}.json"));
        for expand in [false, true] {
            let request = TypeRequest {
                query: TypeQuery::At {
                    file: fixture.path("cases.ts"),
                    position: position(
                        SOURCE,
                        SOURCE.find(&format!("const {marker}Chosen")).unwrap() + 6,
                    ),
                },
                expand,
                depth: 2,
            };
            let TypeAnswer::Selected(result) = project.type_of(request).unwrap() else {
                panic!("expected selected {profile}/{marker}");
            };
            assert_eq!(result.outcome, TypeOutcome::Found);
            assert!(
                result.issues.is_empty(),
                "{profile}/{marker}: {:?}",
                result.issues
            );
            assert_eq!(
                result.description.summary, expected,
                "{profile}/{marker}/{expand}"
            );
            if let Some(graph) = &result.description.expansion {
                let root = graph
                    .nodes
                    .iter()
                    .find(|node| node.id == graph.root)
                    .unwrap();
                let TypeNodeData::Union { alternatives, .. } = &root.data else {
                    panic!("{profile}/{marker}: {:?}", root.data);
                };
                let summaries: Vec<_> = alternatives
                    .iter()
                    .map(|reference| match reference {
                        TypeRef::Ref { r#ref } => graph
                            .nodes
                            .iter()
                            .find(|node| &node.id == r#ref)
                            .unwrap()
                            .summary
                            .as_str(),
                        TypeRef::Omitted { .. } => panic!("small key union must be fully expanded"),
                    })
                    .collect();
                assert_eq!(summaries, ["\"first\"", "\"second\""]);
            }
        }
    }
}

#[test]
fn interface_key_origins_keep_the_selected_target() {
    check_origin("interface", "keyof InterfaceB");
}

#[test]
fn reverse_interface_acquisition_keeps_the_selected_target() {
    check_origin("reverse", "keyof InterfaceA");
}

#[test]
fn class_key_origins_keep_the_selected_target() {
    check_origin("class", "keyof ClassB");
}

#[test]
fn alias_key_origins_keep_the_selected_target() {
    check_origin("alias", "keyof AliasB");
}

#[test]
fn a_plain_union_cannot_absorb_a_later_keyof_origin() {
    check_origin("plainFirst", "keyof InterfaceB");
}

#[test]
fn a_keyof_origin_cannot_absorb_a_later_plain_union() {
    check_origin("indexFirst", "\"first\" | \"second\"");
}

fn check_instantiation(name: &str) {
    let inputs: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/types/native-keyof-origin-identity/instantiation.json"
    ))
    .unwrap();
    let case = &inputs["cases"][name];
    let source = case["source"].as_str().unwrap();
    let fixture = Fixture::new(&[
        ("tsconfig.json", &inputs["config"].to_string()),
        (
            "globals.d.ts",
            include_str!("../fixtures/types/flow-families/globals.d.ts"),
        ),
        ("case.ts", source),
    ]);
    let offset = source.rfind("query").unwrap();
    let start = position(source, offset);
    let answer = fixture.load().type_of(TypeRequest {
        query: TypeQuery::At {
            file: fixture.path("case.ts"),
            position: start,
        },
        expand: false,
        depth: 2,
    });
    let Ok(TypeAnswer::Selected(result)) = answer else {
        panic!("{name}: {answer:?}");
    };
    assert_eq!(result.outcome, TypeOutcome::Found, "{name}");
    assert_eq!(result.target.kind, TypeQuestion::Value, "{name}");
    assert_eq!(result.target.location.file, "case.ts", "{name}");
    assert_eq!(result.target.location.start, start, "{name}");
    assert_eq!(
        result.target.location.end,
        position(source, offset + "query".len()),
        "{name}"
    );
    assert!(result.issues.is_empty(), "{name}: {:?}", result.issues);
    assert!(!result.description.summary_truncated, "{name}");
    assert_eq!(result.description.summary, case["summary"], "{name}");
}

#[test]
fn instantiation_preserves_keyof_interface_with_template_index() {
    check_instantiation("avalid");
}

#[test]
fn instantiation_preserves_keyof_alias_with_template_index() {
    check_instantiation("aplain");
}

#[test]
fn instantiation_preserves_keyof_non_generic_target_with_template_index() {
    check_instantiation("apure");
}

#[test]
fn raw_anonymous_and_symbol_keys_and_direct_substitution() {
    for name in ["araw", "aanon", "afixed", "adirect"] {
        check_instantiation(name);
    }
}

#[test]
fn instantiation_preserves_named_union_grouping() {
    check_instantiation("acomp");
}

#[test]
fn instantiation_preserves_distributed_intersection_grouping() {
    check_instantiation("ainter");
}

#[test]
fn invalid_generic_index_is_excluded_before_substitution() {
    check_instantiation("ainvalid");
}
