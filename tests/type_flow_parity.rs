//! Capability F, tasks N1 and N2 (docs/flow-plan.md): the `cases/parity.ts`
//! reads of the N0 flow families in every option profile. They cover branches
//! the admission gate masked: `getTypeAtFlowAssignment`'s
//! `containsMatchingReference` (with its function-expression continuation past
//! `isVarConstLike` declarations) and its `for (… in ref)` non-null branch,
//! `getFlowTypeOfReferenceEx`'s non-null parent rule, plus the arms the N1
//! parity audit corrected (the `hasOwnProperty` false branch, optional-chain
//! switch containment, and the exhaustive-switch cache). The `cases/definite.ts`
//! reads cover `checkIdentifier`'s definite-assignment branch and the declared
//! types the option profiles change (catch variables, unchecked element
//! access). Expected answers are the pinned TypeScript 7.0.2 goldens: every
//! read, changed or declared, is the compiler's completed
//! `getFlowTypeOfReferenceEx` result.
mod support;
use support::Fixture;
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticFailureReason};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeQuestion, TypeRequest};

const PROFILES: [&str; 11] = [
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

/// The `cases/parity.ts` markers in source order. Every one must have a golden
/// row in every profile.
const MARKERS: [&str; 32] = [
    "containsref",
    "containsrefControl",
    "continueConst",
    "continueConstArrow",
    "continueConstObject",
    "continueUsing",
    "continueAwaitUsing",
    "continueVar",
    "continueLet",
    "nonnull",
    "nonnullUndefined",
    "nonnullControl",
    "nonnullParenthesized",
    "forin",
    "forinOptionalChain",
    "forinExisting",
    "forinAfter",
    "switchOptionalChain",
    "widenedlet",
    "containsrefElement",
    "containsrefDeep",
    "containsrefUnreachable",
    "continueConstParenthesized",
    "nonnullProperty",
    "nonnullThis",
    "nonnullNever",
    "hasOwnFalseGeneric",
    "hasOwnFalseVoid",
    "switchOptionalBypass",
    "switchTypeofOptionalBypass",
    "nonnullForin",
    "nonnullBoth",
];

/// The `cases/definite.ts` markers in source order: captured and uncaptured
/// `let` before and after assignment, then the option-only rows.
const DEFINITE: [&str; 17] = [
    "letUncaptured",
    "letOneBranch",
    "letAssigned",
    "letCapturedAssignedLater",
    "letCapturedNeverAssigned",
    "letCapturedPast",
    "letDefinite",
    "letUnionUndefined",
    "letAny",
    "catchTruthy",
    "catchTypeof",
    "catchAssigned",
    "uncheckedElement",
    "uncheckedUnguarded",
    "uncheckedAssigned",
    "uncheckedArray",
    "uncheckedProperty",
];

#[test]
fn parity_reads_answer_the_pinned_compiler_type() {
    let mismatches = case_mismatches("cases/parity.ts", &MARKERS);
    assert!(
        mismatches.is_empty(),
        "parity reads differ from the compiler:\n{}",
        report(mismatches)
    );
}

#[test]
fn definite_assignment_and_option_reads_answer_the_pinned_compiler_type() {
    let mismatches = case_mismatches("cases/definite.ts", &DEFINITE);
    assert!(
        mismatches.is_empty(),
        "definite-assignment and option reads differ from the compiler:\n{}",
        report(mismatches)
    );
}

/// Query every golden read of `case` (whose markers, in source order, are
/// `markers`) in every profile; return the reads whose answer is not the
/// compiler's, each with the product's answer.
fn case_mismatches(case: &str, markers: &[&str]) -> Vec<(String, String)> {
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/types/flow-families"),
    );
    let file = fixture.path(case);
    let mut mismatches = Vec::new();
    for profile in PROFILES {
        let golden: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(fixture.path(&format!("expected-{profile}.json"))).unwrap(),
        )
        .unwrap();
        let rows: Vec<&serde_json::Value> = golden["reads"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["file"] == case)
            .collect();
        let names: Vec<&str> = rows
            .iter()
            .map(|row| row["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, markers, "{profile}: {case} rows");
        let project = fixture.load_config(&format!("{profile}.json"));
        for row in rows {
            let name = row["name"].as_str().unwrap();
            let context = format!("{profile}/{name}");
            // Recovery reads belong to their families' tasks; every row here
            // is an ordinary expression read without an error-typed dependency
            // or a native demand failure.
            assert_eq!(row["kind"], "expression", "{context}");
            assert_eq!(row["errorType"], false, "{context}");
            assert_eq!(row["flow"]["errorType"], false, "{context}");
            assert_eq!(row["acquired"], serde_json::json!([]), "{context}");
            assert_eq!(row["errorAcquisitions"], 0, "{context}");
            assert_eq!(row["demandFailures"], serde_json::json!([]), "{context}");
            let at = SourcePosition {
                line: row["at"]["line"].as_u64().unwrap() as usize,
                column: row["at"]["column"].as_u64().unwrap() as usize,
            };
            let answer = project.type_of(TypeRequest {
                query: TypeQuery::At {
                    file: file.clone(),
                    position: at,
                },
                expand: false,
                depth: 1,
            });
            let summary = row["summary"].as_str().unwrap();
            let matches = matches!(&answer, Ok(TypeAnswer::Selected(answer))
                if answer.outcome == TypeOutcome::Found
                    && answer.target.kind == TypeQuestion::Expression
                    && answer.description.summary == summary
                    && answer.issues.is_empty());
            if !matches {
                mismatches.push((describe(&answer), format!("{context} (`{summary}`)")));
            }
        }
    }
    mismatches
}

/// `isExhaustiveSwitchStatement` installs an answer only for a completed
/// computation. In the JSX project a switch's exhaustiveness depends on a
/// JSX-typed condition, which the product refuses (`jsx_typing_required`).
/// TypeScript answers `string` for both reads and both `Host` properties
/// (the switch is exhaustive). Every question of one request that needs that
/// exhaustiveness is refused: the second deferred `Host` property too, after
/// the first property's refusal interrupted the computation.
#[test]
fn an_interrupted_exhaustiveness_check_stays_a_failure_for_later_questions() {
    let fixture = Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/types/flow-families/jsx"),
    );
    let file = fixture.path("cases.tsx");
    for profile in PROFILES {
        let golden: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(fixture.path(&format!("expected-{profile}.json"))).unwrap(),
        )
        .unwrap();
        let row = |name: &str| {
            let row = golden["reads"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["name"] == name)
                .unwrap_or_else(|| panic!("{profile}: no golden row for {name}"));
            assert_eq!(row["errorType"], false, "{profile}/{name}");
            (
                SourcePosition {
                    line: row["at"]["line"].as_u64().unwrap() as usize,
                    column: row["at"]["column"].as_u64().unwrap() as usize,
                },
                row["summary"].as_str().unwrap().to_owned(),
            )
        };
        let project = fixture.load_config(&format!("{profile}.json"));
        let request = |position, expand| TypeRequest {
            query: TypeQuery::At {
                file: file.clone(),
                position,
            },
            expand,
            depth: 1,
        };
        for name in ["exhaustiveFirst", "exhaustiveSecond"] {
            let (at, summary) = row(name);
            assert_eq!(summary, "string", "{profile}/{name}");
            let answer = project.type_of(request(at, false));
            let Err(AnalysisError::Semantic(error)) = &answer else {
                panic!("{profile}/{name}: {}", describe(&answer));
            };
            assert_eq!(
                error.kind,
                SemanticErrorKind::UnsupportedSemantic,
                "{profile}/{name}"
            );
            assert_eq!(
                error.reason,
                SemanticFailureReason::JsxTypingRequired.into(),
                "{profile}/{name}"
            );
        }
        let (at, summary) = row("exhaustiveHost");
        assert_eq!(summary, "Host", "{profile}");
        let answer = project.type_of(request(at, true));
        let Ok(TypeAnswer::Selected(answer)) = &answer else {
            panic!("{profile}/exhaustiveHost: {}", describe(&answer));
        };
        assert_eq!(answer.outcome, TypeOutcome::Partial, "{profile}");
        assert_eq!(answer.description.summary, "Host", "{profile}");
        let wire = serde_json::to_value(&answer.description).unwrap();
        let nodes = wire["expansion"]["nodes"].as_array().unwrap();
        let node = |id: &serde_json::Value| {
            nodes
                .iter()
                .find(|node| &node["id"] == id)
                .unwrap_or_else(|| panic!("{profile}: no node {id}"))
        };
        let root = node(&wire["expansion"]["root"]);
        let properties: Vec<(&str, &serde_json::Value)> = root["properties"]
            .as_array()
            .unwrap()
            .iter()
            .map(|property| {
                (
                    property["key"]["name"].as_str().unwrap(),
                    node(&property["type"]["ref"]),
                )
            })
            .collect();
        assert_eq!(
            properties.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            ["first", "second"],
            "{profile}"
        );
        for (name, value) in properties {
            assert_eq!(value["kind"], "unsupported", "{profile}/{name}: {value}");
            assert_eq!(
                value["reason"], "jsx_typing_required",
                "{profile}/{name}: {value}"
            );
        }
    }
}

