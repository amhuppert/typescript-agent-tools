//! C-N1b: native relationships plus the deliberate JSX exclusion contract.
//! Goldens are ordinary pinned requests, never product captures.
mod support;
use serde_json::{Value, json};
use support::Fixture;
use support::service::Service;
use typescript_parser::analysis::AnalysisError;
use typescript_parser::constructs::{ConstructsAnswer, ConstructsRequest};
use typescript_parser::references::{ReferenceAnswer, ReferenceQuery, ReferenceRequest};
use typescript_parser::types::{TypeAnswer, TypeQuery, TypeRequest};

const CONTEXT: &str = "native contextual JSX acquisition requires excluded JSX typing";
const ATTRIBUTE: &str =
    "a JSX attribute relates to its props member only through deferred JSX attribute typing";
const JSX: &str = "jsx_typing_required";

fn fixture() -> Fixture {
    Fixture::copy_from_repository("fixtures/types/native-contextual-jsx-gaps")
}
fn read(fixture: &Fixture, file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(fixture.path(file)).unwrap()).unwrap()
}
fn location(file: &str, line: usize, column: usize, end_line: usize, end_column: usize) -> Value {
    json!({"file": file, "start": {"line": line, "column": column},
        "end": {"line": end_line, "column": end_column}})
}
fn gap(location: &Value, message: &str, parent: Option<Value>) -> Value {
    let mut result = json!({"reason": JSX, "location": location, "message": message});
    if let Some(parent) = parent {
        result["causes"] = json!([{"reason": JSX, "location": parent, "message": message}]);
    }
    result
}
fn member_request() -> ReferenceRequest {
    ReferenceRequest {
        query: ReferenceQuery::Name {
            name: "Props.maxCollapsedHeight".into(),
            file: None,
        },
        filters: Default::default(),
    }
}
fn member_expected(fixture: &Fixture) -> Value {
    let native = read(fixture, "expected-members.json");
    assert_eq!(native["groups"].as_array().unwrap().len(), 1);
    assert_eq!(native["codes"], json!([]));
    assert_eq!(native["demandFailures"], json!([]));
    let group = &native["groups"][0];
    let uses = group["occurrences"].as_array().unwrap();
    assert_eq!(uses.len(), 5);
    // Native membership does not make a deliberately excluded location a match.
    // The two ordinary reads survive; the nested prelude and two simple JSX
    // attributes remain exact gaps, with distinct source-owned messages.
    json!({
        "operation": "references", "outcome": "partial",
        "project": fixture.path("tsconfig.json").canonicalize().unwrap(),
        "selection": {"name": {"name": "Props.maxCollapsedHeight", "file": null}},
        "groups": [{
            "declarations": [{"name": "maxCollapsedHeight", "location": group["origins"][0]["location"]}],
            "occurrences": [
                {"name": "maxCollapsedHeight", "location": uses[0], "roles": ["declaration"]},
                {"name": "maxCollapsedHeight", "location": uses[2], "roles": ["use"]}
            ]
        }],
        "filters": {"calls": false, "excludeTests": false},
        "coverage": {"baseline": "member", "status": "partial", "gaps": [
            gap(&uses[1], CONTEXT, Some(location("member.tsx", 7, 15, 9, 6))),
            gap(&uses[3], ATTRIBUTE, None), gap(&uses[4], ATTRIBUTE, None)
        ]},
        "unsearchedMembers": {"count": 0, "selectors": []}
    })
}

#[test]
fn corpus_shaped_member_prelude_preserves_context_reason_and_parent_range() {
    let fixture = fixture();
    let project = fixture.load();
    for _ in 0..2 {
        let answer = project.references(member_request()).unwrap();
        let ReferenceAnswer::Selected(result) = answer else {
            panic!("{answer:?}")
        };
        // Explicit wrong-reason RED at the final public gap, before the full
        // result comparison (which includes ordered causes and omission fields).
        assert_eq!(
            serde_json::to_value(result.coverage.gaps[0].reason).unwrap(),
            json!(JSX)
        );
        for gap in &result.coverage.gaps {
            assert_eq!(gap.omitted_causes, None);
        }
        assert_eq!(
            serde_json::to_value(&result).unwrap(),
            member_expected(&fixture)
        );
    }
}

