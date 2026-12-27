//! Missing modules in an otherwise bound generation. The binder identifies
//! the exact blocked requests. Here we decide which ones a search can reach,
//! and describe a path using the captured files, without resolving again.
use super::{Filters, Project, binding, location};
use crate::analysis::{AnalysisError, QueryError, QueryErrorKind};
use crate::project::UnresolvedImports;
use crate::project::sources::FileId;
use crate::references::{ReferenceGap, ReferenceGapReason};
use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

/// A selected name whose alias chain reaches a missing module.
#[derive(Clone, Copy)]
pub(in crate::project) struct Blocked {
    pub(super) file: FileId,
    pub(super) offset: usize,
    pub(super) import: binding::MissingImportId,
}

impl Blocked {
    pub(super) fn error(self, project: &Project) -> AnalysisError {
        let missing = &project.bindings.missing[self.import.index()];
        let paths = Paths::from_files(project, [self.file]);
        let message = paths.message(project, missing);
        if let Some(error) = &missing.diagnostic {
            return crate::analysis::InputError {
                message,
                ..error.clone()
            }
            .into();
        }
        // A skipped declaration still has no project diagnostic. Report
        // the unresolved target at the selected token, with its cause.
        let source = project.sources.get(self.file);
        QueryError {
            kind: QueryErrorKind::UnresolvedTarget,
            message,
            path: Some(source.path.clone()),
            position: Some(source.text.position(self.offset)),
        }
        .into()
    }
}

/// A path over captured file edges. Prefer a path from a consumer to
/// an import site over one starting at the site itself. A second pass
/// includes the remaining roots. Each file enters the queue at most once.
struct Paths {
    parent: HashMap<FileId, FileId>,
}

impl Paths {
    fn from_files(project: &Project, starts: impl IntoIterator<Item = FileId>) -> Self {
        let sites: HashSet<_> = project
            .bindings
            .missing
            .iter()
            .map(|m| m.site.file())
            .collect();
        let (sites, consumers): (Vec<_>, Vec<_>) =
            starts.into_iter().partition(|id| sites.contains(id));
        let mut parent = HashMap::new();
        let mut queue = VecDeque::new();
        for roots in [consumers, sites] {
            for start in roots {
                if let Entry::Vacant(entry) = parent.entry(start) {
                    entry.insert(start);
                    queue.push_back(start);
                }
            }
            while let Some(file) = queue.pop_front() {
                for target in project.bindings.imported_files(file) {
                    if let Entry::Vacant(entry) = parent.entry(target) {
                        entry.insert(file);
                        queue.push_back(target);
                    }
                }
            }
        }
        Self { parent }
    }

    fn chain<'a>(
        &self,
        project: &'a Project,
        missing: &binding::MissingImport,
    ) -> (Vec<&'a str>, &'a str) {
        let mut file = missing.site.file();
        let mut path = vec![project.sources.get(file).display.as_str()];
        while let Some(&parent) = self.parent.get(&file) {
            if parent == file {
                break;
            }
            path.push(project.sources.get(parent).display.as_str());
            file = parent;
        }
        path.reverse();
        let files = binding::inputs::BindingFiles::Retained(&project.bindings);
        (path, files.reference_module_specifier(missing.site))
    }

    fn message(&self, project: &Project, missing: &binding::MissingImport) -> String {
        let (path, specifier) = self.chain(project, missing);
        format!(
            "cannot resolve module on path {} -> {specifier:?}",
            path.join(" -> ")
        )
    }
}

fn affects_project(missing: &binding::MissingImport) -> bool {
    missing.diagnostic.is_some() || !missing.consumers.is_empty()
}

impl Project {
    /// A project-wide check has no occurrence filters. Include strict
    /// diagnostics even in dependencies, but a suppressed one matters only
    /// when a searched name actually depends on that import.
    pub(in crate::project) fn unresolved_imports(&self) -> Option<Box<UnresolvedImports>> {
        let mut unresolved = self.bindings.missing.iter().filter(|m| affects_project(m));
        let first = unresolved.next()?;
        let starts = self
            .sources
            .ids()
            .filter(|&file| self.bindings.reference_file_is_searched(file));
        let paths = Paths::from_files(self, starts);
        let (path, specifier) = paths.chain(self, first);
        let files = binding::inputs::BindingFiles::Retained(&self.bindings);
        let span = files.reference_module_site(first.site).span;
        Some(Box::new(UnresolvedImports {
            count: 1 + unresolved.count(),
            location: location(self, first.site.file(), span),
            path: path.into_iter().map(str::to_owned).collect(),
            specifier: specifier.to_owned(),
        }))
    }
}

/// A missing import can stand for an alias of any export. Never infer
/// completeness by comparing the requested spelling with the import text.
/// Selection is unfiltered, so account for blocked candidates even when
/// their own files cannot contribute occurrences.
pub(super) fn add_gaps(
    project: &Project,
    filters: Filters,
    blocked: &[Blocked],
    gaps: &mut Vec<ReferenceGap>,
) {
    if !project.bindings.missing.iter().any(affects_project) {
        return;
    }
    let starts = project.sources.ids().filter(|&file| {
        project.bindings.reference_file_is_searched(file) && filters.allows_file(project, file)
    });
    let paths = Paths::from_files(project, starts.chain(blocked.iter().map(|b| b.file)));
    let selected: HashSet<_> = blocked.iter().map(|b| b.import.index()).collect();
    let files = binding::inputs::BindingFiles::Retained(&project.bindings);
    for (index, missing) in project.bindings.missing.iter().enumerate() {
        let file = missing.site.file();
        let relevant = (missing.diagnostic.is_some() && paths.parent.contains_key(&file))
            || missing
                .consumers
                .iter()
                .any(|user| paths.parent.contains_key(user))
            || selected.contains(&index);
        if !relevant {
            continue;
        }
        let span = files.reference_module_site(missing.site).span;
        gaps.push(ReferenceGap {
            reason: ReferenceGapReason::UnresolvedSymbol,
            location: location(project, file, span),
            message: paths.message(project, missing),
            module: files.reference_missing_module(missing.site).cloned(),
            causes: Vec::new(),
            omitted_causes: None,
        });
    }
    gaps.sort_by(|left, right| left.location.cmp(&right.location));
}
