//! What a request selects before anything is read, and one question asked of
//! several selections at once: `ProjectRequest::Selections`, which one
//! generation of a project answers, so that no two selections of a request
//! are answered from different versions of a file.

use crate::analysis::AnalysisError;
use crate::navigation::{LineFilter, LineText, NameSelector, ShowQuery, ShowRequest};
use crate::project::ProjectRequest;
use crate::references::{ReferenceFilters, ReferenceQuery, ReferenceRequest};
use crate::source::SourcePosition;
use crate::types::{TypeQuery, TypeRequest, TypeTableRequest};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// What one selection of a request selects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    /// A whole file, which `Question::Show` answers by its outline and
    /// `Question::Uses` by its exports, and no other can.
    File(PathBuf),
    /// One line of a file, whose declarations decide what it selects
    /// (`crate::navigation`), once `text`, if any, is found on it.
    Line {
        file: PathBuf,
        line: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<LineText>,
        /// The one-based column in UTF-16 units that the compiler or a stack
        /// trace gives, which print no text. An operation that searches for a
        /// name asks for the one there, or that a text says it is at, and for
        /// the line's declaration where neither is in a name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        column: Option<usize>,
    },
    /// The declaration whose position begins a row that this tool printed.
    Row {
        file: PathBuf,
        position: SourcePosition,
        /// What a row of counts calls it (`crate::uses::SymbolUses::name`),
        /// which tells a member from what else its position denotes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Site(Site),
}

/// A declaration, as a name or a position selects one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Site {
    Name {
        name: String,
        file: Option<PathBuf>,
    },
    At {
        file: PathBuf,
        position: SourcePosition,
    },
}

/// What a request asks of each of its selections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Question {
    /// The declaration's source, of which its reader wants these lines.
    Show(LineFilter),
    References(ReferenceFilters),
    /// How many references there are, of each kind (`crate::uses`).
    Uses(ReferenceFilters),
    Definition,
    Type {
        expand: bool,
        depth: usize,
    },
    /// The type by a table of its members (`TypeTableRequest`).
    TypeTable {
        whole: bool,
    },
}

/// One question of several selections. Relative paths use the current
/// working directory and are matched as every project query matches them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionsRequest {
    pub question: Question,
    pub selections: Vec<Choice>,
    /// Search a symbol that several selections name once
    /// (`Unanswered::SameAs`), which only `Question::References` and
    /// `Question::Uses` do.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
}

/// Why a selection of a list has no answer of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unanswered {
    /// All that it selects is in the answers to earlier ones, which have these
    /// indexes.
    SameAs(Vec<usize>),
    /// A limit of the caller ended the request before its turn
    /// (`crate::project::Progress`).
    Unreached(AnalysisError),
    /// The search of a list that is searched `once` failed.
    Failed(AnalysisError),
}

impl Choice {
    /// The file it selects in, unless it is a name in any file.
    pub fn file(&self) -> Option<&Path> {
        match self {
            Self::File(file)
            | Self::Line { file, .. }
            | Self::Row { file, .. }
            | Self::Site(
                Site::At { file, .. }
                | Site::Name {
                    file: Some(file), ..
                },
            ) => Some(file),
            Self::Site(Site::Name { file: None, .. }) => None,
        }
    }

    /// `file`, to spell it otherwise.
    pub fn file_mut(&mut self) -> Option<&mut PathBuf> {
        match self {
            Self::File(file)
            | Self::Line { file, .. }
            | Self::Row { file, .. }
            | Self::Site(
                Site::At { file, .. }
                | Site::Name {
                    file: Some(file), ..
                },
            ) => Some(file),
            Self::Site(Site::Name { file: None, .. }) => None,
        }
    }
}

impl Question {
    /// This question of the declaration that `site` alone selects.
    pub fn request(&self, site: Site) -> ProjectRequest {
        match self {
            Self::Show(lines) => ProjectRequest::Show(ShowRequest {
                query: site.into(),
                lines: lines.clone(),
            }),
            Self::References(filters) => ProjectRequest::ReferenceSearch(ReferenceRequest {
                query: site.into(),
                filters: filters.clone(),
            }),
            Self::Uses(filters) => ProjectRequest::Uses(ReferenceRequest {
                query: site.into(),
                filters: filters.clone(),
            }),
            Self::Definition => ProjectRequest::Definition(site.into()),
            &Self::Type { expand, depth } => ProjectRequest::Type(TypeRequest {
                query: site.into(),
                expand,
                depth,
            }),
            Self::TypeTable { whole } => ProjectRequest::TypeTable(TypeTableRequest {
                query: site.into(),
                whole: *whole,
            }),
        }
    }
}

impl From<Site> for Choice {
    fn from(site: Site) -> Self {
        Self::Site(site)
    }
}

impl From<Site> for TypeQuery {
    fn from(site: Site) -> Self {
        match site {
            Site::Name { name, file } => Self::Name { name, file },
            Site::At { file, position } => Self::At { file, position },
        }
    }
}

impl From<ReferenceQuery> for Site {
    fn from(query: ReferenceQuery) -> Self {
        match query {
            ReferenceQuery::Name { name, file } => Self::Name { name, file },
            ReferenceQuery::At { file, position } => Self::At { file, position },
        }
    }
}

impl From<Site> for ReferenceQuery {
    fn from(site: Site) -> Self {
        match site {
            Site::Name { name, file } => Self::Name { name, file },
            Site::At { file, position } => Self::At { file, position },
        }
    }
}

impl From<Site> for ShowQuery<NameSelector> {
    fn from(site: Site) -> Self {
        match site {
            Site::Name { name, file } => Self::Name {
                name: name.into(),
                file,
            },
            Site::At { file, position } => Self::At { file, position },
        }
    }
}

/// One item after `FILE:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item<'a> {
    Name(&'a str),
    Line(usize),
    At(SourcePosition),
}

/// `LINE`, `LINE:COLUMN`, or a name.
pub fn item(text: &str) -> Option<Item<'_>> {
    if let Some((line, column)) = text.split_once(':') {
        return Some(Item::At(SourcePosition {
            line: number(line)?,
            column: number(column)?,
        }));
    }
    if text.starts_with(|c: char| c.is_ascii_digit()) {
        return number(text).map(Item::Line);
    }
    text.split('.')
        .enumerate()
        .all(|(index, segment)| is_segment(segment, index == 0))
        .then_some(Item::Name(text))
}

/// Whether `segment` may stand between the `.` of a name after `FILE:`: an
/// identifier or private name, in which `-` may also stand, as in a quoted
/// key, or, after the first, an index. A name of other characters is
/// selected with `--name`, or by its line or position.
pub fn is_segment(segment: &str, first: bool) -> bool {
    if !first && !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_digit()) {
        return true;
    }
    let mut name = segment.strip_prefix('#').unwrap_or(segment).chars();
    name.next()
        .is_some_and(|c| crate::identifier_character(c, true))
        && name.all(|c| c == '-' || crate::identifier_character(c, false))
}

/// A one-based line or column. Text that is no positive number is none,
/// which each caller answers for its own spelling.
pub fn number(text: &str) -> Option<usize> {
    text.parse().ok().filter(|&number| number > 0)
}
