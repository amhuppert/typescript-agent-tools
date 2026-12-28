//! `ProjectRequest::CheckNames`: of what does not resolve in the project
//! (`UnresolvedNames`), the rows of the changed files and of the files that
//! import from them, and the counts; and what of it the proposed text of an edit
//! has and the original has not (`Project::new_names`).

use super::binding::MissingImportId;
use super::binding::unresolved::Unresolved;
use super::sources::FileId;
use super::{Project, references};
use crate::analysis::{AnalysisError, QueryErrorKind};
use crate::input::{Case, InputKind, exact_path};
use crate::name_check::{
    CheckedNames, NameComparison, NameProblem, NameProblemKind, NamesBefore, NamesRequest,
    NewNames, Subject, by_subject,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// How many files a row names that export its name.
const EXPORTERS: usize = 3;

/// The files that a change reaches, and what does not resolve in them.
struct Checked<'a> {
    importers: BTreeSet<FileId>,
    /// By file and position, the changed files before their importers.
    problems: Vec<&'a Unresolved>,
    /// Those of the other files.
    elsewhere: Vec<&'a Unresolved>,
    unjudged: Vec<(FileId, MissingImportId)>,
}

impl Project {
    pub(super) fn check_names(&self, request: NamesRequest) -> Result<CheckedNames, AnalysisError> {
        let files = request.files.iter().map(PathBuf::as_path);
        let (changed, outside) = self.searched_among(files)?;
        // What a declaration file that is gone declared is not known.
        let reaches_all =
            self.declare_globally(&changed) || request.gone.iter().any(|gone| is_declaration(gone));
        let found = self.checked(&changed, reaches_all, !request.gone.is_empty(), None);
        let is_problem = |row: &&Unresolved| {
            row.kind != NameProblemKind::UnusedImport || self.semantic.no_unused_locals
        };
        let missing: BTreeSet<&str> = found
            .unjudged
            .iter()
            .map(|&(_, missing)| self.bindings.missing_specifier(missing))
            .collect();
        let shown = self.rows(found.problems, request.by_place);
        let elsewhere = found.elsewhere.into_iter().filter(is_problem).collect();
        let problems = shown.iter().filter(|(row, _)| is_problem(row)).count();
        Ok(CheckedNames {
            project: self.config.clone(),
            problems,
            unused: shown.len() - problems,
            checked: changed.len(),
            importers: found.importers.len(),
            outside,
            unjudged: found.unjudged.len(),
            missing: missing.into_iter().map(str::to_owned).collect(),
            elsewhere: self.rows(elsewhere, request.by_place).len(),
            rows: shown
                .into_iter()
                .take(request.limit)
                .map(|(row, places)| self.name_problem(row, places))
                .collect(),
        })
    }

