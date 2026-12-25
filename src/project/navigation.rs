//! Navigation queries on a project snapshot: outlines and selections over
//! the searched files. Loading keeps a compact selection index of each
//! searched TypeScript file, built while its syntax tree is alive. A name
//! search, across the files or narrowed to one, reads only the indexes,
//! which describe a missing name or several matches, with the source of
//! those that are short; a single match, an
//! outline, and a position project the selected file's captured text again,
//! with the shared parsing capability, into its complete catalog. Queries
//! read no files. See `docs/navigation-performance.md` for why the snapshot
//! keeps indexes rather than complete catalogs.

use super::Project;
use super::sources::FileId;
use crate::Ast;
use crate::analysis::{AnalysisError, InputError, InputErrorKind};
use crate::input::InputKind;
use crate::navigation::{
    self, Catalog, Hit, Index, LineFilter, LineText, Listed, NameFilter, NameSelector, Outline,
    Reads, Selector, Show, ShowOutcome, ShowQuery, ShowRequest,
};
use crate::references::{MemberSuggestion, ReferenceAnchor, UnsearchedMembers};
use crate::source::{SourcePosition, SourceText};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

/// One site a name selects in a searched file.
pub(super) struct NameSite<'p> {
    pub(super) display: &'p str,
    pub(super) file: FileId,
    index: &'p Index,
    site: usize,
}

impl NameSite<'_> {
    /// The same captured Q2 candidate used by navigation's own outcomes.
    pub(super) fn candidate(&self) -> crate::navigation::Candidate {
        self.index.candidate(self.site, self.display)
    }

    /// Where its captured source is.
    fn listed(&self) -> Listed<'_> {
        self.index.listed(self.site)
    }
}

/// What a name selects: one site, or the outcome of no match or several.
pub(super) enum Named<'p> {
    One(NameSite<'p>),
    Other(ShowOutcome),
}

impl<'p> Named<'p> {
    /// From every site the name selects.
    pub(super) fn of(mut sites: Vec<NameSite<'p>>) -> Self {
        match sites.len() {
            0 => Self::Other(ShowOutcome::NotFound {
                specifiers: Vec::new(),
            }),
            1 => Self::One(sites.remove(0)),
            _ => Self::Other(ShowOutcome::Ambiguous(
                sites.iter().map(NameSite::candidate).collect(),
            )),
        }
    }
}

/// What loading captures of one input for navigation.
#[derive(Debug, Clone)]
pub(super) enum Captured {
    /// A TypeScript file's selection index.
    Index(Arc<Index>),
    /// A JSON module, which is not navigation input.
    Json,
}

impl Captured {
    /// The index of a TypeScript input, parsed into `ast` from `source`.
    pub(super) fn typescript(ast: &Ast<'_>, source: &Arc<SourceText>) -> Self {
        Self::Index(Arc::new(Index::new(ast, Arc::clone(source))))
    }
}

/// The navigation state of one generation: what loading captured of each
/// searched file, by `FileId`, and nothing for other inputs.
#[derive(Debug)]
pub(super) struct Navigation {
    pub(super) files: Vec<Option<Captured>>,
}

impl Navigation {
    /// From each input's capture, by `FileId`, which loading keeps only for
    /// searched files.
    pub(super) fn new(files: Vec<Option<Captured>>) -> Self {
        Self { files }
    }
}

impl Project {
    /// Matching Q2 member declarations omitted by a lexical name query. Reads
    /// captured selection indexes only, never disk or the semantic evaluator.
    pub(super) fn unsearched_members(&self, name: &str, only: Option<FileId>) -> UnsearchedMembers {
        let mut selectors = Vec::new();
        for (id, captured) in self.sources.ids().zip(&self.navigation.files) {
            if only.is_some_and(|only| only != id) {
                continue;
            }
            let Some(Captured::Index(index)) = captured else {
                continue;
            };
            let display = &self.sources.get(id).display;
            selectors.extend(
                index
                    .member_candidates(name, display)
                    .into_iter()
                    .map(|candidate| MemberSuggestion {
                        file: candidate.file.clone(),
                        selector: candidate.selector,
                        anchor: ReferenceAnchor {
                            file: candidate.file,
                            position: candidate.anchor,
                        },
                        // A semantic request names it (`reference_search`).
                        search: None,
                    }),
            );
        }
        // Stable ordering keeps the earliest declaration anchor when overloads,
        // merged sites, or getter/setter syntax share one display selector.
        selectors.sort_by(|a, b| {
            (&a.file, &a.selector, a.anchor.position).cmp(&(
                &b.file,
                &b.selector,
                b.anchor.position,
            ))
        });
        selectors.dedup_by(|a, b| {
            a.file == b.file
                && a.selector == b.selector
                && (a.selector.is_some() || a.anchor.position == b.anchor.position)
        });
        UnsearchedMembers {
            count: selectors.len(),
            selectors,
        }
    }

