//! Public signature continuation and original graph identity contracts.
mod support;
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::types::{TypeAnswer, TypeNodeData, TypeOutcome, TypeQuery, TypeRequest};

#[test]
fn signature_summary_repaired_controls_preserve_public_contract() {
    let fixture = Fixture::copy_from_repository("fixtures/types/signature-summary-continuation");
    let rows: [(&str, &[&str]); 3] = [
        ("raw-parameters-repaired", &["R"]),
        ("raw-repaired", &[]),
        ("tuple-repaired", &[]),
    ];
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
                    if name == "raw-repaired" {
                        "(p: string, ...s: number[]) => boolean"
                    } else {
                        "(p: string, a: string, b: number) => boolean"
                    },
                    "{label}"
                );
                if expand && depth > 0 {
                    let graph = result.description.expansion.as_ref().unwrap();
                    let root = graph
                        .nodes
                        .iter()
                        .find(|node| node.id == graph.root)
                        .unwrap();
                    let TypeNodeData::Function { members } = &root.data else {
                        panic!("{label}: {root:?}");
                    };
                    let signatures = members.call_signatures.as_ref().unwrap();
                    assert_eq!(signatures.len(), 1);
                    assert_eq!(
                        signatures[0]
                            .parameters
                            .iter()
                            .map(|parameter| (parameter.name.as_str(), parameter.rest))
                            .collect::<Vec<_>>(),
                        vec![("p", false), ("s", true)],
                        "original graph inventory"
                    );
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
            // This repaired row has only R left; no later invalid acquisition.
            assert!(error.causes.is_empty(), "{label}: {error:?}");
        }
    }
}

