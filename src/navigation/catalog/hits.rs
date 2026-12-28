//! What several hits of a search select in one catalog, each declaration
//! once (`crate::navigation::hit`).

use super::members::Members;
use super::{Catalog, SelectedSite};
use crate::Span;
use crate::analysis::AnalysisError;
use crate::hash::FastMap;
use crate::navigation::{Hit, HitSelection, Kind, LineFilter, Selector, Show, ShowOutcome};
use std::cmp::Reverse;
use std::path::Path;

/// What makes two hits one selection.
#[derive(PartialEq, Eq, Hash)]
enum Same {
    /// The same source: a declaration, or a statement by any of its names.
    Source { start: usize, end: usize },
    /// The same declarations, of which a hit selects no one.
    Several(Vec<SelectedSite>),
    /// The same hit that selects nothing, with the answer it has.
    Nothing { selector: String, failed: bool },
}

impl Catalog {
    /// The selections of `hits`, in the order of their first hits, in `file`,
    /// which failures name `path`. `filter` is as for `Catalog::show`.
    pub(crate) fn hits(
        &self,
        file: &str,
        path: &Path,
        hits: &[Hit],
        filter: &LineFilter,
    ) -> Vec<HitSelection> {
        let mut selections: Vec<HitSelection> = Vec::new();
        let mut sources: Vec<Option<(Span, SelectedSite)>> = Vec::new();
        let mut known: FastMap<Same, usize> = FastMap::default();
        // What the lines before select, since a search prints one for each of
        // its matches on it.
        let mut lines: FastMap<usize, usize> = FastMap::default();
        for (index, hit) in hits.iter().enumerate() {
            let checked = self.checked(hit, path);
            let selector = &hit.selector;
            // What a line selects depends on it alone, unless a row says which
            // of its places is asked for.
            let line = match *selector {
                Selector::Line(line) if checked.is_ok() && !hit.has_column() => Some(line),
                _ => None,
            };
            if let Some(&at) = line.and_then(|line| lines.get(&line)) {
                selections[at].hits.push(index);
                continue;
            }
            let selected = match &checked {
                Ok(()) if hit.row.as_ref().is_some_and(|row| row.changed.is_some()) => {
                    Ok(Vec::new())
                }
                Ok(()) => self.select(selector).map(|selection| selection.0),
                Err(_) => Ok(Vec::new()),
            };
            let around = match &selected {
                Ok(sites) if checked.is_ok() && sites.len() != 1 => self.around_row(hit),
                Ok(_) | Err(_) => None,
            };
            let selected = match around {
                Some(site) => Ok(vec![site]),
                None => selected,
            };
            let source = match selected.as_deref() {
                Ok(&[site]) => Some((self.listed(site).range, site)),
                Ok(_) | Err(_) => None,
            };
            let same = match (source, selected) {
                (Some((Span { start, end }, _)), _) => Same::Source { start, end },
                (None, Ok(sites)) if !sites.is_empty() => Same::Several(sites),
                (None, Ok(_) | Err(_)) => Same::Nothing {
                    selector: format!("{selector:?}"),
                    failed: checked.is_err(),
                },
            };
            let known_at = known.get(&same).copied();
            if let Some(line) = line {
                lines.insert(line, known_at.unwrap_or(selections.len()));
            }
            if let Some(at) = known_at {
                selections[at].hits.push(index);
                if let (Some((_, by)), Some((range, first))) = (source, sources[at])
                    && by != first
                    && let Some(statement) = self.statement_of(range)
                {
                    // Two of its names select it, so it is no longer the
                    // declaration of the first.
                    sources[at] = Some((range, statement));
                    let query = hits[selections[at].hits[0]].selector.clone();
                    selections[at].answer = Ok(self.found_at(statement, file, query));
                }
                continue;
            }
            known.insert(same, selections.len());
            sources.push(source);
            selections.push(HitSelection {
                hits: vec![index],
                answer: checked.and_then(|()| match around {
                    Some(site) => Ok(self.found_at(site, file, selector.clone())),
                    None => self.show(file, path, selector, filter),
                }),
                entry: None,
                within: None,
            });
        }
        for (selection, source) in selections.iter_mut().zip(&sources) {
            selection.entry = source.and_then(|(_, site)| self.entry(site));
        }
        let mut order: Vec<(Span, usize)> = sources
            .iter()
            .enumerate()
            .filter_map(|(index, source)| Some(((*source)?.0, index)))
            .collect();
        order.sort_unstable_by_key(|(range, _)| (range.start, Reverse(range.end)));
        // Sources nest or lie apart, so those that contain the next one are
        // the open ones that end no earlier.
        let mut open: Vec<(Span, usize)> = Vec::new();
        for (range, index) in order {
            while open
                .last()
                .is_some_and(|(around, _)| around.end < range.end)
            {
                open.pop();
            }
            selections[index].within = open.last().map(|&(_, around)| around);
            open.push((range, index));
        }
        selections
    }

