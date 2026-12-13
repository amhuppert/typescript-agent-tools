//! Annotated generator signature checks: compiler-backed final public requests.
mod support;
use serde_json::{Value, json};
use support::{Fixture, position};
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

fn fixture() -> Fixture {
    Fixture::copy_from_repository("fixtures/types/native-generator-annotation")
}

fn read(fixture: &Fixture, file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(fixture.path(file)).unwrap()).unwrap()
}

/// One pinned-compiler row, at summary only and at expansion depths zero and
/// two. Rows listed in `product-failures.json` consume native global recovery
/// and must fail admission with exactly those causes; every other row must
/// succeed with the compiler's summary.
fn check_type(selected: &str, selected_profile: &str) {
    let fixture = fixture();
    let rows = read(&fixture, "expected-types.json");
    let failures = read(&fixture, "product-failures.json");
    let rows: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["name"] == selected && row["profile"] == selected_profile)
        .collect();
    assert_eq!(rows.len(), 1, "{selected}-{selected_profile}");
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let profile = row["profile"].as_str().unwrap();
        let file = row["file"].as_str().unwrap();
        let key = format!("{name}-{profile}");
        let project = fixture.load_config(&format!("{key}.json"));
        let source = std::fs::read_to_string(fixture.path(file)).unwrap();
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
                let summary = row["summary"].as_str().unwrap();
                assert_eq!(result.description.summary, summary, "{label}");
                assert!(!result.description.summary_truncated, "{label}");
                assert_eq!(result.description.expansion.is_some(), expand, "{label}");
                assert!(result.issues.is_empty(), "{label}: {result:?}");
                if let Some(graph) = result.description.expansion {
                    let node = &graph.nodes[0];
                    assert!(!node.summary_truncated, "{label}");
                    if summary.starts_with('(') {
                        // A function node names its declaration; its call
                        // signature's generator members exceed these depths.
                        let located = node.summary.strip_prefix(summary).unwrap_or_default();
                        assert!(located.starts_with(" ("), "{label}: {node:?}");
                    } else {
                        assert!(!graph.truncated, "{label}: {graph:?}");
                        assert_eq!(graph.nodes.len(), 1, "{label}: {graph:?}");
                        assert_eq!(node.summary, summary, "{label}");
                        assert!(node.omitted.is_none(), "{label}");
                        assert!(node.omitted_type_arguments.is_none(), "{label}");
                    }
                }
            }
        }
    }
}

#[test]
fn every_compiler_row_has_a_test() {
    let fixture = fixture();
    let rows = read(&fixture, "expected-types.json");
    let mut rows: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["name"].as_str().unwrap().to_owned(),
                row["profile"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let mut tested: Vec<_> = CASES
        .iter()
        .map(|(name, profile)| ((*name).to_owned(), (*profile).to_owned()))
        .collect();
    rows.sort();
    tested.sort();
    assert_eq!(rows, tested);
}

/// One test per (name, profile) row, so one row's failure cannot hide
/// another profile of the same file.
macro_rules! cases {
    ($($test:ident => ($name:literal, $profile:literal)),* $(,)?) => {
        const CASES: &[(&str, &str)] = &[$(($name, $profile)),*];
        $(#[test] fn $test() { check_type($name, $profile); })*
    };
}
cases! {
    sync_generator_lib => ("sync-generator", "lib"),
    async_generator_lib => ("async-generator", "lib"),
    sync_iterable_lib => ("sync-iterable", "lib"),
    sync_iterable_iterator_lib => ("sync-iterable-iterator", "lib"),
    sync_iterator_lib => ("sync-iterator", "lib"),
    async_iterable_lib => ("async-iterable", "lib"),
    async_iterable_iterator_lib => ("async-iterable-iterator", "lib"),
    async_iterator_lib => ("async-iterator", "lib"),
    sync_any_lib => ("sync-any", "lib"),
    async_any_lib => ("async-any", "lib"),
    sync_void_lib => ("sync-void", "lib"),
    sync_void_nolib => ("sync-void", "nolib"),
    async_void_lib => ("async-void", "lib"),
    async_void_nolib => ("async-void", "nolib"),
    sync_unrelated_lib => ("sync-unrelated", "lib"),
    async_unrelated_lib => ("async-unrelated", "lib"),
    bad_generator_lib => ("bad-generator", "lib"),
    yield_only_lib => ("yield-only", "lib"),
    async_sync_iterable_lib => ("async-sync-iterable", "lib"),
    sync_async_iterable_lib => ("sync-async-iterable", "lib"),
    awaited_failure_protocol => ("awaited-failure", "protocol"),
    awaited_failure_lib => ("awaited-failure", "lib"),
    async_sync_thenable_protocol => ("async-sync-thenable", "protocol"),
    cache_lib => ("cache", "lib"),
    cache_quiet_no_iterable => ("cache-quiet", "no-iterable"),
    method_lib => ("method", "lib"),
    sync_generator_nocheck => ("sync-generator", "nocheck"),
    sync_unrelated_nocheck => ("sync-unrelated", "nocheck"),
    fallback_sync_no_generator => ("fallback-sync", "no-generator"),
    fallback_async_no_generator => ("fallback-async", "no-generator"),
    fallback_sync_none => ("fallback-sync", "none"),
    fallback_async_none => ("fallback-async", "none"),
    nolib_local_nolib => ("nolib-local", "nolib"),
    sync_merged_global_lib => ("sync-merged-global", "lib"),
    async_promise_yield_lib => ("async-promise-yield", "lib"),
    async_promise_return_lib => ("async-promise-return", "lib"),
    async_promise_method_lib => ("async-promise-method", "lib"),
    async_promise_annotation_lib => ("async-promise-annotation", "lib"),
    async_function_variance_lib => ("async-function-variance", "lib"),
    async_function_variance_loose_functions => ("async-function-variance", "loose-functions"),
    async_bad_generator_lib => ("async-bad-generator", "lib"),
    async_yield_only_lib => ("async-yield-only", "lib"),
    value_sync_lib => ("value-sync", "lib"),
    value_async_lib => ("value-async", "lib"),
}
