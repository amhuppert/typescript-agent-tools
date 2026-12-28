//! The declaration catalog of one captured source: projected records, the
//! statement sites beside them, the selection rules over both, and their
//! public form. Outline and show use the same records; selection reads only
//! keys, containment, targets, and statements' first tokens, never syntax. A selection index owns name selection and the facts that
//! describe a keyed site, for a snapshot's captured index and a catalog's
//! records alike. A catalog holds the source its records describe, so no
//! caller can pair it with other text, such as another generation's.

mod close;
mod hits;
mod members;

pub(crate) use close::shared_words;

use super::line::{Lines, Sites};
use super::projection::{self, Detail, Record, StatementSite};
use super::recovery::{self, LineFilter, Listed};
use super::{
    Candidate, Declaration, Found, Hit, Kind, NameFilter, Selector, Show, ShowOutcome, SourceRange,
    Specifier, TestEntry,
};
use crate::analysis::AnalysisError;
use crate::hash::FastMap;
use crate::source::{PositionError, SourcePosition, SourceText};
use crate::{Ast, NodeId, Span};
use smallvec::SmallVec;
use std::collections::HashMap;
use std::iter;
use std::num::NonZeroU32;
use std::ops::Range;
use std::sync::Arc;

/// What a read selects by, besides names and positions, that a catalog
/// prepares while it has the syntax tree.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Reads {
    pub(crate) paths: bool,
    pub(crate) lines: bool,
    /// What a row needs that says what its position declares
    /// (`Hit::names_declared`).
    pub(crate) members: bool,
    /// The bindings of the file, for what a declaration uses
    /// (`LineFilter::uses`).
    pub(crate) uses: bool,
}

impl Reads {
    /// These, with what `filter` asks for besides.
    pub(crate) fn with(self, filter: &LineFilter) -> Self {
        Self {
            uses: self.uses || filter.uses,
            ..self
        }
    }

    pub(crate) fn of<'s>(selectors: impl Iterator<Item = &'s Selector>) -> Self {
        let mut reads = Self::default();
        for selector in selectors {
            match selector {
                Selector::TestPath(_) => reads.paths = true,
                Selector::Line(_) => reads.lines = true,
                Selector::At(_) | Selector::Name(_) => {}
            }
        }
        reads
    }

    pub(crate) fn of_hits(hits: &[Hit]) -> Self {
        let mut reads = Self::of(hits.iter().map(|hit| &hit.selector));
        reads.members = hits.iter().any(Hit::names_declared);
        reads.lines |= reads.members
            || hits
                .iter()
                .any(|hit| hit.row.as_ref().is_some_and(|r| r.changed.is_some()));
        reads
    }
}

#[derive(Debug)]
pub(crate) struct Catalog {
    records: Vec<Record>,
    /// The statement sites, ordered by first token: a collection apart from
    /// `records`, so the outline, record ordinals, and `index` are the
    /// records' alone.
    statements: Vec<StatementSite>,
    /// The selection index of `records`, which owns name selection and the
    /// key, selector, and candidate of each keyed record, as it does for a
    /// snapshot's captured index; it holds the text `records` describe.
    index: Index,
    modules: projection::Modules,
    tests: Option<Vec<TestEntry>>,
    lines: Option<Lines>,
    members: Option<members::Members>,
}

impl Catalog {
    /// The catalog of `ast`, which was parsed from `source`.
    pub(crate) fn new(ast: &Ast<'_>, source: Arc<SourceText>) -> Self {
        Self::for_reads(ast, source, Reads::default())
    }

    /// Project tests, and what a line selects by, once when a read needs
    /// them. Edits, outlines and other queries never pay for a test walk.
    pub(crate) fn for_reads(ast: &Ast<'_>, source: Arc<SourceText>, reads: Reads) -> Self {
        debug_assert!(
            std::ptr::eq(ast.source(), source.as_str()),
            "a catalog describes the text its syntax tree was parsed from"
        );
        let Reads {
            paths,
            lines,
            members,
            uses: _,
        } = reads;
        let (records, statements) = projection::complete(ast);
        let index = Index::of(&records, source);
        let mut catalog = Self {
            modules: projection::Modules::new(ast, &records),
            tests: (paths || lines).then(|| super::test_outline::entries(ast, &index.source)),
            records,
            statements,
            index,
            lines: None,
            members: members.then(|| members::Members::new(ast)),
        };
        if lines {
            let tests = catalog
                .tests
                .iter()
                .flatten()
                .filter(|entry| !super::test_outline::is_suite(entry))
                .map(|entry| {
                    catalog
                        .test_statement(entry)
                        .expect("a test's position is in the text it was read from")
                });
            catalog.lines = Some(Lines::new(
                ast,
                &catalog.records,
                &catalog.statements,
                tests,
            ));
        }
        catalog
    }

