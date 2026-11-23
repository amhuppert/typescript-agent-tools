//! Optional-chain and truthiness facts narrow their arms, and the exact intermediate facts
//! rejoin to the declared read type afterwards.
mod support;

use support::{Fixture, position};
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

const SOURCE: &str = include_str!("../fixtures/types/optional-joins/cases.ts");

fn fixture() -> Fixture {
    Fixture::new(&[
        ("cases.ts", SOURCE),
        (
            "globals.d.ts",
            include_str!("../fixtures/types/optional-joins/globals.d.ts"),
        ),
        (
            "tsconfig.json",
            include_str!("../fixtures/types/optional-joins/tsconfig.json"),
        ),
        (
            "loose.json",
            include_str!("../fixtures/types/optional-joins/loose.json"),
        ),
    ])
}

#[test]
fn optionality_and_truthiness_narrow_their_arms_and_rejoin_the_declared_type() {
    let fixture = fixture();
    for config in ["tsconfig.json", "loose.json"] {
        let project = fixture.load_config(config);
        let optional = if config == "loose.json" {
            ""
        } else {
            " | undefined"
        };
        for (name, base, narrowed) in [
            ("afterDot", "Box", false),
            ("afterElement", "Box", false),
            ("afterCall", "Handler", false),
            ("afterKeyEffect", "Box", false),
            ("afterReceiverEffect", "Box", false),
            ("falsyArm", "Box", false),
            ("afterBranch", "Box", false),
            ("narrowedArm", "Box", true),
            ("afterNullish", "string", false),
            ("afterTruthy", "string", false),
            ("truthyArm", "string", true),
        ] {
            for expand in [false, true] {
                let mut request = TypeRequest::new(TypeQuery::At {
                    file: fixture.path("cases.ts"),
                    position: position(
                        SOURCE,
                        SOURCE.find(&format!("const {name} =")).unwrap() + 6,
                    ),
                });
                request.expand = expand;
                let answer = project.type_of(request);
                let Ok(TypeAnswer::Selected(result)) = answer else {
                    panic!("{config}/{name}: {answer:?}");
                };
                assert_eq!(result.outcome, TypeOutcome::Found, "{config}/{name}");
                let summary = if narrowed {
                    base.to_owned()
                } else {
                    format!("{base}{optional}")
                };
                assert_eq!(result.description.summary, summary, "{config}/{name}");
            }
        }
    }
}
