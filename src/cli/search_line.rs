//! The grammar of a search's output: which place each line names, as text
//! tools and the compiler print it.
//!
//! | Line | Printed by | Selects |
//! | --- | --- | --- |
//! | `FILE:LINE:TEXT` | `rg -n`, `grep -rn`, `git grep -n` | the line, while TEXT is on it |
//! | `FILE:LINE:COLUMN:TEXT` | `rg --column`, `rg --vimgrep` | the same |
//! | `FILE(LINE,COLUMN): error TS…` | `tsc` | the line |
//! | `FILE:LINE:COLUMN - error TS…` | `tsc --pretty` | the line |
//! | an operand with a FILE (`super::selector`) | `rg -l`, `rg -o`, a list | as that operand |
//!
//! FILE stands at the start of the line and ends at the first `:LINE:`, so
//! that neither it nor TEXT has to be free of `:`. Where that is the end of
//! no file, a file before it makes the line `FILE:TEXT`, which lacks its
//! number. A line of another form names nothing: the context of a hit,
//! `FILE-LINE-TEXT`, a separator, the indented lines after a message, the
//! source that `tsc --pretty` quotes and its summary, and a line about a
//! file that navigation does not read.
//!
//! Lines are bytes until their FILE is known to be text: a cut may end a
//! TEXT inside a character, and one line that is no UTF-8 says nothing about
//! the others. Colours are no part of a line, which is read without them
//! only: with them, a TEXT that quotes a place could pass for the hit.

use super::delivery::{self, Cap};
use super::selector::{self, Refused, Selection, navigable};
use serde::Deserialize;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::HashSet;
use std::iter;
use std::str;
use typescript_parser::navigation::{Kind, LineText, is_input_name};
use typescript_parser::references::{ReferenceGapReason, Role};
use typescript_parser::selections::{Choice, Site};

/// What the lines of a search name.
#[derive(Debug, Default)]
pub(crate) struct Search {
    /// In the order of the lines.
    pub(crate) selections: Vec<Selection>,
    /// The names that are not Unicode, each once and exact: two of them may
    /// look alike in a message.
    pub(crate) unnamable: Vec<Vec<u8>>,
    /// How many lines there are, and how many of them name nothing.
    pub(crate) lines: usize,
    pub(crate) skipped: usize,
}

/// What most lines of a search lack, with the first that does.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Lacks {
    /// `FILE:TEXT`, which has no line number.
    Number { line: String },
    /// `LINE:TEXT`, which has no file, or has it on a line above it.
    File { line: String, heading: bool },
}

/// What one line names.
enum Named {
    Selections(Vec<Selection>),
    /// A file whose name is not Unicode.
    Unnamable(Vec<u8>),
    NoNumber,
    Nothing,
}

/// The selections that the lines of `input` name, unless more of them lack
/// their number or their file than name a place, which one odd line among
/// good ones does not amount to.
pub(crate) fn read(input: &[u8]) -> Result<Search, Lacks> {
    let input = input.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(input);
    let lines: Vec<Written> = input
        .split_inclusive(|&byte| byte == b'\n')
        .map(Written::new)
        .collect();
    let searched: HashSet<&[u8]> = lines
        .iter()
        .filter_map(|line| match place(&line.plain, &HashSet::new())? {
            Place::Hit { file, .. } => Some(file),
            Place::Message { .. } | Place::Context => None,
        })
        .collect();
    let mut search = Search {
        lines: lines.len(),
        ..Search::default()
    };
    let (mut placed, mut no_number, mut no_file) = (0, Vec::new(), Vec::new());
    // Whether the line before is a file alone, which `rg --heading` prints
    // above its hits and the lines around them; it is then no line that
    // places one.
    let mut under_file = false;
    let mut heading = false;
    for (line, without_file) in lines.iter().zip(without_file(&lines)) {
        if let Some(separator) = without_file {
            search.skipped += 1;
            if separator == b':' {
                no_file.push(line);
            }
            if under_file {
                placed -= 1;
                heading = true;
            }
            under_file = false;
            continue;
        }
        under_file = false;
        match named(line, &searched) {
            Named::Selections(selections) => {
                placed += 1;
                under_file = matches!(
                    selections[..],
                    [Selection {
                        choice: Choice::File(_),
                        ..
                    }]
                );
                search.selections.extend(selections);
            }
            Named::Unnamable(file) => {
                placed += 1;
                under_file = file[..] == *line.plain;
                if !search.unnamable.contains(&file) {
                    search.unnamable.push(file);
                }
            }
            Named::NoNumber => {
                search.skipped += 1;
                no_number.push(line);
            }
            Named::Nothing => search.skipped += 1,
        }
    }
    let first = |lines: &[&Written]| String::from_utf8_lossy(&lines[0].plain).into_owned();
    if no_number.len().max(no_file.len()) <= placed {
        Ok(search)
    } else if no_number.len() >= no_file.len() {
        Err(Lacks::Number {
            line: first(&no_number),
        })
    } else {
        Err(Lacks::File {
            line: first(&no_file),
            heading,
        })
    }
}

