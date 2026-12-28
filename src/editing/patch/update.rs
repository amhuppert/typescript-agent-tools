//! Translate successful placements into byte splices, keeping untouched
//! context verbatim. The composition and comparison are shared with edits.

use super::super::{
    compare::{self, Slot},
    compose::{self, Composition, Side},
    diff,
    file::Captured,
    seam,
};
use super::format::{Change, Line};
use super::scope::{BESIDE, Original, offset};
use super::{Problem, Row, RowAction, placement, typescript};
use crate::Span;
use crate::analysis::Parser;
use crate::navigation::{SelectedSite, Syntax};
use crate::source::SourceText;
use std::sync::Arc;

impl Change {
    pub(super) fn search(
        &self,
        scope: super::scope::Scope,
        length: usize,
    ) -> placement::Search<'_> {
        let mut old = Vec::new();
        let mut new = Vec::new();
        for line in &self.lines {
            match line {
                Line::Remove(s) => old.push(s.as_str()),
                Line::Add(s) => new.push(s.as_str()),
                Line::Context(s) => {
                    old.push(s);
                    new.push(s);
                }
            }
        }
        let leading = self.leading();
        let trailing = self.lines[leading..]
            .iter()
            .rev()
            .take_while(|l| matches!(l, Line::Context(_)))
            .count();
        let changed = leading..old.len() - trailing;
        let mut allowed = scope.lines;
        if scope.site.is_some() {
            allowed.start = allowed.start.saturating_sub(leading);
            allowed.end = (allowed.end + trailing).min(length);
        }
        placement::Search {
            number: self.number,
            old,
            new,
            allowed,
            changed,
            end: self.end,
            recorded: self.place,
        }
    }

    pub(super) fn leading(&self) -> usize {
        self.lines
            .iter()
            .take_while(|l| matches!(l, Line::Context(_)))
            .count()
    }

    /// Each consecutive run of + and - lines is one replacement. A
    /// context line, including its exact terminator, belongs to neither.
    fn splices(
        &self,
        mut at: usize,
        source: &SourceText,
        lines: &[diff::Line<'_>],
    ) -> Vec<compose::Change> {
        let mut splices = Vec::new();
        for run in self.lines.split(|l| matches!(l, Line::Context(_))) {
            let added: Vec<_> = run
                .iter()
                .filter_map(|line| match line {
                    Line::Add(line) => Some(line.as_str()),
                    _ => None,
                })
                .collect();
            let end = at + run.len() - added.len();
            if !run.is_empty()
                && let Some(change) = splice(source, lines, at, end, &added, self.number)
            {
                splices.push(change);
            }
            at = end + 1;
        }
        splices
    }
}