/// The `depth/` goldens: `getTypeAtFlowNode`'s recursion limit on a chain of
/// narrowing guards (1,999 answers the narrowed `string | number`; 2,000 and
/// 2,001 are the error type), two flat chains of 4,000 assignments that stay
/// shallow (the matching chain stops at its last assignment, the unrelated
/// one iterates to the start), and `getTypeAtFlowAssignment`'s expando
/// continuation, which is a recursive invocation rather than a tail step:
/// after 1,998 guards it is the last level the compiler allows and answers the
/// narrowed `string`, after 1,999 it reaches the limit. Sources come from the
/// depth project's recipe.
#[test]
fn depth_rows_follow_the_compiler_recursion_limit() {
    const ROWS: [&str; 7] = [
        "depthGuards1999",
        "depthGuards2000",
        "depthGuards2001",
        "depthFlat4000",
        "depthFlatUnrelated4000",
        "depthContinuation1998",
        "depthContinuation1999",
    ];
    let depth =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/types/flow-families/depth");
    let read = |name: &str| std::fs::read_to_string(depth.join(name)).unwrap();
    let recipe: serde_json::Value = serde_json::from_str(&read("cases.json")).unwrap();
    let names: Vec<&str> = recipe["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ROWS, "depth recipe cases");
    let mut mismatches = Vec::new();
    for profile in PROFILES {
        let golden: serde_json::Value =
            serde_json::from_str(&read(&format!("expected-{profile}.json"))).unwrap();
        for name in ROWS {
            let context = format!("{profile}/{name}");
            let case = recipe["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|case| case["name"] == name)
                .unwrap();
            let row = golden["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["name"] == name)
                .unwrap_or_else(|| panic!("{context}: no golden row"));
            assert_eq!(row["kind"], "expression", "{context}");
            assert_eq!(row["acquired"], serde_json::json!([]), "{context}");
            let text = format!(
                "{}{}{}",
                case["prefix"]
                    .as_str()
                    .unwrap_or_else(|| recipe["prefix"].as_str().unwrap()),
                case["line"]
                    .as_str()
                    .unwrap()
                    .repeat(case["count"].as_u64().unwrap() as usize),
                case["suffix"]
                    .as_str()
                    .unwrap_or_else(|| recipe["suffix"].as_str().unwrap())
            );
            let config = format!("{profile}.json");
            let fixture = Fixture::new(&[
                ("tsconfig.json", &read("tsconfig.json")),
                (&config, &read(&config)),
                ("globals.d.ts", &read("globals.d.ts")),
                ("cases.ts", &text),
            ]);
            let at = SourcePosition {
                line: row["at"]["line"].as_u64().unwrap() as usize,
                column: row["at"]["column"].as_u64().unwrap() as usize,
            };
            let path = fixture.path("cases.ts");
            let answer = fixture.load_config(&config).type_of(TypeRequest {
                query: TypeQuery::At {
                    file: path.clone(),
                    position: at,
                },
                expand: false,
                depth: 1,
            });
            let summary = row["summary"].as_str().unwrap();
            let matches = if row["errorType"] == true {
                // The compiler's recursion limit: the error type, reported on
                // the read's line as an invalid native dependency.
                assert_eq!(
                    row["demandFailures"],
                    serde_json::json!(["error_type"]),
                    "{context}"
                );
                matches!(&answer, Err(AnalysisError::Semantic(error))
                    if error.kind == SemanticErrorKind::InvalidSemantic
                        && error.reason == SemanticFailureReason::ErrorType.into()
                        && error.path.as_deref() == Some(path.as_path())
                        && error.position.is_some_and(|position| position.line == at.line))
            } else {
                assert_eq!(row["demandFailures"], serde_json::json!([]), "{context}");
                matches!(&answer, Ok(TypeAnswer::Selected(answer))
                    if answer.outcome == TypeOutcome::Found
                        && answer.target.kind == TypeQuestion::Expression
                        && answer.description.summary == summary
                        && answer.issues.is_empty())
            };
            if !matches {
                let expected = if row["errorType"] == true {
                    "the native depth error".to_owned()
                } else {
                    format!("`{summary}`")
                };
                mismatches.push((describe(&answer), format!("{context} ({expected})")));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "depth reads differ from the compiler:\n{}",
        report(mismatches)
    );
}

/// Mismatches grouped by the product's answer, each with the reads (and their
/// compiler answers) that received it.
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
        Err(AnalysisError::Semantic(error)) => {
            format!("{:?} {:?}: {}", error.kind, error.reason, error.message)
        }
        other => format!("{other:?}"),
    }
}