    /// A change row names the innermost declaration at the changed
    /// character, including one-line declarations that line reads expand.
    pub(crate) fn changed(&self, offset: usize) -> Option<SelectedSite> {
        self.lines().changed(self.sites(), offset)
    }

    pub(crate) fn covering(&self, offset: usize) -> impl Iterator<Item = SelectedSite> {
        self.lines().around(offset)
    }

    pub(crate) fn label(&self, site: SelectedSite) -> String {
        let declaration = match site {
            SelectedSite::Statement(i) => self.found_statement(i, "").declaration,
            SelectedSite::Record(i) => self.declaration(i),
        };
        super::on_one_line(&declaration.selector.unwrap_or(declaration.label))
    }

    pub(crate) fn titled(&self, text: &str) -> Vec<SelectedSite> {
        self.tests
            .iter()
            .flatten()
            .filter(|entry| {
                entry.segment == text
                    || entry.name.as_deref().is_some_and(|name| {
                        name == text
                            || ['\'', '"', '`'].iter().any(|&q| {
                                name.strip_prefix(q).and_then(|s| s.strip_suffix(q)) == Some(text)
                            })
                    })
            })
            .map(|entry| {
                SelectedSite::Statement(self.test_statement(entry).expect("test in its source"))
            })
            .collect()
    }

    /// A patch can name a suite by its outline line even though a line
    /// read inside the suite deliberately skips the enclosing call.
    pub(crate) fn test_starting_on(&self, line: usize) -> Option<SelectedSite> {
        let mut entries = self
            .tests
            .as_ref()?
            .iter()
            .filter(|e| e.anchor.line == line);
        let entry = entries.next()?;
        entries.next().is_none().then(|| {
            SelectedSite::Statement(self.test_statement(entry).expect("test in its source"))
        })
    }

    /// The statement site that is a test call.
    fn test_statement(&self, entry: &TestEntry) -> Result<usize, PositionError> {
        let offset = self.index.source.offset(entry.anchor)?;
        Ok(self
            .statement_at(offset)
            .expect("a test is an expression statement"))
    }

    /// Project position reads and file reads have identical recovery rules:
    /// what `selector` selects, or what its reader needs next, whose source
    /// is given for the lines `filter` asks for. Edits call select directly.
    pub(crate) fn show(
        &self,
        file: &str,
        path: &std::path::Path,
        selector: &Selector,
        filter: &LineFilter,
    ) -> Result<Show, AnalysisError> {
        let selection = self
            .select(selector)
            .map_err(|error| super::invalid_position(error, path, selector))?;
        let mut show = Show {
            project: None,
            file: Some(file.to_owned()),
            query: selector.clone(),
            outcome: outcome(file, self, &selection),
            suggestions: Vec::new(),
            close: Vec::new(),
            head: None,
            sources: Vec::new(),
        };
        let around = match (&mut show.outcome, selector) {
            (ShowOutcome::Found(_), _) | (ShowOutcome::NotFound { .. }, Selector::TestPath(_)) => {
                return Ok(show);
            }
            (ShowOutcome::Ambiguous(_), _) => {
                let sites = selection.0.iter().map(|&site| self.listed(site));
                show.sources = recovery::sources(sites, filter);
                return Ok(show);
            }
            (ShowOutcome::NotFound { specifiers }, Selector::Name(name)) => {
                *specifiers = self.specifiers(&name.name, path)?;
                show.close = self.index.close_names(name, file);
                return Ok(show);
            }
            (ShowOutcome::NotFound { .. }, Selector::At(at)) => {
                let offset = self.index.source.offset(*at).expect("valid miss");
                self.around(file, offset..offset + 1)
            }
            (ShowOutcome::NotFound { .. }, Selector::Line(line)) => {
                self.around(file, self.line_miss(*line))
            }
        };
        show.suggestions = around.suggestions;
        show.sources = recovery::sources(
            around.enclosing.into_iter().map(|site| self.listed(site)),
            filter,
        );
        Ok(show)
    }

