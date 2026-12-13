//! Native intersection normalization is observed through the final Project.
mod support;

use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{
    TypeAnswer, TypeNodeData, TypeOutcome, TypeQuery, TypeRef, TypeRequest,
};

const SOURCE: &str = include_str!("../fixtures/types/native-algebra/cases.ts");

fn fixture() -> Fixture {
    Fixture::new(&[
        ("cases.ts", SOURCE),
        (
            "tsconfig.json",
            include_str!("../fixtures/types/native-algebra/tsconfig.json"),
        ),
        (
            "loose.json",
            include_str!("../fixtures/types/native-algebra/loose.json"),
        ),
    ])
}

fn request(fixture: &Fixture, marker: &str, expand: bool, depth: usize) -> TypeRequest {
    let tag = format!("/*#{marker}*/");
    let mut request = TypeRequest::new(TypeQuery::At {
        file: fixture.path("cases.ts"),
        position: position(SOURCE, SOURCE.find(&tag).unwrap() + tag.len()),
    });
    request.expand = expand;
    request.depth = depth;
    request
}

#[test]
fn primitive_and_unit_intersections_return_the_actual_normalized_type() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for (marker, expected) in [
            ("intersectionSame", "string"),
            ("intersectionDisjoint", "never"),
            ("intersectionUnknown", "string"),
            ("intersectionAny", "any"),
            ("intersectionLiteral", "\"ready\""),
            ("intersectionUnits", "never"),
            ("intersectionBoolean", "never"),
            ("intersectionEmpty", "{}"),
        ] {
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                let answer = project.type_of(request(&fixture, marker, expand, depth));
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!(
                        "native scalar intersection must normalize ({config}/{marker}): {answer:?}"
                    );
                };
                assert_eq!(result.outcome, TypeOutcome::Found);
                assert_eq!(
                    result.description.summary, expected,
                    "{config}/{marker}/{depth}"
                );
                assert!(result.issues.is_empty());
                if let Some(graph) = result.description.expansion {
                    assert!(!matches!(
                        graph.nodes[0].data,
                        TypeNodeData::Intersection { .. }
                    ));
                }
            }
        }
    }
}

#[test]
fn nullable_intersections_and_common_union_nullables_follow_the_option_state() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        let strict = config == "tsconfig.json";
        for (marker, expected) in [
            (
                "intersectionNullable",
                if strict { "never" } else { "null" },
            ),
            (
                "intersectionUndefined",
                if strict { "never" } else { "undefined" },
            ),
            (
                "intersectionNullUnions",
                if strict { "null" } else { "never" },
            ),
            (
                "intersectionUndefinedUnions",
                if strict { "undefined" } else { "never" },
            ),
        ] {
            let answer = project.type_of(request(&fixture, marker, true, 2));
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!(
                    "native nullable intersection must normalize ({config}/{marker}): {answer:?}"
                );
            };
            assert_eq!(result.outcome, TypeOutcome::Found);
            assert_eq!(result.description.summary, expected);
            assert!(result.issues.is_empty());
        }
    }
}

#[test]
fn object_intersections_preserve_first_order_and_exact_native_deduplication() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for marker in ["intersectionOrder", "intersectionFlatten"] {
            let answer = project.type_of(request(&fixture, marker, true, 2));
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!(
                    "native ordered object intersection must succeed ({config}/{marker}): {answer:?}"
                );
            };
            assert_eq!(result.outcome, TypeOutcome::Found);
            assert_eq!(result.description.summary, "B & A");
            assert!(result.issues.is_empty());
            let graph = result.description.expansion.unwrap();
            let root = graph
                .nodes
                .iter()
                .find(|node| node.id == graph.root)
                .unwrap();
            let TypeNodeData::Intersection {
                alternatives,
                omitted_alternatives,
            } = &root.data
            else {
                panic!("two actual object constituents retain Intersection kind");
            };
            assert_eq!(alternatives.len(), 2);
            assert_eq!(*omitted_alternatives, None);
            // Graph labels retain the native spelling and the first actual
            // nominal declaration's qualifier; the root summary stays bare.
            for (edge, expected) in alternatives
                .iter()
                .zip(["B (cases.ts:4:11)", "A (cases.ts:3:11)"])
            {
                let TypeRef::Ref { r#ref } = edge else {
                    panic!("the admitted child is established")
                };
                let child = graph.nodes.iter().find(|node| &node.id == r#ref).unwrap();
                assert_eq!(child.summary, expected);
            }
            assert!(!graph.truncated);
        }
    }
}

