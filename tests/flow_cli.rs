//! N8b: pinned narrowed reads through direct delivery and one live service.
//! The compiler oracle assembles the same lifecycle assets in a temporary
//! project. JSX keeps the product's explicit refusal policy.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use support::Fixture;
use support::service::Service;

const GUARDED: &str = include_str!("../fixtures/types/flow-cli/guarded.ts");
const UNGUARDED: &str = include_str!("../fixtures/types/flow-cli/unguarded.ts");
const UNRELATED: &str = include_str!("../fixtures/types/flow-cli/unrelated-before.ts");
const CHANGED: &str = include_str!("../fixtures/types/flow-cli/unrelated-after.ts");

/// Compare both entry paths, then independently check the compiler answer,
/// exact expression range, channels and live generation after each format.
fn found(service: &Service, location: &Value, summary: &str, generation: u64) -> Value {
    let file = location["file"].as_str().unwrap();
    let line = location["start"]["line"].as_u64().unwrap();
    let column = location["start"]["column"].as_u64().unwrap();
    let at = format!("{file}:{line}:{column}");
    let output = service.both(&["--type", "--at", &at, "--json"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["operation"], "type");
    assert_eq!(document["outcome"], "found");
    assert_eq!(document["target"]["kind"], "expression");
    assert_eq!(&document["target"]["location"], location);
    assert_eq!(document["type"]["summary"], summary);
    assert_eq!(document["issues"], json!([]));
    assert_eq!(service.generation(), generation);

    let output = service.both(&["--type", "--at", &at]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "TYPE\n{}:{line}:{column}\n{summary}\n",
            service.fixture.path(file).display()
        )
    );
    assert_eq!(service.generation(), generation);
    document
}

#[test]
fn narrowing_refreshes_in_one_service_after_guard_and_unrelated_edits() {
    let expected: Value =
        serde_json::from_str(include_str!("../fixtures/types/flow-cli/expected.json")).unwrap();
    assert_eq!(expected["compiler"], "7.0.2");
    let location = &expected["location"];
    let guard = "if (typeof value === \"string\")";
    assert_eq!(UNGUARDED, GUARDED.replace(guard, &" ".repeat(guard.len())));
    let marker = "/*#read*/";
    for source in [GUARDED, UNGUARDED] {
        let offset = source.find(marker).unwrap() + marker.len();
        assert_eq!(json!(support::position(source, offset)), location["start"]);
        assert_eq!(
            json!(support::position(source, offset + "value".len())),
            location["end"]
        );
    }
    assert_ne!(UNRELATED.len(), CHANGED.len());
    for config in [
        include_str!("../fixtures/types/flow-cli/tsconfig.json"),
        include_str!("../fixtures/types/flow-cli/loose.json"),
    ] {
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", config),
            (
                "globals.d.ts",
                include_str!("../fixtures/types/native-operators/globals.d.ts"),
            ),
            ("cases.ts", GUARDED),
            ("unrelated.ts", UNRELATED),
        ]));
        let guarded = expected["guarded"].as_str().unwrap();
        let unguarded = expected["unguarded"].as_str().unwrap();
        let first = found(&service, location, guarded, 1);
        assert_eq!(found(&service, location, guarded, 1), first);
        std::fs::write(service.fixture.path("cases.ts"), UNGUARDED).unwrap();
        let second = found(&service, location, unguarded, 2);
        std::fs::write(service.fixture.path("unrelated.ts"), CHANGED).unwrap();
        assert_eq!(found(&service, location, unguarded, 3), second);
        assert_eq!(found(&service, location, unguarded, 3), second);
    }
}

#[test]
fn jsx_refusal_preserves_its_dependency_location_and_the_healthy_generation() {
    let source = include_str!("../fixtures/types/flow-families/jsx/cases.tsx");
    let service = Service::of(Fixture::new(&[
        (
            "tsconfig.json",
            include_str!("../fixtures/types/flow-families/jsx/tsconfig.json"),
        ),
        (
            "globals.d.ts",
            include_str!("../fixtures/types/flow-families/jsx/globals.d.ts"),
        ),
        ("cases.tsx", source),
    ]));
    let golden: Value = serde_json::from_str(include_str!(
        "../fixtures/types/flow-families/jsx/expected-tsconfig.json"
    ))
    .unwrap();
    assert_eq!(golden["compiler"], "7.0.2");
    let read = |name: &str| {
        golden["reads"]
            .as_array()
            .unwrap()
            .iter()
            .find(|read| read["name"] == name)
            .unwrap()
    };
    let independent = read("jsxIndependent");
    assert_eq!(independent["summary"], "string");
    let start = &independent["at"];
    let location = json!({
        "file": independent["file"], "start": start,
        "end": {"line": start["line"], "column": start["column"].as_u64().unwrap() + "value".len() as u64}
    });
    let first = found(
        &service,
        &location,
        independent["summary"].as_str().unwrap(),
        1,
    );
    let refused = read("jsxNarrowed");
    // Native's Element is deliberately outside the admitted product profile.
    assert_eq!(refused["summary"], "Element");
    let at = format!(
        "cases.tsx:{}:{}",
        refused["at"]["line"], refused["at"]["column"]
    );
    let position = support::position(source, source.find("<div />").unwrap());
    let message = "JSX result types require deferred JSX typing";
    let output = service.both(&["--type", "--at", &at, "--json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(document["operation"], "type");
    assert_eq!(document["outcome"], "error");
    assert_eq!(
        document["error"],
        json!({
            "kind": "UnsupportedSemantic", "reason": "jsx_typing_required",
            "message": message, "path": service.fixture.path("cases.tsx"),
            "position": position
        })
    );
    assert_eq!(service.generation(), 1);
    let output = service.both(&["--type", "--at", &at]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!(
            "{}:{}:{}: {message}\n",
            service.fixture.path("cases.tsx").display(),
            position.line,
            position.column
        )
    );
    assert_eq!(service.generation(), 1);
    assert_eq!(found(&service, &location, "string", 1), first);
}
