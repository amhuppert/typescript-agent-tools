//! Public property summaries retain recovery through entered children and siblings.
mod support;
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

#[test]
fn property_summary_retains_entered_child_and_sibling_failures() {
    let fixture = Fixture::copy_from_repository("fixtures/types/property-summary-continuation");
    let rows: [(&str, &[&str]); 6] = [
        ("plain-failed", &["MissingFirst", "MissingTail"]),
        ("plain-first-repaired", &["MissingTail"]),
        ("plain-repaired", &[]),
        (
            "accessor-failed",
            &["MissingWrite", "MissingChild", "MissingTail"],
        ),
        ("accessor-write-repaired", &["MissingChild", "MissingTail"]),
        ("accessor-repaired", &[]),
    ];
    let mut failures = Vec::new();
    for (name, missing) in rows {
        let file = format!("{name}.ts");
        let source = std::fs::read_to_string(fixture.path(&file)).unwrap();
        let project = fixture.load_config(&format!("{name}.json"));
        for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
            let answer = project.type_of(TypeRequest {
                query: TypeQuery::At {
                    file: fixture.path(&file),
                    position: position(
                        &source,
                        source.find("/*#query*/").unwrap() + "/*#query*/".len(),
                    ),
                },
                expand,
                depth,
            });
            let label = format!("{name}/{expand}/{depth}");
            if missing.is_empty() {
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{label}: {answer:?}");
                };
                assert_eq!(result.outcome, TypeOutcome::Found, "{label}");
                assert!(result.issues.is_empty(), "{label}");
                assert!(!result.description.summary_truncated, "{label}");
                assert_eq!(result.description.expansion.is_some(), expand, "{label}");
                assert_eq!(
                    result.description.summary,
                    if name == "plain-repaired" {
                        "{ first: number; tail: boolean; }"
                    } else {
                        "{ get first(): { child: number; }; set first(value: string); tail: boolean; }"
                    },
                    "{label}"
                );
                continue;
            }
            let Err(AnalysisError::Semantic(error)) = answer else {
                panic!("{label}: {answer:?}");
            };
            assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic, "{label}");
            assert_eq!(
                error.reason,
                SemanticFailureReason::UnresolvedSymbol.into(),
                "{label}"
            );
            assert_eq!(
                error.message,
                format!("cannot find `{}`", missing[0]),
                "{label}"
            );
            assert_eq!(
                error.path.as_deref(),
                Some(fixture.path(&file).canonicalize().unwrap().as_path()),
                "{label}"
            );
            assert_eq!(
                error.position,
                Some(position(&source, source.find(missing[0]).unwrap())),
                "{label}"
            );
            assert_eq!(error.omitted_causes, None, "{label}");
            let expected = missing[1..]
                .iter()
                .map(|name| {
                    let start = source.find(name).unwrap();
                    (
                        SemanticFailureReason::UnresolvedSymbol.into(),
                        format!("cannot find `{name}`"),
                        Some((
                            file.clone(),
                            position(&source, start),
                            position(&source, start + name.len()),
                        )),
                    )
                })
                .collect::<Vec<_>>();
            let actual = error
                .causes
                .iter()
                .map(|cause| {
                    (
                        cause.reason,
                        cause.message.clone(),
                        cause
                            .location
                            .as_ref()
                            .map(|location| (location.file.clone(), location.start, location.end)),
                    )
                })
                .collect::<Vec<_>>();
            if actual != expected {
                failures.push(format!(
                    "{label}:\nactual: {actual:#?}\nexpected: {expected:#?}"
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "final Project query omitted acquired causes:\n{}",
        failures.join("\n")
    );
}

#[test]
fn graph_child_label_continues_after_a_successful_nominal_root_summary() {
    use typescript_parser::types::{TypeKey, TypeNodeData, TypeRef};
    let fixture = Fixture::copy_from_repository("fixtures/types/property-summary-continuation");
    let mut failures = Vec::new();
    for name in ["graph-repaired", "graph-failed"] {
        let file = format!("{name}.ts");
        let source = std::fs::read_to_string(fixture.path(&file)).unwrap();
        let project = fixture.load_config(&format!("{name}.json"));
        for (expand, depth) in [(false, 0), (true, 0), (true, 1), (true, 2)] {
            let label = format!("{name}/{expand}/{depth}");
            let answer = project.type_of(TypeRequest {
                query: TypeQuery::At {
                    file: fixture.path(&file),
                    position: position(
                        &source,
                        source.find("/*#query*/").unwrap() + "/*#query*/".len(),
                    ),
                },
                expand,
                depth,
            });
            if name == "graph-repaired" || !expand || depth == 0 {
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{label}: {answer:?}");
                };
                assert_eq!(result.outcome, TypeOutcome::Found, "{label}");
                assert_eq!(result.description.summary, "Box", "{label}");
                assert!(!result.description.summary_truncated, "{label}");
                assert!(result.issues.is_empty(), "{label}");
                assert_eq!(result.description.expansion.is_some(), expand, "{label}");
                if let Some(graph) = result.description.expansion {
                    let root = graph
                        .nodes
                        .iter()
                        .find(|node| node.id == graph.root)
                        .unwrap();
                    let TypeNodeData::Object { members } = &root.data else {
                        panic!("{label}: {root:?}");
                    };
                    if depth == 0 {
                        assert_eq!(graph.nodes.len(), 1, "{label}");
                        assert!(members.properties.is_none(), "{label}");
                    } else {
                        let child = members
                            .properties
                            .as_ref()
                            .unwrap()
                            .iter()
                            .find(|property| {
                                property.key
                                    == TypeKey::String {
                                        name: "child".into(),
                                    }
                            })
                            .unwrap();
                        let TypeRef::Ref { r#ref } = &child.read_type else {
                            panic!("{label}: {child:?}");
                        };
                        let node = graph.nodes.iter().find(|node| &node.id == r#ref).unwrap();
                        assert_eq!(node.summary, "{ first: number; tail: boolean; }", "{label}");
                        assert!(!node.summary_truncated, "{label}");
                        assert!(matches!(node.data, TypeNodeData::Object { .. }), "{label}");
                    }
                }
                continue;
            }
            let Err(AnalysisError::Semantic(error)) = answer else {
                panic!("{label}: {answer:?}");
            };
            assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic, "{label}");
            assert_eq!(
                error.reason,
                SemanticFailureReason::UnresolvedSymbol.into(),
                "{label}"
            );
            assert_eq!(error.message, "cannot find `MissingFirst`", "{label}");
            assert_eq!(
                error.path.as_deref(),
                Some(fixture.path(&file).canonicalize().unwrap().as_path()),
                "{label}"
            );
            assert_eq!(
                error.position,
                Some(position(&source, source.find("MissingFirst").unwrap())),
                "{label}"
            );
            assert_eq!(error.omitted_causes, None, "{label}");
            let start = source.find("MissingTail").unwrap();
            let expected = vec![(
                SemanticFailureReason::UnresolvedSymbol.into(),
                "cannot find `MissingTail`".to_owned(),
                Some((
                    file.clone(),
                    position(&source, start),
                    position(&source, start + "MissingTail".len()),
                )),
            )];
            let actual = error
                .causes
                .iter()
                .map(|cause| {
                    (
                        cause.reason,
                        cause.message.clone(),
                        cause
                            .location
                            .as_ref()
                            .map(|location| (location.file.clone(), location.start, location.end)),
                    )
                })
                .collect::<Vec<_>>();
            if actual != expected {
                failures.push(format!("{label}: actual {actual:?}; expected {expected:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "graph child label omitted acquired causes:\n{}",
        failures.join("\n")
    );
}
