//! What a request selects before anything is read, and one question asked of
//! several selections at once: `ProjectRequest::Selections`, which one
//! generation of a project answers, so that no two selections of a request
//! are answered from different versions of a file.

use crate::navigation::{LineFilter, LineText, NameSelector, ShowQuery, ShowRequest};
use crate::project::ProjectRequest;
use crate::references::{ReferenceFilters, ReferenceQuery, ReferenceRequest};
use crate::source::SourcePosition;
use crate::types::{TypeQuery, TypeRequest};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// What one selection of a request selects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    /// A whole file, which only `Question::Show` can answer, by its outline.
    File(PathBuf),
    /// One line of a file, whose declarations decide what it selects
    /// (`crate::navigation`), once `text`, if any, is found on it.
    Line {
        file: PathBuf,
        line: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<LineText>,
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
    Definition,
    Type {
        expand: bool,
        depth: usize,
    },
}

/// One question of several selections. Relative paths use the current
/// working directory and are matched as every project query matches them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionsRequest {
    pub question: Question,
    pub selections: Vec<Choice>,
}

impl Choice {
    /// The file it selects in, unless it is a name in any file.
    pub fn file(&self) -> Option<&Path> {
        match self {
            Self::File(file)
            | Self::Line { file, .. }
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
            Self::Definition => ProjectRequest::Definition(site.into()),
            &Self::Type { expand, depth } => ProjectRequest::Type(TypeRequest {
                query: site.into(),
                expand,
                depth,
            }),
        }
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
