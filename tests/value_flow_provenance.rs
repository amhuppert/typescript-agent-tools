//! Public reconstruction preserves exact provenance and optional metadata.
#[path = "support/value_flow_rows.rs"]
mod rows;
mod support;
use rows::{named, selected};
use typescript_parser::references::Location;
use typescript_parser::value_flow::{Direction, Owner, Site};

#[test]
fn shared_provenance_keeps_empty_keys_unicode_spans_and_distinct_files() {
    let source = "import {payload} from '../payload';\nconst box = {'': payload, 'é': payload, 'é': payload, 'A': payload, 'a': payload};\n";
    let fixture = support::module_project(&[
        ("tsconfig.json", support::CONFIG),
        ("payload.ts", "export const payload = {};\n"),
        ("one/é.ts", source),
        ("two/é.ts", source),
    ]);
    let result = selected(&fixture.load(), named("payload"), Direction::Sinks);
    assert!(result.coverage.unknowns.is_empty(), "{result:?}");
    let fields: Vec<_> = result
        .results
        .iter()
        .filter(|r| r.site.kind == "field")
        .collect();
    let start = source.find("{'':").unwrap();
    let end = source[start..].find('}').unwrap() + start + 1;
    let mut expected = Vec::new();
    for file in ["one/é.ts", "two/é.ts"] {
        let location = Location {
            file: file.into(),
            start: support::position(source, start),
            end: support::position(source, end),
        };
        // Distinct exact spellings sort by their actual text, not a folded or
        // normalized form. Empty is a present key, not an unknown-key field.
        for key in ["", "A", "a", "é", "é"] {
            expected.push(Site {
                kind: "field".into(),
                role: None,
                name: None,
                key: Some(key.into()),
                key_kind: None,
                key_class: None,
                owner: Some(Owner {
                    kind: "object_literal".into(),
                    location: location.clone(),
                }),
                location: location.clone(),
            });
        }
    }
    assert_eq!(
        fields.iter().map(|r| r.site.clone()).collect::<Vec<_>>(),
        expected
    );
    for field in fields {
        let store = field.path.iter().find(|s| s.step == "field_store").unwrap();
        assert_eq!(store.key, field.site.key);
        assert_eq!(store.key_kind, None);
        assert_eq!(store.key_class, None);
        assert_eq!(store.location.file, field.site.location.file);
    }
}
