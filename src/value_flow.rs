//! Runtime identity relationships in one captured project, without type inference.
use crate::references::Location;
use crate::types::{SelectionFailure, TypeQuery};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// In a build with the cargo feature `solution-digest`, the variable that
/// makes a value-flow request answered in this process print its solution
/// digest on stderr (`project::semantic::value_flow::graph::digest`).
#[cfg(feature = "solution-digest")]
pub const DIGEST_SWITCH: &str = "TSPARSE_VALUE_FLOW_DIGEST";

/// Whether this process prints value-flow solution digests: off until the
/// binary reads the switch for a request it answers itself.
#[cfg(feature = "solution-digest")]
static DIGESTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Read `DIGEST_SWITCH` for the request this process answers itself. The
/// binary calls it for every request but the project service's, so only a
/// direct request honors the variable; a service ignores it in its own
/// environment, and a shared service never digests one caller's requests
/// for another.
#[cfg(feature = "solution-digest")]
pub fn honor_digest_switch() {
    DIGESTS.store(
        std::env::var_os(DIGEST_SWITCH).is_some(),
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// Whether `honor_digest_switch` found the variable set.
#[cfg(feature = "solution-digest")]
pub(crate) fn digests_requested() -> bool {
    DIGESTS.load(std::sync::atomic::Ordering::Relaxed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Sources,
    Sinks,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueFlowRequest {
    #[serde(flatten, with = "query_wire")]
    pub query: TypeQuery,
    pub direction: Direction,
    pub returns: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValueFlowAnswer {
    Selected(Box<ValueFlowResult>),
    Unselected(ValueFlowSelection),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueFlowOperation {
    #[serde(rename = "value-flow")]
    ValueFlow,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueFlowSelection {
    pub operation: ValueFlowOperation,
    pub project: PathBuf,
    pub selection: ValueFlowRequest,
    #[serde(flatten)]
    pub outcome: SelectionFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Complete,
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValueFlowResult {
    pub operation: ValueFlowOperation,
    pub outcome: Outcome,
    pub project: PathBuf,
    pub selection: ValueFlowRequest,
    /// Selected runtime value. An admitted object accessor declaration uses
    /// field metadata for its owning allocation and exact key, but addresses
    /// the getter's readable return value (implicit undefined for setter-only
    /// properties). Selection creates no call and never merges setter input.
    pub root: Site,
    pub results: Vec<Relationship>,
    pub coverage: Coverage,
}

/// A public runtime origin or destination. Internal expression slots never escape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Site {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A `field`'s exact property key. Unknown-key fields omit this and use
    /// `role: "unknown_key"`, retaining their actual allocation owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Present for symbol/private keys; omitted for text and unknown keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_kind: Option<String>,
    /// Declaring class identity for authored private names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_class: Option<Location>,
    /// The owning allocation of a `field`, an array's `elements`, or a
    /// function's language-created `prototype`. Its `location` is the
    /// owner's whole site; kind distinguishes a function from its prototype.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,
    pub location: Location,
}

/// The origin that owns storage or a prototype: its kind and allocation site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owner {
    pub kind: String,
    pub location: Location,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Relationship {
    #[serde(flatten)]
    pub site: Site,
    pub path: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub step: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    /// The exact key of a `field_store` or `field_load`.
    /// `unknown_key_store` / `unknown_key_load` omit the key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Present for symbol/private keys; omitted for text and unknown keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_kind: Option<String>,
    /// Declaring class identity for authored private names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_class: Option<Location>,
    pub location: Location,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unknown {
    pub reason: String,
    pub location: Location,
    pub message: String,
    pub path: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Universe {
    pub files: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub universe: Universe,
    pub assumptions: Vec<String>,
    pub status: Outcome,
    pub unknowns: Vec<Unknown>,
}

/// The public selection echo has the documented name/at shape. Conversion
/// only serializes shared TypeQuery values; it performs no selector parsing.
mod query_wire {
    use super::*;
    use crate::source::SourcePosition;

    #[derive(Serialize, Deserialize)]
    #[serde(untagged)]
    enum Query {
        Name {
            name: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            file: Option<PathBuf>,
        },
        At {
            at: At,
        },
    }
    #[derive(Serialize, Deserialize)]
    struct At {
        file: PathBuf,
        line: usize,
        column: usize,
    }

    pub(super) fn serialize<S: serde::Serializer>(
        query: &TypeQuery,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match query {
            TypeQuery::Name { name, file } => Query::Name {
                name: name.clone(),
                file: file.clone(),
            },
            TypeQuery::At { file, position } => Query::At {
                at: At {
                    file: file.clone(),
                    line: position.line,
                    column: position.column,
                },
            },
        }
        .serialize(serializer)
    }
    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<TypeQuery, D::Error> {
        Ok(match Query::deserialize(deserializer)? {
            Query::Name { name, file } => TypeQuery::Name { name, file },
            Query::At { at } => TypeQuery::At {
                file: at.file,
                position: SourcePosition {
                    line: at.line,
                    column: at.column,
                },
            },
        })
    }
}
