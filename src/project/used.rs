//! What a declaration uses (`crate::navigation::Used`): a row for each
//! declaration outside it that its text reads by name. The bindings say what a
//! name denotes, in a project and for one file alone, and the catalog of the
//! file that declares it has its row.

use super::binding::javascript::{JsUnsupported, Rules};
use super::binding::{UsedSite, UsedTarget};
use super::navigation::Captured;
use super::sources::FileId;
use super::{ImportPolicy, Project, Release, program};
use crate::analysis::{AnalysisError, Parser};
use crate::navigation::{Catalog, LineFilter, SourceRange, Used, UsedDeclaration};
use crate::source::SourceText;
use crate::{Ast, Span};
use std::collections::HashSet;
use std::ops::Deref;
use std::sync::Arc;

/// The bindings of one file without a project.
pub(crate) struct BoundFile {
    project: Project,
    /// What of its JSDoc they lack.
    unread: Vec<JsUnsupported>,
}

/// What a file is read in whose declarations are asked what they use.
#[derive(Clone, Copy)]
pub(super) enum Reading<'a> {
    /// A project, in which an import leads somewhere.
    Project,
    /// Nothing: the file alone, with the JSDoc for which a project refuses it.
    /// It declares names and has uses that the bindings lack.
    File(&'a [JsUnsupported]),
}

impl BoundFile {
    /// Of `ast`, parsed from `source`, the text of the file whose absolute path
    /// is `name`.
    pub(crate) fn new(
        ast: &Ast<'_>,
        source: &Arc<SourceText>,
        name: &str,
        parser: &Parser,
    ) -> Result<Self, AnalysisError> {
        let program = program::Program::of_file(ast, source, name, parser)?;
        let unread = program.files[0].facts.unread_jsdoc(Rules::TYPESCRIPT_7);
        let project =
            Project::from_program(program, parser, Release::Inline, ImportPolicy::Navigation)?;
        Ok(Self { project, unread })
    }

    /// Local spellings still read after replacing part of a file.
    pub(super) fn used_imports(&self) -> std::collections::HashSet<String> {
        let file = self.project.sources.ids().next().expect("one file");
        let bindings = &self.project.bindings;
        bindings
            .used_names(file)
            .iter()
            .filter(|n| bindings.used_import(n).is_some())
            .map(|n| bindings.used_text(n).to_owned())
            .collect()
    }

    /// What the declaration of the file with this `catalog` uses that is
    /// `source`, the text of `range`, on the lines that `filter` asks for.
    pub(crate) fn used(
        &self,
        catalog: &Catalog,
        range: SourceRange,
        source: &str,
        filter: &LineFilter,
    ) -> Result<Used, AnalysisError> {
        let mut files = self.project.sources.ids();
        let file = files.next().expect("the one file");
        let reading = Reading::File(&self.unread);
        self.project
            .used(file, range, source, filter, reading, |_| Ok(catalog))
    }
}

impl Project {
    /// What the declaration in `file` uses that is `source`, the text of
    /// `range`, on the lines that `filter` asks for. `catalog` gives that of
    /// each file.
    pub(super) fn used<C: Deref<Target = Catalog>>(
        &self,
        file: FileId,
        range: SourceRange,
        source: &str,
        filter: &LineFilter,
        reading: Reading<'_>,
        catalog: impl Fn(FileId) -> Result<C, AnalysisError>,
    ) -> Result<Used, AnalysisError> {
        let bindings = &self.bindings;
        let captured = self.sources.get(file);
        let text = &captured.text;
        let (resolves, unread) = match reading {
            Reading::Project => (true, &[][..]),
            Reading::File(unread) => (false, unread),
        };
        let offset = |position| {
            let offset = text.offset(position);
            offset.expect("a declaration is in the text that it was read from")
        };
        let within = offset(range.start)..offset(range.end);
        let asked: Vec<Span> = filter
            .lines(source, range.start.line)
            .filter(|(.., asked)| *asked)
            .map(|(_, bytes, _)| Span {
                start: within.start + bytes.start,
                end: within.start + bytes.end,
            })
            .collect();
        let is_asked = |start: usize| {
            let next = asked.partition_point(|line| line.end <= start);
            asked.get(next).is_some_and(|line| line.start <= start)
        };
        if let Some(unread) = unread.iter().find(|unread| is_asked(unread.span.start)) {
            return Err(unread.error(text, &captured.path).into());
        }
        let is_listed = |site: &UsedSite| {
            site.file == file
                || matches!(
                    self.navigation.files[site.file.index()],
                    Some(Captured::Index(_))
                )
        };
        let mut used = Used::default();
        let mut known = HashSet::new();
        for name in bindings.used_names(file) {
            if !is_asked(name.span.start) {
                continue;
            }
            let target = bindings.used_target(&name);
            let unresolved = matches!(target, UsedTarget::Unresolved);
            let declared = match target {
                UsedTarget::Declared(sites) => {
                    let is_meant = sites.iter().any(|site| site.is_meant);
                    let mut sites = sites.iter().filter(|site| site.is_meant == is_meant);
                    let is_inside =
                        |site: &UsedSite| site.file == file && within.contains(&site.start);
                    if sites.clone().any(is_inside) {
                        continue;
                    }
                    let here = sites.clone().find(|site| site.file == file);
                    here.or_else(|| sites.find(|site| is_listed(site))).copied()
                }
                UsedTarget::BuiltIn | UsedTarget::Unresolved => None,
            };
            let mut row = match declared {
                Some(site) => {
                    let catalog = catalog(site.file)?;
                    let record = catalog.record_of(site.start);
                    record.map(|record| (site.file, catalog, record))
                }
                None => None,
            };
            // What no outline lists, such as the value of `export default 1 + 1`,
            // and what is in no searched file, is the import of it.
            if row.is_none()
                && let Some(start) = bindings.used_import(&name)
            {
                let catalog = catalog(file)?;
                let record = catalog.record_of(start);
                row = record.map(|record| (file, catalog, record));
            }
            let Some((declaring, catalog, record)) = row else {
                if !unresolved {
                    continue;
                }
                if let Some(unread) = unread.iter().find(|unread| name.may_be_of(unread)) {
                    return Err(unread.error(text, &captured.path).into());
                }
                let name = bindings.used_text(&name);
                if !used.undeclared.iter().any(|known| known == name) {
                    used.undeclared.push(name.to_owned());
                }
                continue;
            };
            if known.insert((declaring, record)) {
                let project = resolves.then(|| self.config.clone());
                let display = self.sources.get(declaring).display.clone();
                used.declarations.push(UsedDeclaration {
                    outline: catalog.row(project, display, record),
                    unresolved: resolves && unresolved,
                });
            }
        }
        Ok(used)
    }
}
