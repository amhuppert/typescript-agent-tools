//! The capability F flow-family goldens (`fixtures/types/flow-families`,
//! docs/flow-plan.md N0): every read of one case file, queried through
//! `Project::type_of` in each of the eleven option profiles, against the
//! pinned TypeScript 7.0.2 answer. A golden whose default display is elided
//! also records the compiler's untruncated display, which is what the
//! product's summary is.
#![allow(dead_code)]

use crate::support::{Fixture, position};
use typescript_parser::analysis::{
    AnalysisError, SemanticCause, SemanticErrorKind, SemanticFailureReason,
};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeQuestion, TypeRequest};

pub const PROFILES: [&str; 11] = [
    "tsconfig",
    "loose",
    "exact",
    "unchecked",
    "nocheck",
    "legacy",
    "implicit",
    "nullable",
    "uninitialized",
    "catchany",
    "unset",
];

/// What a golden read must produce.
#[derive(Clone, Copy)]
pub enum Expect {
    /// The compiler's answer: `Found` at the expression, no issues.
    Exact,
    /// The read consumes the error type of the unresolved name (the
    /// `occurrence`-th in the file), which TypeScript reports as TS2304: an
    /// invalid native dependency located there, never an exact answer.
    Recovery {
        missing: &'static str,
        occurrence: usize,
    },
    /// `Recovery` in every profile but `exact_in`, whose options never demand
    /// the unresolved name (without `noImplicitAny` no variable is automatic),
    /// so the golden there is an exact answer. Taken from the goldens per
    /// profile; never either answer in one profile. `error_typed` declares a
    /// recovery whose result is the error type itself (`recoveryAuto`).
    /// `then` is a second unresolved name the read acquires after `missing`
    /// (the golden's `errorTypeNodes` order): the failure stays located at
    /// `missing` and `then` is one of its causes.
    RecoveryExcept {
        missing: &'static str,
        occurrence: usize,
        exact_in: &'static [&'static str],
        error_typed: bool,
        then: Option<(&'static str, usize)>,
    },
    /// `Exact` in every profile but `prelude_in`, where the read lies inside
    /// a call that has no applicable overload there (the golden's TS2345,
    /// with no error type acquired). The request's call prelude resolves that
    /// call before the read (types design, the fresh-request prelude), and
    /// its overload recovery is a located `OverloadRecovery` failure at the
    /// call, as `tests/type_checking_prelude.rs` pins: never an answer.
    PreludeOverload { prelude_in: &'static [&'static str] },
    /// `Exact` in `exact_in`; elsewhere the read's property type reads the
    /// property inside its own inference, and the compiler's
    /// `reportCircularityError` recovery answers `any` (TS7022, not the error
    /// type). The product reports that consumed recovery as the located
    /// `CircularType` failure at the property's declaration, the first
    /// member of `class`, as `tests/type_circular.rs` and
    /// `tests/type_constant_return.rs` pin it: never an answer.
    CircularExcept {
        class: &'static str,
        exact_in: &'static [&'static str],
    },
    /// Not this file's family; `task`'s own test file asserts it.
    Elsewhere { task: &'static str },
}
use Expect::{CircularExcept, Elsewhere, Exact, PreludeOverload, Recovery, RecoveryExcept};