/// What ends the number of each of `lines` that a search prints without its
/// file, `LINE:TEXT` of a hit and `LINE-TEXT` of a line around one. A file may
/// have a name of the second form, so that needs a hit in the same group. Its
/// text says nothing of the line, whatever it looks like.
fn without_file(lines: &[Written]) -> Vec<Option<u8>> {
    let mut separators: Vec<Option<u8>> = lines
        .iter()
        .map(|line| match digits(&line.plain)?.1.first()? {
            separator @ (b':' | b'-') => Some(*separator),
            _ => None,
        })
        .collect();
    for group in separators.split_mut(Option::is_none) {
        if !group.contains(&Some(b':')) {
            group.fill(None);
        }
    }
    separators
}

/// The selection of an operand that is a line which a search or the compiler
/// prints, and no selector. Numbers alone after `FILE:LINE:` are a position
/// or a range written wrong rather than a text, and the grammar of operands
/// says what is right.
pub(crate) fn pasted(operand: &str) -> Option<Selection> {
    let line = Written::new(operand.as_bytes());
    if let Some(Place::Hit { file, rest, .. }) = place(&line.plain, &HashSet::new()) {
        let text = after_column(rest).unwrap_or(rest);
        let numbers = text.iter().any(u8::is_ascii_digit)
            && text
                .iter()
                .all(|byte| byte.is_ascii_digit() || b":-,".contains(byte));
        if line.items(file).is_some() || numbers {
            return None;
        }
    }
    match printed(&line, &HashSet::new())? {
        Named::Selections(selections) => selections.into_iter().next(),
        Named::Unnamable(_) | Named::NoNumber | Named::Nothing => None,
    }
}

/// A line as it was written, and without its colours and line break.
struct Written<'a> {
    raw: &'a [u8],
    plain: Cow<'a, [u8]>,
}

impl<'a> Written<'a> {
    fn new(line: &'a [u8]) -> Self {
        let raw = line.strip_suffix(b"\n").unwrap_or(line);
        let mut plain = without_colours(raw);
        // A colour may end after the CR of a CRLF.
        if plain.ends_with(b"\r") {
            match &mut plain {
                Cow::Borrowed(line) => *line = &line[..line.len() - 1],
                Cow::Owned(line) => {
                    line.pop();
                }
            }
        }
        Self { raw, plain }
    }

    /// The selections of the line as `FILE:ITEMS`.
    fn items(&self, file: &[u8]) -> Option<Vec<Selection>> {
        let items = str::from_utf8(self.plain.get(file.len() + 1..)?).ok()?;
        selector::listed(str::from_utf8(file).ok()?, items)
    }
}

/// `line` without the sequences that colour it.
fn without_colours(line: &[u8]) -> Cow<'_, [u8]> {
    if !line.contains(&b'\x1b') {
        return Cow::Borrowed(line);
    }
    let mut plain = Vec::with_capacity(line.len());
    let mut rest = line;
    while let Some((&byte, after)) = rest.split_first() {
        rest = after_colour(rest).unwrap_or_else(|| {
            plain.push(byte);
            after
        });
    }
    Cow::Owned(plain)
}