    /// Where a listed site's source is.
    fn listed(&self, site: SelectedSite) -> Listed<'_> {
        Listed {
            text: &self.index.source,
            range: match site {
                SelectedSite::Record(record) => self.records[record].range,
                SelectedSite::Statement(statement) => self.statements[statement].range,
            },
        }
    }

    /// The anchor of the one declaration that `line` asks about, or the answer that it asks about none or several. A test,
    /// a hook and an import of no name declare none to ask about, and an
    /// import of several does not say which.
    pub(crate) fn declared(
        &self,
        file: &str,
        path: &std::path::Path,
        line: usize,
    ) -> Result<Result<SourcePosition, Show>, AnalysisError> {
        let query = Selector::Line(line);
        let sites = self
            .lines()
            .innermost(self.sites(), line)
            .map_err(|error| super::invalid_position(error, path, &query))?;
        let suggestions = match sites[..] {
            [] => self.around(file, self.line_miss(line)).suggestions,
            _ => Vec::new(),
        };
        let names: Vec<SelectedSite> = sites
            .into_iter()
            .flat_map(|site| match site {
                SelectedSite::Record(record) => vec![SelectedSite::Record(record)],
                SelectedSite::Statement(statement) => {
                    let range = self.statements[statement].range;
                    (0..self.records.len())
                        .filter(|&record| self.records[record].range == range)
                        .map(SelectedSite::Record)
                        .collect()
                }
            })
            .collect();
        Ok(match names[..] {
            [SelectedSite::Record(record)] => {
                Ok(self.index.source.position(self.records[record].anchor))
            }
            _ => Err(Show {
                project: None,
                file: Some(file.to_owned()),
                query,
                outcome: outcome(file, self, &Selection(names)),
                suggestions,
                close: Vec::new(),
                head: None,
                sources: Vec::new(),
            }),
        })
    }

    /// What a line that selects none asks about: its tokens, or all of it
    /// when it has none.
    fn line_miss(&self, line: usize) -> Range<usize> {
        let line = self.index.source.line(line).expect("valid miss");
        self.lines()
            .tokens(self.index.source.as_str(), &line)
            .unwrap_or(line)
    }

    fn lines(&self) -> &Lines {
        self.lines.as_ref().expect("lines in file read selectors")
    }

    fn sites(&self) -> Sites<'_> {
        Sites {
            source: &self.index.source,
            records: &self.records,
            statements: &self.statements,
        }
    }

    /// A test path selects matching expression statements in outline order.
    /// A line selects what `Lines::readable` shows its reader.
    /// A name selects records only. A position selects the records
    /// anchored at it or with a target that
    /// contains it, in source order; only when there are none, the
    /// statement whose first token contains it, from the token's first
    /// character up to but not including its end. A position outside the
    /// text is an error; one that names no site selects no record.
    pub(crate) fn select(&self, selector: &Selector) -> Result<Selection, PositionError> {
        Ok(match selector {
            Selector::Name(name) => Selection(
                self.index
                    .select_name(&name.name, name.filter)
                    .into_iter()
                    .map(|site| SelectedSite::Record(self.index.record(site)))
                    .collect(),
            ),
            Selector::At(position) => self.at(self.index.source.offset(*position)?),
            Selector::TestPath(path) => {
                let tests = self
                    .tests
                    .as_deref()
                    .expect("test path in file read selectors");
                Selection(
                    super::test_outline::matching(tests, path)
                        .map(|entry| self.test_statement(entry).map(SelectedSite::Statement))
                        .collect::<Result<_, PositionError>>()?,
                )
            }
            Selector::Line(line) => Selection(self.lines().readable(self.sites(), *line)?),
        })
    }

    fn at(&self, offset: usize) -> Selection {
        let mut sites: Vec<_> = self
            .records
            .iter()
            .enumerate()
            .filter(|(_, record)| {
                record.anchor == offset
                    || record
                        .targets
                        .iter()
                        .any(|target| target.start <= offset && offset < target.end)
            })
            .map(|(index, _)| SelectedSite::Record(index))
            .collect();
        if sites.is_empty()
            && let Some(statement) = self.statement_at(offset)
        {
            sites.push(SelectedSite::Statement(statement));
        }
        Selection(sites)
    }

    /// On a valid miss of `span` only, suggest the innermost statement
    /// containing its start and the smallest declaration enclosing all of it
    /// (otherwise the smallest enclosing its start, otherwise the nearest
    /// anchor). Omit a site whose anchor would select something else, so
    /// that each has a command that reads it.
    fn around(&self, file: &str, span: Range<usize>) -> Around {
        let offset = span.start;
        let mut suggestions = Vec::new();
        if let Some(i) = self.innermost_statement(offset)
            && self.at(self.statements[i].first.start).single() == Some(SelectedSite::Statement(i))
        {
            suggestions.push(self.site_candidate(SelectedSite::Statement(i), file));
        }
        let extent = self.extents(offset);
        let encloses = |r: &Record| {
            let extent = extent(r);
            extent.start <= offset && offset < extent.end
        };
        let holds = |r: &Record| encloses(r) && span.end <= extent(r).end;
        let mut enclosing = None;
        if let Some((i, record)) = self.records.iter().enumerate().min_by_key(|(_, r)| {
            let size = if encloses(r) {
                extent(r).end - extent(r).start
            } else {
                0
            };
            (
                !holds(r),
                !encloses(r),
                size,
                r.anchor.abs_diff(offset),
                r.anchor,
            )
        }) && self.at(record.anchor).single() == Some(SelectedSite::Record(i))
        {
            suggestions.push(self.candidate(i, file));
            enclosing = holds(record).then_some(SelectedSite::Record(i));
        }
        Around {
            suggestions,
            enclosing,
        }
    }

    /// What each record encloses, for the records around `offset`.
    ///
    /// Several declarations can designate one statement, as two variables
    /// or the names of an import do. Each encloses its own part of that
    /// statement (`Reach::own`), and none what is outside every part, such
    /// as the module's name. One that has a statement to itself encloses all
    /// of it, also the assignment or `export default` that names a function
    /// (`Reach::cover`), as for a line.
    fn extents(&self, offset: usize) -> impl Fn(&Record) -> Span + use<> {
        let mut designated: FastMap<(usize, usize), usize> = FastMap::default();
        for Record { range, .. } in &self.records {
            if range.start <= offset && offset < range.end {
                *designated.entry((range.start, range.end)).or_default() += 1;
            }
        }
        move |r| match (r.reach, designated.get(&(r.range.start, r.range.end))) {
            (Some(reach), Some(2..)) => reach.own,
            (Some(reach), _) => reach.cover,
            (None, _) => r.range,
        }
    }

    /// The innermost statement site around `offset`.
    fn innermost_statement(&self, offset: usize) -> Option<usize> {
        self.statements
            .iter()
            .rposition(|site| site.range.start <= offset && offset < site.range.end)
    }

    /// The statement site whose first token contains `offset`. First tokens
    /// are ordered and never overlap, since a token is the first token of at
    /// most one statement.
    fn statement_at(&self, offset: usize) -> Option<usize> {
        let at = self
            .statements
            .partition_point(|statement| statement.first.end <= offset);
        self.statements
            .get(at)
            .filter(|statement| statement.first.start <= offset)
            .map(|_| at)
    }

    /// The import and export specifiers that spell `name` without
    /// declaring it, in source order: the records whose `unkeyed_alias`,
    /// which the projection gives only such specifiers, is exactly `name`.
    pub(crate) fn specifiers(
        &self,
        name: &str,
        path: &std::path::Path,
    ) -> Result<Vec<Specifier>, crate::analysis::InputError> {
        self.records
            .iter()
            .filter(|record| record.unkeyed_alias.as_deref() == Some(name))
            .map(|record| {
                let anchor = self.index.source.position(record.anchor);
                let module =
                    self.modules
                        .get(record)
                        .map_err(|()| crate::analysis::InputError {
                            kind: crate::analysis::InputErrorKind::Unsupported,
                            message: "module specifier is not a Unicode string literal".into(),
                            path: Some(path.to_owned()),
                            position: Some(anchor),
                        })?;
                Ok(Specifier {
                    kind: record.kind,
                    anchor,
                    module,
                })
            })
            .collect()
    }

    /// Every declaration, in source order.
    pub(crate) fn outline(
        &self,
        project: Option<std::path::PathBuf>,
        file: String,
    ) -> super::Outline {
        self.outline_of(project, file, 0..self.records.len())
    }

    /// The part of the outline that the row of `record` is made of: its entry,
    /// the last one, and before it those of the declarations around it.
    pub(crate) fn row(
        &self,
        project: Option<std::path::PathBuf>,
        file: String,
        record: usize,
    ) -> super::Outline {
        let around = iter::successors(Some(record), |&index| self.records[index].parent);
        let mut records: Vec<usize> = around.collect();
        records.reverse();
        self.outline_of(project, file, records.into_iter())
    }

    /// The outline of `records`, which ascend.
    fn outline_of(
        &self,
        project: Option<std::path::PathBuf>,
        file: String,
        records: impl ExactSizeIterator<Item = usize>,
    ) -> super::Outline {
        let mut literals = Vec::new();
        let mut names = Vec::with_capacity(records.len());
        let mut modules = Vec::new();
        let mut module_names = Vec::new();
        let mut positions = Vec::new();
        let mut exports = Vec::new();
        let mut shared = Vec::new();
        let every_shared = self.index.shared();
        let entries = records
            .enumerate()
            .map(|(index, ordinal)| {
                let record = &self.records[ordinal];
                if !record.literals.is_empty() {
                    literals.push((index, record.literals.clone()));
                }
                names.push(record.name.clone());
                if let Some(literal) = self.modules.label(record) {
                    if literal.contains('\\')
                        && let Ok(Some(exact)) = self.modules.get(record)
                        && !exact.starts_with('"')
                    {
                        module_names.push((index, exact));
                    }
                    modules.push((index, literal));
                }
                if record.place != record.anchor {
                    positions.push((index, self.index.source.position(record.place)));
                }
                if record.exported {
                    exports.push(index);
                }
                if every_shared.binary_search(&ordinal).is_ok() {
                    shared.push(index);
                }
                self.declaration(ordinal)
            })
            .collect();
        super::Outline {
            project,
            file,
            entries,
            literals,
            names,
            modules,
            module_names,
            positions,
            exports,
            shared,
        }
    }

    /// The record that declares the name at `offset`, or without one, as for a
    /// parameter, the innermost around it, whose row or source shows it.
    pub(crate) fn record_of(&self, offset: usize) -> Option<usize> {
        let names = |record: &Record| {
            record.anchor == offset
                || record.place == offset
                || record.targets.iter().any(|target| target.start == offset)
        };
        self.records.iter().position(names).or_else(|| {
            let extent = self.extents(offset);
            let around = self.records.iter().enumerate().filter(|(_, record)| {
                let extent = extent(record);
                extent.start <= offset && offset < extent.end
            });
            // Records precede their descendants.
            let innermost = around.rev().min_by_key(|(_, record)| {
                let extent = extent(record);
                extent.end - extent.start
            });
            innermost.map(|(index, _)| index)
        })
    }

    /// The selected site with its exact source, in `file`.
    pub(crate) fn selected(&self, site: SelectedSite, file: &str) -> Found {
        match site {
            SelectedSite::Record(index) => self.found(index, file),
            SelectedSite::Statement(statement) => self.found_statement(statement, file),
        }
    }

    /// The selected declaration with its exact source, in `file`.
    pub(crate) fn found(&self, index: usize, file: &str) -> Found {
        let Record { range, parent, .. } = self.records[index];
        Found {
            file: file.to_owned(),
            declaration: self.declaration(index),
            source: self.index.source.as_str()[range.start..range.end].to_owned(),
            enclosing: self.selectors_from(parent),
            used: None,
        }
    }

    /// The selectors of `record` and the records around it that have one, the
    /// innermost first.
    fn selectors_from(&self, record: Option<usize>) -> Vec<String> {
        iter::successors(record, |&index| self.records[index].parent)
            .filter_map(|index| self.index.selector(self.index.site_of(index)?))
            .collect()
    }

    /// The selected statement site with its exact source, in `file`: a
    /// declaration of kind `Statement`, without a key, selector, or
    /// signature.
    pub(crate) fn found_statement(&self, statement: usize, file: &str) -> Found {
        let source = &self.index.source;
        let statement = &self.statements[statement];
        let range = statement.range;
        let extent = self.extents(range.start);
        // One with the statement's range is what the statement declares. Records
        // precede their descendants, so of equal extents the last is the
        // innermost.
        let around = self.records.iter().enumerate().rev().filter(|(_, record)| {
            let extent = extent(record);
            extent.start <= range.start && range.end <= extent.end && record.range != range
        });
        let nearest = around.min_by_key(|(_, record)| {
            let extent = extent(record);
            extent.end - extent.start
        });
        Found {
            file: file.to_owned(),
            declaration: Declaration {
                label: statement.label.clone(),
                key: None,
                selector: None,
                kind: Kind::Statement,
                anchor: source.position(statement.first.start),
                range: SourceRange {
                    start: source.position(range.start),
                    end: source.position(range.end),
                },
                signature: None,
                depth: statement.depth,
            },
            source: source.as_str()[range.start..range.end].to_owned(),
            enclosing: self.selectors_from(nearest.map(|(index, _)| index)),
            used: None,
        }
    }

    fn declaration(&self, index: usize) -> Declaration {
        let source = &self.index.source;
        let record = &self.records[index];
        let site = self.index.site_of(index);
        Declaration {
            label: record.label.clone(),
            key: site.map(|site| self.index.key(site).to_owned()),
            selector: site.and_then(|site| self.index.selector(site)),
            kind: record.kind,
            anchor: source.position(record.anchor),
            range: SourceRange {
                start: source.position(record.range.start),
                end: source.position(record.range.end),
            },
            signature: record.signature.clone(),
            depth: record.depth,
        }
    }

    fn site_candidate(&self, site: SelectedSite, file: &str) -> Candidate {
        match site {
            SelectedSite::Record(index) => self.candidate(index, file),
            SelectedSite::Statement(index) => {
                let statement = &self.statements[index];
                Candidate {
                    file: file.to_owned(),
                    label: statement.label.clone(),
                    kind: Kind::Statement,
                    key: None,
                    selector: None,
                    anchor: self.index.source.position(statement.first.start),
                }
            }
        }
    }

    /// One of several matches, in `file`: a keyed record as its index
    /// describes it, which is also how a project-wide name search gives it.
    pub(crate) fn candidate(&self, index: usize, file: &str) -> Candidate {
        if let Some(site) = self.index.site_of(index) {
            return self.index.candidate(site, file);
        }
        // Only a position selects a site without a key.
        let record = &self.records[index];
        Candidate {
            file: file.to_owned(),
            label: record.label.clone(),
            kind: record.kind,
            key: None,
            selector: None,
            anchor: self.index.source.position(record.anchor),
        }
    }
}

