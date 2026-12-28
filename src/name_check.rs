//! Whether the names of the changed files, and of the files that import from
//! them, still resolve (`ProjectRequest::CheckNames`): what TypeScript's
//! checker reports of names and imports alone, without a type check. An edit
//! asks it of the project before and after (`NewNames`).

use crate::checking::Code;
use crate::references::Location;
use crate::source::SourcePosition;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamesRequest {
    /// The changed files.
    pub files: Vec<PathBuf>,
    /// Those that the change deleted or renamed, whose importers no import
    /// leads from any more.
    pub gone: Vec<PathBuf>,
    /// Whether each place is a row of its own. Otherwise those of one subject
    /// are one (`NameProblem::places`), which every count counts as one.
    pub by_place: bool,
    /// How many rows the answer has at most.
    pub limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckedNames {
    pub project: PathBuf,
    /// The first `NamesRequest::limit` of what does not resolve or is not
    /// used, by file and position, the changed files before their importers.
    pub rows: Vec<NameProblem>,
    /// All of those, without the unused imports of a project that allows them.
    pub problems: usize,
    /// The unused imports of a project that allows them.
    pub unused: usize,
    /// How many of `NamesRequest::files` are files of the project.
    pub checked: usize,
    /// How many others import from them.
    pub importers: usize,
    /// The indices in `NamesRequest::files` of those that are no searched files
    /// of the project.
    pub outside: Vec<usize>,
    /// The names in the checked files that a missing module would declare.
    pub unjudged: usize,
    /// The specifiers of those modules, in order.
    pub missing: Vec<String>,
    /// The problems in the files that are neither changed nor importers.
    pub elsewhere: usize,
}

/// One name or import, where and as TypeScript's checker reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameProblem {
    /// Named as [`Location::file`] names files.
    pub file: String,
    pub start: SourcePosition,
    pub kind: NameProblemKind,
    /// TypeScript's code.
    pub code: u32,
    /// The name, or the names of an import statement none of which is used;
    /// `None` for a missing module.
    pub name: Option<String>,
    /// The specifier of the import, where it is one.
    pub module: Option<String>,
    /// The name that TypeScript suggests.
    pub suggestion: Option<String>,
    /// Files of the project that export the name with the meaning that its
    /// place asks for, the nearest first.
    pub exported_by: Vec<Location>,
    /// How many places of its subject this stands for, of which it is the
    /// first.
    pub places: usize,
}

/// What a problem is about, wherever in its file it stands: what several places
/// share that are one row, and a problem with itself before an edit.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct Subject {
    pub(crate) file: String,
    pub(crate) kind: NameProblemKind,
    pub(crate) name: Option<String>,
    pub(crate) module: Option<String>,
}

impl Subject {
    /// The names of a problem. A row for a whole import statement has several
    /// (`NAMES`).
    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.name.iter().flat_map(|names| names.split(NAMES))
    }
}

/// What stands between the names of an import statement of which nothing is
/// used.
pub const NAMES: &str = ", ";

/// `places` in their order, those of one subject as the first of them, with how
/// many they are.
pub(crate) fn by_subject<T>(
    places: impl IntoIterator<Item = T>,
    subject: impl Fn(&T) -> Subject,
) -> Vec<(T, usize)> {
    let mut rows: Vec<(T, usize)> = Vec::new();
    let mut known: HashMap<Subject, usize> = HashMap::new();
    for place in places {
        let row = *known.entry(subject(&place)).or_insert(rows.len());
        match rows.get_mut(row) {
            Some((_, places)) => *places += 1,
            None => rows.push((place, 1)),
        }
    }
    rows
}

/// What the check finds in a project before an edit, which only the check of
/// the proposed text reads (`Project::new_names`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamesBefore {
    /// Indices of patched paths that were outside before the write.
    pub(crate) outside: Vec<usize>,
    /// A missing import after a deletion has no edge back to its old target.
    pub(crate) importers: std::collections::BTreeSet<String>,
    /// Analysis names of changed files, keyed by their display names.
    pub(crate) edited: HashMap<String, PathBuf>,
    /// Whether every file may use what the edited ones declare.
    pub(crate) reaches_all: bool,
    /// Every problem of the project, each with its offset in its file.
    pub(crate) problems: Vec<(Subject, Option<usize>)>,
    /// The file of each name that is not judged, and the module that is missing.
    pub(crate) unjudged: Vec<(String, String)>,
}