/// Query every golden read of `case` in the flow-families project
/// `project` (the main project is `""`, a sub-project its directory) in every
/// profile against its expectation; the golden rows must be exactly `rows`,
/// in source order, so a row cannot be dropped silently.
pub fn assert_case(project: &str, case: &str, rows: &[(&str, Expect)]) {
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixtures/types/flow-families")
            .join(project),
    );
    let file = fixture.path(case);
    let source = std::fs::read_to_string(&file).unwrap();
    let mut mismatches = Vec::new();
    for profile in PROFILES {
        let golden: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(fixture.path(&format!("expected-{profile}.json"))).unwrap(),
        )
        .unwrap();
        let golden: Vec<&serde_json::Value> = golden["reads"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["file"] == case)
            .collect();
        let names: Vec<&str> = golden
            .iter()
            .map(|row| row["name"].as_str().unwrap())
            .collect();
        let expected: Vec<&str> = rows.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, expected, "{profile}: {case} rows");
        let project = fixture.load_config(&format!("{profile}.json"));
        for (row, &(name, expect)) in golden.into_iter().zip(rows) {
            let context = format!("{profile}/{name}");
            if let Elsewhere { task } = expect {
                assert!(!task.is_empty(), "{context}");
                continue;
            }
            // Only a row declared error-typed may have an error-typed golden,
            // and only where it recovers; it is still the located failure
            // below, never an answer.
            let (expect, error_typed, then) = match expect {
                RecoveryExcept { exact_in, .. } if exact_in.contains(&profile) => {
                    (Exact, false, None)
                }
                RecoveryExcept {
                    missing,
                    occurrence,
                    error_typed,
                    then,
                    ..
                } => (
                    Recovery {
                        missing,
                        occurrence,
                    },
                    error_typed,
                    then,
                ),
                PreludeOverload { prelude_in } if !prelude_in.contains(&profile) => {
                    (Exact, false, None)
                }
                CircularExcept { exact_in, .. } if exact_in.contains(&profile) => {
                    (Exact, false, None)
                }
                expect => (expect, false, None),
            };
            assert_eq!(row["kind"], "expression", "{context}");
            assert_eq!(row["errorType"], error_typed, "{context}");
            assert_eq!(row["demandFailures"], serde_json::json!([]), "{context}");
            let at = SourcePosition {
                line: row["at"]["line"].as_u64().unwrap() as usize,
                column: row["at"]["column"].as_u64().unwrap() as usize,
            };
            let summary = row["untruncatedSummary"]
                .as_str()
                .unwrap_or_else(|| row["summary"].as_str().unwrap());
            let recovered = row["errorAcquisitions"].as_u64().unwrap() > 0;
            let answer = || {
                project.type_of(TypeRequest {
                    query: TypeQuery::At {
                        file: file.clone(),
                        position: at,
                    },
                    expand: false,
                    depth: 1,
                })
            };
            let (matches, expected) = match expect {
                Elsewhere { .. } | RecoveryExcept { .. } => {
                    unreachable!("{context}: resolved above")
                }
                PreludeOverload { .. } => {
                    assert!(!recovered, "{context}: the golden consumed a recovery");
                    assert!(
                        row["codes"]
                            .as_array()
                            .unwrap()
                            .contains(&serde_json::json!(2345)),
                        "{context}: the golden's call has an applicable overload"
                    );
                    let call = statement_start(&source, at.line);
                    let answer = answer();
                    let matches = matches!(&answer, Err(AnalysisError::Semantic(error))
                    if error.kind == SemanticErrorKind::InvalidSemantic
                        && error.reason == SemanticFailureReason::OverloadRecovery.into()
                        && error.path.as_deref() == Some(file.as_path())
                        && error.position == Some(call));
                    (
                        matches.then_some(()).ok_or(answer),
                        format!("overload recovery at {}:{}", call.line, call.column),
                    )
                }
                CircularExcept { class, .. } => {
                    assert!(!recovered, "{context}: the golden consumed a recovery");
                    assert!(
                        row["codes"]
                            .as_array()
                            .unwrap()
                            .contains(&serde_json::json!(7022)),
                        "{context}: the golden reports no circularity"
                    );
                    let header = source
                        .find(&format!("class {class} {{"))
                        .unwrap_or_else(|| panic!("{context}: no class {class}"));
                    let declaration =
                        statement_start(&source, source[..header].matches('\n').count() + 2);
                    let answer = answer();
                    let matches = matches!(&answer, Err(AnalysisError::Semantic(error))
                    if error.kind == SemanticErrorKind::InvalidSemantic
                        && error.reason == SemanticFailureReason::CircularType.into()
                        && error.path.as_deref() == Some(file.as_path())
                        && error.position == Some(declaration)
                        && error.causes.iter().all(|cause| {
                            cause.reason == SemanticFailureReason::CircularType.into()
                        }));
                    (
                        matches.then_some(()).ok_or(answer),
                        format!("circularity at {}:{}", declaration.line, declaration.column),
                    )
                }
                Exact => {
                    assert!(!recovered, "{context}: the golden consumed a recovery");
                    let answer = answer();
                    (
                        found(&answer, summary).then_some(()).ok_or(answer),
                        format!("`{summary}`"),
                    )
                }
                Recovery {
                    missing,
                    occurrence,
                } => {
                    // TypeScript reports the unresolved name (TS2304) and
                    // answers with the type the recovery leaves.
                    assert!(recovered, "{context}: the golden consumed no recovery");
                    assert!(
                        row["codes"]
                            .as_array()
                            .unwrap()
                            .contains(&serde_json::json!(2304)),
                        "{context}"
                    );
                    let site = identifier(&source, missing, occurrence)
                        .unwrap_or_else(|| panic!("{context}: no {missing} #{occurrence}"));
                    // A second unresolved name follows the first in the
                    // compiler's acquisition order; a single one has none.
                    let order: Vec<&str> = row
                        .get("errorTypeNodes")
                        .map(|nodes| {
                            nodes
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|node| node.as_str().unwrap())
                                .collect()
                        })
                        .unwrap_or_default();
                    assert_eq!(
                        order,
                        then.map_or(vec![], |(then, _)| vec![missing, then]),
                        "{context}: acquisition order"
                    );
                    let second = then.map(|(then, occurrence)| {
                        identifier(&source, then, occurrence)
                            .unwrap_or_else(|| panic!("{context}: no {then} #{occurrence}"))
                    });
                    // The error-typed flow returns the compiler acquired: each
                    // `/*$name*/` dependency identifier.
                    let acquired: Vec<SourcePosition> = row["acquired"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|name| {
                            let tag = format!("/*${}*/", name.as_str().unwrap());
                            position(&source, source.find(&tag).unwrap() + tag.len())
                        })
                        .collect();
                    let answer = answer();
                    // The first unresolved name is the failure; every
                    // acquisition in its causal chain is an unresolved name or
                    // an acquired error-typed dependency, never a refusal, and
                    // a second unresolved name is among them.
                    let unresolved = |cause: &SemanticCause, at: SourcePosition| {
                        cause.reason == SemanticFailureReason::UnresolvedSymbol.into()
                            && cause.location.as_ref().is_some_and(|location| {
                                location.file == case && location.start == at
                            })
                    };
                    let matches = matches!(&answer, Err(AnalysisError::Semantic(error))
                    if error.kind == SemanticErrorKind::InvalidSemantic
                        && error.reason == SemanticFailureReason::UnresolvedSymbol.into()
                        && error.path.as_deref() == Some(file.as_path())
                        && error.position == Some(site)
                        && error.omitted_causes.is_none()
                        && error.causes.iter().all(|cause| {
                            let at = cause.location.as_ref().filter(|location| location.file == case);
                            at.is_some_and(|location| if cause.reason
                                == SemanticFailureReason::UnresolvedSymbol.into()
                            {
                                location.start == site || Some(location.start) == second
                            } else {
                                cause.reason == SemanticFailureReason::ErrorType.into()
                                    && acquired.contains(&location.start)
                            })
                        })
                        && second.is_none_or(|second| {
                            error.causes.iter().any(|cause| unresolved(cause, second))
                        }));
                    (
                        matches.then_some(()).ok_or(answer),
                        format!(
                            "unresolved {missing} at {}:{} (`{summary}`)",
                            site.line, site.column
                        ),
                    )
                }
            };
            if let Err(answer) = matches {
                mismatches.push((describe(&answer), format!("{context} ({expected})")));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "{case} reads differ from the compiler:\n{}",
        report(mismatches)
    );
}

