//! N8c-consumers: product whole-failure and no-demand contracts, not new
//! compiler goldens or runtime attribution of the internal structural caller.
mod support;

use serde_json::{Value, json};
use std::path::Path;
use support::Fixture;
use typescript_parser::analysis::{AnalysisError, SemanticErrorKind, SemanticResourceReason};
use typescript_parser::constructs::{
    ConstructsAnswer, ConstructsOutcome, ConstructsRequest, LiteralUniverse, Presence,
};
use typescript_parser::references::{
    ReferenceAnswer, ReferenceBaseline, ReferenceFilters, ReferenceOutcome, ReferenceQuery,
    ReferenceRequest, UnsearchedMembers,
};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeKey, TypeQuery, TypeRequest};

const MESSAGE: &str = "an operation inspected an evolving array type, which has no structure";
const ADAPTERS: [(&str, &str); 7] = [
    (
        "dependency.ts",
        "import { switchTypeof } from '../flow-switch-boundary/seeds';\nconst dependency = switchTypeof();\n",
    ),
    (
        "member-demand.ts",
        "import { switchTypeof } from '../flow-switch-boundary/seeds';\nconst demanding = switchTypeof()./*#length*/length;\n",
    ),
    (
        "member-healthy.ts",
        "import { annotatedTypeof } from '../flow-switch-boundary/controls';\nconst healthy = annotatedTypeof()./*#length*/length;\n",
    ),
    (
        "holder.ts",
        "export interface /*#holder*/Holder { value: unknown; spare?: boolean }\n",
    ),
    (
        "spread.ts",
        "import { Holder } from './holder';\nimport { switchTypeof } from '../flow-switch-boundary/seeds';\nconst spread: Holder = /*#literal*/{value: 0, ...switchTypeof()};\n",
    ),
    (
        "named.ts",
        "import { Holder } from './holder';\nimport { switchTypeof } from '../flow-switch-boundary/seeds';\nconst named: Holder = /*#literal*/{value: switchTypeof()};\n",
    ),
    (
        "healthy.ts",
        "import { Holder } from './holder';\nconst healthy: Holder = /*#literal*/{value: 0};\n",
    ),
];