#[test]
fn intersection_alias_metadata_belongs_to_the_actual_alias_symbol() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for (marker, expected) in [
            ("intersectionAlias", "IntersectionAlias"),
            ("intersectionOtherAlias", "OtherIntersectionAlias"),
        ] {
            let answer = project.type_of(request(&fixture, marker, true, 2));
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!(
                    "actual intersection alias must be retained ({config}/{marker}): {answer:?}"
                );
            };
            assert_eq!(result.outcome, TypeOutcome::Found);
            assert_eq!(result.description.summary, expected);
            let graph = result.description.expansion.unwrap();
            let root = graph
                .nodes
                .iter()
                .find(|node| node.id == graph.root)
                .unwrap();
            let alias = root.alias.as_ref().unwrap();
            assert_eq!(alias.name, expected);
            assert_eq!(alias.origins.len(), 1);
            let declaration = format!("type {expected}");
            assert_eq!(
                alias.origins[0].start,
                position(SOURCE, SOURCE.find(&declaration).unwrap() + 5)
            );
            assert!(matches!(root.data, TypeNodeData::Intersection { .. }));
        }
    }
}

#[test]
fn constrained_parameter_intersections_and_union_products_use_the_native_operation() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for (marker, expected) in [
            ("intersectionConstrainedSame", "T"),
            ("intersectionConstrainedDisjoint", "never"),
            (
                "intersectionProduct",
                "(A | { gamma: boolean; }) & (B | { delta: bigint; })",
            ),
        ] {
            let answer = project.type_of(request(&fixture, marker, true, 3));
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!(
                    "native constraint/distribution operation must succeed ({config}/{marker}): {answer:?}"
                );
            };
            assert_eq!(result.outcome, TypeOutcome::Found);
            assert_eq!(result.description.summary, expected);
            assert!(result.issues.is_empty());
            if marker == "intersectionProduct" {
                let graph = result.description.expansion.unwrap();
                let root = graph
                    .nodes
                    .iter()
                    .find(|node| node.id == graph.root)
                    .unwrap();
                let TypeNodeData::Union {
                    alternatives,
                    omitted_alternatives,
                } = &root.data
                else {
                    panic!(
                        "native cross product is a real Union despite its denormalized printed origin"
                    );
                };
                assert_eq!(alternatives.len(), 4);
                assert_eq!(*omitted_alternatives, None);
            }
        }
    }
}

#[test]
fn an_intersection_consumes_missing_type_recovery_before_any_reduction_can_succeed() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        let answer = project.type_of(request(&fixture, "intersectionMissing", false, 0));
        let path = fixture.path("cases.ts");
        let missing = position(SOURCE, SOURCE.find("MissingIntersection").unwrap());
        assert!(
            matches!(&answer, Err(AnalysisError::Semantic(error))
            if error.kind == SemanticErrorKind::InvalidSemantic
            && error.reason == SemanticFailureReason::UnresolvedSymbol.into()
            && error.path.as_deref() == Some(path.as_path())
            && error.position == Some(missing)),
            "consumed actual recovery stays invalid: {answer:?}"
        );
    }
}

