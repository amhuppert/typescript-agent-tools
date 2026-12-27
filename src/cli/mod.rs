//! Command-line requests: the vocabulary of operations and flags
//! (`registry`) and the help derived from it (`help`), the operand grammar
//! (`selector`) and that of the lines a search prints (`search_line`), one
//! parsed-request boundary (`request`), the execution of
//! queries in file, direct, and service entry (`query`), and of several
//! selections in one (`selections`), the rows of files and directories
//! (`outlines`), the answer to a search on stdin (`hits`), the rows that count
//! the uses of symbols (`summary`), one delivery
//! policy for their outcomes (`delivery`), the typed failure of a command that leaves none
//! (`failure`), how text names files (`paths`), the commit that they are read
//! at (`revisions`), navigation's text and JSON
//! forms (`navigation`), a reference answer's (`references`), editing
//! commands (`editing`), the report of what project queries depend on
//! (`doctor`), and printed follow-up commands (`command_line`).

mod batch;
mod check;
pub(crate) mod command_line;
pub(crate) mod constructs;
pub(crate) mod delivery;
pub(crate) mod doctor;
pub(crate) mod editing;
pub(crate) mod failure;
mod gaps;
pub(crate) mod help;
mod hits;
mod member_table;
mod missed_members;
pub(crate) mod navigation;
mod outlines;
pub(crate) mod parse;
pub(crate) mod paths;
pub(crate) mod query;
pub(crate) mod references;
pub(crate) mod registry;
pub(crate) mod request;
mod revisions;
pub(crate) mod search_line;
mod selections;
pub(crate) mod selector;
mod summary;
pub(crate) mod types;

pub(crate) use failure::{Failure, Issue};

/// This program's identity, as `--version` and the doctor print it: its
/// package version and the complete build stamp `build.rs` compiles in,
/// which keys the project's service and which a plan records. The stamp is
/// identity text, so it is never shortened (decisions.md, step 5).
pub(crate) fn version() -> String {
    format!(
        "tsparse {} (build {})",
        env!("CARGO_PKG_VERSION"),
        env!("TSPARSE_SERVICE_BUILD")
    )
}

mod call_paths;
mod value_flow;