    /// The complete declaration outline of one searched file. Relative paths
    /// use the current working directory and are matched lexically; a path
    /// that is not Unicode names no file (`FileLookup::find`).
    pub fn outline(&self, file: &Path) -> Result<Outline, AnalysisError> {
        self.catalogs(Reads::default()).outline(file)
    }

    /// The declaration a query selects among the searched files, with its
    /// exact source, or every candidate when several match, ordered by file
    /// and then position. Relative paths use the current working directory
    /// and are matched lexically; a path that is not Unicode names no file
    /// (`FileLookup::find`).
    pub fn show(&self, query: ShowQuery<NameSelector>) -> Result<Show, AnalysisError> {
        self.show_lines(query.into())
    }

    /// `show` for a reader of certain lines, which decide whether a query
    /// that selects no one declaration gives source (`Show::sources`).
    pub fn show_lines(&self, request: ShowRequest) -> Result<Show, AnalysisError> {
        let ShowRequest { query, lines } = request;
        self.catalogs(Reads::default()).show(query, &lines)
    }

    /// The catalogs of one request, which select by names, positions and
    /// what `reads` adds.
    pub(super) fn catalogs(&self, reads: Reads) -> Catalogs<'_> {
        Catalogs {
            project: self,
            reads,
            projected: RefCell::default(),
        }
    }

    /// Raw selector sites before semantic identity/meaning normalization.
    /// Navigation decides its own syntax-site ambiguity; semantic selection
    /// can resolve these same sites before deciding its different question.
    pub(super) fn declaration_name_sites(
        &self,
        name: &str,
        only: Option<FileId>,
    ) -> Result<Vec<NameSite<'_>>, AnalysisError> {
        self.name_sites(name, only, NameFilter::default())
    }

    /// The sites a name selects in the searched files, or only in `only`,
    /// by the indexes alone, ordered by file and then position.
    pub(super) fn name_sites(
        &self,
        name: &str,
        only: Option<FileId>,
        filter: NameFilter,
    ) -> Result<Vec<NameSite<'_>>, AnalysisError> {
        let files: Vec<(FileId, &Index)> = match only {
            Some(id) => vec![(id, self.index(id)?)],
            None => self
                .sources
                .ids()
                .zip(&self.navigation.files)
                .filter_map(|(id, captured)| match captured {
                    Some(Captured::Index(index)) => Some((id, index.as_ref())),
                    _ => None,
                })
                .collect(),
        };
        let mut matches = Vec::new();
        for (id, index) in files {
            let display = self.sources.get(id).display.as_str();
            let sites = index.select_name(name, filter);
            matches.extend(sites.into_iter().map(|site| NameSite {
                display,
                file: id,
                index,
                site,
            }));
        }
        // Stable, so each file's matches stay in source order.
        matches.sort_by(|a, b| a.display.cmp(b.display));
        Ok(matches)
    }

    /// The captured index of a searched file, which is navigation input
    /// unless it is a JSON module.
    pub(super) fn index(&self, id: FileId) -> Result<&Index, AnalysisError> {
        match &self.navigation.files[id.index()] {
            Some(Captured::Index(index)) => Ok(index),
            Some(Captured::Json) => Err(navigation::not_navigation_input(
                InputKind::Json,
                &self.sources.get(id).path,
            )
            .into()),
            None => unreachable!("loading captures every searched file"),
        }
    }
}

/// The complete catalogs that one request reads, each its file's index's text
/// projected again, once however many of its selections read it.
pub(super) struct Catalogs<'p> {
    project: &'p Project,
    reads: Reads,
    projected: RefCell<BTreeMap<FileId, Rc<Catalog>>>,
}