/// The sites around a missed position or line.
struct Around {
    suggestions: Vec<Candidate>,
    /// The declaration that contains all of it, the last of `suggestions`.
    enclosing: Option<SelectedSite>,
}

/// A catalog with the syntax tree its records were projected from: the one
/// way to learn which syntax a selected site is, lent only while the tree
/// lives. Selection, candidates, and excerpts are the catalog's, so an
/// operation on a selected site, such as an edit, selects exactly as
/// `show` does and decides afterwards what the site supports.
pub(crate) struct Syntax<'t, 'src> {
    ast: &'t Ast<'src>,
    catalog: Catalog,
}

/// What a selector selects in one catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Selection(Vec<SelectedSite>);

impl Selection {
    pub(crate) fn sites(&self) -> &[SelectedSite] {
        &self.0
    }

    /// The one site selected, if exactly one is.
    pub(crate) fn single(&self) -> Option<SelectedSite> {
        match self.0.as_slice() {
            [site] => Some(*site),
            _ => None,
        }
    }
}

/// One selected site of a catalog: a record, by ordinal, or a statement
/// site, by its place among the statement sites.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SelectedSite {
    Record(usize),
    Statement(usize),
}

/// One selected site's syntax in a `Syntax`'s tree.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SiteSyntax {
    /// The site's own node, such as a variable declaration or a method.
    pub(crate) node: NodeId,
    /// What the site designates as a whole, which `show` excerpts: a
    /// binding's variable statement, a specifier's import or export
    /// declaration, and otherwise the site's node (`projection::Record`),
    /// which for a statement site is the statement.
    pub(crate) designation: NodeId,
    pub(crate) kind: Kind,
}

