//! What a whole line selects (`Selector::Line`), the form a text search
//! prints: the one owner of that rule. A deliberate addition beside the
//! compiler's document symbols; TypeScript asks no such question.
//!
//! A line selects the innermost named declaration, test or hook that covers
//! it (`Lines::innermost`), and a reader is shown the innermost one of
//! several lines, where there is one (`Lines::readable`): the line itself is
//! what the reader has seen already. The declarations are the catalog's
//! records, except the callbacks and other expressions that nothing names
//! (`projection::Reach`), which a line skips for the declaration around them;
//! the imports and exports that bind no name are their statements; and the
//! tests and hooks are the statements that call one (`test_outline`), of
//! which `describe` is none. What a line holds is its tokens: the trivia at
//! either end, and a separator (`,` or `;`) that ends it, belong to no
//! declaration. In order:
//!
//! 1. A line without a token that touches a comment selects the declaration
//!    or test that begins with the next token: its leading comment.
//! 2. Several declarations that together make up the line's tokens, none of
//!    them holding all, are all selected, so the caller lists them.
//! 3. The smallest declaration or test holding every token is selected.
//! 4. Without one, several declarations that begin on the line are all
//!    selected.
//!
//! Several declarations can designate one statement, as `const a = 1, b = 2`,
//! a destructuring, or an import does. Such a statement's line selects the
//! one it names; where it names several they are all selected, except on an
//! import or export declaration, which is selected as a whole, and so is any
//! statement on a line that names none of them. A statement of several lines
//! is read as a whole too, since each of its names would show all of it.

use super::Kind;
use super::catalog::SelectedSite;
use super::projection::{Record, StatementSite};
use crate::lexer;
use crate::source::{PositionError, SourceText};
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, Span};
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::ops::Range;

/// What the lines select among: the sites of one catalog, and the text they
/// describe.
#[derive(Clone, Copy)]
pub(super) struct Sites<'a> {
    pub(super) source: &'a SourceText,
    pub(super) records: &'a [Record],
    pub(super) statements: &'a [StatementSite],
}

impl Sites<'_> {
    /// Whether `show` prints several lines for a site of `group`, which all
    /// print the same.
    fn has_lines(self, group: &Group) -> bool {
        let line = |offset| self.source.position(offset).line;
        group.sites.iter().any(|&(site, _)| {
            let range = match site {
                SelectedSite::Record(record) => self.records[record].range,
                SelectedSite::Statement(statement) => self.statements[statement].range,
            };
            line(range.start) < line(range.end)
        })
    }
}

/// What the rule reads of a file besides its catalog's sites.
#[derive(Debug)]
pub(super) struct Lines {
    /// Every comment, and every token whose text is literal content, which
    /// alone may span lines, each in source order.
    comments: Vec<Span>,
    literals: Vec<Span>,
    /// The sites a line may select, in source order, each before those
    /// inside it.
    groups: Vec<Group>,
}

/// The sites that designate one piece of syntax, almost always one.
#[derive(Debug)]
struct Group {
    cover: Range<usize>,
    /// Each with its own part of that syntax.
    sites: Vec<(SelectedSite, Range<usize>)>,
}

impl Group {
    fn holds(&self, span: &Range<usize>) -> bool {
        self.cover.start <= span.start && span.end <= self.cover.end
    }
}

/// The span in `spans`, ordered and disjoint, that holds the character at
/// `at`.
fn containing(spans: &[Span], at: usize) -> Option<Span> {
    let next = spans.partition_point(|span| span.end <= at);
    spans.get(next).copied().filter(|span| span.start <= at)
}

/// The groups one line selects, before what they name is decided.
struct Selected<'a> {
    groups: Vec<&'a Group>,
    /// What a wider declaration must hold to hold them.
    within: Range<usize>,
    /// The part of the line that says which name of a statement it is about.
    on: Range<usize>,
}

impl Lines {
    /// The rule's view of `ast`, whose projection is `records` and
    /// `statements`, of which `tests` are tests and hooks.
    pub(super) fn new(
        ast: &Ast<'_>,
        records: &[Record],
        statements: &[StatementSite],
        tests: impl Iterator<Item = usize>,
    ) -> Self {
        let literals = ast.literal_token_spans();
        Self {
            comments: lexer::comment_spans(ast.source(), literals.clone()).collect(),
            literals,
            groups: groups(ast, records, statements, tests),
        }
    }

    /// The first token character at or after `from`, or `end`; past
    /// separators too when `separators`.
    fn token(&self, text: &str, from: usize, end: usize, separators: bool) -> usize {
        let mut at = from;
        while at < end {
            if let Some(comment) = containing(&self.comments, at) {
                at = comment.end;
                continue;
            }
            if containing(&self.literals, at).is_some() {
                break;
            }
            match text[at..].chars().next() {
                Some(c) if lexer::whitespace(c) || separators && separator(c) => {
                    at += c.len_utf8();
                }
                Some(_) | None => break,
            }
        }
        at.min(end)
    }