/// A comparison prepared from a captured baseline. Its offsets are in
/// the proposed text and the changed paths include both ends of a move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameComparison {
    pub(crate) files: Vec<PathBuf>,
    pub(crate) deletion: bool,
    pub(crate) before: NamesBefore,
}

/// What the check finds with the proposed text of an edit and not without it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewNames {
    /// Changed TypeScript paths in the project before or after the edit.
    pub checked_files: usize,
    /// Changed TypeScript paths in neither generation.
    pub files_outside: usize,
    /// Whether the comparison covered the whole project.
    pub whole_project: bool,
    /// Each place, in the proposed text, in the order of `CheckedNames::rows`.
    pub problems: Vec<NameProblem>,
    /// How many names more a missing module keeps from being judged.
    pub unjudged: usize,
    /// The specifiers of those modules, in order.
    pub missing: Vec<String>,
}

impl NewNames {
    /// The places of one subject as one row, as the check has them.
    pub fn rows(&self) -> Vec<NameProblem> {
        let rows = by_subject(&self.problems, |problem| problem.subject());
        let row = |(problem, places): (&NameProblem, usize)| NameProblem {
            places,
            ..problem.clone()
        };
        rows.into_iter().map(row).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NameProblemKind {
    /// No declaration in scope has the name, or none with the meaning that its
    /// place asks for.
    UnresolvedName,
    /// The module has no such export.
    NotExported,
    /// The import leads to no module.
    MissingModule,
    /// Nothing in the file uses the import.
    UnusedImport,
}

impl NameProblemKind {
    /// The word of its row.
    pub fn word(self) -> &'static str {
        match self {
            Self::UnresolvedName => "unresolved_name",
            Self::NotExported => "not_exported",
            Self::MissingModule => "missing_module",
            Self::UnusedImport => "unused_import",
        }
    }
}

impl NameProblem {
    fn subject(&self) -> Subject {
        Subject {
            file: self.file.clone(),
            kind: self.kind,
            name: self.name.clone(),
            module: self.module.clone(),
        }
    }

    /// Why the name does not resolve, in a few words, where there is more to
    /// say than its kind.
    pub fn why(&self) -> Option<&'static str> {
        let is = |(everywhere, listed): (Code, Code)| [everywhere.0, listed.0].contains(&self.code);
        Some(match Code(self.code) {
            Code::TYPE_AS_VALUE | Code::LATER_TYPE_AS_VALUE | Code::EXTENDED_INTERFACE => {
                "a type, used as a value"
            }
            Code::VALUE_AS_TYPE => "a value, used as a type",
            Code::TYPE_AS_NAMESPACE | Code::MEMBER_OF_TYPE_MEANT => "a type, used as a namespace",
            Code::NAMESPACE_AS_VALUE => "a namespace of types, used as a value",
            Code::NAMESPACE_AS_TYPE => "a namespace, used as a type",
            Code::IMPORTED_AS_TYPE => "imported as a type, used as a value",
            Code::EXPORTED_AS_TYPE => "exported as a type, used as a value",
            Code::LATER_NAME => "of a later lib than the project's",
            Code::DOM_NAME => "of the lib dom, which the project does not have",
            Code::NOT_EXPORTED_BUT_DECLARED => "declared there without export",
            Code::EXPORTED_BY_ANOTHER_NAME => "exported by another name",
            Code::NOT_A_MODULE => "the file is not a module",
            _ if is(Code::NODE_NAME) => "needs the types of node",
            _ if is(Code::JQUERY_NAME) => "needs the types of jquery",
            _ if is(Code::TEST_NAME) => "needs the types of a test runner",
            _ if is(Code::BUN_NAME) => "needs the types of bun",
            _ => return None,
        })
    }
}
