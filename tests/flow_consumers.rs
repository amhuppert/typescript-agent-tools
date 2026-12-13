//! Capability F, N8a: semantic consumers of narrowed reads through the public
//! Project APIs. Expectations come directly from the TypeScript 7.0.2
//! flow-family goldens verified by tools/type-flow-families-oracle.test.mjs.
#[path = "support/constructs.rs"]
mod constructs_oracle;
#[path = "support/flow_families.rs"]
mod flow_families;
mod support;

use constructs_oracle::product_sites;
use serde_json::{Value, json};
use support::Fixture;
use typescript_parser::constructs::{
    ConstructsAnswer, ConstructsFilters, ConstructsOutcome, ConstructsRequest, LiteralUniverse,
};
use typescript_parser::references::{
    ReferenceAnswer, ReferenceBaseline, ReferenceFilters, ReferenceOutcome, ReferenceQuery,
    ReferenceRequest, UnsearchedMembers,
};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::TypeQuery;

fn fixture() -> Fixture {
    Fixture::existing(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/types/flow-families"),
    )
}

fn golden(fixture: &Fixture, profile: &str) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(fixture.path(&format!("expected-{profile}.json"))).unwrap(),
    )
    .unwrap()
}

fn at(row: &Value) -> SourcePosition {
    serde_json::from_value(row["at"].clone()).unwrap()
}

#[test]
fn narrowed_member_references_match_every_golden_group() {
    let fixture = fixture();
    for profile in flow_families::PROFILES {
        let golden = golden(&fixture, profile);
        let [row] = golden["members"].as_array().unwrap().as_slice() else {
            panic!("{profile}: expected the drawCircle member inventory");
        };
        assert_eq!(row["name"], "drawCircle", "{profile}");
        assert_eq!(row["demandFailures"], json!([]), "{profile}");
        let project = fixture.load_config(&format!("{profile}.json"));
        let ReferenceAnswer::Selected(result) = project
            .references(ReferenceRequest {
                query: ReferenceQuery::At {
                    file: fixture.path("cases/consumers.ts"),
                    position: at(row),
                },
                filters: Default::default(),
            })
            .unwrap_or_else(|error| panic!("{profile}: {error}"))
        else {
            panic!("{profile}: drawCircle not selected");
        };
        assert_eq!(result.filters, ReferenceFilters::default(), "{profile}");
        assert_eq!(
            result.unsearched_members,
            UnsearchedMembers::default(),
            "{profile}"
        );
        assert_eq!(result.outcome, ReferenceOutcome::Complete, "{profile}");
        assert_eq!(
            result.coverage.baseline,
            ReferenceBaseline::Member,
            "{profile}"
        );
        assert_eq!(
            result.coverage.status,
            ReferenceOutcome::Complete,
            "{profile}"
        );
        assert!(result.coverage.gaps.is_empty(), "{profile}: {result:?}");

        // Compare the complete ordered groups, retaining their boundaries.
        // Only the compiler's origin kind is outside the product vocabulary.
        let expected: Vec<Value> = row["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|group| {
                json!({
                    "origins": group["origins"].as_array().unwrap().iter()
                        .map(|origin| &origin["location"]).collect::<Vec<_>>(),
                    "occurrences": group["occurrences"],
                })
            })
            .collect();
        let actual: Vec<Value> = result
            .groups
            .iter()
            .map(|group| {
                json!({
                    "origins": group.declarations.iter().map(|origin| &origin.location).collect::<Vec<_>>(),
                    "occurrences": group.occurrences.iter().map(|occurrence| &occurrence.location).collect::<Vec<_>>(),
                })
            })
            .collect();
        assert_eq!(actual, expected, "{profile}");
    }
}

#[test]
fn narrowed_construction_sites_match_the_complete_golden_inventory() {
    let fixture = fixture();
    for profile in flow_families::PROFILES {
        let golden = golden(&fixture, profile);
        let [row] = golden["constructs"].as_array().unwrap().as_slice() else {
            panic!("{profile}: expected the ConsumerOptions construction inventory");
        };
        assert_eq!(row["name"], "ConsumerOptions", "{profile}");
        assert_eq!(row["demandFailures"], json!([]), "{profile}");
        // `codes` aggregates diagnostics across the searched project. For
        // example, implicit's TS2345 codes come from evolving.ts, not these
        // sites. Demand failures and the examined literals' recovery flags
        // below determine this consumer query's complete/no-gap contract.
        let literals = row["literals"].as_array().unwrap();
        let examined: Vec<&Value> = literals
            .iter()
            .filter(|literal| literal["examinedByDefault"].as_bool().unwrap())
            .collect();
        let mut expected_sites = Vec::new();
        for literal in &examined {
            assert_eq!(literal["contextError"], false, "{profile}: {literal}");
            if let Some(constructed) = literal.get("constructed") {
                if !constructed.as_array().unwrap().is_empty() {
                    assert_eq!(literal["literalError"], false, "{profile}: {literal}");
                    expected_sites.push(json!({
                        "at": literal["at"],
                        "context": literal["context"],
                        "constructed": constructed,
                    }));
                }
            } else {
                // The unrelated empty object is examined, but is not a site.
                assert_eq!(literal["contextIsTarget"], false, "{profile}: {literal}");
            }
        }
        let project = fixture.load_config(&format!("{profile}.json"));
        let ConstructsAnswer::Selected(result) = project
            .constructs(ConstructsRequest::new(TypeQuery::At {
                file: fixture.path("cases/consumers.ts"),
                position: at(row),
            }))
            .unwrap_or_else(|error| panic!("{profile}: {error}"))
        else {
            panic!("{profile}: ConsumerOptions not selected");
        };
        assert_eq!(result.target.summary.summary, row["target"], "{profile}");
        let alternatives: Vec<&str> = result
            .target
            .alternatives
            .iter()
            .map(|alternative| alternative.summary.summary.as_str())
            .collect();
        assert_eq!(json!(alternatives), row["alternatives"], "{profile}");
        assert_eq!(product_sites(&result), expected_sites, "{profile}");
        assert_eq!(result.filters, ConstructsFilters::default(), "{profile}");
        assert_eq!(result.outcome, ConstructsOutcome::Complete, "{profile}");
        assert_eq!(
            result.coverage.status,
            ConstructsOutcome::Complete,
            "{profile}"
        );
        assert!(result.coverage.gaps.is_empty(), "{profile}: {result:?}");
        assert_eq!(
            result.coverage.universe,
            LiteralUniverse::TargetKeys,
            "{profile}"
        );
        assert_eq!(
            json!(result.coverage.universe),
            row["universe"],
            "{profile}"
        );
        assert_eq!(result.coverage.literals, literals.len(), "{profile}");
        assert_eq!(result.coverage.examined, examined.len(), "{profile}");
        assert_eq!(result.coverage.sites, expected_sites.len(), "{profile}");
    }
}
