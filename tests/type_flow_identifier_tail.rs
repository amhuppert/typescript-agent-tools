//! Identifier completion after ordinary native flow-limit recovery.
//! The pinned 32-row native oracle owns summaries and acquisition order.
mod support;
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

#[test]
fn already_disabled_identifier_tail_retains_its_index_dependency() {
    let descriptor: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/types/flow-identifier-tail/cases.json"
    ))
    .unwrap();
    let depth: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/types/flow-families/depth/cases.json"
    ))
    .unwrap();
    let mut cases = Vec::new();
    for row in depth["cases"].as_array().unwrap().iter().take(4) {
        let count = row["count"].as_u64().unwrap() as usize;
        cases.push((
            row["name"].as_str().unwrap().to_owned(),
            String::new(),
            count,
            format!(
                "{}{}{}",
                depth["prefix"].as_str().unwrap(),
                row["line"].as_str().unwrap().repeat(count),
                depth["suffix"].as_str().unwrap()
            ),
        ));
    }
    for family in descriptor["families"].as_array().unwrap() {
        for count in [1999, 2000, 2001, 4000] {
            let name = family["name"].as_str().unwrap();
            let line = if count == 4000 { "assignment" } else { "guard" };
            cases.push((
                format!("{name}{count}"),
                name.to_owned(),
                count,
                format!(
                    "{}{}{}{}",
                    descriptor["prefix"].as_str().unwrap(),
                    descriptor[line].as_str().unwrap().repeat(count),
                    descriptor["receiver"].as_str().unwrap(),
                    family["suffix"].as_str().unwrap()
                ),
            ));
        }
    }
    assert_eq!(cases.len(), 16);
    let mut calls = 0;
    let mut differences = Vec::new();
    for strict in [true, false] {
        for (name, family, count, source) in &cases {
            let config = serde_json::json!({"compilerOptions": {"strict": strict, "noLib": true}, "files": ["flow.ts"]}).to_string();
            let fixture = Fixture::new(&[("flow.ts", source), ("tsconfig.json", &config)]);
            let project = fixture.load_config("tsconfig.json");
            let selected = source.find("/*#query*/").unwrap() + "/*#query*/".len();
            let failed = *count >= 2000 && *count < 4000;
            for expand in [false, true] {
                // Each public call owns fresh evaluator state; the initializer
                // and receiver must run in this one call, never a prior call.
                let answer = project.type_of(TypeRequest {
                    query: TypeQuery::At {
                        file: fixture.path("flow.ts"),
                        position: position(source, selected),
                    },
                    expand,
                    depth: 2,
                });
                calls += 1;
                match answer {
                    Err(AnalysisError::Semantic(error)) => {
                        assert!(failed, "{name}/{strict}: {error:?}");
                        assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
                        assert_eq!(error.reason, SemanticFailureReason::ErrorType.into());
                        assert_eq!(error.path, Some(fixture.path("flow.ts")));
                        let primary = if family.is_empty() {
                            selected
                        } else {
                            source.rfind("seed;").unwrap()
                        };
                        assert_eq!(error.position, Some(position(source, primary)));
                        assert!(error.omitted_causes.is_none());
                        let mut expected = Vec::new();
                        if !family.is_empty() {
                            expected.push(position(source, selected));
                        }
                        if family == "dependent" {
                            expected.push(position(source, selected + "receiver[".len()));
                        }
                        let actual: Vec<_> = error
                            .causes
                            .iter()
                            .map(|cause| {
                                assert_eq!(cause.reason, SemanticFailureReason::ErrorType.into());
                                let location = cause.location.as_ref().unwrap();
                                assert_eq!(location.file, "flow.ts");
                                location.start
                            })
                            .collect();
                        if actual != expected {
                            differences.push(format!(
                                "{name}/{strict}/expand={expand}: expected {expected:?}, actual {actual:?}"
                            ));
                        }
                    }
                    Ok(TypeAnswer::Selected(result)) => {
                        assert!(!failed, "{name}/{strict}: expected whole native failure");
                        assert_eq!(result.outcome, TypeOutcome::Found);
                        assert!(result.issues.is_empty());
                        let expected = if !family.is_empty() {
                            "number"
                        } else if *count == 4000 {
                            "string"
                        } else {
                            "string | number"
                        };
                        assert_eq!(
                            result.description.summary, expected,
                            "{name}/{strict}/{expand}"
                        );
                    }
                    other => panic!("{name}/{strict}: {other:?}"),
                }
            }
        }
    }
    assert_eq!(calls, 64);
    assert!(
        differences.is_empty(),
        "missing native tail acquisitions:\n{}",
        differences.join("\n")
    );
}