    /// `line` from its first token to its last, without a separator that
    /// ends it, or `None` when it holds no token.
    pub(super) fn tokens(&self, text: &str, line: &Range<usize>) -> Option<Range<usize>> {
        let start = self.token(text, line.start, line.end, false);
        let first = text[start..line.end].chars().next()?;
        let mut end = line.end;
        while let Some(c) = text[start..end].chars().next_back() {
            let last = end - c.len_utf8();
            if let Some(comment) = containing(&self.comments, last) {
                end = comment.start;
            } else if containing(&self.literals, last).is_none()
                && (lexer::whitespace(c) || separator(c))
            {
                end = last;
            } else {
                break;
            }
        }
        // A line of separators alone is its first one.
        Some(start..end.max(start + first.len_utf8()))
    }

    /// Whether a comment is on `line`, or `line` is inside one.
    fn comments_on(&self, line: &Range<usize>) -> bool {
        let next = self
            .comments
            .partition_point(|comment| comment.end <= line.start);
        self.comments
            .get(next)
            .is_some_and(|comment| comment.start < line.end)
    }

    /// The innermost declarations, tests or hooks of the one-based `line` of
    /// `sites`, which this view was made of: what a question about the line
    /// is about.
    pub(super) fn innermost(
        &self,
        sites: Sites,
        line: usize,
    ) -> Result<Vec<SelectedSite>, PositionError> {
        let selected = self.selected(sites, line)?;
        Ok(all(&selected.groups, &selected.on, sites))
    }

    /// Patch rows use the exact position on a line of code. On a
    /// comment-only line, rule 1 identifies the declaration below,
    /// even when the comment itself lies inside a larger declaration.
    pub(super) fn changed(&self, sites: Sites, offset: usize) -> Option<SelectedSite> {
        let source = sites.source;
        let number = source.line_index(offset) + 1;
        let line = source.line(number).expect("line of the change");
        if self.comments_on(&line) && self.tokens(source.as_str(), &line).is_none() {
            return match self
                .innermost(sites, number)
                .expect("line of the change")
                .as_slice()
            {
                [site] => Some(*site),
                _ => None,
            };
        }
        self.innermost_at(offset)
    }

    /// Declarations, tests or hooks around the character at `offset`,
    /// innermost first. Of several that designate one statement, take
    /// the one whose own part it is in.
    pub(super) fn around(&self, offset: usize) -> impl Iterator<Item = SelectedSite> {
        self.groups
            .iter()
            .rev()
            .filter(move |group| group.cover.contains(&offset))
            .map(move |group| {
                let own = group.sites.iter().find(|(_, own)| own.contains(&offset));
                own.unwrap_or(&group.sites[0]).0
            })
    }

    pub(super) fn innermost_at(&self, offset: usize) -> Option<SelectedSite> {
        self.around(offset).next()
    }

    /// What shows the reader more than `line`: the smallest declaration,
    /// test or hook of several lines that holds the innermost one, or
    /// without one what `innermost` selects.
    pub(super) fn readable(
        &self,
        sites: Sites,
        line: usize,
    ) -> Result<Vec<SelectedSite>, PositionError> {
        let selected = self.selected(sites, line)?;
        let larger = self
            .groups
            .iter()
            .filter(|group| group.holds(&selected.within) && sites.has_lines(group))
            .min_by_key(|group| group.cover.len());
        Ok(match larger {
            Some(group) => named(group, &selected.on, sites, true),
            None => all(&selected.groups, &selected.on, sites),
        })
    }

    fn selected(&self, sites: Sites, line: usize) -> Result<Selected<'_>, PositionError> {
        let line = sites.source.line(line)?;
        let text = sites.source.as_str();
        let groups = &self.groups;
        let smallest = |span: &Range<usize>| {
            groups
                .iter()
                .filter(|group| group.holds(span))
                .min_by_key(|group| group.cover.len())
        };
        let Some(tokens) = self.tokens(text, &line) else {
            let below = self
                .comments_on(&line)
                .then(|| self.token(text, line.end, text.len(), false))
                .and_then(|next| {
                    groups
                        .iter()
                        .filter(|group| group.cover.start == next)
                        .max_by_key(|group| group.cover.len())
                });
            return Ok(Selected {
                within: below.map_or(line.clone(), |group| group.cover.clone()),
                groups: below.or_else(|| smallest(&line)).into_iter().collect(),
                on: line,
            });
        };
        let widest_at = |at: usize| {
            groups
                .iter()
                .filter(|group| group.cover.contains(&at) && !group.holds(&tokens))
                .max_by_key(|group| group.cover.len())
        };
        // Rule 2: the line's tokens as a run of declarations, whose first
        // may begin before the line and whose last may end after it.
        let mut run = Vec::new();
        let mut at = tokens.start;
        while at < tokens.end
            && let Some(group) = widest_at(at)
        {
            run.push(group);
            at = self.token(text, group.cover.end, text.len(), true);
        }
        let selected = if at >= tokens.end && run.len() > 1 {
            run
        } else if let Some(group) = smallest(&tokens) {
            vec![group]
        } else {
            let mut begun: Vec<&Group> = Vec::new();
            for group in groups {
                let nested = begun
                    .last()
                    .is_some_and(|outer| group.cover.start < outer.cover.end);
                if tokens.contains(&group.cover.start) && !nested {
                    begun.push(group);
                }
            }
            if all(&begun, &tokens, sites).len() > 1 {
                begun
            } else {
                Vec::new()
            }
        };
        Ok(Selected {
            groups: selected,
            within: tokens.clone(),
            on: tokens,
        })
    }
}

