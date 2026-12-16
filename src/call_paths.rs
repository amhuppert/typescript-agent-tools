//! The authored call sites connecting one or more entry points to a target.
//! Calls represent possible dispatch in the captured project, not execution.
use crate::references::{Location, NamedLocation, ReferenceGap, ReferenceOutcome};
use crate::types::{SelectionFailure, TypeQuery};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallPathsRequest {
    pub entries: Vec<TypeQuery>,
    pub target: TypeQuery,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CallPathsAnswer {
    Selected(Box<Comparison>),
    Unselected {
        operation: Operation,
        project: PathBuf,
        selection: TypeQuery,
        #[serde(flatten)]
        outcome: SelectionFailure,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Operation {
    #[serde(rename = "call-paths")]
    CallPaths,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comparison {
    pub operation: Operation,
    pub project: PathBuf,
    pub outcome: ReferenceOutcome,
    pub target: NamedLocation,
    pub entries: Vec<Entry>,
    /// Once per site and resolved callee, even in a cycle or shared suffix.
    pub paths: Vec<Edge>,
    /// Other calls in the same functions as the paths, for context.
    pub branches: Vec<Edge>,
    /// Direct incoming calls to the target from outside the paths.
    pub other_callers: Vec<Edge>,
    pub unknowns: Vec<UncertainCall>,
    pub coverage: Coverage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub gaps: Vec<ReferenceGap>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    #[serde(flatten)]
    pub function: NamedLocation,
    /// A known path exists. False under partial coverage leaves reachability open.
    pub reaches: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    pub caller: String,
    /// Absent only at module scope. Name alone cannot distinguish nested functions.
    pub caller_definition: Option<Location>,
    pub callee: String,
    pub definition: Location,
    #[serde(flatten)]
    pub call: CallSite,
    pub uncertain: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UncertainCall {
    pub caller: String,
    /// Absent only at module scope. Name alone cannot distinguish nested functions.
    pub caller_definition: Option<Location>,
    pub reason: Dispatch,
    pub location: Location,
    pub source: String,
    /// Its caller was reached from at least one entry in the comparison.
    pub reachable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dispatch {
    Unresolved,
    MultipleTargets,
    UnknownTarget,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallSite {
    pub location: Location,
    /// The expression at the site and any preceding text on its first line.
    pub source: String,
    pub prefix: String,
}