    /// Those of `places` that have rows, each with the number of its places.
    fn rows<'a>(
        &self,
        places: Vec<&'a Unresolved>,
        by_place: bool,
    ) -> Vec<(&'a Unresolved, usize)> {
        match by_place {
            true => places.into_iter().map(|place| (place, 1)).collect(),
            false => by_subject(places, |place| self.subject(place)),
        }
    }

    /// The searched files that `files` name, and the indices of the names that
    /// name none.
    fn searched_among<'f>(
        &self,
        files: impl Iterator<Item = &'f Path>,
    ) -> Result<(HashSet<FileId>, Vec<usize>), AnalysisError> {
        let mut searched = HashSet::new();
        let mut outside = Vec::new();
        for (index, file) in files.enumerate() {
            match self.searched_file(file) {
                Ok(file) => {
                    searched.insert(file);
                }
                Err(AnalysisError::Query(error))
                    if error.kind == QueryErrorKind::OutsideProject =>
                {
                    outside.push(index);
                }
                Err(error) => return Err(error),
            }
        }
        Ok((searched, outside))
    }

    /// Whether every file may use what one of `files` declares.
    fn declare_globally(&self, files: &HashSet<FileId>) -> bool {
        files
            .iter()
            .any(|&file| self.bindings.declares_globally(file))
    }

    /// What does not resolve in the `changed` files and in those that import
    /// from them, or in all, and after a deletion in every file with an import
    /// that leads nowhere.
    fn checked(
        &self,
        changed: &HashSet<FileId>,
        all: bool,
        is_deletion: bool,
        before: Option<&NamesBefore>,
    ) -> Checked<'_> {
        let found = &self.bindings.unresolved;
        let mut importers: BTreeSet<FileId> = if all {
            let files = self.sources.ids();
            files
                .filter(|&file| self.bindings.is_searched(file))
                .collect()
        } else {
            self.bindings.importers(self.sources.ids(), changed)
        };
        if let Some(before) = before
            && !all
            && !before.importers.is_empty()
        {
            importers.extend(
                self.sources
                    .ids()
                    .filter(|&file| before.importers.contains(&self.sources.get(file).display)),
            );
        }
        if is_deletion {
            let broken = found.problems.iter();
            let broken = broken.filter(|row| row.kind == NameProblemKind::MissingModule);
            importers.extend(broken.map(|row| row.file));
        }
        importers.retain(|file| !changed.contains(file));

        let is_checked = |file: &FileId| changed.contains(file) || importers.contains(file);
        let (mut problems, elsewhere): (Vec<&Unresolved>, Vec<&Unresolved>) =
            found.problems.iter().partition(|row| is_checked(&row.file));
        problems.sort_by_key(|row| {
            let file = &self.sources.get(row.file).display;
            (!changed.contains(&row.file), file, row.start)
        });
        let unjudged = found.unjudged.iter();
        let unjudged = unjudged.filter(|(file, _)| is_checked(file)).copied();
        Checked {
            unjudged: unjudged.collect(),
            importers,
            problems,
            elsewhere,
        }
    }

    fn subject(&self, row: &Unresolved) -> Subject {
        Subject {
            file: self.sources.get(row.file).display.clone(),
            kind: row.kind,
            name: row.name.as_deref().map(str::to_owned),
            module: row
                .request
                .map(|request| self.bindings.specifier(row.file, request).to_owned()),
        }
    }

    /// What the check finds in this project, for an edit of `files` to be
    /// compared with (`new_names`).
    pub(super) fn names_before(&self, files: impl Iterator<Item = FileId>) -> NamesBefore {
        let found = &self.bindings.unresolved;
        let problem = |row: &Unresolved| (self.subject(row), Some(row.start));
        let files: HashSet<_> = files.collect();
        let reaches_all = self.declare_globally(&files);
        let importers = if reaches_all {
            BTreeSet::new()
        } else {
            self.bindings
                .importers(self.sources.ids(), &files)
                .into_iter()
                .map(|id| self.sources.get(id).display.clone())
                .collect()
        };
        NamesBefore {
            outside: Vec::new(),
            reaches_all,
            importers,
            edited: files
                .into_iter()
                .map(|id| {
                    let file = self.sources.get(id);
                    (file.display.clone(), file.path.clone())
                })
                .collect(),
            problems: found.problems.iter().map(problem).collect(),
            unjudged: found
                .unjudged
                .iter()
                .map(|&name| self.unjudged(name))
                .collect(),
        }
    }

    pub(super) fn patch_names_before(
        &self,
        files: &[PathBuf],
    ) -> Result<NamesBefore, AnalysisError> {
        let (changed, outside) = self.searched_among(files.iter().map(PathBuf::as_path))?;
        let mut before = self.names_before(changed.into_iter());
        before.outside = outside;
        for file in files {
            if self.files.is_configuration(file)? {
                before.reaches_all = true;
                break;
            }
        }
        Ok(before)
    }

    fn unjudged(&self, (file, missing): (FileId, MissingImportId)) -> (String, String) {
        let file = self.sources.get(file).display.clone();
        (file, self.bindings.missing_specifier(missing).to_owned())
    }

    /// What the check finds in this project, which has the proposed text of
    /// `edited`, and did not find `before`, in the files that the edit reaches in
    /// either. A problem is one from before if it is of the same subject,
    /// wherever it stands. Of more than before of one subject, those are old that
    /// stand where one stood, and then the first.
    pub(crate) fn new_names(&self, comparison: &NameComparison) -> Result<NewNames, AnalysisError> {
        let before = &comparison.before;
        let (changed, outside) =
            self.searched_among(comparison.files.iter().map(PathBuf::as_path))?;
        let mut reaches_all = before.reaches_all || self.declare_globally(&changed);
        let mut files_outside = 0;
        let mut checked_files = 0;
        for (index, file) in comparison.files.iter().enumerate() {
            reaches_all |= self.files.is_configuration(file)?;
            if InputKind::of(exact_path(file)?, Case::detect()) == InputKind::TypeScript {
                // A creation is absent before, a deletion after. Both ends
                // of a move have their own index in the same path list.
                if outside.binary_search(&index).is_ok()
                    && before.outside.binary_search(&index).is_ok()
                {
                    files_outside += 1;
                } else {
                    checked_files += 1;
                }
            }
        }
        let found = self.checked(&changed, reaches_all, comparison.deletion, Some(before));

        // The places from before in the proposed text, `None` for one that an
        // edit replaced.
        let mut known: HashMap<&Subject, Vec<Option<usize>>> = HashMap::new();
        let mut unused = HashSet::new();
        for (subject, start) in &before.problems {
            known.entry(subject).or_default().push(*start);
            if subject.kind == NameProblemKind::UnusedImport {
                let names = subject.names();
                unused.extend(names.map(|name| (&*subject.file, name, &subject.module)));
            }
        }
        let mut new: Vec<(&Unresolved, Subject)> = Vec::new();
        for place in found.problems {
            let subject = self.subject(place);
            // A name fewer makes another row of an import statement.
            let was_unused = |name: &str| unused.contains(&(&*subject.file, name, &subject.module));
            let is_left =
                subject.kind == NameProblemKind::UnusedImport && subject.names().all(was_unused);
            let before = known.get_mut(&subject).and_then(|known| {
                let at = known.iter().position(|start| *start == Some(place.start));
                at.map(|at| known.swap_remove(at))
            });
            if before.is_none() && !is_left {
                new.push((place, subject));
            }
        }
        new.retain(|(_, subject)| known.get_mut(subject).and_then(Vec::pop).is_none());

        let mut unjudged = Vec::new();
        let mut known: Vec<&(String, String)> = before.unjudged.iter().collect();
        for name in found.unjudged.iter().map(|&name| self.unjudged(name)) {
            match known.iter().position(|known| **known == name) {
                Some(known_at) => {
                    known.swap_remove(known_at);
                }
                None => unjudged.push(name),
            }
        }
        let missing: BTreeSet<&String> = unjudged.iter().map(|(_, module)| module).collect();
        Ok(NewNames {
            files_outside,
            checked_files,
            whole_project: reaches_all,
            problems: new
                .into_iter()
                .map(|(place, _)| self.name_problem(place, 1))
                .collect(),
            missing: missing.into_iter().cloned().collect(),
            unjudged: unjudged.len(),
        })
    }

    fn name_problem(&self, row: &Unresolved, places: usize) -> NameProblem {
        let source = self.sources.get(row.file);
        let mut exporters: Vec<_> = row
            .exporters
            .iter()
            .map(|&(file, span)| references::location(self, file, span))
            .collect();
        exporters.sort_by_cached_key(|exporter| {
            (distance(&source.display, &exporter.file), exporter.clone())
        });
        exporters.truncate(EXPORTERS);
        let Subject {
            file,
            kind,
            name,
            module,
        } = self.subject(row);
        NameProblem {
            file,
            start: source.text.position(row.start),
            kind,
            code: row.code.0,
            name,
            module,
            suggestion: row.suggestion.as_deref().map(str::to_owned),
            exported_by: exporters,
            places,
        }
    }
}

fn is_declaration(file: &Path) -> bool {
    file.to_str().is_some_and(crate::declaration_file_name)
}

/// How many directories lie on the way from one file to another.
fn distance(from: &str, to: &str) -> usize {
    let directories = |file: &'_ str| -> usize { file.matches('/').count() };
    let shared = from
        .split_inclusive('/')
        .zip(to.split_inclusive('/'))
        .take_while(|(a, b)| a == b && a.ends_with('/'))
        .count();
    directories(from) + directories(to) - 2 * shared
}