/// A `Found` expression answer with `summary` and no issues.
fn found(answer: &Result<TypeAnswer, AnalysisError>, summary: &str) -> bool {
    matches!(answer, Ok(TypeAnswer::Selected(answer))
        if answer.outcome == TypeOutcome::Found
            && answer.target.kind == TypeQuestion::Expression
            && answer.description.summary == summary
            && answer.issues.is_empty())
}

/// The first token of the statement on `line`, after indentation and block
/// comments. `PreludeOverload` expects the failing call there, which holds
/// for every row that uses it: each call begins its expression statement
/// (`(other = arr).push(2)` included); a row whose call starts elsewhere
/// needs its own position. `CircularExcept` expects the property declaration
/// on the line after its class header.
fn statement_start(source: &str, line: usize) -> SourcePosition {
    let start: usize = source
        .split_inclusive('\n')
        .take(line - 1)
        .map(str::len)
        .sum();
    let mut rest = &source[start..];
    loop {
        let trimmed = rest.trim_start_matches([' ', '\t']);
        match trimmed.strip_prefix("/*") {
            Some(comment) => rest = &comment[comment.find("*/").unwrap() + 2..],
            None => return position(source, source.len() - trimmed.len()),
        }
    }
}

/// The `occurrence`-th whole identifier `name` in `source`.
fn identifier(source: &str, name: &str, occurrence: usize) -> Option<SourcePosition> {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    source
        .match_indices(name)
        .filter(|&(offset, _)| {
            !source[..offset].ends_with(part) && !source[offset + name.len()..].starts_with(part)
        })
        .nth(occurrence)
        .map(|(offset, _)| position(source, offset))
}

/// Mismatches grouped by the product's answer, each with the reads (and their
/// expected answers) that received it.
fn report(mismatches: Vec<(String, String)>) -> String {
    let count = mismatches.len();
    let mut groups = std::collections::BTreeMap::<String, Vec<String>>::new();
    for (answer, read) in mismatches {
        groups.entry(answer).or_default().push(read);
    }
    let groups: Vec<String> = groups
        .into_iter()
        .map(|(answer, reads)| format!("got {answer}:\n  {}", reads.join(", ")))
        .collect();
    format!("{count} reads\n{}", groups.join("\n"))
}

fn describe(answer: &Result<TypeAnswer, AnalysisError>) -> String {
    match answer {
        Ok(TypeAnswer::Selected(answer)) => format!(
            "{:?} `{}` ({} issues)",
            answer.outcome,
            answer.description.summary,
            answer.issues.len()
        ),
        Err(AnalysisError::Semantic(error)) => format!(
            "{:?} {:?} at {:?}: {} ({} causes: {:?})",
            error.kind,
            error.reason,
            error.position,
            error.message,
            error.causes.len(),
            error
                .causes
                .iter()
                .map(|cause| (
                    cause.reason,
                    cause.location.as_ref().map(|location| location.start)
                ))
                .collect::<Vec<_>>()
        ),
        other => format!("{other:?}"),
    }
}
