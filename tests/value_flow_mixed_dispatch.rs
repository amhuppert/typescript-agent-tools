//! Interface types do not manufacture dispatch targets.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::value_flow::Direction;

const TEXT: &str = include_str!("../fixtures/value-flow/mixed-dispatch/main.ts");

#[test]
fn mixed_dispatch_enters_only_flowing_bodies_with_payload_and_actual_this() {
    let service = support::service::Service::modules(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"noLib":true},"files":["app.ts"]}"#,
        ),
        ("app.ts", TEXT),
    ]);
    let p = service.fixture.load();
    for name in [
        "structuralInput",
        "declaredInput",
        "structuralResult",
        "declaredResult",
        "structuralStored",
        "declaredStored",
    ] {
        let result = selected(
            &p,
            if name.ends_with("Input") {
                rows::at(
                    &service.fixture,
                    "app.ts",
                    TEXT,
                    &format!("{name}: any"),
                    name,
                )
            } else {
                named(name)
            },
            Direction::Sources,
        );
        assert!(result.coverage.unknowns.is_empty(), "{name}: {result:?}");
        assert_eq!(result.results.len(), 1, "{name}: {result:?}");
        let origin = &result.results[0];
        assert_eq!(
            rows::spelled(&service.fixture, &origin.site.location),
            "app.ts:2 {tag: \"payload\"}"
        );
        assert!(
            origin.path.iter().any(|step| step.step == "argument"),
            "{name}: {origin:?}"
        );
    }
    for (context, kind, spelling) in [
        (
            "this.stored = structuralInput",
            "object_literal",
            "write(structuralInput: any)",
        ),
        ("this.stored = declaredInput", "instance", "new Declared()"),
    ] {
        let receiver = selected(
            &p,
            rows::at(&service.fixture, "app.ts", TEXT, context, "this"),
            Direction::Sources,
        );
        assert!(receiver.coverage.unknowns.is_empty(), "{receiver:?}");
        // The inclusion solver joins the receiver set at the shared call;
        // it does not correlate each callee with a single receiver alternative.
        assert_eq!(receiver.results.len(), 2, "{receiver:?}");
        assert!(
            receiver.results.iter().all(|r| {
                let location = rows::spelled(&service.fixture, &r.site.location);
                (location.contains("write(structuralInput: any)")
                    || location.ends_with("new Declared()"))
                    && r.path.iter().any(|s| s.step == "receiver")
            }),
            "{receiver:?}"
        );
        assert!(
            receiver.results.iter().any(|r| {
                r.site.kind == kind
                    && rows::spelled(&service.fixture, &r.site.location).contains(spelling)
            }),
            "{receiver:?}"
        );
    }
    let idle = selected(
        &p,
        rows::at(
            &service.fixture,
            "app.ts",
            TEXT,
            "idleInput: any",
            "idleInput",
        ),
        Direction::Sources,
    );
    assert!(
        idle.results.is_empty(),
        "non-flowing implementation: {idle:?}"
    );
    assert!(idle.coverage.unknowns.is_empty(), "{idle:?}");
    let sinks = selected(&p, named("item"), Direction::Sinks);
    for name in ["structuralInput", "declaredInput"] {
        assert!(
            sinks
                .results
                .iter()
                .any(|r| r.site.name.as_deref() == Some(name)
                    && r.path.iter().any(|s| s.step == "argument")),
            "{sinks:?}"
        );
    }
    assert!(
        !sinks
            .results
            .iter()
            .any(|r| r.site.name.as_deref() == Some("idleInput")),
        "{sinks:?}"
    );
    for (name, direction, flag) in [
        ("structuralStored", Direction::Sources, "--sources"),
        ("declaredResult", Direction::Sources, "--sources"),
        ("item", Direction::Sinks, "--sinks"),
    ] {
        let output = rows::delivered(
            &service.both(&["--value-flow", "--name", name, flag, "--json"]),
            0,
        );
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let library = serde_json::to_value(selected(&p, named(name), direction)).unwrap();
        for member in ["outcome", "root", "results", "coverage"] {
            assert_eq!(document[member], library[member], "{name}: {member}");
        }
    }
}