/// What follows the sequence `ESC [ … LETTER` that `line` begins with:
/// nothing where a cut ended the line inside it.
fn after_colour(line: &[u8]) -> Option<&[u8]> {
    let after = line.strip_prefix(b"\x1b")?;
    let Some(sequence) = after.strip_prefix(b"[") else {
        return after.is_empty().then_some(after);
    };
    match sequence
        .iter()
        .position(|byte| !matches!(byte, b'0'..=b'9' | b';' | b':'))
    {
        Some(end) => sequence[end]
            .is_ascii_alphabetic()
            .then(|| &sequence[end + 1..]),
        None => Some(&[]),
    }
}

/// Where a line says its hit is.
enum Place<'a> {
    Hit {
        file: &'a [u8],
        line: &'a [u8],
        /// What follows `FILE:LINE:`.
        rest: &'a [u8],
    },
    /// A message of the compiler, which prints no source.
    Message { file: &'a [u8], line: &'a [u8] },
    /// `FILE-LINE-TEXT`, a line around a hit.
    Context,
}

/// The first place in `line`, which its FILE stands before. A `-` may stand
/// in any name, so it ends only that of a file that navigation reads, or of
/// one of those `searched`: `rg -C` prints a hit in each file that it prints
/// lines of, and these may quote a place of their own.
fn place<'a>(line: &'a [u8], searched: &HashSet<&[u8]>) -> Option<Place<'a>> {
    for (at, separator) in line.iter().enumerate() {
        if !matches!(separator, b':' | b'-' | b'(') {
            continue;
        }
        let file = &line[..at];
        let Some((number, after)) = digits(&line[at + 1..]) else {
            continue;
        };
        match (separator, after.split_first()) {
            (b':', Some((b':', rest))) => {
                return Some(match digits(rest) {
                    Some((_, message)) if message.starts_with(b" - error TS") => {
                        Place::Message { file, line: number }
                    }
                    _ => Place::Hit {
                        file,
                        line: number,
                        rest,
                    },
                });
            }
            (b'-', Some((b'-', _))) if navigable(file) || searched.contains(file) => {
                return Some(Place::Context);
            }
            (b'(', Some((b',', rest)))
                if digits(rest).is_some_and(|(_, rest)| rest.starts_with(b"): error TS")) =>
            {
                return Some(Place::Message { file, line: number });
            }
            _ => {}
        }
    }
    None
}

/// The digits that `text` begins with, and the rest.
fn digits(text: &[u8]) -> Option<(&[u8], &[u8])> {
    let end = text
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(text.len());
    (end > 0).then(|| text.split_at(end))
}

/// What follows the column that `rest` begins with, if it does.
fn after_column(rest: &[u8]) -> Option<&[u8]> {
    digits(rest)?.1.strip_prefix(b":")
}

fn named(line: &Written, searched: &HashSet<&[u8]>) -> Named {
    let plain = &*line.plain;
    // The lines after a message, and the source that it quotes.
    if plain.starts_with(b" ") || plain.starts_with(b"\t") || line.raw.starts_with(b"\x1b[7m") {
        return Named::Nothing;
    }
    if is_about_an_answer(plain) {
        return Named::Nothing;
    }
    if let Some(named) = printed(line, searched) {
        return named;
    }
    // `Found 1 error in FILE:LINE`, which ends the output of `tsc --pretty`.
    if let Some(summary) = plain.strip_prefix(b"Found ")
        && digits(summary).is_some_and(|(_, rest)| rest.starts_with(b" error"))
    {
        return Named::Nothing;
    }
    let Ok(operand) = str::from_utf8(plain) else {
        return undecodable(plain);
    };
    match selector::selections(operand) {
        Ok(selections) => {
            let in_file = selections.iter().all(|selection| match &selection.choice {
                Choice::File(file) => file.to_str().is_some_and(is_input_name),
                Choice::Site(Site::Name { file, .. }) => file.is_some(),
                Choice::Line { .. } | Choice::Site(Site::At { .. }) => true,
            });
            match in_file {
                true => Named::Selections(selections),
                false => Named::Nothing,
            }
        }
        Err(Refused::Items { .. }) => Named::NoNumber,
        Err(Refused::Empty | Refused::Stdin | Refused::NoFile) => Named::Nothing,
    }
}

