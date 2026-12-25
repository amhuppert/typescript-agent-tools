//! A view over one declaration's source: the selected one's, or one that a
//! failed selection lists with its source. Source runs and gaps partition
//! its file lines in order. The cap counts the union before withholding its
//! tail, so neither overlap nor an omitted line consumes display budget. A
//! declaration read for a line keeps that line: its cap is a window of the
//! union around it.

use super::{Bounded, Cap, Display};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::ops::Range;
use typescript_parser::navigation::{LineFilter, SourceRange};
use typescript_parser::source::line_ranges;

struct Run {
    start: usize,
    end: usize,
    /// Bytes in `Excerpt::source`, or a gap.
    bytes: Option<Range<usize>>,
}

pub(super) struct Excerpt<'a> {
    range: SourceRange,
    source: &'a str,
    runs: Vec<Run>,
    total: usize,
    returned: usize,
    cap: Cap<'a>,
    /// The lines were asked for, by number, text, or as spans.
    selected: bool,
    /// The cap keeps lines after the first, so what it omits has two sides.
    window: bool,
    compact: bool,
}

impl<'a> Excerpt<'a> {
    /// The lines of `source`, which is `range` of its file, that `display`
    /// shows: at most its cap of `lines`, around line `focus` if any.
    pub(super) fn new(
        range: SourceRange,
        source: &'a str,
        display: &'a Display,
        lines: &Bounded,
        focus: Option<usize>,
    ) -> Self {
        let options = display.excerpt.as_deref();
        let every = LineFilter::default();
        let filter = options.map_or(&every, |options| &options.lines);
        let first = range.start.line;
        let cap = display.cap(lines);
        // How many included lines stand before the first one shown.
        let skipped = focus.map_or(0, |focus| {
            let (mut total, mut before) = (0, 0);
            for (line, _, include) in filter.lines(source, first) {
                total += usize::from(include);
                before += usize::from(include && line < focus);
            }
            let shown = cap.shown(total);
            before.saturating_sub(shown / 2).min(total - shown)
        });
        let mut excerpt = Self {
            range,
            source,
            runs: Vec::new(),
            total: 0,
            returned: 0,
            cap,
            selected: options.is_some(),
            window: skipped > 0,
            compact: options.is_some_and(|o| o.compact),
        };
        for (line, bytes, include) in filter.lines(source, first) {
            excerpt.total += usize::from(include);
            let shown = excerpt.total.saturating_sub(skipped);
            let keep = include && shown > 0 && cap.shown(shown) == shown;
            excerpt.returned += usize::from(keep);
            if let Some(last) = excerpt.runs.last_mut()
                && last.bytes.is_some() == keep
            {
                last.end = line;
                if let Some(range) = &mut last.bytes {
                    range.end = bytes.end;
                }
            } else {
                excerpt.runs.push(Run {
                    start: line,
                    end: line,
                    bytes: keep.then_some(bytes),
                });
            }
        }
        excerpt
    }

    /// Whether lines were asked for, so that nothing else may repeat source
    /// that the request excludes.
    pub(super) fn selected(&self) -> bool {
        self.selected
    }

    /// Whether the cap withholds lines that were asked for.
    pub(super) fn cut(&self) -> bool {
        self.returned < self.total
    }

    /// Whether the text needs no heading: each of its runs names its place.
    pub(super) fn places_itself(&self) -> bool {
        self.compact && self.total > 0
    }

    /// Add the source shown to `document`, whole or as spans, and its cut.
    pub(super) fn add_json(&self, document: &mut Value) {
        if self.selected || self.window {
            let mut spans = Vec::new();
            let mut omitted = Vec::new();
            for run in &self.runs {
                let mut span = json!({"start": run.start, "end": run.end});
                if let Some(bytes) = &run.bytes {
                    span["source"] = json!(&self.source[bytes.clone()]);
                    spans.push(span);
                } else {
                    omitted.push(span);
                }
            }
            document["spans"] = spans.into();
            document["omitted"] = omitted.into();
        } else {
            let bytes = self.runs[0].bytes.clone().expect("positive line cap");
            document["source"] = json!(&self.source[bytes]);
        }
        if let Some(display) = self.cap.display(self.total, self.returned) {
            document["display"] = display;
        }
    }

    /// Add the lines shown to `text`, under the heading it ends with if any.
    pub(super) fn add_text(&self, file: &str, text: &mut String) {
        if self.total == 0 {
            text.push_str("\nno lines selected");
        }
        let width = self.range.end.line.to_string().len();
        for run in &self.runs {
            let (start, end) = (run.start, run.end);
            if let Some(bytes) = &run.bytes {
                let source = &self.source[bytes.clone()];
                if self.compact {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    let _ = write!(text, "{file}:{start}-{end}\n{source}");
                } else {
                    for (line, range) in (start..=end).zip(line_ranges(source)) {
                        let _ = write!(text, "\n{line:>width$} |");
                        if !range.is_empty() {
                            let _ = write!(text, " {}", &source[range]);
                        }
                    }
                }
            } else if self.selected || self.window {
                if !text.is_empty() {
                    text.push('\n');
                }
                let _ = write!(text, "… lines {start}-{end} omitted");
            }
        }
        self.cap.end(text, self.total, self.returned, None, None);
    }
}