/// The sites that `on` selects of each of `groups`.
fn all(groups: &[&Group], on: &Range<usize>, sites: Sites) -> Vec<SelectedSite> {
    groups
        .iter()
        .flat_map(|group| named(group, on, sites, false))
        .collect()
}

fn separator(c: char) -> bool {
    matches!(c, ',' | ';')
}

/// The sites a line may select, by the syntax they designate.
fn groups(
    ast: &Ast<'_>,
    records: &[Record],
    statements: &[StatementSite],
    tests: impl Iterator<Item = usize>,
) -> Vec<Group> {
    let mut groups: BTreeMap<(usize, Reverse<usize>), Vec<_>> = BTreeMap::new();
    let mut add = |cover: Span, site: SelectedSite, own: Span| {
        groups
            .entry((cover.start, Reverse(cover.end)))
            .or_default()
            .push((site, own.start..own.end));
    };
    for (index, record) in records.iter().enumerate() {
        if let Some(reach) = record.reach {
            add(reach.cover, SelectedSite::Record(index), reach.own);
        }
    }
    for test in tests {
        let range = statements[test].range;
        add(range, SelectedSite::Statement(test), range);
    }
    // An import or export that no record designates binds no name: a side
    // effect, an empty clause, `export *`, or an exported expression.
    for (index, statement) in statements.iter().enumerate() {
        if matches!(
            ast.node(statement.node).syntax_kind,
            SyntaxKind::ImportDeclaration
                | SyntaxKind::ExportDeclaration
                | SyntaxKind::ExportAssignment
                | SyntaxKind::NamespaceExportDeclaration
        ) {
            let range = statement.range;
            groups
                .entry((range.start, Reverse(range.end)))
                .or_insert_with(|| vec![(SelectedSite::Statement(index), range.start..range.end)]);
        }
    }
    groups
        .into_iter()
        .map(|((start, Reverse(end)), sites)| Group {
            cover: start..end,
            sites,
        })
        .collect()
}

/// The sites of `group` that `on`, the line's part, selects: its only site,
/// or the one of several whose own part is there. Several there are all
/// selected, or as the one statement they designate where `together` or for
/// an import or export declaration; and so is any statement none of whose
/// sites is there.
fn named(group: &Group, on: &Range<usize>, sites: Sites, together: bool) -> Vec<SelectedSite> {
    if let [(site, _)] = group.sites[..] {
        return vec![site];
    }
    let there: Vec<SelectedSite> = group
        .sites
        .iter()
        .filter(|(_, own)| own.start < on.end && on.start < own.end)
        .map(|&(site, _)| site)
        .collect();
    let whole = match there[..] {
        [] => true,
        [_] => false,
        [first, ..] => match first {
            SelectedSite::Record(record) => {
                together || matches!(sites.records[record].kind, Kind::Import | Kind::Export)
            }
            SelectedSite::Statement(_) => false,
        },
    };
    if whole {
        // A loop's declarations, which are no statement, have only
        // themselves to select.
        let statements = sites.statements;
        let at = statements.partition_point(|statement| statement.range.start < group.cover.start);
        if statements
            .get(at)
            .is_some_and(|statement| statement.range.end == group.cover.end)
        {
            return vec![SelectedSite::Statement(at)];
        }
    }
    if there.is_empty() {
        group.sites.iter().map(|&(site, _)| site).collect()
    } else {
        there
    }
}

/// The whitespace and contiguous, standalone comments directly above a
/// declaration belong to it for both a patch scope and a statement cut.
/// Start at the parser's full start so a trailing comment never travels.
pub(crate) fn leading_start(ast: &Ast<'_>, node: crate::NodeId) -> usize {
    let text = ast.source();
    let token = ast.token_span(node).start;
    let line_start = |at| {
        let line = text[..at].rsplit(lexer::line_break).next().expect("line");
        if line.chars().all(lexer::whitespace) {
            at - line.len()
        } else {
            at
        }
    };
    let mut start = line_start(token);
    let trivia = ast.node(node).span.start.max(lexer::shebang_end(text));
    let comments: Vec<_> = lexer::comments(text, trivia).collect();
    for comment in comments.into_iter().rev() {
        let end = comment.start + comment.text.len();
        if end > start
            || crate::source::line_breaks(&text[end..start])
                .nth(1)
                .is_some()
            || crate::pragmas::is_edit_directive(comment.text)
        {
            break;
        }
        let line = line_start(comment.start);
        if line != 0 && !text[..line].ends_with(lexer::line_break) {
            break;
        }
        start = line;
    }
    start
}