impl Catalogs<'_> {
    /// `Project::outline`.
    pub(super) fn outline(&self, file: &Path) -> Result<Outline, AnalysisError> {
        let id = self.project.searched_file(file)?;
        Ok(self.of(id)?.outline(
            Some(self.project.config.clone()),
            self.project.sources.get(id).display.clone(),
        ))
    }

    /// `Project::show_lines`.
    pub(super) fn show(
        &self,
        query: ShowQuery<NameSelector>,
        filter: &LineFilter,
    ) -> Result<Show, AnalysisError> {
        match query {
            ShowQuery::Name { name, file } => {
                let only = file
                    .as_deref()
                    .map(|file| self.project.searched_file(file))
                    .transpose()?;
                self.show_name(name, only, filter)
            }
            ShowQuery::At { file, position } => {
                self.show_in(&file, &Selector::At(position).into(), filter)
            }
        }
    }

    /// The site that a position or a line selects in one searched file.
    pub(super) fn show_in(
        &self,
        file: &Path,
        hit: &Hit,
        filter: &LineFilter,
    ) -> Result<Show, AnalysisError> {
        let id = self.project.searched_file(file)?;
        let display = &self.project.sources.get(id).display;
        let catalog = self.of(id)?;
        catalog.checked(hit, file)?;
        let mut show = catalog.show(display, file, &hit.selector, filter)?;
        show.project = Some(self.project.config.clone());
        Ok(show)
    }

    /// The file of a line, and the anchor there of the one declaration that
    /// the line asks about, or its answer when it asks about none or several
    /// (`Catalog::declared`).
    pub(super) fn declared(
        &self,
        file: &Path,
        line: usize,
        text: Option<LineText>,
    ) -> Result<(FileId, Result<SourcePosition, Box<Show>>), AnalysisError> {
        let id = self.project.searched_file(file)?;
        let display = &self.project.sources.get(id).display;
        let catalog = self.of(id)?;
        let selector = Selector::Line(line);
        catalog.checked(&Hit { selector, text }, file)?;
        let declared = catalog.declared(display, file, line)?;
        let declared = declared.map_err(|mut show| {
            show.project = Some(self.project.config.clone());
            Box::new(show)
        });
        Ok((id, declared))
    }

    /// A name's matches in the searched files, or only in `only`: found by
    /// the indexes alone, which describe several matches as candidates, with
    /// their source where it is short, and the one match's file projected
    /// again for its source. Every name selection, in a project or a single
    /// file, follows the index's rule. A name that misses `only` lists the
    /// names of its index that are close and the specifiers of its complete
    /// catalog that spell it, which only projecting it again gives, as for
    /// a position; a failure to project it fails the request.
    fn show_name(
        &self,
        name: NameSelector,
        only: Option<FileId>,
        filter: &LineFilter,
    ) -> Result<Show, AnalysisError> {
        let project = self.project;
        let sites = project.name_sites(&name.name, only, name.filter)?;
        let mut close = Vec::new();
        let mut sources = Vec::new();
        if sites.len() > 1 {
            sources = navigation::sources(sites.iter().map(NameSite::listed), filter);
        }
        let outcome = match (Named::of(sites), only) {
            (Named::Other(ShowOutcome::NotFound { .. }), Some(file)) => {
                let source = project.sources.get(file);
                close = project.index(file)?.close_names(&name, &source.display);
                ShowOutcome::NotFound {
                    specifiers: self.of(file)?.specifiers(&name.name, &source.path)?,
                }
            }
            (Named::Other(outcome), _) => outcome,
            (
                Named::One(NameSite {
                    display,
                    file,
                    index,
                    site,
                }),
                _,
            ) => {
                let record = index.record(site);
                let catalog = self.of(file)?;
                debug_assert_eq!(
                    catalog.candidate(record, display),
                    index.candidate(site, display),
                    "an index and the catalog projected again from its text agree"
                );
                ShowOutcome::Found(Box::new(catalog.found(record, display)))
            }
        };
        Ok(Show {
            project: Some(project.config.clone()),
            file: only.map(|id| project.sources.get(id).display.clone()),
            query: Selector::Name(name),
            outcome,
            suggestions: Vec::new(),
            close,
            sources,
        })
    }

    /// The complete catalog of a searched file, projected on the parsing
    /// thread. Failures name the captured file by its canonical path, as
    /// other input failures do, whichever path the request named it by, so a
    /// request answers alike from any working directory and through the
    /// service.
    fn of(&self, id: FileId) -> Result<Rc<Catalog>, AnalysisError> {
        if let Some(catalog) = self.projected.borrow().get(&id) {
            return Ok(Rc::clone(catalog));
        }
        let path = &self.project.sources.get(id).path;
        let source = self.project.index(id)?.source();
        let catalog = Rc::new(catalog(path, source, self.reads)?);
        self.projected.borrow_mut().insert(id, Rc::clone(&catalog));
        Ok(catalog)
    }
}