impl<'t, 'src> Syntax<'t, 'src> {
    /// The catalog of `ast`, which was parsed from `source`, with its tree.
    pub(crate) fn new(ast: &'t Ast<'src>, source: Arc<SourceText>) -> Self {
        Self {
            ast,
            catalog: Catalog::new(ast, source),
        }
    }

    pub(crate) fn for_patch(ast: &'t Ast<'src>, source: Arc<SourceText>) -> Self {
        Self {
            ast,
            catalog: Catalog::for_reads(
                ast,
                source,
                Reads {
                    lines: true,
                    ..Reads::default()
                },
            ),
        }
    }

    pub(crate) fn ast(&self) -> &'t Ast<'src> {
        self.ast
    }

    pub(crate) fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The same extent for finding a patch and checking its boundary.
    pub(crate) fn patch_span(&self, site: SelectedSite) -> Span {
        let node = self.site(site).designation;
        let mut span = self.ast.token_span(node);
        span.start = super::leading_start(self.ast, node);
        span
    }

    /// The syntax of a selected site.
    pub(crate) fn site(&self, site: SelectedSite) -> SiteSyntax {
        match site {
            SelectedSite::Record(index) => {
                let record = &self.catalog.records[index];
                SiteSyntax {
                    node: record.node,
                    designation: record.designation,
                    kind: record.kind,
                }
            }
            SelectedSite::Statement(statement) => {
                let node = self.catalog.statements[statement].node;
                SiteSyntax {
                    node,
                    designation: node,
                    kind: Kind::Statement,
                }
            }
        }
    }
}

