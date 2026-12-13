//! Natural repeated calls share one evaluator's diagnostic-node cache.
//! The native observer proves cache transitions; these final queries reject
//! any lost recovery or unfinished display dependency.
mod support;
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

const SOURCE: &str = include_str!("../fixtures/types/native-diagnostic-cache/cases.ts");

fn fixture() -> Fixture {
    Fixture::new(&[
        ("native-diagnostic-cache/cases.ts", SOURCE),
        (
            "native-variable-patterns/globals.d.ts",
            include_str!("../fixtures/types/native-variable-patterns/globals.d.ts"),
        ),
        (
            "native-diagnostic-cache/tsconfig.json",
            include_str!("../fixtures/types/native-diagnostic-cache/tsconfig.json"),
        ),
        (
            "native-diagnostic-cache/loose.json",
            include_str!("../fixtures/types/native-diagnostic-cache/loose.json"),
        ),
        (
            "native-diagnostic-cache/untruncated.json",
            include_str!("../fixtures/types/native-diagnostic-cache/untruncated.json"),
        ),
    ])
}

fn query(fixture: &Fixture, marker: &str, expand: bool) -> TypeRequest {
    let tag = format!("/*#{marker}*/");
    TypeRequest {
        query: TypeQuery::At {
            file: fixture.path("native-diagnostic-cache/cases.ts"),
            position: position(SOURCE, SOURCE.find(&tag).unwrap() + tag.len()),
        },
        expand,
        depth: 1,
    }
}

#[test]
fn cold_warm_and_distinct_display_scopes_retain_only_actual_overload_recovery() {
    let fixture = fixture();
    for profile in ["tsconfig", "loose", "untruncated"] {
        let project = fixture.load_config(&format!("native-diagnostic-cache/{profile}.json"));
        for marker in [
            "cold",
            "warm",
            "different",
            "longCold",
            "longWarm",
            "thisCold",
            "thisWarm",
            "recursive",
        ] {
            for expand in [false, true] {
                let answer = project.type_of(query(&fixture, marker, expand));
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!("{profile}/{marker}/{expand}: {answer:?}");
                };
                assert_eq!(
                    error.kind,
                    SemanticErrorKind::InvalidSemantic,
                    "{profile}/{marker}: {error:?}"
                );
                assert_eq!(
                    error.reason,
                    SemanticFailureReason::OverloadRecovery.into(),
                    "{profile}/{marker}: {error:?}"
                );
                assert!(error.causes.iter().all(|cause| cause.reason == SemanticFailureReason::OverloadRecovery.into()), "{profile}/{marker}: {error:?}");
                assert!(
                    error.omitted_causes.is_none(),
                    "{profile}/{marker}: {error:?}"
                );
            }
        }
    }
}

#[test]
fn cached_display_replays_the_actual_missing_annotation() {
    let fixture = fixture();
    let missing_start = SOURCE.find("MissingCache").unwrap();
    let expected = position(SOURCE, missing_start);
    let expected_end = position(SOURCE, missing_start + "MissingCache".len());
    let warm_start = SOURCE.find("take(recovered), take(recovered)").unwrap();
    let second_start = warm_start + "take(recovered), ".len();
    for profile in ["tsconfig", "loose", "untruncated"] {
        let project = fixture.load_config(&format!("native-diagnostic-cache/{profile}.json"));
        for marker in ["recoveredCold", "recoveredWarm"] {
            let warm = marker == "recoveredWarm";
            let call_start = if warm {
                warm_start
            } else {
                SOURCE.find("take(recovered /*#recoveredCold*/").unwrap()
            };
            for expand in [false, true] {
                let answer = project.type_of(query(&fixture, marker, expand));
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!("{profile}/{marker}/{expand}: {answer:?}");
                };
                assert_eq!(
                    error.kind,
                    SemanticErrorKind::InvalidSemantic,
                    "{profile}/{marker}: {error:?}"
                );
                assert_eq!(
                    error.reason,
                    SemanticFailureReason::OverloadRecovery.into(),
                    "{profile}/{marker}: {error:?}"
                );
                assert_eq!(
                    error.position,
                    Some(position(SOURCE, call_start)),
                    "{profile}/{marker}: {error:?}"
                );
                // Each display retains five actual acquisitions. The second
                // call also reads the first Failed relation twice, once before
                // and once after its overload marker. See the native trace and
                // slot accounting in docs/types-diagnostic-cache-evidence.md.
                let retained_missing = if warm { 15 } else { 10 };
                assert_eq!(
                    error.causes.len(),
                    retained_missing + usize::from(warm),
                    "{profile}/{marker}: {error:?}"
                );
                for (index, cause) in error.causes.iter().enumerate() {
                    let location = cause.location.as_ref().expect("actual dependency range");
                    assert_eq!(location.file, "cases.ts");
                    if index < retained_missing {
                        assert_eq!(
                            cause.reason,
                            SemanticFailureReason::UnresolvedSymbol.into(),
                            "{profile}/{marker}: {error:?}"
                        );
                        assert_eq!(location.start, expected, "{profile}/{marker}: {error:?}");
                        assert_eq!(location.end, expected_end, "{profile}/{marker}: {error:?}");
                    } else {
                        assert_eq!(
                            cause.reason,
                            SemanticFailureReason::OverloadRecovery.into(),
                            "{profile}/{marker}: {error:?}"
                        );
                        assert_eq!(
                            location.start,
                            position(SOURCE, second_start),
                            "{profile}/{marker}: {error:?}"
                        );
                        assert_eq!(
                            location.end,
                            position(SOURCE, second_start + "take(recovered)".len()),
                            "{profile}/{marker}: {error:?}"
                        );
                    }
                }
                assert_eq!(
                    error.omitted_causes,
                    warm.then_some(15),
                    "{profile}/{marker}: {error:?}"
                );
            }
        }
    }
}