/// The complete catalog of a captured text, projected again under the
/// canonical path that loading parsed it by.
pub(super) fn catalog(
    path: &Path,
    source: &Arc<SourceText>,
    reads: Reads,
) -> Result<Catalog, AnalysisError> {
    let name = path.to_str().expect("loading names its inputs with text");
    crate::analysis::on_parsing_thread("tsparse-navigation", |parser| {
        match parser.parse(source.as_str(), name) {
            Ok(ast) => Ok(Catalog::for_reads(&ast, Arc::clone(source), reads)),
            Err(error) => {
                // Loading parsed the same text with the same capability.
                let mut error = InputError::unparsable(error, source, path);
                error.message = format!("captured text no longer parses: {}", error.message);
                Err(AnalysisError::Input(error))
            }
        }
    })
    .unwrap_or_else(|error| {
        Err(AnalysisError::Input(InputError {
            kind: InputErrorKind::Io,
            message: format!("cannot start the parsing thread: {error}"),
            path: Some(path.to_path_buf()),
            position: None,
        }))
    })
}

#[cfg(test)]
mod tests {
    use super::Captured;
    use crate::analysis::{AnalysisError, InputErrorKind};
    use crate::navigation::{Index, Kind, ShowOutcome, ShowQuery, Specifier};
    use crate::project::{Project, ProjectRequest, ProjectResponse};
    use crate::source::{SourcePosition, SourceText};
    use std::path::PathBuf;
    use std::sync::Arc;

    /// A temporary directory, removed on drop, a failed assertion included.
    struct Removed(PathBuf);

    impl Drop for Removed {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A name that misses FILE lists FILE's specifiers from its captured
    /// text projected again. When that projection fails, the request fails
    /// with that input failure, the one `--show --at` gives, and never
    /// answers `not_found`. The fault, captured text that no longer parses,
    /// is made after loading, since loading captures only text that parses.
    #[test]
    fn a_failed_projection_of_file_fails_a_missed_name() {
        let directory =
            std::env::temp_dir().join(format!("tsparse-reprojection-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        let directory = std::fs::canonicalize(&directory).unwrap();
        let _remove = Removed(directory.clone());
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{ "compilerOptions": { "noLib": true } }"#,
        )
        .unwrap();
        std::fs::write(directory.join("lib.ts"), "export const a = 1;\n").unwrap();
        let app = directory.join("app.ts");
        std::fs::write(&app, "import { a } from \"./lib\";\nexport const b = a;\n").unwrap();
        let mut project = Project::load(&directory.join("tsconfig.json")).unwrap();
        let show = |project: &Project, query: ShowQuery<super::NameSelector>| match project
            .execute(ProjectRequest::Show(query.into()))
        {
            Ok(ProjectResponse::Show(show)) => Ok(show.outcome),
            Ok(other) => panic!("{other:?}"),
            Err(error) => Err(error),
        };
        let missed = || ShowQuery::Name {
            name: "a".into(),
            file: Some(app.clone()),
        };
        let at = SourcePosition {
            line: 1,
            column: 10,
        };
        assert_eq!(
            show(&project, missed()).unwrap(),
            ShowOutcome::NotFound {
                specifiers: vec![Specifier {
                    kind: Kind::Import,
                    module: Some("./lib".into()),
                    anchor: at,
                }],
            }
        );

        let id = project.searched_file(&app).unwrap();
        project.navigation.files[id.index()] = Some(Captured::Index(Arc::new(
            Index::without_sites(Arc::new(SourceText::new("import { a } from;\n".into()))),
        )));
        let failure = show(&project, missed()).unwrap_err();
        let AnalysisError::Input(input) = &failure else {
            panic!("{failure:?}");
        };
        assert_eq!(input.kind, InputErrorKind::Syntax, "{input:?}");
        assert!(
            input
                .message
                .starts_with("captured text no longer parses: "),
            "{input:?}"
        );
        assert_eq!(input.path.as_deref(), Some(app.as_path()));
        // `--show --at` projects the file the same way and fails alike.
        assert_eq!(
            show(
                &project,
                ShowQuery::At {
                    file: app.clone(),
                    position: at,
                }
            )
            .unwrap_err(),
            failure
        );
        // A miss across the project names no file, so it projects none.
        assert_eq!(
            show(
                &project,
                ShowQuery::Name {
                    name: "absent".into(),
                    file: None,
                }
            )
            .unwrap(),
            ShowOutcome::NotFound {
                specifiers: Vec::new()
            }
        );
    }
}
