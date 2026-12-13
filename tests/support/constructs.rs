//! Construction results in the pinned compiler oracle vocabulary.
//! Included via `#[path]` by `constructs.rs` and `flow_consumers.rs` only;
//! keep it out of `support/mod.rs` so other test crates do not compile it.
use serde_json::{Value, json};
use typescript_parser::constructs::{ConstructsResult, Presence};
use typescript_parser::references::Location;
use typescript_parser::types::TypeKey;

pub fn span(location: &Location) -> String {
    format!(
        "{}:{}:{}-{}:{}",
        location.file,
        location.start.line,
        location.start.column,
        location.end.line,
        location.end.column
    )
}

/// Q5's product-to-oracle vocabulary. No sorting,
/// deduplication or filtering: extra or missing sites/alternatives/lacks fail.
pub fn product_sites(result: &ConstructsResult) -> Vec<Value> {
    result
        .sites
        .iter()
        .map(|site| {
            json!({
                "at": span(&site.location),
                "context": site.contextual_type.summary,
                "constructed": site.constructs.iter().map(|construction| json!({
                    "alternative": construction.alternative.strip_prefix('a').unwrap().parse::<u64>().unwrap(),
                    "summary": construction.summary.summary,
                    "lacks": construction.lacks.iter().map(|lack| {
                        let mut row = json!({
                            "optional": lack.optional,
                            "presence": match lack.presence {
                                Presence::Absent => "absent",
                                Presence::Unknown => "unknown",
                            },
                        });
                        // The oracle names string keys bare and tags other kinds.
                        let (key, kind) = match &lack.key {
                            TypeKey::String { name } => (name, None),
                            TypeKey::Private { name, .. } => (name, Some("private")),
                            TypeKey::Symbol { name, .. } => (name, Some("symbol")),
                        };
                        row["key"] = json!(key);
                        if let Some(kind) = kind {
                            row["kind"] = json!(kind);
                        }
                        row
                    }).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        })
        .collect()
}
