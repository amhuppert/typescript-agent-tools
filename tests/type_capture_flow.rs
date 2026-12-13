//! Final reads use actual closure and canonical last-assignment questions.
mod support;

use support::{Fixture, position};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

const SOURCE: &str = include_str!("../fixtures/types/native-capture-flow/flow.ts");
const STRICT: &str = include_str!("../fixtures/types/native-capture-flow/tsconfig.json");
const LOOSE: &str = include_str!("../fixtures/types/native-capture-flow/loose.json");

fn check(configs: &[&str], markers: &[&str], summary: &str) {
    let fixture = Fixture::new(&[
        ("flow.ts", SOURCE),
        ("tsconfig.json", STRICT),
        ("loose.json", LOOSE),
    ]);
    for &config in configs {
        let project = fixture.load_config(config);
        for marker in markers {
            let comment = format!("/*{marker}*/ ");
            let offset = SOURCE.find(&comment).unwrap() + comment.len();
            let answer = project.type_of(TypeRequest::new(TypeQuery::At {
                file: fixture.path("flow.ts"),
                position: position(SOURCE, offset),
            }));
            assert!(
                matches!(&answer, Ok(TypeAnswer::Selected(result)) if result.outcome == TypeOutcome::Found),
                "the native captured read must be found ({config}, {marker}): {answer:?}"
            );
            let TypeAnswer::Selected(result) = answer.unwrap() else {
                unreachable!()
            };
            assert_eq!(result.description.summary, summary, "{config}: {marker}");
            assert!(result.issues.is_empty());
        }
    }
}

#[test]
fn initialized_constant_mutable_and_parameter_capture_keep_scalar_identity() {
    check(
        &["tsconfig.json", "loose.json"],
        &[
            "constant-arrow",
            "constant-function",
            "mutable-arrow",
            "mutable-function",
            "parameter-no-assignment",
        ],
        "number",
    );
}

#[test]
fn later_nested_and_exported_assignments_preserve_native_capture_boundaries() {
    check(
        &["tsconfig.json", "loose.json"],
        &[
            "before-last",
            "declaration-after-last",
            "nested-assignment",
            "constant-refined-declaration",
            "exported-let",
            "module-local-let",
            "parameter-before-last",
        ],
        "string | number",
    );
}

#[test]
fn compound_assignment_positions_extend_through_the_complete_statement() {
    check(
        &["tsconfig.json", "loose.json"],
        &["compound-inside", "compound-after"],
        "string | number",
    );
}

#[test]
fn only_object_literal_and_class_expression_members_extend_constant_capture() {
    check(
        &["tsconfig.json", "loose.json"],
        &[
            "class-declaration-method",
            "class-declaration-getter",
            "class-declaration-setter",
        ],
        "string | number",
    );
    check(
        &["tsconfig.json", "loose.json"],
        &[
            "object-method",
            "object-getter",
            "object-setter",
            "class-expression-method",
            "class-expression-getter",
            "class-expression-setter",
        ],
        "number",
    );
}

#[test]
fn known_constant_or_past_last_assignment_reads_are_refined() {
    check(
        &["tsconfig.json", "loose.json"],
        &["after-last", "function-after-last", "parameter-after-last"],
        "string",
    );
    check(
        &["tsconfig.json", "loose.json"],
        &[
            "constant-refined-arrow",
            "constant-refined-expression",
            "type-only-export",
        ],
        "number",
    );
}

#[test]
fn definite_assignment_anywhere_and_compound_assignment_have_distinct_initialization() {
    check(
        &["tsconfig.json", "loose.json"],
        &[
            "definitely-assigned-before",
            "definitely-assigned-after",
            "never-initialized",
            "compound-not-definite",
        ],
        "number",
    );
}
