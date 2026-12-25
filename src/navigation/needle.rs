//! The text a reader searches rows or lines for, spelled as one argument:
//! `lease|expir` is either word in any case. The one owner of that spelling
//! and of when a text contains it, for `LineFilter` and for every output
//! that `--match` searches. A deliberate addition; TypeScript has no such
//! operation.

use crate::input::simple_case_fold;
use crate::lexer;
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// One or more literals, any of which matches, in any case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Needle(Vec<String>);

impl Needle {
    /// The literals that `text` separates by `|`. A `\|` is a bar in one of
    /// them, and every other character, a backslash too, is itself. `None`
    /// when one is empty, which every text contains, or has a line break,
    /// which no line and no row contains.
    pub fn parse(text: &str) -> Option<Self> {
        let mut literals = vec![String::new()];
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            let last = literals.last_mut().expect("one literal at least");
            match c {
                '\\' if chars.peek() == Some(&'|') => last.extend(chars.next()),
                '|' => literals.push(String::new()),
                c => last.push(c),
            }
        }
        let valid = |literal: &String| !literal.is_empty() && !literal.contains(lexer::line_break);
        literals.iter().all(valid).then_some(Self(literals))
    }

    /// The literals, as spelled but for `\|`.
    pub fn literals(&self) -> &[String] {
        &self.0
    }

    /// Whether `text` contains any of the literals.
    pub fn matches(&self, text: &str) -> bool {
        self.0
            .iter()
            .any(|literal| occurrences(literal, text).next().is_some())
    }

    /// Where `text` contains each literal, in the order of `literals`.
    pub fn occurrences<'a>(
        &'a self,
        text: &'a str,
    ) -> impl Iterator<Item = impl Iterator<Item = Range<usize>> + 'a> + 'a {
        self.0.iter().map(move |literal| occurrences(literal, text))
    }
}

/// Every place of `literal` in `text`, overlapping ones too, compared as
/// Go's `strings.EqualFold` compares: a letter equals itself in another
/// case, whose length may differ, so that each place is found in `text` as
/// it is and not in a folded copy of it.
fn occurrences<'a>(literal: &'a str, text: &'a str) -> impl Iterator<Item = Range<usize>> + 'a {
    text.char_indices().filter_map(move |(start, _)| {
        let mut rest = text[start..].chars();
        literal
            .chars()
            .all(|c| {
                rest.next().is_some_and(|found| {
                    found == c || simple_case_fold(found) == simple_case_fold(c)
                })
            })
            .then(|| start..text.len() - rest.as_str().len())
    })
}