/// What a line that is no text names, which is one of the forms of an
/// operand. Its FILE decides, and not what follows that.
fn undecodable(line: &[u8]) -> Named {
    let Some(file) = selector::files(line).next() else {
        return match navigable(line) {
            true => Named::Unnamable(line.to_owned()),
            false => Named::Nothing,
        };
    };
    match str::from_utf8(&line[file.len() + 1..]) {
        // The bytes that are no text are in the name then.
        Ok(items) if selector::is_list(items) => Named::Unnamable(file.to_owned()),
        Ok(_) | Err(_) => Named::NoNumber,
    }
}

/// What a line of one of the forms that a tool prints names, or `None` for a
/// line of another form.
fn printed(line: &Written, searched: &HashSet<&[u8]>) -> Option<Named> {
    let mut row = None;
    let (file, number, text) = match place(&line.plain, searched)? {
        Place::Context => return Some(Named::Nothing),
        Place::Message { file, line } => (file, line, None),
        Place::Hit {
            file,
            line: number,
            rest,
        } => {
            if navigable(file)
                && let Some(selections) = line.items(file)
            {
                return Some(Named::Selections(selections));
            }
            row = self::row(rest);
            let text = row.is_none().then(|| LineText::new(readings(rest)));
            (file, number, text)
        }
    };
    if !navigable(file) {
        // The text of `FILE:TEXT` may hold what looks like a place.
        return Some(match selector::files(file).next() {
            Some(_) => Named::NoNumber,
            None => Named::Nothing,
        });
    }
    let Ok(file) = str::from_utf8(file) else {
        return Some(Named::Unnamable(file.to_owned()));
    };
    let number = str::from_utf8(number).expect("digits are text");
    if let Some(Row::Declaration { column }) = row {
        let selections = selector::listed(file, &format!("{number}:{column}"));
        return Some(selections.map_or(Named::Nothing, Named::Selections));
    }
    Some(match selector::number(number) {
        Some(line) => Named::Selections(vec![Selection {
            label: format!("{file}:{number}"),
            choice: Choice::Line {
                file: file.into(),
                line,
                text,
            },
        }]),
        None => Named::Nothing,
    })
}

/// A row that this tool prints, which begins `FILE:LINE:COLUMN WORD` and
/// carries no text of its line.
enum Row<'a> {
    /// Of `--outline` or of `--show -`: the declaration there.
    Declaration { column: &'a str },
    /// Of `--references`, which asks for the code around it; so does the row
    /// of an import or export, whose position may be one of its names.
    Occurrence,
}

/// The row that goes on with `rest` after `FILE:LINE:`, by the word that
/// follows its column.
fn row(rest: &[u8]) -> Option<Row<'_>> {
    let (column, words) = digits(rest)?;
    let words = str::from_utf8(words).ok()?.strip_prefix(' ')?;
    let word = Value::from(words.split([' ', ',']).next()?);
    if Role::deserialize(&word).is_ok() {
        Some(Row::Occurrence)
    } else if Kind::deserialize(&word).is_ok() {
        let column = str::from_utf8(column).expect("digits are text");
        Some(Row::Declaration { column })
    } else {
        None
    }
}

