//! N8c-facts final-query proof. Positive answers come only from the separately
//! verified pinned oracle. Whole-failure controls are product contracts, not
//! native goldens; the native oracle never requests those ten cells.
mod support;

use support::Fixture;
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticResourceReason};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeQuestion, TypeRequest};

fn fixture() -> Fixture {
    Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/types/flow-switch-boundary"),
    )
}

fn expected() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../fixtures/types/flow-object-facts/expected.json"
    ))
    .unwrap()
}

fn success(profile: &str, name: &str) {
    let expected = expected();
    let row = expected["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["profile"] == profile && row["name"] == name)
        .unwrap();
    assert_eq!(row["errorType"], false);
    for stage in ["beforeSummary", "afterSummary"] {
        assert_eq!(row[stage]["errors"], serde_json::json!([]));
        assert_eq!(row[stage]["errorFlows"], serde_json::json!([]));
        assert_eq!(row[stage]["demandFailures"], serde_json::json!([]));
    }
    let fixture = fixture();
    let project = fixture.load_config(&format!("{profile}.json"));
    let answer = project.type_of(TypeRequest::new(TypeQuery::At {
        file: fixture.path(row["at"]["file"].as_str().unwrap()),
        position: SourcePosition {
            line: row["at"]["line"].as_u64().unwrap() as usize,
            column: row["at"]["column"].as_u64().unwrap() as usize,
        },
    }));
    let summary = row["summary"].as_str().unwrap();
    assert!(
        matches!(&answer, Ok(TypeAnswer::Selected(result))
            if result.outcome == TypeOutcome::Found
                && result.description.summary == summary
                && result.issues.is_empty()),
        "{profile}/{name}: expected successful `{summary}`, got {answer:?}"
    );
    let TypeAnswer::Selected(result) = answer.unwrap() else {
        unreachable!()
    };
    let kind: TypeQuestion = serde_json::from_value(row["kind"].clone()).unwrap();
    assert_eq!(result.target.kind, kind, "{profile}/{name}");
    assert_eq!(
        serde_json::to_value(result.target.location).unwrap(),
        row["location"]
    );
}

macro_rules! successes {
    ($($test:ident: ($profile:literal, $name:literal),)*) => {
        $(#[test] fn $test() { success($profile, $name); })*

        #[test]
        fn every_verified_positive_is_tested() {
            let expected = expected();
            let rows = expected["rows"].as_array().unwrap();
            let tested = vec![$(($profile, $name)),*];
            let recorded: Vec<_> = rows.iter().map(|row| (
                row["profile"].as_str().unwrap(), row["name"].as_str().unwrap()
            )).collect();
            assert_eq!(tested.len(), 91);
            assert_eq!(tested, recorded);
        }
    };
}

// AGENTS.md: failures stay failures. These exercise the final product result
// before and after the shared facts change. No native request is made here.
fn whole_failure(profile: &str, file: &str, line: usize, column: usize) {
    let fixture = fixture();
    let project = fixture.load_config(&format!("{profile}.json"));
    let answer = project.type_of(TypeRequest::new(TypeQuery::At {
        file: fixture.path(file),
        position: SourcePosition { line, column },
    }));
    assert!(
        matches!(&answer, Err(AnalysisError::Semantic(error))
            if error.kind == SemanticErrorKind::Internal
                && error.reason == SemanticResourceReason::InternalFailure.into()),
        "{profile}/{file}:{line}:{column}: expected whole Internal/internal_failure, got {answer:?}"
    );
}

macro_rules! failures {
    ($($test:ident: ($profile:literal, $file:literal, $line:literal, $column:literal),)*) => {
        $(#[test] fn $test() { whole_failure($profile, $file, $line, $column); })*
    };
}

failures! {
    failure_tsconfig_switch_typeof: ("tsconfig", "seeds.ts", 14, 29),
    failure_exact_switch_typeof: ("exact", "seeds.ts", 14, 29),
    failure_unchecked_switch_typeof: ("unchecked", "seeds.ts", 14, 29),
    failure_nocheck_switch_typeof: ("nocheck", "seeds.ts", 14, 29),
    failure_legacy_switch_typeof: ("legacy", "seeds.ts", 14, 29),
    failure_uninitialized_switch_typeof: ("uninitialized", "seeds.ts", 14, 29),
    failure_catchany_switch_typeof: ("catchany", "seeds.ts", 14, 29),
    failure_unset_switch_typeof: ("unset", "seeds.ts", 14, 29),
    failure_tsconfig_typeof_branch: ("tsconfig", "boundaries.ts", 20, 82),
    failure_tsconfig_typeof_post: ("tsconfig", "boundaries.ts", 21, 27),
}

successes! {
    tsconfig_switch_true: ("tsconfig", "switchTrue"),
    tsconfig_annotated_self: ("tsconfig", "annotatedSelf"),
    tsconfig_annotated_typeof: ("tsconfig", "annotatedTypeof"),
    tsconfig_finalized_self: ("tsconfig", "finalizedSelf"),
    tsconfig_finalized_typeof: ("tsconfig", "finalizedTypeof"),
    tsconfig_self_empty: ("tsconfig", "selfEmpty"),
    tsconfig_self_default: ("tsconfig", "selfDefault"),
    tsconfig_self_any: ("tsconfig", "selfAny"),
    tsconfig_self_never: ("tsconfig", "selfNever"),
    tsconfig_typeof_empty: ("tsconfig", "typeofEmpty"),
    tsconfig_typeof_default: ("tsconfig", "typeofDefault"),
    tsconfig_typeof_nonliteral: ("tsconfig", "typeofNonliteral"),
    tsconfig_typeof_unknown: ("tsconfig", "typeofUnknown"),
    tsconfig_typeof_empty_string: ("tsconfig", "typeofEmptyString"),
    tsconfig_declaration: ("tsconfig", "declaration"),
    tsconfig_discriminant: ("tsconfig", "discriminant"),
    tsconfig_typeof_declaration: ("tsconfig", "typeofDeclaration"),
    tsconfig_typeof_discriminant: ("tsconfig", "typeofDiscriminant"),
    loose_switch_true: ("loose", "switchTrue"),
    loose_switch_typeof: ("loose", "switchTypeof"),
    loose_switch_self: ("loose", "switchSelf"),
    loose_annotated_self: ("loose", "annotatedSelf"),
    loose_annotated_typeof: ("loose", "annotatedTypeof"),
    loose_finalized_self: ("loose", "finalizedSelf"),
    loose_finalized_typeof: ("loose", "finalizedTypeof"),
    exact_switch_true: ("exact", "switchTrue"),
    exact_annotated_self: ("exact", "annotatedSelf"),
    exact_annotated_typeof: ("exact", "annotatedTypeof"),
    exact_finalized_self: ("exact", "finalizedSelf"),
    exact_finalized_typeof: ("exact", "finalizedTypeof"),
    unchecked_switch_true: ("unchecked", "switchTrue"),
    unchecked_annotated_self: ("unchecked", "annotatedSelf"),
    unchecked_annotated_typeof: ("unchecked", "annotatedTypeof"),
    unchecked_finalized_self: ("unchecked", "finalizedSelf"),
    unchecked_finalized_typeof: ("unchecked", "finalizedTypeof"),
    nocheck_switch_true: ("nocheck", "switchTrue"),
    nocheck_annotated_self: ("nocheck", "annotatedSelf"),
    nocheck_annotated_typeof: ("nocheck", "annotatedTypeof"),
    nocheck_finalized_self: ("nocheck", "finalizedSelf"),
    nocheck_finalized_typeof: ("nocheck", "finalizedTypeof"),
    legacy_switch_true: ("legacy", "switchTrue"),
    legacy_annotated_self: ("legacy", "annotatedSelf"),
    legacy_annotated_typeof: ("legacy", "annotatedTypeof"),
    legacy_finalized_self: ("legacy", "finalizedSelf"),
    legacy_finalized_typeof: ("legacy", "finalizedTypeof"),
    implicit_switch_true: ("implicit", "switchTrue"),
    implicit_switch_typeof: ("implicit", "switchTypeof"),
    implicit_switch_self: ("implicit", "switchSelf"),
    implicit_annotated_self: ("implicit", "annotatedSelf"),
    implicit_annotated_typeof: ("implicit", "annotatedTypeof"),
    implicit_finalized_self: ("implicit", "finalizedSelf"),
    implicit_finalized_typeof: ("implicit", "finalizedTypeof"),
    nullable_switch_true: ("nullable", "switchTrue"),
    nullable_switch_typeof: ("nullable", "switchTypeof"),
    nullable_switch_self: ("nullable", "switchSelf"),
    nullable_annotated_self: ("nullable", "annotatedSelf"),
    nullable_annotated_typeof: ("nullable", "annotatedTypeof"),
    nullable_finalized_self: ("nullable", "finalizedSelf"),
    nullable_finalized_typeof: ("nullable", "finalizedTypeof"),
    nullable_self_empty: ("nullable", "selfEmpty"),
    nullable_self_default: ("nullable", "selfDefault"),
    nullable_self_any: ("nullable", "selfAny"),
    nullable_self_never: ("nullable", "selfNever"),
    nullable_typeof_empty: ("nullable", "typeofEmpty"),
    nullable_typeof_default: ("nullable", "typeofDefault"),
    nullable_typeof_nonliteral: ("nullable", "typeofNonliteral"),
    nullable_typeof_unknown: ("nullable", "typeofUnknown"),
    nullable_typeof_empty_string: ("nullable", "typeofEmptyString"),
    nullable_declaration: ("nullable", "declaration"),
    nullable_discriminant: ("nullable", "discriminant"),
    nullable_branch: ("nullable", "branch"),
    nullable_post: ("nullable", "post"),
    nullable_typeof_declaration: ("nullable", "typeofDeclaration"),
    nullable_typeof_discriminant: ("nullable", "typeofDiscriminant"),
    nullable_typeof_branch: ("nullable", "typeofBranch"),
    nullable_typeof_post: ("nullable", "typeofPost"),
    uninitialized_switch_true: ("uninitialized", "switchTrue"),
    uninitialized_annotated_self: ("uninitialized", "annotatedSelf"),
    uninitialized_annotated_typeof: ("uninitialized", "annotatedTypeof"),
    uninitialized_finalized_self: ("uninitialized", "finalizedSelf"),
    uninitialized_finalized_typeof: ("uninitialized", "finalizedTypeof"),
    catchany_switch_true: ("catchany", "switchTrue"),
    catchany_annotated_self: ("catchany", "annotatedSelf"),
    catchany_annotated_typeof: ("catchany", "annotatedTypeof"),
    catchany_finalized_self: ("catchany", "finalizedSelf"),
    catchany_finalized_typeof: ("catchany", "finalizedTypeof"),
    unset_switch_true: ("unset", "switchTrue"),
    unset_annotated_self: ("unset", "annotatedSelf"),
    unset_annotated_typeof: ("unset", "annotatedTypeof"),
    unset_finalized_self: ("unset", "finalizedSelf"),
    unset_finalized_typeof: ("unset", "finalizedTypeof"),
}