#[test]
fn intersection_normalization_skips_unresolved_inventories_and_uses_the_exact_empty_literal_identity()
 {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for (marker, expected, intersection) in [
            ("intersectionAnySkipsIndex", "any", false),
            ("intersectionNeverSkipsIndex", "never", false),
            ("intersectionAnySkipsReturn", "any", false),
            ("intersectionNeverSkipsReturn", "never", false),
            ("intersectionAliasedEmptyString", "string", false),
        ] {
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                let answer = project.type_of(request(&fixture, marker, expand, depth));
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!(
                        "native normalization must not demand skipped index/return children ({config}/{marker}): {answer:?}"
                    );
                };
                assert_eq!(result.outcome, TypeOutcome::Found);
                assert_eq!(result.description.summary, expected);
                assert!(result.issues.is_empty());
                if let Some(graph) = result.description.expansion {
                    let root = graph
                        .nodes
                        .iter()
                        .find(|node| node.id == graph.root)
                        .unwrap();
                    assert_eq!(
                        matches!(root.data, TypeNodeData::Intersection { .. }),
                        intersection
                    );
                }
            }
        }
    }
}

#[test]
fn public_display_reduces_objects_without_replacing_semantic_graphs() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for (marker, expected) in [
            ("intersectionConflict", "never"),
            ("intersectionProductConflict", "never"),
            (
                "intersectionProductPartial",
                "{ kind: \"c\"; d: string; } & { kind: \"c\"; c: boolean; }",
            ),
            ("intersectionConflictElement", "never[]"),
            ("intersectionConflictMember", "string"),
            ("intersectionConflictProperty", "{ value: never; }"),
            (
                "intersectionOptionalConflict",
                if config == "tsconfig.json" {
                    "{ kind?: \"a\" | undefined; } & { kind?: \"b\" | undefined; }"
                } else {
                    "{ kind?: \"a\"; } & { kind?: \"b\"; }"
                },
            ),
        ] {
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                let answer = project.type_of(request(&fixture, marker, expand, depth));
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{config}/{marker}/{expand}/{depth}: {answer:?}");
                };
                assert_eq!(result.outcome, TypeOutcome::Found);
                assert_eq!(
                    result.description.summary, expected,
                    "{config}/{marker}/{expand}/{depth}"
                );
                assert!(result.issues.is_empty());
                if let Some(graph) = result.description.expansion {
                    let root = graph
                        .nodes
                        .iter()
                        .find(|node| node.id == graph.root)
                        .unwrap();
                    match marker {
                        "intersectionConflict" => {
                            let TypeNodeData::Intersection {
                                alternatives,
                                omitted_alternatives,
                            } = &root.data
                            else {
                                panic!("a reduced label must retain the intersection: {root:?}")
                            };
                            assert_eq!(alternatives.len(), if depth == 0 { 0 } else { 2 });
                            assert_eq!(
                                *omitted_alternatives,
                                if depth == 0 { Some(2) } else { None }
                            );
                        }
                        "intersectionProductConflict" | "intersectionProductPartial" => {
                            let TypeNodeData::Union {
                                alternatives,
                                omitted_alternatives,
                            } = &root.data
                            else {
                                panic!("distributed constituents retain their union: {root:?}")
                            };
                            assert_eq!(alternatives.len(), if depth == 0 { 0 } else { 2 });
                            assert_eq!(
                                *omitted_alternatives,
                                if depth == 0 { Some(2) } else { None }
                            );
                        }
                        "intersectionConflictElement" => {
                            let TypeNodeData::Array { element, .. } = &root.data else {
                                panic!("{root:?}")
                            };
                            assert_eq!(root.summary, "never[]");
                            if depth == 0 {
                                assert!(
                                    matches!(element, TypeRef::Omitted { kind: typescript_parser::types::TypeKind::Intersection, summary, .. } if summary == "never")
                                );
                            } else {
                                let TypeRef::Ref { r#ref } = element else {
                                    panic!("{element:?}")
                                };
                                let child =
                                    graph.nodes.iter().find(|node| node.id == *r#ref).unwrap();
                                assert_eq!(child.summary, "never");
                                assert!(matches!(child.data, TypeNodeData::Intersection { .. }));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

#[test]
fn display_consumes_missing_primitive_globals_in_original_nolib_profiles() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        for (marker, global) in [
            ("intersectionConstrainedNarrow", "String"),
            ("intersectionLiteralEmptyString", "String"),
            ("intersectionLiteralEmptyNumber", "Number"),
            ("intersectionLiteralEmptyBigint", "BigInt"),
        ] {
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                let answer = project.type_of(request(&fixture, marker, expand, depth));
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!("{config}/{marker}/{expand}/{depth}: {answer:?}");
                };
                assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
                assert_eq!(error.reason, SemanticFailureReason::ErrorType.into());
                assert_eq!(
                    error.message,
                    format!("global type '{global}' dependency consumed compiler recovery")
                );
                let tag = format!("/*#{marker}*/");
                assert_eq!(
                    error.position,
                    Some(position(SOURCE, SOURCE.find(&tag).unwrap() + tag.len()))
                );
                assert_eq!(
                    error.path.as_deref(),
                    Some(fixture.path("cases.ts").as_path())
                );
                assert!(error.causes.iter().any(|cause| cause.reason
                    == SemanticFailureReason::UnresolvedSymbol.into()
                    && cause.message == format!("Cannot find global type '{global}'.")));
            }
        }
    }
}

#[test]
fn presentation_recovery_tracks_actual_global_producers_and_later_dependencies() {
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/types/type-presentation-reduction"),
    );
    let source = include_str!("../fixtures/types/type-presentation-reduction/cases.ts");
    for config in ["tsconfig.json", "supplied.json", "wrong.json"] {
        let project = fixture.load_config(config);
        for (marker, expected, global) in [
            ("string", "{} & string", "String"),
            ("number", "number & {}", "Number"),
            ("bigint", "{} & bigint", "BigInt"),
            ("constrained", "U & \"ready\"", "String"),
            ("alias", "Named", "String"),
            ("diagnostic", "1", "Number"),
        ] {
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                let tag = format!("/*#{marker}*/");
                let offset = source.find(&tag).unwrap() + tag.len();
                let mut request = TypeRequest::new(TypeQuery::At {
                    file: fixture.path("cases.ts"),
                    position: position(source, offset),
                });
                request.expand = expand;
                request.depth = depth;
                let answer = project.type_of(request);
                if config == "supplied.json" {
                    let Ok(TypeAnswer::Selected(result)) = answer else {
                        panic!("{config}/{marker}: {answer:?}")
                    };
                    assert_eq!(result.outcome, TypeOutcome::Found);
                    assert_eq!(result.description.summary, expected);
                    assert!(result.issues.is_empty());
                } else {
                    let Err(AnalysisError::Semantic(error)) = answer else {
                        panic!("{config}/{marker}: {answer:?}")
                    };
                    assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
                    assert_eq!(error.reason, SemanticFailureReason::ErrorType.into());
                    assert_eq!(
                        error.message,
                        format!("global type '{global}' dependency consumed compiler recovery")
                    );
                    assert_eq!(
                        error.path.as_deref(),
                        Some(fixture.path("cases.ts").canonicalize().unwrap().as_path())
                    );
                    let consumer = if marker == "diagnostic" {
                        source.find("1 satisfies string").unwrap()
                    } else {
                        offset
                    };
                    assert_eq!(
                        error.position,
                        Some(position(source, consumer)),
                        "{config}/{marker}: {error:?}"
                    );
                    let cause = &error.causes[0];
                    if config == "tsconfig.json" {
                        assert_eq!(cause.reason, SemanticFailureReason::UnresolvedSymbol.into());
                        assert_eq!(
                            cause.message,
                            format!("Cannot find global type '{global}'.")
                        );
                        assert_eq!(cause.location, None);
                    } else {
                        assert_eq!(cause.reason, SemanticFailureReason::ErrorType.into());
                        let wrong = include_str!(
                            "../fixtures/types/type-presentation-reduction/wrong.d.ts"
                        );
                        let location = cause.location.as_ref().unwrap();
                        assert_eq!(location.file, "wrong.d.ts");
                        assert_eq!(location.start, position(wrong, wrong.find(global).unwrap()));
                        assert_eq!(
                            cause.message,
                            if global == "Number" {
                                "Global type 'Number' must be a class or interface type.".to_owned()
                            } else {
                                format!("Global type '{global}' must have 0 type parameter(s).")
                            }
                        );
                    }
                }
            }
        }
    }
    for (config, global) in [("tsconfig.json", true), ("supplied.json", false)] {
        let project = fixture.load_config(config);
        let tag = "/*#independent*/";
        let answer = project.type_of(TypeRequest::new(TypeQuery::At {
            file: fixture.path("cases.ts"),
            position: position(source, source.find(tag).unwrap() + tag.len()),
        }));
        let Err(AnalysisError::Semantic(error)) = answer else {
            panic!("{answer:?}")
        };
        assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
        if global {
            assert_eq!(error.reason, SemanticFailureReason::ErrorType.into());
            assert_eq!(
                error.message,
                "global type 'String' dependency consumed compiler recovery"
            );
            assert_eq!(error.causes[0].message, "Cannot find global type 'String'.");
            assert_eq!(
                error.causes[1].reason,
                SemanticFailureReason::UnresolvedSymbol.into()
            );
            assert_eq!(
                error.causes[1].location.as_ref().unwrap().start,
                position(source, source.find("MissingDisplay").unwrap())
            );
        } else {
            assert_eq!(error.reason, SemanticFailureReason::UnresolvedSymbol.into());
            assert_eq!(
                error.position,
                Some(position(source, source.find("MissingDisplay").unwrap()))
            );
        }
    }
    for config in ["augmentation-missing.json", "augmentation-supplied.json"] {
        let project = fixture.load_config(config);
        let tag = "/*#constrained*/";
        let answer = project.type_of(TypeRequest::new(TypeQuery::At {
            file: fixture.path("cases.ts"),
            position: position(source, source.find(tag).unwrap() + tag.len()),
        }));
        if config == "augmentation-missing.json" {
            let Err(AnalysisError::Semantic(error)) = answer else {
                panic!("{answer:?}")
            };
            assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
            assert_eq!(error.reason, SemanticFailureReason::ErrorType.into());
            assert_eq!(
                error.message,
                "global type 'Object' dependency consumed compiler recovery"
            );
            assert_eq!(error.causes[0].message, "Cannot find global type 'Object'.");
        } else {
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!("{answer:?}")
            };
            assert_eq!(result.outcome, TypeOutcome::Found);
            assert_eq!(result.description.summary, "U & \"ready\"");
        }
    }
}

#[test]
fn native_discriminant_alternatives_and_distributed_origin_keep_their_spelling() {
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/types/type-presentation-reduction"),
    );
    let source = include_str!("../fixtures/types/type-presentation-reduction/cases.ts");
    let project = fixture.load_config("supplied.json");
    for (marker, expected) in [
        ("nonliteral", "{ value: string; } & { value: number; }"),
        ("private", "never"),
        ("origin", "(A | { c: boolean; }) & (B | { d: bigint; })"),
    ] {
        let tag = format!("/*#{marker}*/");
        let answer = project.type_of(TypeRequest::new(TypeQuery::At {
            file: fixture.path("cases.ts"),
            position: position(source, source.find(&tag).unwrap() + tag.len()),
        }));
        let Ok(TypeAnswer::Selected(result)) = answer else {
            panic!("{answer:?}")
        };
        assert_eq!(result.outcome, TypeOutcome::Found);
        assert_eq!(result.description.summary, expected);
        assert!(result.issues.is_empty());
    }
}