#[test]
fn signature_summary_retains_entered_parameter_and_return_failures() {
    let fixture = Fixture::copy_from_repository("fixtures/types/signature-summary-continuation");
    let rows: [(&str, &[&str]); 8] = [
        ("raw-failed", &["S", "P", "S", "R"]),
        ("raw-rest-repaired", &["P", "R"]),
        ("raw-parameters-repaired", &["R"]),
        ("raw-repaired", &[]),
        ("tuple-failed", &["A", "P", "R"]),
        ("tuple-argument-repaired", &["P", "R"]),
        ("tuple-repaired", &[]),
        ("raw-return-tail", &["R", "Q"]),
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
                    if name == "raw-repaired" {
                        "(p: string, ...s: number[]) => boolean"
                    } else {
                        "(p: string, a: string, b: number) => boolean"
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

// New expectations are pinned by the P4b ordinary native phase controls.
#[test]
fn shared_signature_clauses_continue_to_later_members_and_overloads() {
    let fixture = Fixture::copy_from_repository("fixtures/types/signature-summary-continuation");
    let mut failures = Vec::new();
    for (name, missing, repaired) in [
        ("order", vec!["A", "B", "P", "R"], ""),
        (
            "method",
            vec!["X", "Y", "Z"],
            "{ m(x: number): string; t: boolean; }",
        ),
        (
            "construct",
            vec!["X", "Y", "Z"],
            "{ new (x: number): string; t: boolean; }",
        ),
        (
            "this",
            vec!["X", "R", "Q"],
            "{ (this: number, p: number): boolean; (q: string): boolean; }",
        ),
        // Non-error tuple identities retain accessor mode; cached annotation
        // recovery is consumed by mode, getter return and setter parameter.
        (
            "accessor",
            vec!["X", "Y", "X", "Y", "Z"],
            "{ get a(): [number]; set a(p: [string]); t: boolean; }",
        ),
        // Native read/write error gating selects plain property display.
        (
            "accessor-gated",
            vec!["X", "Y", "Z"],
            "{ get a(): number; set a(p: string); t: boolean; }",
        ),
    ] {
        for repair in [false, true] {
            if repair && repaired.is_empty() {
                continue;
            }
            let name = format!("{name}{}", if repair { "-repaired" } else { "" });
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                check_case(
                    &fixture,
                    &name,
                    &name,
                    expand,
                    depth,
                    if repair { &[] } else { &missing },
                    repaired,
                    &mut failures,
                );
            }
        }
    }
    assert!(
        failures.is_empty(),
        "shared-clause missing causes:\n{}",
        failures.join("\n")
    );
}

#[test]
fn optional_and_initialized_display_keep_the_raw_acquisition_multiplicity() {
    let fixture = Fixture::copy_from_repository("fixtures/types/signature-summary-continuation");
    let mut failures = Vec::new();
    for name in ["optional", "required-initialized", "trailing-initialized"] {
        for strict in [true, false] {
            for repair in [false, true] {
                let file = format!("{name}{}", if repair { "-repaired" } else { "" });
                let config = format!("{file}-{}", if strict { "strict" } else { "loose" });
                let summary = match (name, strict) {
                    ("optional", true) => "(p?: number | undefined) => boolean",
                    ("required-initialized", true) => {
                        "(p: number | undefined, q: number) => boolean"
                    }
                    ("required-initialized", false) => "(p: number, q: number) => boolean",
                    _ => "(p?: number) => boolean",
                };
                for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                    check_case(
                        &fixture,
                        &file,
                        &config,
                        expand,
                        depth,
                        if repair { &[] } else { &["P", "R"] },
                        summary,
                        &mut failures,
                    );
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "option missing causes:\n{}",
        failures.join("\n")
    );
}

#[test]
fn graph_signature_child_label_continues_after_a_successful_nominal_root() {
    let fixture = Fixture::copy_from_repository("fixtures/types/signature-summary-continuation");
    let mut failures = Vec::new();
    for name in ["graph", "graph-repaired"] {
        for (expand, depth) in [(false, 0), (true, 0), (true, 1), (true, 2)] {
            check_case(
                &fixture,
                name,
                name,
                expand,
                depth,
                if name == "graph" && expand && depth > 0 {
                    &["P", "R"]
                } else {
                    &[]
                },
                "Holder",
                &mut failures,
            );
        }
    }
    assert!(
        failures.is_empty(),
        "graph child-label missing causes:\n{}",
        failures.join("\n")
    );
}

#[allow(clippy::too_many_arguments)]
fn check_case(
    fixture: &Fixture,
    name: &str,
    config: &str,
    expand: bool,
    depth: usize,
    missing: &[&str],
    summary: &str,
    failures: &mut Vec<String>,
) {
    let file = format!("{name}.ts");
    let source = std::fs::read_to_string(fixture.path(&file)).unwrap();
    let answer = fixture
        .load_config(&format!("{config}.json"))
        .type_of(TypeRequest {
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
    let label = format!("{config}/{expand}/{depth}");
    if missing.is_empty() {
        let Ok(TypeAnswer::Selected(result)) = answer else {
            panic!("{label}: {answer:?}")
        };
        assert_eq!(result.outcome, TypeOutcome::Found, "{label}");
        assert!(result.issues.is_empty(), "{label}");
        assert_eq!(result.description.summary, summary, "{label}");
        assert_eq!(
            result.description.summary_truncated,
            summary == "…",
            "{label}"
        );
        assert_eq!(result.description.expansion.is_some(), expand, "{label}");
        if name.starts_with("graph") && expand {
            let graph = result.description.expansion.unwrap();
            if depth == 0 {
                assert_eq!(graph.nodes.len(), 1, "{label}");
            } else {
                assert!(
                    graph
                        .nodes
                        .iter()
                        .any(|node| node.summary == "(p: number) => boolean"),
                    "{label}: {graph:?}"
                );
            }
        }
        return;
    }
    let Err(AnalysisError::Semantic(error)) = answer else {
        panic!("{label}: {answer:?}")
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
        failures.push(format!("{label}: actual {actual:?}; expected {expected:?}"));
    }
}

#[test]
fn signature_causes_survive_complete_spelling_rollback_at_the_byte_boundary() {
    let fixture = Fixture::copy_from_repository("fixtures/types/signature-summary-continuation");
    let mut failures = Vec::new();
    // Complete repaired spellings are 511, 512 and 513 bytes. Both semantic
    // operands are entered before the last spelling exceeds the public cap.
    for size in [493, 494, 495] {
        for repair in [false, true] {
            let name = format!("rollback-{size}{}", if repair { "-repaired" } else { "" });
            let complete = format!("(p: 1) => {{ {}: 2; }}", "k".repeat(size));
            assert_eq!(complete.len(), size + 18);
            let expected = if complete.len() > 512 {
                "…"
            } else {
                &complete
            };
            for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
                check_case(
                    &fixture,
                    &name,
                    &name,
                    expand,
                    depth,
                    if repair { &[] } else { &["P", "R"] },
                    expected,
                    &mut failures,
                );
            }
        }
    }
    assert!(
        failures.is_empty(),
        "signature rollback lost causes:\n{}",
        failures.join("\n")
    );
}