fn fixture(profile: &str) -> Fixture {
    // Inherit the original files/options; include only adds the caller files.
    let wrapper = json!({
        "extends": format!("./flow-switch-boundary/{profile}.json"),
        "include": ["adapters/*.ts"]
    })
    .to_string();
    let fixture = Fixture::new(&[("tsconfig.json", &wrapper)]);
    let expected: Value = serde_json::from_str(include_str!(
        "../fixtures/types/flow-object-facts/expected.json"
    ))
    .unwrap();
    let rows: Vec<_> = expected["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["profile"] == profile && row["name"] == "switchTrue")
        .collect();
    assert_eq!(rows.len(), 1);
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/types/flow-switch-boundary");
    for input in rows[0]["inputs"].as_array().unwrap() {
        let file = input["file"].as_str().unwrap();
        let target = fixture.path("flow-switch-boundary").join(file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(source.join(file), &target).unwrap();
        assert_eq!(
            std::fs::read(source.join(file)).unwrap(),
            std::fs::read(target).unwrap()
        );
    }
    std::fs::create_dir_all(fixture.path("adapters")).unwrap();
    for (file, source) in ADAPTERS {
        std::fs::write(fixture.path(&format!("adapters/{file}")), source).unwrap();
    }
    fixture
}

fn at(fixture: &Fixture, file: &str, marker: &str, token: &str) -> SourcePosition {
    let source = std::fs::read_to_string(fixture.path(file)).unwrap();
    assert_eq!(source.matches(marker).count(), 1);
    let offset = source.find(marker).unwrap() + marker.len();
    assert!(source[offset..].starts_with(token));
    SourcePosition {
        line: source[..offset].bytes().filter(|&b| b == b'\n').count() + 1,
        column: source[..offset]
            .rsplit('\n')
            .next()
            .unwrap()
            .encode_utf16()
            .count()
            + 1,
    }
}

fn member(fixture: &Fixture, file: &str, filter: Option<&str>) -> ReferenceRequest {
    ReferenceRequest {
        query: ReferenceQuery::At {
            file: fixture.path(file),
            position: at(fixture, file, "/*#length*/", "length"),
        },
        filters: ReferenceFilters {
            file: filter.map(|file| fixture.path(file)),
            ..Default::default()
        },
    }
}

fn constructs(fixture: &Fixture, file: &str) -> ConstructsRequest {
    let mut request = ConstructsRequest::new(TypeQuery::At {
        file: fixture.path("adapters/holder.ts"),
        position: at(fixture, "adapters/holder.ts", "/*#holder*/", "Holder"),
    });
    request.filters.file = Some(fixture.path(file));
    request
}

fn whole<T: std::fmt::Debug>(answer: Result<T, AnalysisError>) {
    let Err(AnalysisError::Semantic(error)) = answer else {
        panic!("expected whole Internal/internal_failure, got {answer:?}");
    };
    assert_eq!(error.kind, SemanticErrorKind::Internal);
    assert_eq!(error.reason, SemanticResourceReason::InternalFailure.into());
    assert_eq!(error.message, MESSAGE);
    assert_eq!(error.path, None);
    assert_eq!(error.position, None);
    assert!(error.causes.is_empty());
    assert_eq!(error.omitted_causes, None);
    assert_eq!(
        serde_json::to_value(error).unwrap(),
        json!({"kind": "Internal", "reason": "internal_failure", "message": MESSAGE,
               "path": null, "position": null})
    );
}

// Only disposable caller bytes change. Keeping the root and byte lengths gives
// exact equality of entire public results, without erasing paths or locations.
fn replace(fixture: &Fixture, file: &str, from: &str, to: &str) {
    assert!(from.len() >= to.len());
    let path = fixture.path(file);
    let source = std::fs::read_to_string(&path).unwrap();
    assert_eq!(source.matches(from).count(), 1);
    let padded = format!("{to}{}", " ".repeat(from.len() - to.len()));
    let changed = source.replacen(from, &padded, 1);
    assert_eq!(source.len(), changed.len());
    std::fs::write(path, changed).unwrap();
}

fn dependency(profile: &str) {
    let fixture = fixture(profile);
    whole(fixture.load().type_of(TypeRequest::new(TypeQuery::Name {
        name: "dependency".into(),
        file: Some(fixture.path("adapters/dependency.ts")),
    })));
}

fn member_seed(profile: &str) {
    let fixture = fixture(profile);
    // The failing length token is the selection, even when reporting only
    // the healthy member file. Selection happens before reporting filters.
    whole(fixture.load().references(member(
        &fixture,
        "adapters/member-demand.ts",
        Some("adapters/member-healthy.ts"),
    )));
}

fn member_candidate(profile: &str) {
    let fixture = fixture(profile);
    // Separate fresh request: healthy seed, only the demanding ordinary
    // candidate allowed. The filtered control below establishes seed health.
    whole(fixture.load().references(member(
        &fixture,
        "adapters/member-healthy.ts",
        Some("adapters/member-demand.ts"),
    )));
}

fn construction_spread(profile: &str) {
    let fixture = fixture(profile);
    whole(
        fixture
            .load()
            .constructs(constructs(&fixture, "adapters/spread.ts")),
    );
}

fn reference_filter(profile: &str) {
    let fixture = fixture(profile);
    let request = member(
        &fixture,
        "adapters/member-healthy.ts",
        Some("adapters/member-healthy.ts"),
    );
    let before = fixture.load().references(request.clone()).unwrap();
    let ReferenceAnswer::Selected(result) = &before else {
        panic!("healthy member must be selected: {before:?}");
    };
    assert_eq!(result.outcome, ReferenceOutcome::Complete);
    assert_eq!(result.coverage.status, ReferenceOutcome::Complete);
    assert_eq!(result.coverage.baseline, ReferenceBaseline::Member);
    assert!(result.coverage.gaps.is_empty());
    assert_eq!(result.unsearched_members, UnsearchedMembers::default());
    let [group] = result.groups.as_slice() else {
        panic!("one Array.length group: {result:?}");
    };
    let [declaration] = group.declarations.as_slice() else {
        panic!("one Array.length declaration: {group:?}");
    };
    // The unchanged globals fixture declares Array.length at 31:5-31:11.
    assert_eq!(declaration.name, "length");
    assert_eq!(declaration.location.file, "flow-families/globals.d.ts");
    assert_eq!(
        declaration.location.start,
        SourcePosition {
            line: 31,
            column: 5
        }
    );
    assert_eq!(
        declaration.location.end,
        SourcePosition {
            line: 31,
            column: 11
        }
    );
    let [occurrence] = group.occurrences.as_slice() else {
        panic!("one healthy length occurrence: {group:?}");
    };
    assert_eq!(occurrence.name, "length");
    assert_eq!(occurrence.location.file, "adapters/member-healthy.ts");
    let start = at(
        &fixture,
        "adapters/member-healthy.ts",
        "/*#length*/",
        "length",
    );
    assert_eq!(occurrence.location.start, start);
    assert_eq!(
        occurrence.location.end,
        SourcePosition {
            line: start.line,
            column: start.column + "length".len()
        }
    );
    assert_eq!(
        occurrence.roles,
        vec![typescript_parser::references::Role::Use]
    );
    replace(
        &fixture,
        "adapters/member-demand.ts",
        "const demanding = switchTypeof()./*#length*/length;",
        "",
    );
    let after = fixture.load().references(request).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        serde_json::to_value(before).unwrap(),
        serde_json::to_value(after).unwrap()
    );
}

fn assert_named_construction(fixture: &Fixture, file: &str, answer: &ConstructsAnswer) {
    let ConstructsAnswer::Selected(result) = answer else {
        panic!("Holder must be selected: {answer:?}");
    };
    assert_eq!(result.outcome, ConstructsOutcome::Complete);
    assert_eq!(result.coverage.status, ConstructsOutcome::Complete);
    assert!(result.coverage.gaps.is_empty());
    assert_eq!(result.coverage.universe, LiteralUniverse::TargetKeys);
    assert_eq!(
        (
            result.coverage.literals,
            result.coverage.examined,
            result.coverage.sites
        ),
        (1, 1, 1)
    );
    assert_eq!(result.target.location.file, "adapters/holder.ts");
    assert_eq!(result.target.alternatives.len(), 1);
    let [site] = result.sites.as_slice() else {
        panic!("one named site: {result:?}")
    };
    assert_eq!(site.location.file, file);
    assert_eq!(site.location.start, at(fixture, file, "/*#literal*/", "{"));
    let [construction] = site.constructs.as_slice() else {
        panic!("one construction: {site:?}")
    };
    let [lack] = construction.lacks.as_slice() else {
        panic!("only spare is absent: {construction:?}")
    };
    assert_eq!(
        lack.key,
        TypeKey::String {
            name: "spare".into()
        }
    );
    assert!(lack.optional);
    assert_eq!(lack.presence, Presence::Absent);
}

fn construction_filter(profile: &str) {
    let fixture = fixture(profile);
    let file = "adapters/healthy.ts";
    let request = constructs(&fixture, file);
    let before = fixture.load().constructs(request.clone()).unwrap();
    assert_named_construction(&fixture, file, &before);
    replace(
        &fixture,
        "adapters/spread.ts",
        "const spread: Holder = /*#literal*/{value: 0, ...switchTypeof()};",
        "",
    );
    let after = fixture.load().constructs(request).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        serde_json::to_value(before).unwrap(),
        serde_json::to_value(after).unwrap()
    );
}

