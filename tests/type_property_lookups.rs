//! Native index applicability is observed through the final assignment read.
mod support;

use support::{Fixture, position};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

const SOURCE: &str = include_str!("../fixtures/types/native-property-lookups/cases.ts");

#[test]
fn exact_numeric_names_select_number_indexes_before_string_fallback() {
    let fixture = Fixture::new(&[
        ("cases.ts", SOURCE),
        (
            "literals.ts",
            include_str!("../fixtures/types/native-property-lookups/literals.ts"),
        ),
        (
            "globals.d.ts",
            include_str!("../fixtures/types/native-property-lookups/globals.d.ts"),
        ),
        (
            "tsconfig.json",
            include_str!("../fixtures/types/native-property-lookups/tsconfig.json"),
        ),
        (
            "loose.json",
            include_str!("../fixtures/types/native-property-lookups/loose.json"),
        ),
        (
            "unchecked.json",
            include_str!("../fixtures/types/native-property-lookups/unchecked.json"),
        ),
    ]);
    let names: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../fixtures/types/native-property-lookups/names.json"
    ))
    .unwrap();
    for config in ["tsconfig.json", "loose.json", "unchecked.json"] {
        let project = fixture.load_config(config);
        for row in &names {
            let tag = format!("/*#{}*/", row["marker"].as_str().unwrap());
            let offset = SOURCE.find(&tag).unwrap() + tag.len();
            for expand in [false, true] {
                let mut request = TypeRequest::new(TypeQuery::At {
                    file: fixture.path("cases.ts"),
                    position: position(SOURCE, offset),
                });
                request.expand = expand;
                request.depth = 2;
                let answer = project.type_of(request);
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{config}/{row:?}: {answer:?}");
                };
                // The compiler narrows a numeric name's assignment to `number`
                // except under unchecked.json; other reads keep the declared union.
                let summary = if row["numeric"].as_bool().unwrap() && config != "unchecked.json" {
                    "number"
                } else {
                    "string | number"
                };
                assert_eq!(result.outcome, TypeOutcome::Found, "{config}/{row:?}");
                assert_eq!(result.description.summary, summary, "{config}/{row:?}");
                assert!(result.issues.is_empty(), "{config}/{row:?}");
            }
        }
    }
}