/// Key segments, almost always one.
type Segments<'a> = SmallVec<[&'a str; 1]>;

/// A compact selection index of one captured source: the keyed sites,
/// each with its key, nearest keyed container, kind, anchor, and range,
/// enough to select by name, to describe candidates and to give their
/// source, so that a name of many matches parses no file again. It is the
/// one owner of those facts: a catalog derives its keys, selectors, and
/// candidates from the index of its own records. Signatures, unkeyed sites,
/// and statement sites, which only a position selects, are left to the
/// complete catalog, which projecting the same text again gives, with each
/// site at its `record` ordinal.
#[derive(Debug)]
pub(crate) struct Index {
    sites: Vec<Site>,
    /// The labels that differ from their site's key, such as quoted string
    /// names, by site.
    labels: Vec<(u32, Box<str>)>,
    source: Arc<SourceText>,
}

#[derive(Debug)]
struct Site {
    /// The site's ordinal among every projected record of the file.
    record: u32,
    /// The nearest keyed container, as an index into `sites` plus one.
    parent: Option<NonZeroU32>,
    anchor: u32,
    /// `Record::range`.
    start: u32,
    end: u32,
    kind: Kind,
    /// Whether `key` joins several segments with `.`, as a dotted
    /// namespace's does; other keys are one segment that may hold a `.`.
    dotted: bool,
    /// Unlike `parent`, count even a keyless enclosing declaration.
    top_level: bool,
    key: Box<str>,
}

impl Index {
    /// The index of `ast`, which was parsed from `source`, projected
    /// without the labels and signatures only a catalog shows.
    pub(crate) fn new(ast: &Ast<'_>, source: Arc<SourceText>) -> Self {
        debug_assert!(
            std::ptr::eq(ast.source(), source.as_str()),
            "an index describes the text its syntax tree was parsed from"
        );
        Self::of(&projection::project(ast, Detail::Selection), source)
    }