fn named_keys(profile: &str) {
    let fixture = fixture(profile);
    let file = "adapters/named.ts";
    let request = constructs(&fixture, file);
    let before = fixture.load().constructs(request.clone()).unwrap();
    assert_named_construction(&fixture, file, &before);
    replace(&fixture, file, "switchTypeof()", "0");
    let after = fixture.load().constructs(request).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        serde_json::to_value(before).unwrap(),
        serde_json::to_value(after).unwrap()
    );
}

macro_rules! profile {
    ($profile:ident) => {
        mod $profile {
            #[test]
            fn q4_dependency() {
                super::dependency(stringify!($profile));
            }
            #[test]
            fn member_seed() {
                super::member_seed(stringify!($profile));
            }
            #[test]
            fn member_candidate() {
                super::member_candidate(stringify!($profile));
            }
            #[test]
            fn construction_spread() {
                super::construction_spread(stringify!($profile));
            }
            #[test]
            fn reference_filter() {
                super::reference_filter(stringify!($profile));
            }
            #[test]
            fn construction_filter() {
                super::construction_filter(stringify!($profile));
            }
            #[test]
            fn named_keys() {
                super::named_keys(stringify!($profile));
            }
        }
    };
}
profile!(tsconfig);
profile!(exact);
profile!(unchecked);
profile!(nocheck);
profile!(legacy);
profile!(uninitialized);
profile!(catchany);
profile!(unset);
