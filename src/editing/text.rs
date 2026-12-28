//! One exact substring of the source selected by show. Only line breaks
//! adapt to the file. Keep the author's indentation and edge whitespace.

use super::RejectionKind;
use super::policy::Opening;
use super::seam::{self, Seam};
use crate::source::{SourceText, line_breaks};
use crate::{NodeId, Span};
use serde::{Deserialize, Serialize};

/// Both strings travel together as one edit fragment through project
/// selection and plan replay. Neither string has a reserved delimiter.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextReplacement {
    pub old: String,
    pub new: String,
}

impl TextReplacement {
    pub fn fragment(&self) -> String {
        serde_json::to_string(self).expect("a pair of strings")
    }
}

fn with_breaks(text: &str, eol: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut from = 0;
    for br in line_breaks(text) {
        result.push_str(&text[from..br.start]);
        result.push_str(eol);
        from = br.end;
    }
    result.push_str(&text[from..]);
    result
}

pub(super) fn plan(
    source: &SourceText,
    node: NodeId,
    range: Span,
    label: &str,
    fragment: &str,
    edit: usize,
) -> Result<(Opening, Seam), (RejectionKind, String)> {
    let TextReplacement { old, new } = serde_json::from_str(fragment).map_err(|error| {
        (
            RejectionKind::UnsupportedSite,
            format!("invalid replace_text fragment: {error}"),
        )
    })?;
    if old.is_empty() {
        return Err((
            RejectionKind::UnsupportedSite,
            "give nonempty text to find".into(),
        ));
    }
    let text = source.as_str();
    let shown = &text[range.start..range.end];
    let eol = seam::eol(text, range.start);
    let old = with_breaks(&old, eol);
    // Advance one character, not a match length: occurrences can overlap.
    let mut places = Vec::new();
    let mut rest = shown;
    while let Some(at) = rest.find(&old) {
        places.push(range.end - rest.len() + at);
        rest = &rest[at + old.chars().next().expect("nonempty old").len_utf8()..];
    }
    let start = match places.as_slice() {
        [] => {
            return Err((
                RejectionKind::TextNotFound,
                format!("old was not found in {label}"),
            ));
        }
        [start] => *start,
        _ => {
            let positions = places
                .into_iter()
                .map(|byte| {
                    let p = source.position(byte);
                    format!("{}:{}", p.line, p.column)
                })
                .collect::<Vec<_>>();
            return Err((
                RejectionKind::AmbiguousText,
                format!(
                    "old occurs several times in {label} at {}. Include more context",
                    positions.join(", ")
                ),
            ));
        }
    };
    let span = Span {
        start,
        end: start + old.len(),
    };
    let new = with_breaks(&new, seam::eol(text, start));
    Ok((Opening::Text { node }, seam::splice(span, new, edit)))
}