    /// The index of a projection's `records` of `source`.
    fn of(records: &[Record], source: Arc<SourceText>) -> Self {
        // Each record's nearest keyed container or itself, as a site.
        let mut keyed: Vec<Option<u32>> = Vec::with_capacity(records.len());
        let mut sites = Vec::new();
        let mut labels = Vec::new();
        for (ordinal, record) in records.iter().enumerate() {
            let container = record.parent.and_then(|parent| keyed[parent]);
            if record.key.is_empty() {
                keyed.push(container);
                continue;
            }
            let site = narrow(sites.len());
            let key = record.key.join(".");
            if record.label != key {
                labels.push((site, record.label.as_str().into()));
            }
            sites.push(Site {
                record: narrow(ordinal),
                parent: container.map(|parent| {
                    parent
                        .checked_add(1)
                        .and_then(NonZeroU32::new)
                        .expect("a site number fits in u32")
                }),
                anchor: narrow(record.anchor),
                start: narrow(record.range.start),
                end: narrow(record.range.end),
                kind: record.kind,
                dotted: record.key.len() > 1,
                top_level: record.parent.is_none(),
                key: key.into_boxed_str(),
            });
            keyed.push(Some(site));
        }
        sites.shrink_to_fit();
        labels.shrink_to_fit();
        Self {
            sites,
            labels,
            source,
        }
    }

    fn segments(&self, site: usize) -> Segments<'_> {
        let site = &self.sites[site];
        if site.dotted {
            site.key.split('.').collect()
        } else {
            smallvec::smallvec![&*site.key]
        }
    }

    fn parent(&self, site: usize) -> Option<usize> {
        self.sites[site]
            .parent
            .map(|parent| parent.get() as usize - 1)
    }

    /// The records whose qualified name selects other sites too, ascending:
    /// for each site, whether `select_name` of its whole path gives it alone,
    /// answered for all of them in one pass. The end of a path selects every
    /// site whose path has that end, so this counts the sites by each end of
    /// their paths, in a tree that branches at the last segment first.
    fn shared(&self) -> Vec<usize> {
        let mut steps: HashMap<(usize, &str), usize> = HashMap::new();
        let mut selected = vec![0usize];
        let mut ends = Vec::with_capacity(self.sites.len());
        for site in 0..self.sites.len() {
            let mut end = 0;
            for segment in self.path(site).into_iter().rev() {
                end = *steps.entry((end, segment)).or_insert_with(|| {
                    selected.push(0);
                    selected.len() - 1
                });
                selected[end] += 1;
            }
            ends.push(end);
        }
        let shared = ends.into_iter().enumerate();
        shared
            .filter(|&(_, end)| selected[end] > 1)
            .map(|(site, _)| self.record(site))
            .collect()
    }

    /// The sites a name selects, in source order: each site whose key ends
    /// the name, and whose nearest keyed ancestors' keys are the name's
    /// earlier segments, in order. Ancestors without a key are skipped;
    /// ancestors beyond the name are unconstrained.
    pub(crate) fn select_name(&self, name: &str, filter: NameFilter) -> Vec<usize> {
        let segments: Vec<&str> = name.split('.').collect();
        if !segments.iter().all(|segment| spellable(segment)) {
            return Vec::new();
        }
        (0..self.sites.len())
            .filter(|&site| self.passes(site, filter) && self.matches(site, &segments))
            .collect()
    }

    fn passes(&self, site: usize, filter: NameFilter) -> bool {
        let site = &self.sites[site];
        (!filter.top_level || site.top_level) && filter.kind.is_none_or(|kind| kind == site.kind)
    }

    /// The selector of each member declaration with this exact decoded key, by
    /// the offset of its anchor and in that order. One with an unspellable key
    /// or ancestor has none, and several may have the same one. This is a
    /// different question from `select_name`: an empty key is a valid member
    /// identity even though the selector language cannot spell it.
    pub(crate) fn member_selectors(&self, name: &str) -> Vec<(usize, Option<String>)> {
        let mut selectors: Vec<_> = self
            .sites
            .iter()
            .enumerate()
            .filter(|(_, site)| {
                site.key.as_ref() == name
                    && matches!(
                        site.kind,
                        Kind::Method | Kind::Accessor | Kind::Property | Kind::EnumMember
                    )
            })
            .map(|(site, entry)| (entry.anchor as usize, self.selector(site)))
            .collect();
        selectors.sort_by_key(|(anchor, _)| *anchor);
        selectors
    }

    /// The selector of the declaration anchored at `offset`.
    pub(crate) fn selector_at(&self, offset: usize) -> Option<String> {
        let mut sites = self.sites.iter();
        let site = sites.position(|site| site.anchor as usize == offset)?;
        self.selector(site)
    }

    /// The kind of the declaration anchored at `offset`.
    pub(crate) fn kind_at(&self, offset: usize) -> Option<Kind> {
        let mut sites = self.sites.iter();
        Some(sites.find(|site| site.anchor as usize == offset)?.kind)
    }

    /// The selector of the last declaration before `offset` that encloses it:
    /// of `api` for an offset in its object.
    pub(crate) fn enclosing_selector(&self, offset: usize) -> Option<String> {
        let encloses = |site: &Site| site.start as usize <= offset && offset < site.end as usize;
        let sites = self.sites.iter().enumerate();
        let (site, _) = sites
            .filter(|(_, site)| site.anchor as usize <= offset && encloses(site))
            .max_by_key(|(_, site)| site.anchor)?;
        self.selector(site)
    }

    fn matches(&self, site: usize, segments: &[&str]) -> bool {
        let mut remaining = segments;
        let mut current = Some(site);
        while let Some(at) = current {
            for segment in self.segments(at).iter().rev() {
                let Some((last, rest)) = remaining.split_last() else {
                    return true;
                };
                if last != segment {
                    return false;
                }
                remaining = rest;
            }
            if remaining.is_empty() {
                return true;
            }
            current = self.parent(at);
        }
        false
    }

    /// Where a site's source is.
    pub(crate) fn listed(&self, site: usize) -> Listed<'_> {
        let site = &self.sites[site];
        Listed {
            text: &self.source,
            range: Span {
                start: site.start as usize,
                end: site.end as usize,
            },
        }
    }

    /// A site's ordinal among the file's complete catalog records.
    pub(crate) fn record(&self, site: usize) -> usize {
        self.sites[site].record as usize
    }

    /// The site of the record at `ordinal`, if it has a key.
    fn site_of(&self, ordinal: usize) -> Option<usize> {
        self.sites
            .binary_search_by_key(&ordinal, |site| site.record as usize)
            .ok()
    }

    /// A site's key: its name's exact text, or a dotted namespace's
    /// segments joined with `.`.
    fn key(&self, site: usize) -> &str {
        &self.sites[site].key
    }

    /// One of several matches, in `file`.
    pub(crate) fn candidate(&self, site: usize, file: &str) -> Candidate {
        let entry = &self.sites[site];
        let label = match self
            .labels
            .binary_search_by_key(&(site as u32), |(site, _)| *site)
        {
            Ok(at) => self.labels[at].1.to_string(),
            Err(_) => entry.key.to_string(),
        };
        Candidate {
            file: file.to_owned(),
            label,
            kind: entry.kind,
            key: Some(entry.key.to_string()),
            selector: self.selector(site),
            anchor: self.source.position(entry.anchor as usize),
        }
    }

    /// The segments of a site's qualified name: the keys of its keyed
    /// ancestors, outermost first, and its own.
    fn path(&self, site: usize) -> Vec<&str> {
        let mut segments: Vec<&str> = Vec::new();
        let mut current = Some(site);
        while let Some(at) = current {
            segments.extend(self.segments(at).into_iter().rev());
            current = self.parent(at);
        }
        segments.reverse();
        segments
    }

    /// A site's qualified selector: its `path` joined with `.`, when the
    /// selector language can spell every segment (`spellable`).
    fn selector(&self, site: usize) -> Option<String> {
        let path = self.path(site);
        path.iter()
            .all(|segment| spellable(segment))
            .then(|| path.join("."))
    }

    /// An index of `source` with no sites, whatever the text: a test's
    /// stand-in for captured text that projecting again fails to parse,
    /// which loading never captures.
    #[cfg(test)]
    pub(crate) fn without_sites(source: Arc<SourceText>) -> Self {
        Self {
            sites: Vec::new(),
            labels: Vec::new(),
            source,
        }
    }

    /// The captured text the index describes.
    pub(crate) fn source(&self) -> &Arc<SourceText> {
        &self.source
    }
}