#[test]
fn equal_byte_qualification_and_compatible_control_preserve_checked_result() {
    let fixture = fixture();
    for profile in ["tsconfig", "loose", "untruncated"] {
        let project = fixture.load_config(&format!("native-diagnostic-cache/{profile}.json"));
        for marker in ["sameBytes", "equalControl"] {
            for expand in [false, true] {
                let answer = project.type_of(query(&fixture, marker, expand));
                let Ok(TypeAnswer::Selected(answer)) = answer else {
                    panic!("{profile}/{marker}/{expand}: {answer:?}");
                };
                assert_eq!(answer.outcome, TypeOutcome::Found);
                assert_eq!(answer.description.summary, "\"checked\"");
                assert!(answer.issues.is_empty());
            }
        }
    }
}

#[test]
fn completed_reduction_recovery_survives_same_evaluator_cache_replay() {
    let source = include_str!("../fixtures/types/native-diagnostic-cache/reduction.ts");
    let fixture = Fixture::new(&[
        ("native-diagnostic-cache/reduction.ts", source),
        (
            "native-diagnostic-cache/reduction.json",
            include_str!("../fixtures/types/native-diagnostic-cache/reduction.json"),
        ),
        (
            "diagnostic-continuation/globals.d.ts",
            include_str!("../fixtures/types/diagnostic-continuation/globals.d.ts"),
        ),
    ]);
    let project = fixture.load_config("native-diagnostic-cache/reduction.json");
    let first = source.find("take(reduced)").unwrap();
    let second = source.rfind("take(reduced)").unwrap();
    for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
        let answer = project.type_of(TypeRequest {
            query: TypeQuery::At {
                file: fixture.path("native-diagnostic-cache/reduction.ts"),
                position: position(
                    source,
                    source.find("/*#reductionWarm*/").unwrap() + "/*#reductionWarm*/".len(),
                ),
            },
            expand,
            depth,
        });
        let Err(AnalysisError::Semantic(error)) = answer else {
            panic!("{expand}/{depth}: {answer:?}");
        };
        assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
        assert_eq!(error.reason, SemanticFailureReason::OverloadRecovery.into());
        assert_eq!(error.position, Some(position(source, first)));
        assert_eq!(error.causes.len(), 13, "{error:?}");
        assert_eq!(error.omitted_causes, None);
        // Four displays plus two failed-relation reads each carry the String
        // pair. The second selection reads the first relation before its own
        // overload marker; the reporting wrapper reads it again afterward.
        for (index, cause) in error.causes.iter().enumerate() {
            if index == 6 {
                assert_eq!(cause.reason, SemanticFailureReason::OverloadRecovery.into());
                let location = cause.location.as_ref().unwrap();
                assert_eq!(location.file, "reduction.ts");
                assert_eq!(location.start, position(source, second));
                assert_eq!(
                    location.end,
                    position(source, second + "take(reduced)".len())
                );
            } else if (index - usize::from(index > 6)) % 2 == 1 {
                assert_eq!(cause.reason, SemanticFailureReason::UnresolvedSymbol.into());
                assert_eq!(cause.message, "Cannot find global type 'String'.");
                assert_eq!(cause.location, None);
            } else {
                assert_eq!(cause.reason, SemanticFailureReason::ErrorType.into());
                assert_eq!(
                    cause.message,
                    "global type 'String' dependency consumed compiler recovery"
                );
                let location = cause.location.as_ref().unwrap();
                assert_eq!(location.file, "reduction.ts");
                // The global owner attaches the actual argument consumer at
                // acquisition. Cache replay preserves that concrete range;
                // observe_recovery binds only unbound markers on returned copies.
                let start = first + "take(".len();
                assert_eq!(
                    location.start,
                    position(source, start),
                    "cause {index}: {error:?}"
                );
                assert_eq!(location.end, position(source, start + "reduced".len()));
            }
        }
    }
}