#[test]
fn resolved_absent_identifiers_keep_declared_types_and_complete_their_tails() {
    // Ordinary compiler expectations, checked by the dedicated attachment oracle.
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/types/flow-identifier-attachments/cases.json"
    ))
    .unwrap();
    let cases = cases.as_array().unwrap();
    assert_eq!(cases.len(), 8);
    for strict in [true, false] {
        for row in cases {
            let name = row["name"].as_str().unwrap();
            let source = row["source"].as_str().unwrap().replace(
                "/*guards*/",
                &"if (other) throw 0;\n".repeat(row["guards"].as_u64().unwrap_or(0) as usize),
            );
            let config = serde_json::json!({"compilerOptions": {"strict": strict, "noLib": true}, "files": ["flow.ts", "values.ts"]}).to_string();
            let fixture = Fixture::new(&[
                ("flow.ts", &source),
                ("values.ts", "export let value: string | number = 1;\n"),
                ("tsconfig.json", &config),
            ]);
            let project = fixture.load_config("tsconfig.json");
            let selected = source.find("/*#query*/").unwrap() + "/*#query*/".len();
            for expand in [false, true] {
                let answer = project.type_of(TypeRequest {
                    query: TypeQuery::At {
                        file: fixture.path("flow.ts"),
                        position: position(&source, selected),
                    },
                    expand,
                    depth: 2,
                });
                let failed = matches!(name, "absentTargetRecovery" | "disabledAbsentTarget");
                if failed {
                    let Err(AnalysisError::Semantic(error)) = answer else {
                        panic!("{name}/{strict}/{expand}: expected whole failure: {answer:?}");
                    };
                    assert_eq!(error.kind, SemanticErrorKind::InvalidSemantic);
                    assert_eq!(error.path, Some(fixture.path("flow.ts")));
                    assert!(error.omitted_causes.is_none());
                    if name == "absentTargetRecovery" {
                        assert_eq!(error.reason, SemanticFailureReason::UnresolvedSymbol.into());
                        assert_eq!(
                            error.position,
                            Some(position(&source, source.find("MissingIndex").unwrap()))
                        );
                        assert!(error.causes.is_empty());
                    } else {
                        assert_eq!(error.reason, SemanticFailureReason::ErrorType.into());
                        assert_eq!(
                            error.position,
                            Some(position(&source, source.rfind("seed;").unwrap()))
                        );
                        let actual: Vec<_> = error
                            .causes
                            .iter()
                            .map(|cause| {
                                assert_eq!(cause.reason, SemanticFailureReason::ErrorType.into());
                                let location = cause.location.as_ref().unwrap();
                                assert_eq!(location.file, "flow.ts");
                                location.start
                            })
                            .collect();
                        assert_eq!(
                            actual,
                            [
                                position(&source, selected),
                                position(&source, selected + "receiver[".len()),
                            ]
                        );
                    }
                } else {
                    let Ok(TypeAnswer::Selected(result)) = answer else {
                        panic!("{name}/{strict}/{expand}: {answer:?}");
                    };
                    assert_eq!(result.outcome, TypeOutcome::Found);
                    assert!(result.issues.is_empty());
                    assert_eq!(
                        result.description.summary,
                        row["summary"].as_str().unwrap(),
                        "{name}/{strict}/{expand}"
                    );
                    assert_eq!(
                        result.target.kind,
                        if name.contains("TypeQuery") {
                            typescript_parser::types::TypeQuestion::Value
                        } else {
                            typescript_parser::types::TypeQuestion::Expression
                        }
                    );
                }
            }
        }
    }
}
