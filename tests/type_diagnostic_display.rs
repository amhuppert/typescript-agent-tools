//! Native diagnostic truncation affects which lazy semantic failures are read.
mod support;
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};
const SOURCE: &str = include_str!("../fixtures/types/native-diagnostic-display/cases.ts");
fn fixture() -> Fixture {
    Fixture::new(&[
        ("native-diagnostic-display/cases.ts", SOURCE),
        (
            "native-array-expressions/globals.d.ts",
            include_str!("../fixtures/types/native-array-expressions/globals.d.ts"),
        ),
        (
            "native-diagnostic-display/tsconfig.json",
            include_str!("../fixtures/types/native-diagnostic-display/tsconfig.json"),
        ),
        (
            "native-diagnostic-display/true.json",
            include_str!("../fixtures/types/native-diagnostic-display/true.json"),
        ),
        (
            "native-diagnostic-display/false.json",
            include_str!("../fixtures/types/native-diagnostic-display/false.json"),
        ),
        (
            "native-diagnostic-display/inherited.json",
            include_str!("../fixtures/types/native-diagnostic-display/inherited.json"),
        ),
        (
            "native-diagnostic-display/override.json",
            include_str!("../fixtures/types/native-diagnostic-display/override.json"),
        ),
        (
            "native-diagnostic-display/reset.json",
            include_str!("../fixtures/types/native-diagnostic-display/reset.json"),
        ),
    ])
}
fn request(fixture: &Fixture, marker: &str, expand: bool) -> TypeRequest {
    let tag = format!("/*#{marker}*/");
    TypeRequest {
        query: TypeQuery::At {
            file: fixture.path("native-diagnostic-display/cases.ts"),
            position: position(SOURCE, SOURCE.find(&tag).unwrap() + tag.len()),
        },
        expand,
        depth: 1,
    }
}
#[test]
fn native_utf8_length_boundary_and_option_inheritance_control_diagnostic_dependencies() {
    let fixture = fixture();
    let path = fixture
        .path("native-diagnostic-display/cases.ts")
        .canonicalize()
        .unwrap();
    for config in [
        "tsconfig",
        "true",
        "false",
        "inherited",
        "override",
        "reset",
    ] {
        let project = fixture.load_config(&format!("native-diagnostic-display/{config}.json"));
        for marker in [
            "under",
            "at",
            "over",
            "utf8At",
            "utf8Over",
            "first",
            "last",
            "alias",
            "healthyAfter",
            "under",
            "healthyAfter",
        ] {
            let invalid = !matches!(marker, "alias" | "healthyAfter")
                && (!matches!(marker, "over" | "utf8Over")
                    || matches!(config, "true" | "inherited"));
            for expand in [false, true] {
                let answer = project.type_of(request(&fixture, marker, expand));
                if invalid {
                    let dependency = format!("Missing_{marker}");
                    assert!(
                        matches!(&answer,Err(AnalysisError::Semantic(error)) if error.kind==SemanticErrorKind::InvalidSemantic && error.reason==SemanticFailureReason::UnresolvedSymbol.into() && error.path.as_deref()==Some(path.as_path()) && error.position==Some(position(SOURCE,SOURCE.find(&dependency).unwrap()))),
                        "{config}/{marker}/{expand}: {answer:?}"
                    );
                } else {
                    let Ok(TypeAnswer::Selected(result)) = answer else {
                        panic!("{config}/{marker}/{expand}: {answer:?}");
                    };
                    assert_eq!(
                        result.outcome,
                        TypeOutcome::Found,
                        "{config}/{marker}: {:?}",
                        result.issues
                    );
                    assert_eq!(result.description.summary, "number");
                    assert!(result.issues.is_empty());
                }
            }
        }
    }
}

#[test]
fn diagnostic_index_origins_visit_the_target_and_preserve_child_failures() {
    // Pinned by type-native-diagnostic-display-oracle.test.mjs. These are
    // preservation controls: the old extra Index entry has no side effects.
    const ORIGINS: &str = include_str!("../fixtures/types/native-diagnostic-display/origins.ts");
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/types/native-diagnostic-display"),
    );
    let project = fixture.load_config("origins.json");
    let path = fixture.path("origins.ts").canonicalize().unwrap();
    // Repeat the healthy child after recovery on the same Project to guard
    // against recovery leaking into a later request.
    for marker in ["interface", "class", "alias", "child", "recovery", "child"] {
        let tag = format!("/*#{marker}*/");
        for expand in [false, true] {
            let answer = project.type_of(TypeRequest {
                query: TypeQuery::At {
                    file: fixture.path("origins.ts"),
                    position: position(ORIGINS, ORIGINS.find(&tag).unwrap() + tag.len()),
                },
                expand,
                depth: 1,
            });
            if marker == "recovery" {
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!("{marker}/{expand}: {answer:?}");
                };
                assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
                assert_eq!(error.reason, SemanticFailureReason::UnresolvedSymbol.into());
                assert_eq!(error.path.as_deref(), Some(path.as_path()));
                assert_eq!(
                    error.position,
                    Some(position(
                        ORIGINS,
                        ORIGINS.find("Missing_originChild").unwrap()
                    ))
                );
            } else {
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{marker}/{expand}: {answer:?}");
                };
                assert_eq!(result.outcome, TypeOutcome::Found);
                assert_eq!(result.description.summary, "number");
                assert!(result.issues.is_empty());
            }
        }
    }
}
