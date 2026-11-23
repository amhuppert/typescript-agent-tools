//! N8c-delivery: existing whole failures, not compiler-failure goldens.
//! Expansion requests preserve an early whole failure. Root-acquisition failure
//! is source-predicted, not measured here; neither graph child-label execution
//! nor the caller of Model::get is established by these assertions.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::path::Path;
use std::process::Output;
use support::Fixture;
use support::service::Service;
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticResourceReason};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

// Product policy from Model::get and semantic::internal, not an observed golden.
const MESSAGE: &str = "an operation inspected an evolving array type, which has no structure";
const PROFILES: [&str; 11] = [
    "tsconfig",
    "exact",
    "unchecked",
    "nocheck",
    "legacy",
    "uninitialized",
    "catchany",
    "unset",
    "loose",
    "implicit",
    "nullable",
];
const FAILURES: [(&str, &str, usize, usize); 10] = [
    ("tsconfig", "seeds.ts", 14, 29),
    ("exact", "seeds.ts", 14, 29),
    ("unchecked", "seeds.ts", 14, 29),
    ("nocheck", "seeds.ts", 14, 29),
    ("legacy", "seeds.ts", 14, 29),
    ("uninitialized", "seeds.ts", 14, 29),
    ("catchany", "seeds.ts", 14, 29),
    ("unset", "seeds.ts", 14, 29),
    ("tsconfig", "boundaries.ts", 20, 82),
    ("tsconfig", "boundaries.ts", 21, 27),
];

fn public_error() -> Value {
    // SemanticError serializes absent path/position as null and omits empty
    // causes/omittedCauses; exact_location is private and skipped on the wire.
    json!({
        "kind": "Internal", "reason": "internal_failure", "message": MESSAGE,
        "path": null, "position": null
    })
}

fn error_document() -> Vec<u8> {
    // query::delivery passes the original CLI config spelling to
    // delivery::failure, which delegates to failure_with.
    let mut bytes = serde_json::to_vec(&json!({
        "operation": "type", "outcome": "error",
        "project": "tsconfig.json", "error": public_error()
    }))
    .unwrap();
    bytes.push(b'\n');
    bytes
}

