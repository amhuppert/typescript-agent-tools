//! A view over the selected declaration only. Source runs and gaps partition
//! its file lines in order. The cap counts the union before withholding its
//! tail, so neither overlap nor an omitted line consumes display budget.

use super::{Cap, Display, LINES};
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::ops::Range;
use typescript_parser::navigation::Found;
use typescript_parser::source::line_ranges;

struct Run {
    start: usize,
    end: usize,
    /// Bytes in Found.source, or a gap.
    bytes: Option<Range<usize>>,
}

pub(super) struct Excerpt<'a> {
    found: &'a Found,
    runs: Vec<Run>,
    total: usize,
    returned: usize,
    cap: Cap<'a>,
    selected: bool,
    compact: bool,
}

impl<'a> Excerpt<'a> {
    pub(super) fn new(found: &'a Found, display: &'a Display) -> Self {
        let options = display.excerpt.as_deref();
        let mut ranges = options.map_or(&[][..], |o| o.ranges.as_slice());
        let needle = options.and_then(|o| o.needle.as_deref());
        let context = options.map_or(0, |o| o.context);
        let whole = ranges.is_empty() && needle.is_none();
        // The next hit suffices for lookahead, even with enormous context.
        // Never allocate a line buffer or expand a user-supplied range.
        let mut hits = found
            .lines()
            .filter_map(|(line, text)| needle.filter(|s| text.contains(s)).map(|_| line))
            .peekable();
        let mut excerpt = Self {
            found,
            runs: Vec::new(),
            total: 0,
            returned: 0,
            cap: display.cap(&LINES),
            selected: options.is_some(),
            compact: options.is_some_and(|o| o.compact),
        };
        for (line, bytes) in found.line_ranges() {
            while ranges.first().is_some_and(|&(_, end)| end < line) {
                ranges = &ranges[1..];
            }
            let hit = needle.is_some() && {
                while hits
                    .peek()
                    .is_some_and(|&n| n < line.saturating_sub(context))
                {
                    hits.next();
                }
                hits.peek()
                    .is_some_and(|&n| n <= line.saturating_add(context))
            };
            let include = whole || hit || ranges.first().is_some_and(|&(start, _)| start <= line);
            excerpt.total += usize::from(include);
            let keep = include && excerpt.cap.shown(excerpt.total) == excerpt.total;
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

    pub(super) fn add_json(&self, document: &mut Value) {
        let decl = &self.found.declaration;
        document["file"] = json!(self.found.file);
        if self.selected {
            // A signature or statement label can repeat excluded source.
            document["declaration"] = json!({
                "kind": decl.kind, "anchor": decl.anchor, "range": decl.range,
            });
            let mut spans = Vec::new();
            let mut omitted = Vec::new();
            for run in &self.runs {
                let mut span = json!({"start": run.start, "end": run.end});
                if let Some(bytes) = &run.bytes {
                    span["source"] = json!(&self.found.source[bytes.clone()]);
                    spans.push(span);
                } else {
                    omitted.push(span);
                }
            }
            document["spans"] = spans.into();
            document["omitted"] = omitted.into();
        } else {
            document["declaration"] = super::declaration(decl, None);
            let bytes = self.runs[0].bytes.clone().expect("positive line cap");
            document["source"] = json!(&self.found.source[bytes]);
        }
        if let Some(display) = self.cap.display(self.total, self.returned) {
            document["display"] = display;
        }
    }

    pub(super) fn text(&self, file: &str) -> String {
        let decl = &self.found.declaration;
        let anchor = decl.anchor;
        let mut text = String::new();
        if !self.compact || self.total == 0 {
            let _ = write!(
                text,
                "{file}:{}:{} {}",
                anchor.line, anchor.column, decl.kind
            );
            if !self.selected || decl.key.is_some() {
                let _ = write!(text, " {}", decl.label);
            }
        }
        if self.total == 0 {
            text.push_str("\nno lines selected");
        }
        let width = decl.range.end.line.to_string().len();
        for run in &self.runs {
            let (start, end) = (run.start, run.end);
            if let Some(bytes) = &run.bytes {
                let source = &self.found.source[bytes.clone()];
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
            } else if self.selected {
                if !text.is_empty() {
                    text.push('\n');
                }
                let _ = write!(text, "… lines {start}-{end} omitted");
            }
        }
        self.cap
            .end(&mut text, self.total, self.returned, None, None);
        text
    }
}
