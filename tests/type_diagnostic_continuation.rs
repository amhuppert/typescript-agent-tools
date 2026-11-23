//! Final-query continuation of recovered diagnostic preparation. Expectations
//! promote the archived P2a exact RED and its second, index witness.
mod support;
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

#[test]
fn missing_member_retains_every_diagnostic_and_access_acquisition() {
    assert_family("missing-member");
}

#[test]
fn index_retains_repeated_acquisitions_after_recovered_reduction() {
    assert_family("index");
}

fn assert_family(family: &str) {
    let fixture = Fixture::copy_from_repository("fixtures/types/diagnostic-continuation");
    let member = family == "missing-member";
    let mut failures = Vec::new();
    for repaired in [false, true] {
        let stem = format!("{family}-{}", if repaired { "repaired" } else { "failed" });
        let file = format!("{stem}.ts");
        let source = std::fs::read_to_string(fixture.path(&file)).unwrap();
        let range = |needle: &str| {
            let start = source.rfind(needle).unwrap();
            Some((
                file.as_str(),
                position(&source, start),
                position(&source, start + needle.len()),
            ))
        };
        for supplied in [false, true] {
            let name = format!("{stem}-{}", if supplied { "supplied" } else { "missing" });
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
                if !member && repaired && supplied {
                    let Ok(TypeAnswer::Selected(result)) = answer else {
                        panic!("{label}: expected healthy number: {answer:?}");
                    };
                    assert_eq!(result.outcome, TypeOutcome::Found, "{label}");
                    assert_eq!(result.description.summary, "number", "{label}");
                    assert!(result.issues.is_empty(), "{label}");
                    continue;
                }
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!("{label}: expected whole failure: {answer:?}");
                };
                let unresolved = SemanticFailureReason::UnresolvedSymbol.into();
                let error_type = SemanticFailureReason::ErrorType.into();
                let string_message = "global type 'String' dependency consumed compiler recovery";
                let (reason, message, primary) = if member {
                    (
                        error_type,
                        "native getTypeOfSymbol consumed a non-value symbol",
                        "receiver.absent",
                    )
                } else if repaired {
                    (error_type, string_message, "{ value:")
                } else {
                    (unresolved, "cannot find `MissingLater`", "MissingLater")
                };
                assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic, "{label}");
                assert_eq!(error.reason, reason, "{label}");
                assert_eq!(error.message, message, "{label}");
                assert_eq!(
                    error.path.as_deref(),
                    Some(fixture.path(&file).canonicalize().unwrap().as_path()),
                    "{label}"
                );
                assert_eq!(
                    error.position,
                    Some(position(&source, source.rfind(primary).unwrap())),
                    "{label}"
                );
                assert_eq!(error.omitted_causes, None, "{label}");
                let mut expected = Vec::new();
                if !member && !repaired {
                    expected.push((
                        unresolved,
                        "cannot find `MissingLater`",
                        range("MissingLater"),
                    ));
                }
                if !supplied {
                    if member || !repaired {
                        let consumer = if member {
                            range("absent")
                        } else {
                            let start = source.find("{ value:").unwrap();
                            Some((
                                file.as_str(),
                                position(&source, start),
                                position(&source, source.find(">();").unwrap()),
                            ))
                        };
                        expected.push((error_type, string_message, consumer));
                    }
                    expected.push((unresolved, "Cannot find global type 'String'.", None));
                }
                if !repaired {
                    // Distinct native reads retain their multiplicity.
                    for _ in 0..2 {
                        expected.push((
                            unresolved,
                            "cannot find `MissingLater`",
                            range("MissingLater"),
                        ));
                    }
                }
                if member {
                    expected.push((
                        error_type,
                        "property and applicable index signature are absent",
                        range("absent"),
                    ));
                }
                let actual = error
                    .causes
                    .iter()
                    .map(|cause| {
                        (
                            cause.reason,
                            cause.message.as_str(),
                            cause.location.as_ref().map(|location| {
                                (location.file.as_str(), location.start, location.end)
                            }),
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
    }
    assert!(
        failures.is_empty(),
        "final Project query omitted acquired causes:\n{}",
        failures.join("\n")
    );
}