fn splice(
    source: &SourceText,
    lines: &[diff::Line<'_>],
    start: usize,
    end: usize,
    added: &[&str],
    number: usize,
) -> Option<compose::Change> {
    let original = source.as_str();
    let byte = |i| {
        if i == lines.len() {
            original.len()
        } else {
            source.line_start(i)
        }
    };
    let mut span = Span {
        start: byte(start),
        end: byte(end),
    };
    let eol = seam::eol(original, span.start);
    let open = lines.last().is_some_and(|line| line.end.is_empty());
    let mut text = String::new();
    if open && start == lines.len() {
        text.push_str(eol);
    }
    if open && end == lines.len() && added.is_empty() && start > 0 {
        span.start -= lines[start - 1].end.len();
    }
    for (i, line) in added.iter().enumerate() {
        text.push_str(line);
        if i + 1 < added.len() || end < lines.len() || !open && !lines.is_empty() {
            let style = lines
                .get(start + i)
                .filter(|l| start + i < end && !l.end.is_empty())
                .map_or(eol, |l| l.end);
            text.push_str(style);
        }
    }
    // Only the actual difference belongs to the edit. In particular
    // adjacent declarations may share a line, indentation or punctuation.
    let old = &original[span.start..span.end];
    if old == text {
        return None;
    }
    let prefix = old
        .chars()
        .zip(text.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    let suffix = old[prefix..]
        .chars()
        .rev()
        .zip(text[prefix..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    span.start += prefix;
    span.end -= suffix;
    Some(compose::Change {
        span,
        text: text[prefix..text.len() - suffix].into(),
        edit: number,
    })
}

pub(super) fn prepare(
    parser: &Parser,
    file: &Captured,
    output: &Captured,
    changes: &mut [Change],
    replay: bool,
    problems: &mut Vec<Problem>,
) -> Option<(Composition, Vec<Row>)> {
    let start = problems.len();
    let source = Arc::new(SourceText::new(
        file.text().expect("UTF-8 capture").to_owned(),
    ));
    let ast = if typescript(&file.path) {
        match parser.parse(source.as_str(), file.name()) {
            Ok(ast) => Some(ast),
            Err(error) if !crate::parser::exhaustion(&error) => None,
            Err(error) => {
                problems.push(Problem::syntax(
                    &file.path,
                    changes.first()?.number,
                    &source,
                    error,
                ));
                return None;
            }
        }
    } else {
        None
    };
    let syntax = ast
        .as_ref()
        .map(|ast| Syntax::for_patch(ast, source.clone()));
    let lines = diff::lines(source.as_str());
    let content: Vec<_> = lines.iter().map(|l| l.content).collect();
    let original = Original {
        source: &source,
        syntax: syntax.as_ref(),
        lines: &content,
        file,
        parser,
        physical: &lines,
    };
    let mut searches = Vec::new();
    let mut scopes = Vec::new();
    for (index, c) in changes.iter().enumerate() {
        let reason = |message| Problem::new(&file.path, c.number, message);
        if replay && c.place.is_none() {
            problems.push(reason("no recorded place".to_owned()));
            continue;
        }
        if !c.headers.is_empty() && c.lines.iter().all(|l| matches!(l, Line::Add(_))) {
            problems.push(reason(
                "add one line of context after @@ TEXT to locate the insertion".into(),
            ));
            continue;
        }
        match original.scope(c) {
            Ok(scope) => {
                scopes.push((index, scope.site));
                searches.push(c.search(scope, lines.len()));
            }
            Err(problem) => problems.push(*problem),
        }
    }
    let places = placement::place(&content, &searches);
    let mut edits = Vec::new();
    let mut named = Vec::new();
    let mut placed = Vec::new();
    for ((index, site), place) in scopes.into_iter().zip(places) {
        let c = &mut changes[index];
        match place {
            Err(failure) => problems.push(original.failure(c, site, failure)),
            Ok(at) => {
                c.place = Some(at);
                edits.extend(c.splices(at, &source, &lines));
                if let Some(site) = site {
                    named.push((index, site));
                }
                placed.push(index);
            }
        }
    }
    if placed.is_empty() {
        return None;
    }
    edits.sort_by_key(|e| (e.span.start, e.span.end));
    for pair in edits.windows(2) {
        if pair[0].span.end > pair[1].span.start {
            problems.push(Problem::new(
                &file.path,
                pair[1].edit,
                format!("overlaps change {}", pair[0].edit),
            ));
            return None;
        }
    }
    let composed = Composition::ordered(source.as_str(), edits);
    let proposed = Arc::new(SourceText::new(composed.text().to_owned()));
    let checked = typescript(&output.path);
    let result = if checked {
        match parser.parse(proposed.as_str(), output.name()) {
            Ok(ast) => Some(ast),
            Err(error) => {
                let rest = diagnose(
                    parser,
                    output,
                    &source,
                    &composed,
                    error,
                    changes[placed[0]].number,
                    problems,
                )?;
                original.boundaries(&rest, &named, changes, problems);
                return None;
            }
        }
    } else {
        None
    };
    original.boundaries(&composed, &named, changes, problems);
    if problems.len() != start {
        return None;
    }
    let result = result
        .as_ref()
        .map(|ast| Syntax::for_patch(ast, proposed.clone()));
    let mut rows = Vec::new();
    let mut shift = 0isize;
    placed.sort_by_key(|&index| {
        let c = &changes[index];
        c.place.expect("placed") + c.leading()
    });
    for index in placed {
        let c = &changes[index];
        let added = c.lines.iter().filter(|l| matches!(l, Line::Add(_))).count();
        let removed = c
            .lines
            .iter()
            .filter(|l| matches!(l, Line::Remove(_)))
            .count();
        let line = (c.place.expect("placed") + c.leading()).saturating_add_signed(shift);
        let mut at = offset(&proposed, line);
        let declaration = result.as_ref().and_then(|s| {
            let catalog = s.catalog();
            // A single line can contain several declarations. Use the
            // actual difference if the line would name another one.
            if let Some(region) = composed
                .regions()
                .iter()
                .find(|r| r.change.edit == c.number)
            {
                let byte = region.composed.start;
                if proposed.line_index(byte) == line
                    && let Some(site) = catalog.changed(byte)
                    && catalog.changed(at) != Some(site)
                {
                    at = byte;
                }
            }
            catalog.changed(at).map(|site| catalog.label(site))
        });
        let moved = file.path != output.path;
        rows.push(Row {
            file: file.path.clone(),
            number: c.number,
            action: if moved {
                RowAction::Move
            } else {
                RowAction::Update
            },
            to: moved.then(|| output.path.clone()),
            checked,
            added,
            removed,
            position: Some(proposed.position(at)),
            declaration,
        });
        shift += added as isize - removed as isize;
    }
    Some((composed, rows))
}

/// The parser stops at its first error. For diagnostics only, set that
/// change aside and check the rest. Positions refer to the full proposal.
fn diagnose(
    parser: &Parser,
    output: &Captured,
    source: &SourceText,
    full: &Composition,
    mut error: crate::Diagnostic,
    fallback: usize,
    problems: &mut Vec<Problem>,
) -> Option<Composition> {
    let proposed = SourceText::new(full.text().to_owned());
    let mut rest = None;
    loop {
        let trial = rest.as_ref().unwrap_or(full);
        let number = trial
            .regions()
            .iter()
            .rev()
            .find(|r| r.composed.start <= error.span.start)
            .or_else(|| trial.regions().first())
            .map_or(fallback, |r| r.change.edit);
        let exhausted = crate::parser::exhaustion(&error);
        if rest.is_some() {
            error.span.start = in_proposal(trial, full, error.span.start);
        }
        problems.push(Problem::syntax(&output.path, number, &proposed, error));
        if exhausted {
            return None;
        }
        let edits: Vec<_> = trial
            .regions()
            .iter()
            .filter(|r| r.change.edit != number)
            .map(|r| r.change.clone())
            .collect();
        if edits.is_empty() {
            return None;
        }
        let remaining = Composition::ordered(source.as_str(), edits);
        match parser.parse(remaining.text(), output.name()).map(drop) {
            Ok(_) => return Some(remaining),
            Err(next) => error = next,
        }
        rest = Some(remaining);
    }
}

fn in_proposal(trial: &Composition, full: &Composition, position: usize) -> usize {
    match trial.origin(position) {
        compose::Origin::Changed { region } => {
            full.region_of(&region.change).composed.start + (position - region.composed.start)
        }
        compose::Origin::Preserved(byte) => full.map(byte, Side::After).unwrap_or_else(|| {
            full.regions()
                .iter()
                .find(|r| r.change.span.start < byte && byte < r.change.span.end)
                .expect("only replaced bytes lack a mapping")
                .composed
                .start
        }),
    }
}

impl Original<'_, '_, '_> {
    /// Retry just this change with the suggested scope. A unique position
    /// can still be wrong, e.g. a new member just before an existing one.
    pub(super) fn accepts(
        &self,
        change: &Change,
        scope: super::scope::Scope,
        expected: Option<usize>,
    ) -> bool {
        let Some(site) = scope.site else { return false };
        let search = change.search(scope, self.lines.len());
        let Some(at) = search.unique(self.lines) else {
            return false;
        };
        if expected.is_some_and(|line| line != at + search.changed.start) {
            return false;
        }
        let edits = change.splices(at, self.source, self.physical);
        matches!(self.inside(site, edits), Ok(true))
    }

    /// Compare all edits scoped to one declaration together. Unscoped
    /// changes elsewhere in the file need no structural permission.
    fn boundaries(
        &self,
        composed: &Composition,
        named: &[(usize, SelectedSite)],
        changes: &[Change],
        problems: &mut Vec<Problem>,
    ) {
        for (index, &(_, site)) in named.iter().enumerate() {
            if named[..index].iter().any(|(_, s)| *s == site) {
                continue;
            }
            let group: Vec<_> = named
                .iter()
                .filter_map(|&(i, s)| (site == s).then_some(&changes[i]))
                .collect();
            let edits: Vec<_> = composed
                .regions()
                .iter()
                .filter(|r| group.iter().any(|c| c.number == r.change.edit))
                .map(|r| r.change.clone())
                .collect();
            match self.inside(site, edits) {
                Ok(true) => continue,
                Ok(false) => {
                    let label = self.syntax.expect("named change").catalog().label(site);
                    for change in group {
                        let mut message = format!("the change would affect syntax outside {label}");
                        if self.bare_match(change) == change.place {
                            message.push_str(&format!(". {BESIDE}"));
                        }
                        problems.push(Problem::new(&self.file.path, change.number, message));
                    }
                }
                Err(problem) => {
                    for change in group {
                        problems.push(Problem {
                            change: change.number,
                            ..(*problem).clone()
                        });
                    }
                }
            }
        }
    }

    fn inside(
        &self,
        site: SelectedSite,
        edits: Vec<compose::Change>,
    ) -> Result<bool, Box<Problem>> {
        let Some(first) = edits.first() else {
            return Ok(true);
        };
        let number = first.edit;
        let syntax = self.syntax.expect("named change");
        let node = syntax.site(site).designation;
        let span = syntax.patch_span(site);
        if edits
            .iter()
            .any(|e| e.span.start < span.start || e.span.end > span.end)
        {
            return Ok(false);
        }
        let ast = syntax.ast();
        let local = Composition::ordered(ast.source(), edits);
        let (Some(start), Some(end)) = (
            local.map(span.start, Side::Before),
            local.map(span.end, Side::After),
        ) else {
            return Ok(false);
        };
        let region = Span { start, end };
        let tree = self
            .parser
            .parse(local.text(), self.file.name())
            .map_err(|error| {
                Box::new(Problem::syntax(
                    &self.file.path,
                    number,
                    &SourceText::new(local.text().to_owned()),
                    error,
                ))
            })?;
        Ok(compare::compare(
            ast,
            &tree,
            &local,
            &[Slot::Declaration { node, region }],
            &[],
        )
        .is_ok())
    }
}
