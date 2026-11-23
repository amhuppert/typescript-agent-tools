//! Ordinary async annotation checks: compiler-backed final public requests.
mod support;
use serde_json::{Value, json};
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind};
use typescript_parser::references::{
    ReferenceAnswer, ReferenceBaseline, ReferenceOutcome, ReferenceQuery, ReferenceRequest,
};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

fn fixture() -> Fixture {
    Fixture::copy_from_repository("fixtures/types/native-async-annotation")
}

fn read(fixture: &Fixture, file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(fixture.path(file)).unwrap()).unwrap()
}

#[test]
fn method_corpus_dependency() {
    check_member("method");
}

#[test]
fn arrow_corpus_dependency() {
    check_member("arrow");
}

fn check_member(selected: &str) {
    let fixture = fixture();
    let rows = read(&fixture, "expected-members.json");
    assert_eq!(rows.as_array().unwrap().len(), 2);
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["shape"] == selected)
        .unwrap();
    let file = row["file"].as_str().unwrap();
    let project = fixture.load_config(&format!("{selected}-member.json"));
    let answer = project
        .references(ReferenceRequest {
            query: ReferenceQuery::At {
                file: fixture.path(file),
                position: serde_json::from_value(json!({
                    "line": row["at"]["line"], "column": row["at"]["column"],
                }))
                .unwrap(),
            },
            filters: Default::default(),
        })
        .unwrap();
    let ReferenceAnswer::Selected(result) = answer else {
        panic!("{selected}: {answer:?}")
    };
    assert_eq!(
        result.outcome,
        ReferenceOutcome::Complete,
        "{selected}: {result:?}"
    );
    assert_eq!(result.coverage.status, ReferenceOutcome::Complete);
    assert_eq!(result.coverage.baseline, ReferenceBaseline::Member);
    assert!(result.coverage.gaps.is_empty(), "{selected}: {result:?}");
    assert_eq!(result.filters, Default::default());
    assert_eq!(result.unsearched_members, Default::default());
    // Preserve complete group boundaries and ranges. Unrelated candidates
    // are not invented occurrences; complete coverage has no omitted gaps.
    let actual: Vec<_> = result
        .groups
        .iter()
        .map(|group| {
            json!({
                "origins": group.declarations.iter().map(|d| &d.location).collect::<Vec<_>>(),
                "occurrences": group.occurrences.iter().map(|o| &o.location).collect::<Vec<_>>(),
            })
        })
        .collect();
    let expected: Vec<_> = row["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| {
            json!({
                "origins": group["origins"].as_array().unwrap().iter().map(|o| &o["location"]).collect::<Vec<_>>(),
                "occurrences": group["occurrences"],
            })
        })
        .collect();
    assert_eq!(actual, expected, "{selected}");
}

fn check_type(selected: &str) {
    let fixture = fixture();
    let rows = read(&fixture, "expected-types.json");
    let failures = read(&fixture, "product-failures.json");
    let rows: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["name"] == selected)
        .collect();
    assert!(!rows.is_empty(), "missing {selected}");
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let profile = row["profile"].as_str().unwrap();
        let file = row["file"].as_str().unwrap();
        let project = fixture.load_config(&format!("{name}-{profile}.json"));
        let source = std::fs::read_to_string(fixture.path(file)).unwrap();
        let key = format!("{name}-{profile}");
        for (expand, depth) in [(false, 0), (true, 0), (true, 2)] {
            let label = format!("{key}/{expand}/{depth}");
            let answer = project.type_of(TypeRequest {
                query: TypeQuery::At {
                    file: fixture.path(file),
                    position: position(
                        &source,
                        source.find("/*#query*/").unwrap() + "/*#query*/".len(),
                    ),
                },
                expand,
                depth,
            });
            if let Some(expected) = failures.get(&key) {
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!("{label}: {answer:?}")
                };
                assert_eq!(
                    error.kind,
                    SemanticErrorKind::InvalidSemantic,
                    "{label}: {error:?}"
                );
                // Compare the whole ordered cause vector, including repeats.
                let actual = json!({
                    "reason": error.reason,
                    "message": error.message,
                    "path": error.path.as_ref().map(|p| p.strip_prefix(fixture.path("").canonicalize().unwrap())
                        .unwrap().to_str().unwrap().to_owned()),
                    "start": error.position,
                    "causes": error.causes,
                    "omitted": error.omitted_causes,
                });
                assert_eq!(&actual, expected, "{label}");
            } else {
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{label}: {answer:?}")
                };
                assert_eq!(result.outcome, TypeOutcome::Found, "{label}: {result:?}");
                assert_eq!(
                    result.description.summary,
                    row["summary"].as_str().unwrap(),
                    "{label}"
                );
                assert!(!result.description.summary_truncated, "{label}");
                assert_eq!(result.description.expansion.is_some(), expand, "{label}");
                assert!(result.issues.is_empty(), "{label}: {result:?}");
                if let Some(graph) = result.description.expansion {
                    assert!(!graph.truncated, "{label}: {graph:?}");
                    assert_eq!(graph.nodes.len(), 1, "{label}: {graph:?}");
                    let node = &graph.nodes[0];
                    assert_eq!(node.summary, "1", "{label}");
                    assert!(!node.summary_truncated, "{label}");
                    assert!(node.omitted.is_none(), "{label}");
                    assert!(node.omitted_type_arguments.is_none(), "{label}");
                }
            }
        }
    }
}

macro_rules! cases {
    ($($test:ident => $name:literal),* $(,)?) => {
        $(#[test] fn $test() { check_type($name); })*
    };
}
cases! {
    void_annotation => "void",
    value_annotation => "value",
    alias_annotation => "alias",
    other_annotation => "other",
    structural_annotation => "structural",
    scalar_annotation => "scalar",
    any_annotation => "any",
    error_annotation => "error",
    checked_bad_annotation => "checked-bad",
    checked_recursive_annotation => "checked-recursive",
    quiet_nil_annotation => "quiet-nil",
    global_then_annotation => "global-then",
    awaited_missing_annotation => "awaited-missing",
    display_annotation => "display",
    display_repaired_annotation => "display-repaired",
    optional_annotation => "optional",
    method_annotation => "method",
    function_annotation => "function",
    ordinary_annotation => "ordinary",
    unannotated_annotation => "unannotated",
    generic_annotation => "generic",
}
