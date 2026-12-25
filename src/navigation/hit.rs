//! The hits of a text search in one file: whether the text that the search
//! printed is still on its line, and which declarations several hits
//! select. A deliberate addition; TypeScript asks no such question. `line`
//! owns what one line selects, and a command's grammar which part of a
//! search's output is the text.

use super::{Outline, Selector, Show};
use crate::analysis::{AnalysisError, QueryError, QueryErrorKind};
use crate::lexer::{line_break, whitespace};
use crate::source::{SourcePosition, SourceText};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// What a search printed of a line, in each way that its output can be read:
/// `12: 3` after `FILE:LINE:` is a text, or a column and a text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineText(Vec<String>);

impl LineText {
    pub fn new(readings: Vec<String>) -> Self {
        Self(readings)
    }

    /// Whether one of the readings is a part of `line`. A search may print
    /// less than the line, as `rg -o` and `cut` do, and a tool may write the
    /// whitespace before the text anew. A line break is no such whitespace:
    /// a text with one spans several lines here.
    fn is_in(&self, line: &str) -> bool {
        self.0
            .iter()
            .any(|text| line.contains(text.trim_start_matches(|c| whitespace(c) && !line_break(c))))
    }

    /// Fail unless this is on the one-based `line` of `source`, which a
    /// request names `file`. A line that the file does not have holds none:
    /// the search saw another version of it, or other lines.
    pub(crate) fn check(
        &self,
        source: &SourceText,
        line: usize,
        file: &Path,
    ) -> Result<(), QueryError> {
        let text = source.as_str();
        if source.line(line).is_ok_and(|line| self.is_in(&text[line])) {
            return Ok(());
        }
        Err(QueryError {
            kind: QueryErrorKind::LineMismatch,
            message: "the text that the search printed is not on this line: the file changed after the search, or the tool splits lines differently".into(),
            path: Some(file.to_path_buf()),
            position: Some(SourcePosition { line, column: 1 }),
        })
    }
}

/// One place that a search names in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub selector: Selector,
    /// What must be on the line, where the selector is one and the search
    /// printed it.
    pub text: Option<LineText>,
}

impl From<Selector> for Hit {
    fn from(selector: Selector) -> Self {
        Self {
            selector,
            text: None,
        }
    }
}

/// What the hits of one file select.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileHits {
    pub outline: Outline,
    /// In the order of their first hits.
    pub selections: Vec<HitSelection>,
}

/// One answer to one hit or several.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitSelection {
    /// The hits that select it, ascending, as indexes.
    pub hits: Vec<usize>,
    /// The answer to the first of them, or that they select one statement by
    /// several of its names.
    pub answer: Result<Show, AnalysisError>,
    /// The entry of `FileHits::outline` that it is, the first of an import
    /// declaration's names; none for a statement without an entry, such as a
    /// test, and for a hit that selects no one declaration.
    pub entry: Option<usize>,
    /// The innermost other of `FileHits::selections` whose source contains
    /// this one's.
    pub within: Option<usize>,
}
