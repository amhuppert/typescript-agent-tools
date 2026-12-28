//! Interpret @@ in the original catalog, and verify ambiguity suggestions
//! by passing them back through the very same selection.

use super::super::{diff, file::Captured};
use super::format::Change;
use super::{Place, Problem, SourceLine, placement};
use crate::analysis::Parser;
use crate::navigation::{SelectedSite, Selector, Syntax};
use crate::selections::{Item, item};
use crate::source::{SourcePosition, SourceText};
use std::ops::Range;

pub(super) const BESIDE: &str = "For a change beside it use a bare @@";

pub(super) struct Scope {
    pub lines: Range<usize>,
    pub site: Option<SelectedSite>,
}

struct HeaderError {
    message: String,
    places: Vec<usize>,
}

pub(super) struct Original<'a, 't, 's> {
    pub source: &'a SourceText,
    pub syntax: Option<&'a Syntax<'t, 's>>,
    pub lines: &'a [&'a str],
    pub file: &'a Captured,
    pub parser: &'a Parser,
    pub physical: &'a [diff::Line<'a>],
}

/// The first non-blank character, or the start of an empty line.
pub(super) fn offset(source: &SourceText, line: usize) -> usize {
    let Ok(range) = source.line(line + 1) else {
        return source.as_str().len();
    };
    let text = &source.as_str()[range.clone()];
    range.end - text.trim_start_matches(crate::lexer::whitespace).len()
}