/// Whether `line` belongs to an answer of this tool without being a row: one
/// that `delivery::several` writes around the answers to several selections,
/// or one that `references` writes about its occurrences,
/// - `CONFIG: …`, the header, a failure or a notice; a configuration is JSON;
/// - `SELECTOR: N …, the first M shown; …`, the notice of one of several;
/// - `gap FILE:LINE:COLUMN: REASON: …`, a place that could not be searched;
/// - `group N: …`, the heading of a symbol;
/// - `N catalog members … not searched …`.
///
/// Each form is whole, since the name of a file may begin with its words.
fn is_about_an_answer(line: &[u8]) -> bool {
    let Ok(line) = str::from_utf8(line) else {
        return false;
    };
    let of_project = || {
        let (config, _) = line.split_once(": ")?;
        Some(config.ends_with(".json") && place(config.as_bytes(), &HashSet::new()).is_none())
    };
    let gap = || {
        let place = place(line.strip_prefix("gap ")?.as_bytes(), &HashSet::new())?;
        let Place::Hit { rest, .. } = place else {
            return None;
        };
        let message = str::from_utf8(after_column(rest)?.strip_prefix(b" ")?).ok()?;
        let reason = Value::from(message.split_once(": ")?.0);
        Some(ReferenceGapReason::deserialize(&reason).is_ok())
    };
    let notice = || match place(Cap::noticed(line)?.as_bytes(), &HashSet::new()) {
        // A hit has its text there, which may quote a notice.
        Some(Place::Hit { rest, .. }) => Some(digits(rest)?.1.is_empty()),
        Some(Place::Message { .. } | Place::Context) => None,
        None => Some(true),
    };
    let counted = |start: &str, end: &str| {
        let after = digits(line.strip_prefix(start)?.as_bytes())?.1;
        Some(after.starts_with(end.as_bytes()))
    };
    delivery::is_around_several(line)
        || [of_project(), notice(), gap(), counted("group ", ": ")].contains(&Some(true))
        || counted("", " catalog member") == Some(true) && line.contains(" not searched")
}

/// The texts that what follows `FILE:LINE:` may be: all of it, or what
/// follows a column, each also without ripgrep's mark of an omission.
fn readings(rest: &[u8]) -> Vec<String> {
    let mut readings = Vec::new();
    for text in iter::once(rest).chain(after_column(rest)) {
        let text = match str::from_utf8(text) {
            Ok(text) => text,
            // It ends inside a character.
            Err(error) if error.error_len().is_none() => {
                str::from_utf8(&text[..error.valid_up_to()]).expect("text up to there")
            }
            // No source that navigation reads holds it.
            Err(_) => continue,
        };
        readings.push(text.to_owned());
        readings.extend(before_omission(text).map(str::to_owned));
    }
    readings
}

/// What ripgrep shows of a line that is longer than its `--max-columns`:
/// nothing, or with `--max-columns-preview` its start. A message of these
/// words alone says that the rest is left out, since source may hold any
/// other in brackets.
fn before_omission(text: &str) -> Option<&str> {
    let count = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    if let Some(what) = text.strip_prefix("[Omitted long ") {
        let known = matches!(what, "matching line]" | "context line]")
            || what
                .strip_prefix("line with ")
                .and_then(|what| what.strip_suffix(" matches]"))
                .is_some_and(count);
        return known.then_some("");
    }
    let (shown, what) = text.rsplit_once(" [... ")?;
    let known = matches!(what, "omitted end of long line]" | "1 more match]")
        || what.strip_suffix(" more matches]").is_some_and(count);
    known.then_some(shown)
}

#[cfg(test)]
mod tests {
    use super::{Lacks, pasted, read};

    fn labels(input: &str) -> Vec<String> {
        let search = read(input.as_bytes()).unwrap();
        search
            .selections
            .into_iter()
            .map(|selection| selection.label)
            .collect()
    }