/// A record ordinal, site number, or offset of one file, stored in 32 bits
/// as the binder stores its record identities.
fn narrow(value: usize) -> u32 {
    u32::try_from(value).expect("a file's records and offsets fit in u32")
}

/// The outcome of a selection in `catalog`, whose file results name
/// `file`: one site, a record or a statement site, is found, several
/// sites are candidates, and none is not found, listing no specifier: a
/// show that misses a name fills them (`Catalog::specifiers`), and an
/// edit's selection lists none.
pub(crate) fn outcome(file: &str, catalog: &Catalog, selection: &Selection) -> ShowOutcome {
    match selection.0.as_slice() {
        [] => ShowOutcome::NotFound {
            specifiers: Vec::new(),
        },
        [site] => ShowOutcome::Found(Box::new(catalog.selected(*site, file))),
        sites => ShowOutcome::Ambiguous(
            sites
                .iter()
                .map(|&site| catalog.site_candidate(site, file))
                .collect(),
        ),
    }
}

/// The selector language: a selector is key segments joined with `.`, so
/// it can spell exactly the non-empty segments that contain no `.`. This one
/// rule decides which selectors match (`settings..e` matches nothing) and
/// which entries report a `selector` (`settings.display-name` and
/// `@scope/pkg.X` do; a key `"a.b"` does not). A product rule: TypeScript
/// has no selector language.
fn spellable(segment: &str) -> bool {
    !segment.is_empty() && !segment.contains('.')
}
