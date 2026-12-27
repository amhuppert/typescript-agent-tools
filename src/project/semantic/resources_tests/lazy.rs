//! A search that the binder answers starts no checker, which takes most of the
//! time of one. Each search has a checker of its own.
use super::*;
use crate::references::{ReferenceFilters, ReferenceQuery};

/// What a search for `query` counts, and whether it started its checker.
fn search(project: &Project, query: &ReferenceQuery, filters: &ReferenceFilters) -> (usize, bool) {
    let request = ReferenceRequest {
        query: query.clone(),
        filters: filters.clone(),
    };
    let searched = worker(project, None, |parser, control| {
        let inputs = CheckerInputs::from_project(project, Some(&control));
        let mut evaluator = evaluation::Evaluator::new(inputs, parser);
        let answer = reference_search::uses(project, &request, &[], &mut evaluator)?;
        Ok((answer, evaluator.is_started()))
    });
    match searched.unwrap() {
        (crate::uses::UsesAnswer::Counted(counted), is_started) => {
            (counted.symbols[0].uses.count(), is_started)
        }
        (crate::uses::UsesAnswer::Unselected(selection), _) => panic!("{selection:?}"),
    }
}

#[test]
fn a_lexical_search_starts_no_checker() {
    let mut fixture = Fixture::new("let chosen: number = 1;");
    for (file, source) in [
        (
            "a.ts",
            "export function run() {}\nexport class Box { size = 1; }\nexport const lone = 1;\nexport default () => 1;\nexport namespace Space { export const deep = 1; }\nexport type Shape = Box;\n",
        ),
        (
            "b.ts",
            "import one, { run, Box, Space, type Shape } from \"./a\";\nrun(); one(); Space.deep;\nexport const box: Shape = new Box();\nbox.size;\nexport { run as again };\n",
        ),
        ("held.ts", "export const seen = 1;\n"),
        (
            "holds.ts",
            "import * as held from \"./held\";\nheld.seen;\nexport const all = held;\nall.seen;\n",
        ),
    ] {
        std::fs::write(fixture.directory.join(file), source).unwrap();
    }
    std::fs::write(
        fixture.directory.join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true},"files":["a.ts","b.ts","held.ts","holds.ts"]}"#,
    )
    .unwrap();
    fixture.project = Project::load(&fixture.directory.join("tsconfig.json")).unwrap();
    let named = |file: &str, name: &str| ReferenceQuery::Name {
        name: name.into(),
        file: Some(fixture.directory.join(file)),
    };
    let filters = ReferenceFilters::default();
    for (file, name, uses, is_started) in [
        ("a.ts", "run", 1, false),
        ("a.ts", "lone", 0, false),
        ("a.ts", "Box", 2, false),
        ("a.ts", "Shape", 1, false),
        ("a.ts", "default", 1, false),
        ("a.ts", "Space.deep", 1, false),
        ("b.ts", "again", 1, false),
        // A member, and an export that is read from a value.
        ("a.ts", "Box.size", 1, true),
        ("held.ts", "seen", 2, true),
    ] {
        let found = search(&fixture.project, &named(file, name), &filters);
        assert_eq!(found, (uses, is_started), "{file}:{name}");
    }
}