    /// FILE ends at the first `:LINE:`, whatever stands before or after it.
    #[test]
    fn a_file_ends_at_its_line() {
        for (line, label) in [
            ("a.ts:3:x", Some("a.ts:3")),
            ("a.ts:3:", Some("a.ts:3")),
            ("a.ts:3:b.ts:4:x", Some("a.ts:3")),
            ("a.ts:3:// see b.ts:foo", Some("a.ts:3")),
            ("a.ts:3:see b.ts", Some("a.ts:3")),
            ("a.ts:b.ts:3:x", Some("a.ts:b.ts:3")),
            ("a:b.ts:3:x", Some("a:b.ts:3")),
            ("C:\\a.ts:3:4:x", Some("C:\\a.ts:3")),
            ("a-1-b.ts:3:x", Some("a-1-b.ts:3")),
            ("(a)/[b].tsx(3,4): error TS1: x", Some("(a)/[b].tsx:3")),
            ("a.ts:3:4 - error TS1: x", Some("a.ts:3")),
            // The selectors, of which one item list follows FILE.
            ("a.ts:3:4", Some("a.ts:3:4")),
            ("a.ts:3", Some("a.ts:3")),
            ("a.ts:x", Some("a.ts:x")),
            ("a.ts", Some("a.ts")),
            // No place in a file that navigation reads.
            ("a.md:3:see b.ts:4: x", None),
            ("a.md:3:see b.ts", None),
            ("a.json(3,4): error TS1: b.ts:4: x", None),
            ("a.ts-3-x b.ts:4: x", None),
            ("  a.ts:3:4", None),
            ("a.ts:0:x", None),
            ("a.ts:99999999999999999999999:x", None),
            (":3:x", None),
            ("x", None),
            ("src/x", None),
            ("-", None),
            ("--", None),
        ] {
            assert_eq!(labels(line), Vec::from_iter(label), "{line}");
        }
    }

    #[test]
    fn only_a_printed_line_is_pasted() {
        for (operand, label) in [
            ("a.ts:3:x", Some("a.ts:3")),
            ("a.ts(3,4): error TS1: x", Some("a.ts:3")),
            ("a.ts:3:4", None),
            ("a.ts:3:4,x", None),
            ("a.ts:3:0", None),
            ("a.ts:3:4:", Some("a.ts:3")),
            ("a.ts:3:4:5", None),
            ("a.ts:3:4-5", None),
            ("a.ts:3:", Some("a.ts:3")),
            ("a.ts:3:}", Some("a.ts:3")),
            ("a.ts:3", None),
            ("a.ts:x y", None),
            ("a.md:3:x", None),
            ("3:x", None),
            ("a.ts-3-x", None),
        ] {
            let read = pasted(operand).map(|selection| selection.label);
            assert_eq!(read.as_deref(), label, "{operand}");
        }
    }

    #[test]
    fn most_lines_decide_what_a_search_lacks() {
        let number = Some(true);
        let file = Some(false);
        for (input, lacks) in [
            ("a.ts:x y\n", number),
            ("a.ts:x y\na.ts:3:x\n", None),
            ("a.ts:x y\na.ts:3:x\na.ts:y z\n", number),
            ("3:x\n", file),
            ("3:x\na.ts:3:x\n", None),
            ("3:x\na.ts:3:x\n4:y\n", file),
            ("a.ts\n3:x\n", file),
            ("a.ts\n3:x\n\nb.ts\n4:y\n", file),
            ("a.ts\nb.ts\n3:x\n", None),
            // Lines around a hit stand below its file too.
            ("a.ts\n1-x\n2-\n3:y\n", file),
            ("a.ts\n1-x\n2-\n3:y\n4-z\n\nb.ts\n4:y\n", file),
            // `:LINE:` in a text, after a file and after none.
            ("a.ts:b = \"02:34:00\"\n", number),
            ("a.ts:b(3,4): error TS1: x\n", number),
            ("a.md:b = \"02:34:00\"\n", None),
            ("a.ts:b.ts:3:x\n", None),
        ] {
            let read = match read(input.as_bytes()) {
                Ok(_) => None,
                Err(Lacks::Number { .. }) => number,
                Err(Lacks::File { .. }) => file,
            };
            assert_eq!(read, lacks, "{input:?}");
        }
        // A file above its hits that no message can name.
        let below = read(b"\xff.ts\n3:x\n");
        assert!(matches!(below, Err(Lacks::File { heading: true, .. })));
    }
}
