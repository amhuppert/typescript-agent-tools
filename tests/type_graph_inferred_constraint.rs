mod support;
use support::{Fixture, position};
use typescript_parser::types::{
    TypeAnswer, TypeNodeData, TypeOutcome, TypeQuery, TypeQuestion, TypeRef, TypeRequest,
};

const SOURCE: &str = include_str!("../fixtures/types/graph-inferred-constraint/cases.ts");
const CONFIGS: [&str; 3] = ["tsconfig.json", "loose.json", "exact.json"];

fn fixture() -> Fixture {
    Fixture::new(&[
        ("cases.ts", SOURCE),
        (
            "tsconfig.json",
            include_str!("../fixtures/types/graph-inferred-constraint/tsconfig.json"),
        ),
        (
            "loose.json",
            include_str!("../fixtures/types/graph-inferred-constraint/loose.json"),
        ),
        (
            "exact.json",
            include_str!("../fixtures/types/graph-inferred-constraint/exact.json"),
        ),
    ])
}

#[test]
fn inferred_constraint_consumes_a_getter_after_its_parameter_header() {
    let fixture = fixture();
    for config in CONFIGS {
        let project = fixture.load_config(config);
        for depth in [0, 1] {
            let answer = project.type_of(TypeRequest {
                query: TypeQuery::At {
                    file: fixture.path("cases.ts"),
                    position: position(
                        SOURCE,
                        SOURCE.find("/*#query*/").unwrap() + "/*#query*/".len(),
                    ),
                },
                expand: true,
                depth,
            });
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!("{config}/{depth}: {answer:?}");
            };
            assert_eq!(result.description.summary, "U");
            assert_eq!(result.outcome, TypeOutcome::Found, "{config}/{depth}");
            assert!(result.issues.is_empty(), "{config}/{depth}: {result:?}");
            if depth == 0 {
                continue;
            }
            let graph = result.description.expansion.unwrap();
            assert!(
                graph
                    .nodes
                    .iter()
                    .all(|node| !matches!(node.data, TypeNodeData::Unsupported { .. })),
                "{config}: {graph:?}"
            );
            let root = graph
                .nodes
                .iter()
                .find(|node| node.id == graph.root)
                .unwrap();
            let TypeNodeData::TypeParameter {
                name,
                constraint: Some(TypeRef::Ref { r#ref }),
                ..
            } = &root.data
            else {
                panic!("{config}: {root:?}")
            };
            assert_eq!(name, "U");
            assert_eq!(
                graph
                    .nodes
                    .iter()
                    .find(|node| node.id == *r#ref)
                    .unwrap()
                    .summary,
                "string | 0",
                "{config}: {graph:?}"
            );
        }
    }
}

#[test]
fn narrowed_getter_read_behind_the_constraint() {
    let fixture = fixture();
    for config in CONFIGS {
        let answer = fixture
            .load_config(config)
            .type_of(TypeRequest::new(TypeQuery::At {
                file: fixture.path("cases.ts"),
                position: position(
                    SOURCE,
                    SOURCE.find("return external").unwrap() + "return ".len(),
                ),
            }));
        let Ok(TypeAnswer::Selected(result)) = answer else {
            panic!("{config}: {answer:?}");
        };
        assert_eq!(result.outcome, TypeOutcome::Found, "{config}");
        assert!(result.issues.is_empty(), "{config}: {result:?}");
        assert_eq!(result.target.kind, TypeQuestion::Expression, "{config}");
        assert_eq!(result.description.summary, "string", "{config}");
    }
}
