//! What a read that selects no one declaration gives besides the sites it
//! lists: the source its reader would ask for next, where that is short
//! enough to print at once. The one owner of that bound, and of which lines
//! of a declaration a reader asked for, which the bound counts. A
//! deliberate addition; TypeScript has no such operation.

use super::{Needle, SourceRange};
use crate::Span;
use crate::source::{SourceText, line_ranges};
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// The most lines, of all the declarations together, that a read gives of
/// declarations its reader did not name one by one: those it lists without
/// selecting one, and those around the hits of a search. A longer read lists
/// them, for the reader to choose.
pub const UNSELECTED_LINES: usize = 100;

/// Which lines of a declaration its reader asked for: those in `ranges` and
/// those within `context` lines of one that `needle` matches, or every line
/// when it names neither.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineFilter {
    /// Inclusive, one-based lines of the file, ordered by their starts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ranges: Vec<(usize, usize)>,
    /// Matched in each line alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needle: Option<Needle>,
    #[serde(default)]
    pub context: usize,
    /// Whether the reader also asks what those lines use (`Used`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub uses: bool,
}

impl LineFilter {
    /// Each line of `source`, whose first is line `first` of its file: its
    /// number, its bytes without the line break, and whether it was asked
    /// for. Reads no further than the caller does, except to the next hit.
    pub fn lines<'a>(
        &'a self,
        source: &'a str,
        first: usize,
    ) -> impl Iterator<Item = (usize, Range<usize>, bool)> + 'a {
        let numbered = move || {
            line_ranges(source)
                .enumerate()
                .map(move |(index, bytes)| (first + index, bytes))
        };
        let mut ranges = self.ranges.as_slice();
        let needle = self.needle.as_ref();
        let context = self.context;
        let whole = ranges.is_empty() && needle.is_none();
        // The next hit suffices for lookahead, even with enormous context.
        // Never allocate a line buffer or expand a user-supplied range.
        let mut hits = numbered()
            .filter_map(move |(line, bytes)| {
                needle
                    .filter(|needle| needle.matches(&source[bytes]))
                    .map(|_| line)
            })
            .peekable();
        numbered().map(move |(line, bytes)| {
            while ranges.first().is_some_and(|&(_, end)| end < line) {
                ranges = &ranges[1..];
            }
            let hit = needle.is_some() && {
                while hits
                    .peek()
                    .is_some_and(|&hit| hit < line.saturating_sub(context))
                {
                    hits.next();
                }
                hits.peek()
                    .is_some_and(|&hit| hit <= line.saturating_add(context))
            };
            let asked = whole || hit || ranges.first().is_some_and(|&(start, _)| start <= line);
            (line, bytes, asked)
        })
    }

    /// How many lines of `source`, whose first is line `first` of its file,
    /// were asked for, counted no further than one over `most`.
    pub fn count(&self, source: &str, first: usize, most: usize) -> usize {
        self.lines(source, first)
            .filter(|(.., asked)| *asked)
            .take(most.saturating_add(1))
            .count()
    }
}

/// The exact source of a declaration, as `Found` gives a selected one's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclarationSource {
    pub range: SourceRange,
    /// The source slice of `range`.
    pub source: String,
    /// `Found::used`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<super::Used>,
}

/// Where a listed declaration's source is.
pub(crate) struct Listed<'a> {
    pub(crate) text: &'a SourceText,
    pub(crate) range: Span,
}

/// The source of each of `listed`, when those lines of all of them that
/// `filter` asks for are at most `UNSELECTED_LINES`, and at least one, and
/// otherwise none.
/// More declarations than that have more lines, unless a filter leaves some
/// of them none, and are listed without looking at any, so that a name of
/// very many costs what listing them does. None is copied before all are
/// counted, and counting stops at the first line too many.
pub(crate) fn sources<'a>(
    listed: impl ExactSizeIterator<Item = Listed<'a>>,
    filter: &LineFilter,
) -> Vec<DeclarationSource> {
    let mut left = UNSELECTED_LINES;
    if listed.len() > left {
        return Vec::new();
    }
    let mut counted = Vec::with_capacity(listed.len());
    for Listed { text, range } in listed {
        let source = &text.as_str()[range.start..range.end];
        let range = SourceRange {
            start: text.position(range.start),
            end: text.position(range.end),
        };
        let lines = filter.count(source, range.start.line, left);
        if lines > left {
            return Vec::new();
        }
        left -= lines;
        counted.push((range, source));
    }
    if left == UNSELECTED_LINES {
        return Vec::new();
    }
    counted
        .into_iter()
        .map(|(range, source)| DeclarationSource {
            range,
            source: source.to_owned(),
            used: None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{LineFilter, Listed, UNSELECTED_LINES, sources};
    use crate::Span;
    use crate::source::SourceText;
    use std::cell::Cell;

    /// However many declarations are listed, no more are looked at than it
    /// takes to pass the limit, and none when they are too many.
    #[test]
    fn counting_stops_at_the_limit() {
        let text = SourceText::new("a {\n\n\n}\n".into());
        for (count, looked_at, given) in [
            (UNSELECTED_LINES / 4, UNSELECTED_LINES / 4, true),
            (UNSELECTED_LINES / 4 + 1, UNSELECTED_LINES / 4 + 1, false),
            (UNSELECTED_LINES, UNSELECTED_LINES / 4 + 1, false),
            (UNSELECTED_LINES + 1, 0, false),
            (100_000, 0, false),
        ] {
            let looked = Cell::new(0);
            let listed = (0..count).map(|_| {
                looked.set(looked.get() + 1);
                Listed {
                    text: &text,
                    range: Span { start: 0, end: 7 },
                }
            });
            let sources = sources(listed, &LineFilter::default());
            assert_eq!(looked.get(), looked_at, "{count}");
            assert_eq!(sources.len(), if given { count } else { 0 }, "{count}");
        }
    }
}