fn fixture(profile: &str, golden: &Value) -> Fixture {
    let wrapper = format!(r#"{{"extends":"./flow-switch-boundary/{profile}.json"}}"#);
    let fixture = Fixture::new(&[("tsconfig.json", &wrapper)]);
    // The accepted golden inventories the actual source/config closure. Keep
    // nested paths (including ../flow-families) and bytes; do not flatten options.
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/types/flow-switch-boundary");
    for input in golden["inputs"].as_array().unwrap() {
        let file = input["file"].as_str().unwrap();
        let target = fixture.path("flow-switch-boundary").join(file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(source.join(file), &target).unwrap();
        assert_eq!(
            std::fs::read(source.join(file)).unwrap(),
            std::fs::read(target).unwrap()
        );
    }
    fixture
}

fn request(
    fixture: &Fixture,
    file: &str,
    line: usize,
    column: usize,
    depth: Option<usize>,
) -> TypeRequest {
    let mut request = TypeRequest::new(TypeQuery::At {
        file: fixture.path(&format!("flow-switch-boundary/{file}")),
        position: SourcePosition { line, column },
    });
    if let Some(depth) = depth {
        request.expand = true;
        request.depth = depth;
    }
    request
}

fn healthy(service: &Service, golden: &Value) {
    let file = golden["at"]["file"].as_str().unwrap();
    let line = golden["at"]["line"].as_u64().unwrap() as usize;
    let column = golden["at"]["column"].as_u64().unwrap() as usize;
    let summary = golden["summary"].as_str().unwrap();
    let mut location = golden["location"].clone();
    // Only the file prefix changes because the disposable root wraps a nested
    // profile. Start/end and target kind come from each actual golden record.
    location["file"] = json!(format!("flow-switch-boundary/{file}"));
    assert_eq!(golden["errorType"], false);
    let answer =
        service
            .fixture
            .load()
            .type_of(request(&service.fixture, file, line, column, None));
    let TypeAnswer::Selected(result) = answer.unwrap() else {
        panic!("expected a selected positive control: {golden}");
    };
    assert_eq!(result.outcome, TypeOutcome::Found);
    assert!(result.issues.is_empty());
    assert_eq!(result.description.summary, summary);
    assert_eq!(
        serde_json::to_value(result.target.kind).unwrap(),
        golden["kind"]
    );
    assert_eq!(
        serde_json::to_value(result.target.location).unwrap(),
        location
    );

    let at = format!("flow-switch-boundary/{file}:{line}:{column}");
    let output = service.both(&["--type", "--at", &at, "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["operation"], "type");
    assert_eq!(document["outcome"], "found");
    assert_eq!(document["type"]["summary"], summary);
    assert_eq!(document["issues"], json!([]));
    assert_eq!(document["target"]["kind"], golden["kind"]);
    assert_eq!(document["target"]["location"], location);
    let output = service.both(&["--type", "--at", &at]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(
        output.stdout,
        format!(
            "TYPE\n{}:{}:{}\n{summary}\n",
            service
                .fixture
                .path(location["file"].as_str().unwrap())
                .display(),
            location["start"]["line"].as_u64().unwrap(),
            location["start"]["column"].as_u64().unwrap()
        )
        .as_bytes()
    );
}

fn same_service(service: &Service, before: &Value) {
    let after = service.status();
    assert_eq!(after["running"], true);
    assert_eq!(after["pid"], before["pid"]);
    assert_eq!(after["generation"], before["generation"]);
    assert_eq!(service.generation(), 1);
}

fn text_failure(output: &Output) {
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(output.stderr, format!("{MESSAGE}\n").as_bytes());
}

fn file_output(service: &Service) {
    for direct in [false, true] {
        let route = if direct { "direct" } else { "service" };
        let run = |args: &[&str]| {
            let mut args = args.to_vec();
            if direct {
                args.push("--direct");
            }
            service.run(&args)
        };
        let at = "flow-switch-boundary/seeds.ts:14:29";
        let json_file = service.fixture.path(&format!("{route}-error.json"));
        let output = run(&[
            "--type",
            "--at",
            at,
            "--json",
            "-o",
            json_file.to_str().unwrap(),
        ]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(
            output.stdout.is_empty() && output.stderr.is_empty(),
            "{output:?}"
        );
        assert_eq!(std::fs::read(json_file).unwrap(), error_document());

        let absent = service.fixture.path(&format!("{route}-absent.txt"));
        assert!(!absent.exists());
        text_failure(&run(&[
            "--type",
            "--at",
            at,
            "-o",
            absent.to_str().unwrap(),
        ]));
        assert!(!absent.exists());
        let sentinel = service.fixture.path(&format!("{route}-sentinel.txt"));
        std::fs::write(&sentinel, b"keep this exact sentinel\n").unwrap();
        text_failure(&run(&[
            "--type",
            "--at",
            at,
            "-o",
            sentinel.to_str().unwrap(),
        ]));
        assert_eq!(
            std::fs::read(sentinel).unwrap(),
            b"keep this exact sentinel\n"
        );
    }
}

#[test]
fn existing_whole_failures_survive_q4_and_direct_service_delivery() {
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/types/flow-object-facts/expected.json"
    ))
    .unwrap();
    assert_eq!(expected["compiler"], "7.0.2");
    assert_eq!(
        expected["requestSha256"],
        "a363ad703e6ef0656b3a633165d8f3c9ad7816e19f3fbd65d4cc748f0716c444"
    );
    let rows = expected["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 91);
    let mut positives = 0;
    let mut failure_modes = 0;
    for profile in PROFILES {
        let golden = |name: &str| {
            let matching: Vec<_> = rows
                .iter()
                .filter(|row| row["profile"] == profile && row["name"] == name)
                .collect();
            assert_eq!(matching.len(), 1);
            matching[0]
        };
        let service = Service::of(fixture(profile, golden("switchTrue")));
        healthy(&service, golden("switchTrue"));
        positives += 1;
        let before = service.status();
        assert_eq!(before["running"], true);
        assert!(before["pid"].as_u64().unwrap() > 0);
        assert_eq!(before["generation"], 1);
        let project = service.fixture.load();
        for &(cell_profile, file, line, column) in &FAILURES {
            if cell_profile != profile {
                continue;
            }
            for depth in [None, Some(0), Some(2)] {
                let answer = project.type_of(request(&service.fixture, file, line, column, depth));
                let Err(AnalysisError::Semantic(error)) = answer else {
                    panic!(
                        "{profile}/{file}:{line}:{column}, depth {depth:?}: expected whole failure, got {answer:?}"
                    );
                };
                assert_eq!(error.kind, SemanticErrorKind::Internal);
                assert_eq!(error.reason, SemanticResourceReason::InternalFailure.into());
                assert_eq!(error.message, MESSAGE);
                assert_eq!(error.path, None);
                assert_eq!(error.position, None);
                assert!(error.causes.is_empty());
                assert_eq!(error.omitted_causes, None);
                assert_eq!(serde_json::to_value(error).unwrap(), public_error());
                let at = format!("flow-switch-boundary/{file}:{line}:{column}");
                let depth_text = depth.map(|depth| depth.to_string());
                let mut args = vec!["--type", "--at", &at];
                if let Some(depth) = &depth_text {
                    args.extend(["--expand", "--depth", depth]);
                }
                text_failure(&service.both(&args));
                args.push("--json");
                let output = service.both(&args);
                assert_eq!(output.status.code(), Some(2), "{output:?}");
                assert!(output.stderr.is_empty(), "{output:?}");
                assert_eq!(output.stdout, error_document());
                same_service(&service, &before);
                failure_modes += 1;
            }
        }
        if profile == "tsconfig" {
            file_output(&service);
        }
        if ["loose", "implicit", "nullable"].contains(&profile) {
            healthy(&service, golden("switchTypeof"));
            positives += 1;
        }
        healthy(&service, golden("switchTrue"));
        same_service(&service, &before);
        let runtime = service.runtime.clone();
        let root = service.fixture.root.clone();
        assert!(service.run(&["--references-stop"]).status.success());
        let stopped = service.status();
        assert_eq!(stopped["running"], false);
        assert_eq!(stopped["pid"], Value::Null);
        assert_eq!(stopped["generation"], 0);
        drop(service);
        assert!(!runtime.exists());
        assert!(!root.exists());
        println!(
            "{profile}: private runtime {} config {} pid {} generation 1 unchanged; stopped, status absent, runtime and fixture removed",
            runtime.display(),
            root.join("tsconfig.json").display(),
            before["pid"]
        );
    }
    assert_eq!(positives, 14);
    assert_eq!(failure_modes, 30);
}