    /// The declaration around what the row `hit` says is at its position, where
    /// that position selects none itself, or its line not one: a row of an answer
    /// may name a member that no outline lists, or what is in one of several
    /// declarations of a line. It must be at that very position still, and
    /// nothing near it stands for it.
    fn around_row(&self, hit: &Hit) -> Option<SelectedSite> {
        let source = &self.index.source;
        let offset = match (&hit.selector, &hit.row, &hit.text) {
            (Selector::At(position), Some(row), _) if row.changed.is_some() => {
                return self.changed(source.offset(*position).ok()?);
            }
            (Selector::At(position), Some(row), _) if hit.names_declared() => {
                let offset = source.offset(*position).ok()?;
                self.members().is_row_at(offset, row).then_some(offset)?
            }
            // `checked` found it there.
            (Selector::Line(line), None, Some(text)) => text.offset(source, *line)?,
            _ => return None,
        };
        self.lines().innermost_at(offset).or_else(|| {
            self.innermost_statement(offset)
                .map(SelectedSite::Statement)
        })
    }

    fn members(&self) -> &Members {
        self.members.as_ref().expect("members in file read hits")
    }

    /// Fail when the text of `hit` is not on its line, what its row calls a
    /// declaration not declared there, or the position of a row not in the file.
    pub(crate) fn checked(&self, hit: &Hit, path: &Path) -> Result<(), AnalysisError> {
        let source = &self.index.source;
        match (&hit.text, &hit.selector) {
            (Some(text), Selector::Line(line)) if text.is_declared() => {
                let offset = text.offset(source, *line);
                let members = self.members();
                match offset.is_some_and(|offset| members.is_declared(offset, text)) {
                    true => Ok(()),
                    false => Err(crate::navigation::hit::gone(*line, path).into()),
                }
            }
            (Some(text), Selector::Line(line)) => Ok(text.check(source, *line, path)?),
            (_, Selector::At(position))
                if hit.row.as_ref().is_some_and(|row| row.changed.is_some()) =>
            {
                let label = source
                    .offset(*position)
                    .ok()
                    .and_then(|offset| self.changed(offset))
                    .map(|site| self.label(site));
                if label == hit.row.as_ref().and_then(|row| row.changed.clone()) {
                    Ok(())
                } else {
                    Err(crate::navigation::hit::gone(position.line, path).into())
                }
            }
            (_, Selector::At(position))
                if hit.row.is_some() && source.offset(*position).is_err() =>
            {
                Err(crate::navigation::hit::gone(position.line, path).into())
            }
            (Some(_), Selector::At(_) | Selector::Name(_) | Selector::TestPath(_)) | (None, _) => {
                Ok(())
            }
        }
    }

    /// The statement whose source is exactly `range`.
    fn statement_of(&self, range: Span) -> Option<SelectedSite> {
        let at = self
            .statements
            .iter()
            .position(|statement| statement.range == range)?;
        Some(SelectedSite::Statement(at))
    }

    fn found_at(&self, site: SelectedSite, file: &str, query: Selector) -> Show {
        Show {
            project: None,
            file: Some(file.to_owned()),
            query,
            outcome: ShowOutcome::Found(Box::new(self.selected(site, file))),
            suggestions: Vec::new(),
            close: Vec::new(),
            head: None,
            sources: Vec::new(),
        }
    }

    /// The outline entry of a site (`HitSelection::entry`).
    fn entry(&self, site: SelectedSite) -> Option<usize> {
        let import = |range: Span| {
            self.records
                .iter()
                .position(|record| record.kind == Kind::Import && record.range == range)
        };
        match site {
            SelectedSite::Record(record) => import(self.records[record].range).or(Some(record)),
            SelectedSite::Statement(statement) => import(self.statements[statement].range),
        }
    }
}