impl Original<'_, '_, '_> {
    fn position(&self, at: usize) -> SourcePosition {
        self.source.position(offset(self.source, at))
    }

    fn site(&self, at: usize) -> Option<SelectedSite> {
        self.syntax?.catalog().changed(offset(self.source, at))
    }

    fn selected(&self, text: &str) -> Vec<SelectedSite> {
        let Some(syntax) = self.syntax else {
            return Vec::new();
        };
        let catalog = syntax.catalog();
        let mut sites = catalog.titled(text);
        let selector = match item(text) {
            Some(Item::Name(name)) => Selector::Name(name.into()),
            Some(Item::Line(line)) => Selector::Line(line),
            Some(Item::At(position)) => Selector::At(position),
            None => return sites,
        };
        if let Ok(selection) = catalog.select(&selector) {
            for &site in selection.sites() {
                if !sites.contains(&site) {
                    sites.push(site);
                }
            }
        }
        sites
    }

    /// A line starting a declaration has the same meaning as its name.
    /// Every other literal header starts the search on the next line.
    fn header(&self, text: &str, within: &Scope) -> Result<Scope, HeaderError> {
        let mut sites = self.selected(text);
        let mut after = Vec::new();
        for at in within
            .lines
            .clone()
            .filter(|&i| self.lines[i].trim() == text)
        {
            if let Some(site) = self.site(at)
                && let Some(syntax) = self.syntax
                && syntax.ast().token_span(syntax.site(site).designation).start
                    == offset(self.source, at)
            {
                if !sites.contains(&site) {
                    sites.push(site);
                }
            } else {
                after.push(at + 1);
            }
        }
        // Scope the candidates before deciding whether the name is
        // ambiguous, even for two declarations sharing a line.
        if let Some(syntax) = self.syntax {
            if sites.is_empty()
                && after.is_empty()
                && let Some(Item::Line(line)) = item(text)
                && let Some(site) = syntax.catalog().test_starting_on(line)
            {
                sites.push(site);
            }
            let span = |site| syntax.ast().token_span(syntax.site(site).designation);
            let parent = within.site.map(span);
            sites.retain(|&site| {
                let child = span(site);
                within.lines.contains(&self.source.line_index(child.start))
                    && parent.is_none_or(|p| child.start >= p.start && child.end <= p.end)
            });
        }
        if sites.len() + after.len() > 1 {
            let mut places: Vec<_> = sites
                .into_iter()
                .map(|site| {
                    let syntax = self.syntax.expect("site belongs to a catalog");
                    self.source
                        .line_index(syntax.ast().token_span(syntax.site(site).designation).start)
                })
                .chain(after.into_iter().map(|line| line - 1))
                .collect();
            places.sort_unstable();
            return Err(HeaderError {
                message: format!(
                    "ambiguous @@ {text}: it names different places; use a unique line or more context"
                ),
                places,
            });
        }
        if let Some(&start) = after.first() {
            return Ok(Scope {
                lines: start..within.lines.end,
                site: None,
            });
        }
        if let Some(&site) = sites.first() {
            let syntax = self.syntax.expect("site belongs to a catalog");
            let span = syntax.patch_span(site);
            let lines = self.source.line_index(span.start).max(within.lines.start)
                ..self.source.line_index(span.end.saturating_sub(1)) + 1;
            return Ok(Scope {
                lines,
                site: Some(site),
            });
        }
        let reason = if self.syntax.is_none() {
            "a name requires a TypeScript file that parses; no matching source line"
        } else {
            "no such declaration, test or source line"
        };
        Err(HeaderError {
            message: format!("@@ {text} not found: {reason}"),
            places: vec![],
        })
    }

    fn whole(&self) -> Scope {
        Scope {
            lines: 0..self.lines.len(),
            site: None,
        }
    }

    pub fn scope(&self, change: &Change) -> Result<Scope, Box<Problem>> {
        let mut scope = self.whole();
        for header in &change.headers {
            let next = self.header(header, &scope).map_err(|error| {
                let mut p = Problem::new(&self.file.path, change.number, error.message);
                p.places = self.places(&error.places, change, false);
                Box::new(p)
            })?;
            scope.lines = next.lines;
            scope.site = next.site.or(scope.site);
        }
        Ok(scope)
    }

    fn places(&self, places: &[usize], change: &Change, matched: bool) -> Vec<Place> {
        places
            .iter()
            .map(|&at| Place {
                position: self.position(at),
                header: self.suggestion(at, change, matched),
            })
            .collect()
    }

    fn suggestion(&self, at: usize, change: &Change, matched: bool) -> Option<String> {
        let catalog = self.syntax?.catalog();
        // For an ambiguous header the row points to the declaration.
        // For an ambiguous match it points to the first changed line.
        let expected = matched.then_some(at);
        for site in catalog.covering(offset(self.source, at)) {
            let decl = catalog.selected(site, "").declaration;
            let line = (at + 1).to_string();
            let anchor = format!("{}:{}", decl.anchor.line, decl.anchor.column);
            for header in [decl.selector, Some(line), Some(anchor)]
                .into_iter()
                .flatten()
            {
                if let Ok(scope) = self.header(&header, &self.whole())
                    && scope.site == Some(site)
                {
                    if self.accepts(change, scope, expected) {
                        return Some(header);
                    }
                    // Other spellings of this declaration give the same range.
                    break;
                }
            }
        }
        None
    }

    pub(super) fn bare_match(&self, change: &Change) -> Option<usize> {
        let mut search = change.search(self.whole(), self.lines.len());
        // A place recorded under the header cannot establish uniqueness without it.
        search.recorded = None;
        search.unique(self.lines)
    }

    pub fn failure(
        &self,
        change: &Change,
        site: Option<SelectedSite>,
        failure: placement::Failure,
    ) -> Problem {
        let mut p = Problem::new(&self.file.path, change.number, "");
        match failure {
            placement::Failure::Missing { already, closest } => {
                if let Some(site) = site
                    && let Some(at) = self.bare_match(change)
                {
                    let label = self.syntax.expect("named change").catalog().label(site);
                    p.message = format!(
                        "the lines are at line {}, not inside {label}. {BESIDE}",
                        at + 1
                    );
                    return p;
                }
                p.message = if let Some(at) = already {
                    format!(
                        "not found; the new text is already there at line {}",
                        at + 1
                    )
                } else {
                    "not found; closest source (! differs)".into()
                };
                p.closest = closest
                    .into_iter()
                    .map(|(at, differs)| SourceLine {
                        line: at + 1,
                        text: self.lines[at].to_owned(),
                        differs,
                    })
                    .collect();
            }
            placement::Failure::Ambiguous(mut places) => {
                p.message = "ambiguous; select a place with @@ or add more context".into();
                for at in &mut places {
                    *at += change.leading();
                }
                p.places = self.places(&places, change, true);
            }
            placement::Failure::Overlap(other) => p.message = format!("overlaps change {other}"),
        }
        p
    }
}