fn check_type(name: &str) {
    let fixture = fixture();
    let rows = read(&fixture, "expected-types.json");
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == name)
        .unwrap();
    let project = fixture.load_config(&format!("{name}/tsconfig.json"));
    let source = std::fs::read_to_string(fixture.path(&format!("{name}/cases.tsx"))).unwrap();
    let at =
        serde_json::from_value(json!({"line": row["at"]["line"], "column": row["at"]["column"]}))
            .unwrap();
    let failure = match name {
        "jsx-expression" | "forward" => Some((JSX, CONTEXT, "{", 5, 63)),
        "spread" => Some((JSX, CONTEXT, "{...", 5, 85)),
        "yield" => Some((
            "unsupported_semantic_form",
            "native contextual yield operand acquisition is pending",
            "yield",
            5,
            81,
        )),
        "decorator" => Some((
            "unsupported_semantic_form",
            "native contextual decorator acquisition is pending",
            "@",
            6,
            1,
        )),
        "attribute" => Some((
            JSX,
            "JSX result types require deferred JSX typing",
            "<CollapsibleText",
            5,
            24,
        )),
        "attribute-string" => Some((
            "unsupported_semantic_form",
            "native semantic selection for this syntax role is pending",
            "\"text\"",
            6,
            36,
        )),
        "import" => Some((
            "unsupported_semantic_form",
            "native semantic selection for this syntax role is pending",
            "\"json\"",
            5,
            55,
        )),
        _ => None,
    };
    for expand in [false, true, false] {
        let answer = project.type_of(TypeRequest {
            query: TypeQuery::At {
                file: fixture.path(&format!("{name}/cases.tsx")),
                position: at,
            },
            expand,
            depth: 0,
        });
        if let Some((reason, message, token, line, column)) = failure {
            let Err(AnalysisError::Semantic(error)) = answer else {
                panic!("{name}: {answer:?}")
            };
            let line_text = source.lines().nth(line - 1).unwrap();
            assert!(
                line_text[column - 1..].starts_with(token),
                "{name}: expected source parent"
            );
            assert_eq!(error.causes, []);
            assert_eq!(error.omitted_causes, None);
            assert_eq!(
                serde_json::to_value(error).unwrap(),
                json!({
                    "kind": "UnsupportedSemantic", "reason": reason, "message": message,
                    "path": fixture.path(&format!("{name}/cases.tsx")).canonicalize().unwrap(),
                    "position": {"line": line, "column": column}
                }),
                "{name}"
            );
        } else {
            let Ok(TypeAnswer::Selected(result)) = answer else {
                panic!("{name}: {answer:?}")
            };
            assert_eq!(serde_json::to_value(result.outcome).unwrap(), "found");
            assert_eq!(
                result.description.summary,
                row["summary"].as_str().unwrap(),
                "{name}"
            );
            assert!(!result.description.summary_truncated);
            assert!(result.issues.is_empty());
            assert_eq!(result.description.expansion.is_some(), expand);
        }
    }
}
macro_rules! types {
    ($($test:ident => $name:literal),* $(,)?) => { $(#[test] fn $test() { check_type($name); })* };
}
types! {
    jsx_expression => "jsx-expression", forwarding => "forward", jsx_spread => "spread",
    yield_pending => "yield", decorator_pending => "decorator", import_selection_gate => "import",
    jsx_result_gate => "attribute", attribute_string_selection_gate => "attribute-string",
    opening_tag => "opening", self_closing_tag => "self-closing", no_context_demand => "no-demand",
    annotation_context => "annotation", ordinary_context => "ordinary",
}

#[test]
fn construction_context_gaps_preserve_native_sites_and_spread_nonmembership() {
    let fixture = fixture();
    let native = read(&fixture, "expected-constructs.json");
    let literals = native["literals"].as_array().unwrap();
    assert_eq!(literals.len(), 3);
    assert_eq!(literals[0]["context"], "Options");
    assert_eq!(literals[1]["context"], "Options");
    assert_eq!(literals[2]["context"], "Props");
    let project = fixture.load_config("constructs/tsconfig.json");
    for all in [false, true, false] {
        let mut request = ConstructsRequest::new(TypeQuery::Name {
            name: "Options".into(),
            file: None,
        });
        request.filters.all_literals = all;
        let answer = project.constructs(request).unwrap();
        let ConstructsAnswer::Selected(result) = answer else {
            panic!("{answer:?}")
        };
        let mut gaps = vec![gap(
            &literals[1]["location"],
            CONTEXT,
            Some(location("cases.tsx", 6, 39, 6, 53)),
        )];
        if all {
            gaps.push(gap(
                &literals[2]["location"],
                CONTEXT,
                Some(location("cases.tsx", 6, 54, 6, 82)),
            ));
        }
        for gap in &result.coverage.gaps {
            assert_eq!(gap.omitted_causes, None);
        }
        let value = serde_json::to_value(result).unwrap();
        assert_eq!(value["outcome"], "partial");
        assert_eq!(
            value["coverage"],
            json!({"status": "partial", "universe": if all {"all"} else {"target_keys"},
            "literals": 3, "examined": if all {3} else {2}, "sites": 1, "gaps": gaps})
        );
        assert_eq!(
            value["sites"],
            json!([{
                "location": literals[0]["location"], "contextualType": {"summary": "Options", "summaryTruncated": false},
                "constructs": [{"alternative": "a0", "summary": "Options", "summaryTruncated": false, "lacks": []}]
            }])
        );
    }
}

#[test]
fn direct_and_service_deliver_the_same_complete_partial_json_and_text() {
    let service = Service::of(fixture());
    let args = ["--references", "--name", "Props.maxCollapsedHeight"];
    let json_output = service.both(&[args[0], args[1], args[2], "--json"]);
    let expected_json = member_expected(&service.fixture);
    let before = service.stable_status();
    assert_eq!(before["generation"], 1);
    let output = service.both(&args);
    let root = service.fixture.root.canonicalize().unwrap();
    let config = root.join("tsconfig.json").display().to_string();
    let expected = format!(
        "tsconfig.json: `Props.maxCollapsedHeight` 1 group, 2 occurrences in 1 file; coverage member, partial\n\
        gap member.tsx:8:29: {JSX}: {CONTEXT}\n  cause member.tsx:7:15: {JSX}: {CONTEXT}\n\
        gap member.tsx:13:33: {JSX}: {ATTRIBUTE}\ngap member.tsx:14:33: {JSX}: {ATTRIBUTE}\n\
        group 1: maxCollapsedHeight, declared at member.tsx:2:28\n\
        member.tsx:2:28 declaration maxCollapsedHeight\nmember.tsx:12:7 use maxCollapsedHeight\n"
    );
    assert_eq!(service.stable_status(), before);
    let pid = before["pid"].as_u64().unwrap();
    assert!(service.run(&["--references-stop"]).status.success());
    assert_eq!(service.status()["running"], false);
    let runtime = service.runtime.clone();
    drop(service);
    assert!(!runtime.exists());
    assert!(!root.exists());
    assert_eq!(json_output.status.code(), Some(1));
    assert!(json_output.stderr.is_empty());
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&json_output.stdout).unwrap(),
        expected_json
    );
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    println!(
        "C-N1b service pid {pid}, config {config}, executable {}; stopped, fixture/runtime removed",
        env!("CARGO_BIN_EXE_tsparse")
    );
}
