//! Value-flow selection rows shared by the declaration-root tests: a root
//! or result as its kind, identity and `FILE:LINE TEXT` location, so
//! expectations read as source spans rather than coordinates.
#![allow(dead_code)]

use crate::support::{self, Fixture};
use serde_json::{Value, json};
use typescript_parser::project::{Project, ProjectRequest, ProjectResponse};
use typescript_parser::references::Location;
use typescript_parser::types::TypeQuery;
use typescript_parser::value_flow::{
    Direction, Step, ValueFlowAnswer, ValueFlowRequest, ValueFlowResult,
};

pub fn named(name: &str) -> TypeQuery {
    TypeQuery::Name {
        name: name.into(),
        file: None,
    }
}
/// The position of `token` inside the first occurrence of `context` in
/// `file`'s `text`.
pub fn at(fixture: &Fixture, file: &str, text: &str, context: &str, token: &str) -> TypeQuery {
    let start = text.find(context).unwrap_or_else(|| panic!("{context:?}"));
    let offset = start + context.find(token).unwrap_or_else(|| panic!("{token:?}"));
    TypeQuery::At {
        file: fixture.path(file),
        position: support::position(text, offset),
    }
}
pub fn request(query: TypeQuery, direction: Direction, returns: bool) -> ValueFlowRequest {
    ValueFlowRequest {
        query,
        direction,
        returns,
    }
}
/// The library answer, which the project request must equal.
pub fn answer(project: &Project, query: TypeQuery, direction: Direction) -> ValueFlowAnswer {
    let request = request(query, direction, false);
    let answer = project.value_flow(request.clone()).unwrap();
    assert_eq!(
        project.execute(ProjectRequest::ValueFlow(request)).unwrap(),
        ProjectResponse::ValueFlow(Box::new(answer.clone()))
    );
    answer
}
pub fn selected(project: &Project, query: TypeQuery, direction: Direction) -> ValueFlowResult {
    match answer(project, query, direction) {
        ValueFlowAnswer::Selected(result) => *result,
        other => panic!("expected runtime relationships, got {other:?}"),
    }
}
/// A location as `FILE:LINE TEXT`.
pub fn spelled(fixture: &Fixture, location: &Location) -> String {
    let text = std::fs::read_to_string(fixture.path(&location.file)).unwrap();
    let offset = |position| {
        (0..=text.len())
            .find(|&byte| text.is_char_boundary(byte) && support::position(&text, byte) == position)
            .unwrap()
    };
    format!(
        "{}:{} {}",
        location.file,
        location.start.line,
        &text[offset(location.start)..offset(location.end)]
    )
}
/// The root as kind, then a field's key and owner or another root's name,
/// then its location. A field is located at its owner.
pub fn root(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    let site = &result.root;
    let mut row = vec![json!(site.kind)];
    if let Some(owner) = &site.owner {
        assert_eq!(owner.location, site.location, "{site:?}");
        row.push(json!(site.key));
        row.push(json!(owner.kind));
    } else if let Some(name) = &site.name {
        row.push(json!(name));
    }
    row.push(json!(spelled(fixture, &site.location)));
    json!(row)
}
/// Each result as kind, name or field key, location and witness steps.
pub fn relationships(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    json!(
        result
            .results
            .iter()
            .map(|r| {
                let mut row = vec![json!(r.site.kind)];
                if let Some(owner) = &r.site.owner {
                    assert_eq!(owner.location, r.site.location, "{r:?}");
                    row.push(json!(r.site.key));
                } else if let Some(name) = &r.site.name {
                    row.push(json!(name));
                }
                row.push(json!(spelled(fixture, &r.site.location)));
                row.push(json!(
                    r.path
                        .iter()
                        .map(|s| {
                            let mut step = vec![json!(s.step)];
                            if let Some(key) = &s.key {
                                step.push(json!(key));
                            }
                            step.push(json!(spelled(fixture, &s.location)));
                            json!(step)
                        })
                        .collect::<Vec<_>>()
                ));
                json!(row)
            })
            .collect::<Vec<_>>()
    )
}
/// Each result as kind and `FILE:LINE TEXT`.
pub fn origins(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    json!(
        result
            .results
            .iter()
            .map(|r| json!([r.site.kind, spelled(fixture, &r.site.location)]))
            .collect::<Vec<_>>()
    )
}
/// Each result as kind, name or `{key}`, `{owner: [kind, location]}`,
/// location and witness steps, each step with its argument index or key.
pub fn witnesses(fixture: &Fixture, result: &ValueFlowResult) -> Value {
    json!(
        result
            .results
            .iter()
            .map(|r| {
                let mut row = vec![json!(r.site.kind)];
                if let Some(name) = &r.site.name {
                    row.push(json!(name));
                }
                if let Some(key) = &r.site.key {
                    row.push(json!({"key": key}));
                }
                if let Some(owner) = &r.site.owner {
                    assert_eq!(owner.location, r.site.location, "{r:?}");
                    row.push(json!({"owner": [owner.kind, spelled(fixture, &owner.location)]}));
                }
                row.push(json!(spelled(fixture, &r.site.location)));
                row.push(steps(fixture, &r.path));
                json!(row)
            })
            .collect::<Vec<_>>()
    )
}
/// Each step as its kind, argument index or key when present, and
/// `FILE:LINE TEXT` location.
pub fn steps(fixture: &Fixture, path: &[Step]) -> Value {
    json!(
        path.iter()
            .map(|s| {
                let mut step = vec![json!(s.step)];
                if let Some(index) = s.index {
                    step.push(json!(index));
                }
                if let Some(key) = &s.key {
                    step.push(json!(key));
                }
                step.push(json!(spelled(fixture, &s.location)));
                json!(step)
            })
            .collect::<Vec<_>>()
    )
}
pub fn unknowns(fixture: &Fixture, result: &ValueFlowResult) -> Vec<(String, String)> {
    result
        .coverage
        .unknowns
        .iter()
        .map(|u| (u.reason.clone(), spelled(fixture, &u.location)))
        .collect()
}
/// A selected answer on stdout with `code`.
pub fn delivered(output: &std::process::Output, code: i32) -> std::process::Output {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(!output.stdout.is_empty(), "{output:?}");
    output.clone()
}
