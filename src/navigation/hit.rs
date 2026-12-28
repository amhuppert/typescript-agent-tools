//! The hits of a text search in one file: whether the text that the search
//! printed is still on its line, and which declarations several hits
//! select. A deliberate addition; TypeScript asks no such question. `line`
//! owns what one line selects, and a command's grammar which part of a
//! search's output is the text.

use super::{Outline, Selector, Show, on_one_line};
use crate::analysis::{AnalysisError, QueryError, QueryErrorKind};
use crate::lexer::{Kind, Lexer, id_continue, line_break, whitespace};
use crate::printer::quoted_text;
use crate::source::{SourcePosition, SourceText};
use crate::types::TypeRowLabel;
use serde::{Deserialize, Serialize};
use std::iter;
use std::path::Path;

/// What a search printed of a line, in each way that its output can be read:
/// `12: 3` after `FILE:LINE:` is a text, or a column and a text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineText {
    readings: Vec<String>,
    /// The other way to read it: the one-based column that it begins with,
    /// which a search counts in bytes, and the text after that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    after_column: Option<(usize, Vec<String>)>,
    /// The one-based column of a token that has one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    column: Option<usize>,
    /// Whether the one reading is what a row says of a name that is declared at
    /// the column.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    declared: bool,
}

impl LineText {
    pub fn new(readings: Vec<String>) -> Self {
        Self {
            readings,
            after_column: None,
            column: None,
            declared: false,
        }
    }

    /// This text, which may also be a `column` and one of `readings`.
    pub fn or_after_column(self, column: usize, readings: Vec<String>) -> Self {
        Self {
            after_column: Some((column, readings)),
            ..self
        }
    }

    /// Of a row that names what is at its position by one of `names`.
    pub fn at(column: usize, names: Vec<String>) -> Self {
        Self {
            readings: names,
            after_column: None,
            column: Some(column),
            declared: false,
        }
    }

    /// Of a row that calls what is at its position a declaration, and goes on
    /// with `NAME` or `(HERE) NAME`.
    pub fn declared(column: usize, name: String) -> Self {
        Self {
            readings: vec![name],
            after_column: None,
            column: Some(column),
            declared: true,
        }
    }

    pub(crate) fn is_declared(&self) -> bool {
        self.declared
    }

    /// Whether it may say where in its line it is.
    pub fn may_have_column(&self) -> bool {
        self.column.is_some() || self.after_column.is_some()
    }

    /// Whether `name`, which is declared where the row says, is the one that
    /// the row has for it: all of it, as a row writes it.
    pub(crate) fn declares(&self, name: &str) -> bool {
        let name = on_one_line(name);
        self.readings.iter().any(|row| {
            let here = || {
                row.strip_prefix('(')?
                    .strip_prefix(&*name)?
                    .strip_prefix(") ")
            };
            *row == name || here().is_some()
        })
    }

    /// The character of `source` that the column names on the one-based `line`.
    pub(crate) fn offset(&self, source: &SourceText, line: usize) -> Option<usize> {
        let column = self.column?;
        source.offset(SourcePosition { line, column }).ok()
    }

    /// Whether one of the readings is a part of the one-based `line` of
    /// `source`. A search may print less than the line, as `rg -o` and `cut`
    /// do, and a tool may write the whitespace before the text anew. A line
    /// break is no such whitespace: a text with one spans several lines here.
    fn is_in(&self, source: &SourceText, line: usize) -> bool {
        let text = source.as_str();
        if self.column.is_some() {
            let offset = self.offset(source, line);
            return offset.is_some_and(|offset| self.names_token(text, offset));
        }
        let after_column = self.after_column.iter().map(|(_, readings)| readings);
        iter::once(&self.readings)
            .chain(after_column)
            .any(|readings| holds(source, line, readings))
    }

    /// Where in `source` the text says that it is on the one-based `line`,
    /// which it is on (`check`): the column of a row, or the one that a search
    /// printed before the text. A line that holds all of what the search
    /// printed has no column before it.
    pub(crate) fn place(&self, source: &SourceText, line: usize) -> Option<usize> {
        if self.column.is_some() {
            return self.offset(source, line);
        }
        let (column, readings) = self.after_column.as_ref()?;
        if holds(source, line, &self.readings) {
            return None;
        }
        let text = source.as_str();
        let line = source.line(line).ok()?;
        // The text has no byte order mark, and a search that prints the mark
        // counts it.
        let has_mark = |reading: &String| reading.starts_with(BYTE_ORDER_MARK);
        let mark = match line.start == 0 && readings.iter().any(has_mark) {
            true => BYTE_ORDER_MARK.len_utf8(),
            false => 0,
        };
        let offset = line.start + column.checked_sub(1 + mark)?;
        (offset < line.end && text.is_char_boundary(offset)).then_some(offset)
    }

