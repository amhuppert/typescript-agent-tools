//! A relation that consumes a narrowed initializer read completes inside one evaluator
//! invocation, and the relations that follow it stay ordinary.
mod support;
use support::{Fixture, position};
use typescript_parser::types::{
    PrimitiveName, TypeAnswer, TypeKey, TypeNodeData, TypeOutcome, TypeQuery, TypeQuestion,
    TypeRef, TypeRequest,
};
const SOURCE: &str = include_str!("../fixtures/types/native-inference-lifecycle/cases.ts");

fn fixture() -> Fixture {
    Fixture::new(&[
        (
            "tsconfig.json",
            include_str!("../fixtures/types/native-inference-lifecycle/tsconfig.json"),
        ),
        ("cases.ts", SOURCE),
    ])
}

#[test]
fn later_relations_remain_ordinary_after_a_consumed_narrowed_initializer() {
    let fixture = fixture();
    let mut request = TypeRequest::new(TypeQuery::At {
        file: fixture.path("cases.ts"),
        position: position(SOURCE, SOURCE.find("recoveryEnvelope:").unwrap()),
    });
    request.expand = true;
    request.depth = 3;
    let answer = fixture.load().type_of(request);
    let Ok(TypeAnswer::Selected(result)) = &answer else {
        panic!("narrowed initializer dependency: {answer:?}");
    };
    assert_eq!(result.outcome, TypeOutcome::Found, "{result:?}");
    assert!(result.issues.is_empty(), "{result:?}");
    assert_eq!(result.target.kind, TypeQuestion::Value);
    assert_eq!(
        result.description.summary,
        r#"{ failed: "chosen"; healthy: "chosen"; repeated: "chosen"; }"#
    );
    assert!(!result.description.summary_truncated);
    let graph = result.description.expansion.as_ref().unwrap();
    assert!(!graph.truncated);
    let root = graph
        .nodes
        .iter()
        .find(|node| node.id == graph.root)
        .unwrap();
    let TypeNodeData::Object { members } = &root.data else {
        panic!("{root:?}");
    };
    let properties = members.properties.as_ref().unwrap();
    assert_eq!(
        properties
            .iter()
            .map(|property| &property.key)
            .collect::<Vec<_>>(),
        ["failed", "healthy", "repeated"]
            .map(|name| TypeKey::String { name: name.into() })
            .iter()
            .collect::<Vec<_>>(),
        "the healthy relation must run after the failed relation in this evaluator"
    );
    for property in properties {
        let TypeRef::Ref { r#ref } = &property.read_type else {
            panic!("{properties:?}");
        };
        assert_eq!(
            graph
                .nodes
                .iter()
                .find(|node| node.id == *r#ref)
                .unwrap()
                .data,
            TypeNodeData::Literal {
                base: PrimitiveName::String,
                value: "chosen".into()
            },
            "{property:?}"
        );
    }
    assert_eq!(
        properties[0].read_type, properties[2].read_type,
        "both `typeof failedResult` properties share one question"
    );
}

#[test]
fn the_consumed_initializer_read_is_its_narrowed_type() {
    let fixture = fixture();
    let answer = fixture.load().type_of(TypeRequest::new(TypeQuery::At {
        file: fixture.path("cases.ts"),
        position: position(
            SOURCE,
            SOURCE.find("narrowed = value").unwrap() + "narrowed = ".len(),
        ),
    }));
    let Ok(TypeAnswer::Selected(result)) = &answer else {
        panic!("narrowed initializer read: {answer:?}");
    };
    assert_eq!(result.outcome, TypeOutcome::Found, "{result:?}");
    assert!(result.issues.is_empty(), "{result:?}");
    assert_eq!(result.target.kind, TypeQuestion::Expression);
    assert_eq!(result.description.summary, "string");
}