    /// Whether one of the readings is what the token at `offset` of `source`
    /// spells, as it is written or as a row prints its name, or the name that
    /// the quote before `offset` begins: its position is within the quotes.
    fn names_token(&self, source: &str, offset: usize) -> bool {
        let is_written = |name: &String| {
            let after = source[offset..].strip_prefix(&**name);
            let is_word = |c: Option<char>| c.is_some_and(id_continue);
            after.is_some_and(|after| {
                !name.is_empty()
                    && !(is_word(name.chars().next_back()) && is_word(after.chars().next()))
            }) && !(is_word(name.chars().next()) && is_word(source[..offset].chars().next_back()))
        };
        let spelled = |start: usize| {
            let token = Lexer::new(source, start).next();
            let name = (token.start == start).then(|| crate::parser::name_text(token))??;
            Some((token.kind, name))
        };
        let is_string = |kind| matches!(kind, Kind::String | Kind::NoSubstitutionTemplate);
        let here = spelled(offset).map(|(kind, name)| match kind {
            // An empty name has no place within the quotes.
            kind if is_string(kind) && !name.is_empty() => quoted_text(&name, '"'),
            _ => on_one_line(&name),
        });
        let is_quote = |c: &char| matches!(c, '"' | '\'' | '`');
        let quote = source[..offset].chars().next_back().filter(is_quote);
        let quoted = quote
            .and_then(|quote| spelled(offset - quote.len_utf8()))
            .map(|(_, name)| on_one_line(&name));
        self.readings.iter().any(is_written)
            || [here, quoted]
                .iter()
                .flatten()
                .any(|name| self.readings.contains(name))
    }

    /// Fail unless this is on the one-based `line` of `source`, which a
    /// request names `file`. A line that the file does not have holds none:
    /// the search saw another version of it, or other lines. That a name is
    /// declared there (`is_declared`) only the syntax tells: `Catalog::checked`
    /// asks it.
    pub(crate) fn check(
        &self,
        source: &SourceText,
        line: usize,
        file: &Path,
    ) -> Result<(), QueryError> {
        if self.is_in(source, line) {
            return Ok(());
        }
        Err(gone(line, file))
    }
}

const BYTE_ORDER_MARK: char = '\u{feff}';

/// Whether one of `readings` is a part of the one-based `line` of `source`.
fn holds(source: &SourceText, line: usize, readings: &[String]) -> bool {
    let Ok(line) = source.line(line) else {
        return false;
    };
    let line = &source.as_str()[line];
    readings.iter().any(|reading| {
        line.contains(reading.trim_start_matches(|c| whitespace(c) && !line_break(c)))
    })
}

/// That what a search printed is not where it says, on `line` of `file`.
pub(crate) fn gone(line: usize, file: &Path) -> QueryError {
    QueryError {
        kind: QueryErrorKind::LineMismatch,
        message: "the text that the search printed is not on this line: the file changed after the search, or the tool splits lines differently".into(),
        path: Some(file.to_path_buf()),
        position: Some(SourcePosition { line, column: 1 }),
    }
}

/// A row that this tool printed, which names a declaration by its position. A
/// position that the file no longer has is that of a row which is gone, and no
/// mistake of whoever asks for it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HitRow {
    /// The enclosing declaration printed for a changed position.
    pub changed: Option<String>,
    /// What the row of a type's member says is there. Where no declaration
    /// is there for navigation, as in a type alias, but such a member is, the
    /// declaration around it is selected.
    pub member: Option<TypeRowLabel>,
    /// What a row of counts calls it (`crate::uses::SymbolUses::name`). Where
    /// no outline lists it, as in a type alias, the declaration around it is
    /// selected as for a member.
    pub name: Option<String>,
}

/// One place that a search names in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub selector: Selector,
    /// What must be on the line, where the selector is one and the search
    /// printed it.
    pub text: Option<LineText>,
    /// Where a row of this tool printed the selector, which is a position.
    pub row: Option<HitRow>,
}

impl Hit {
    /// Whether it says what is declared at its place, which the syntax verifies.
    pub(crate) fn names_declared(&self) -> bool {
        self.text.as_ref().is_some_and(LineText::is_declared)
            || self
                .row
                .as_ref()
                .is_some_and(|row| row.member.is_some() || row.name.is_some())
    }

    /// Whether the text is that of a row, which says where in its line it is.
    pub(super) fn has_column(&self) -> bool {
        self.text.as_ref().is_some_and(|text| text.column.is_some())
    }
}

impl From<Selector> for Hit {
    fn from(selector: Selector) -> Self {
        Self {
            selector,
            text: None,
            row: None,
        }
    }
}

/// What the hits of one file select.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileHits {
    pub outline: Outline,
    /// In the order of their first hits.
    pub selections: Vec<HitSelection>,
}

/// One answer to one hit or several.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitSelection {
    /// The hits that select it, ascending, as indexes.
    pub hits: Vec<usize>,
    /// The answer to the first of them, or that they select one statement by
    /// several of its names.
    pub answer: Result<Show, AnalysisError>,
    /// The entry of `FileHits::outline` that it is, the first of an import
    /// declaration's names; none for a statement without an entry, such as a
    /// test, and for a hit that selects no one declaration.
    pub entry: Option<usize>,
    /// The innermost other of `FileHits::selections` whose source contains
    /// this one's.
    pub within: Option<usize>,
}
