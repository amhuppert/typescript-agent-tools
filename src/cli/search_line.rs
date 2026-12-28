//! The grammar of a search's output: which place each line names, as text
//! tools and the compiler print it.
//!
//! | Line | Printed by | Selects |
//! | --- | --- | --- |
//! | `FILE:LINE:TEXT` | `rg -n`, `grep -rn`, `git grep -n` | the line, while TEXT is on it |
//! | `FILE:LINE:COLUMN:TEXT` | `rg --column`, `rg --vimgrep` | the same |
//! | `FILE(LINE,COLUMN): error TS…` | `tsc` | the line |
//! | `FILE:LINE:COLUMN - error TS…` | `tsc --pretty` | the line |
//! | `    at NAME (FILE:LINE:COLUMN)`, ` ❯ NAME FILE:LINE:COLUMN` | a stack trace (`frame`) | the line |
//! | an operand with a FILE (`super::selector`) | `rg -l`, `rg -o`, a list | as that operand |
//!
//! A search for references asks for the name at the column of a line where one
//! is, which counts bytes in a search's output and UTF-16 units in the others.
//!
//! FILE stands at the start of the line and ends at the first `:LINE:`, so
//! that neither it nor TEXT has to be free of `:`. Where that is the end of
//! no file, a file before it makes the line `FILE:TEXT`, which lacks its
//! number. A line of another form names nothing: the context of a hit,
//! `FILE-LINE-TEXT`, a separator, the indented lines after a message, the
//! source that `tsc --pretty` quotes and its summary, and a line about a
//! file that navigation does not read.
//!
//! An answer of this tool, both of its streams, selects what its rows do
//! (`Row`). The lines around them have whole forms (`is_about_an_answer`),
//! before which a row is looked for, since the name of a file may begin as one
//! of them does. Why one of several selections failed is any text, and stands
//! below the heading that says so (`delivery::is_failed`): one line, and what
//! it goes on with has a form or is indented. No line below it is taken for
//! more of it, since a search may follow there. A source may hold what these
//! lines say, so one that reads as a hit is a hit while its text is on its
//! line (`Search::said`).
//!
//! That is all that tells an answer from a search. Why a selection failed
//! that was asked for alone, or a file of several outlines, is any text
//! without a heading: `FILE:LINE:COLUMN: MESSAGE` reads as a hit whose text is
//! gone, and is reported as one. To pass over it would pass over such a hit,
//! whose text may begin with a space as the message does.
//!
//! Lines are bytes until their FILE is known to be text: a cut may end a
//! TEXT inside a character, and one line that is no UTF-8 says nothing about
//! the others. Colours are no part of a line, which is read without them
//! only: with them, a TEXT that quotes a place could pass for the hit.

use super::check::{self, There};
use super::delivery::{self, Cap};
use super::navigation::{self, Missed};
use super::outlines::LeftOut;
use super::selector::{self, Refused, Selection, navigable};
use super::{call_paths, constructs, gaps, member_table, references, selections, summary};
use serde::Deserialize;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::mem;
use std::str;
use typescript_parser::editing::EditNotice;
use typescript_parser::navigation::{HitRow, Kind, LineText, is_absent_at_commit, is_input_name};
use typescript_parser::references::Role;
use typescript_parser::selections::{Choice, Site};
use typescript_parser::types::TypeRowLabel;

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
    /// Which of the selections, by index, are of a line that an answer of
    /// this tool may have: it names nothing unless its text is on its line.
    pub(crate) said: HashSet<usize>,
    /// Which of them are rows that begin with the position of a declaration.
    pub(crate) rows: HashMap<usize, HitRow>,
    /// Where the rows declare what they count that begin with another position
    /// of it: what its reader is shown.
    pub(crate) declared: HashMap<usize, Selection>,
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
    /// The declaration of a row, and where that is if the row is elsewhere.
    Row(Selection, HitRow, Option<Box<Selection>>),
    /// What a line selects if it is a hit, and no line of an answer.
    Said(Selection),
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
    // Whether the line before heads a selection that failed.
    let mut is_reason = false;
    for (line, without_file) in lines.iter().zip(without_file(&lines)) {
        let below_failed = mem::replace(&mut is_reason, is_failed(&line.plain));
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
        match named(line, &searched, below_failed) {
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
            Named::Row(selection, row, declared) => {
                placed += 1;
                let at = search.selections.len();
                search.rows.insert(at, row);
                search
                    .declared
                    .extend(declared.map(|declared| (at, *declared)));
                search.selections.push(selection);
            }
            Named::Said(selection) => {
                search.said.insert(search.selections.len());
                search.selections.push(selection);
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

/// How long git's abbreviation of a commit is at least (`core.abbrev`). One of
/// digits alone begins a row of `--rev`; no file has a line with such a number.
const COMMIT_LENGTH: usize = 7;

/// What ends the number of each of `lines` that a search prints without its
/// file, `LINE:TEXT` of a hit and `LINE-TEXT` of a line around one. A file may
/// have a name of the second form, so that needs a hit in the same group. Its
/// text says nothing of the line, whatever it looks like.
fn without_file(lines: &[Written]) -> Vec<Option<u8>> {
    let mut separators: Vec<Option<u8>> = lines
        .iter()
        .map(|line| match digits(&line.plain)? {
            (number, _) if number.len() >= COMMIT_LENGTH => None,
            (_, [separator @ (b':' | b'-'), ..]) => Some(*separator),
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
        Named::Row(selection, ..) => Some(selection),
        Named::Said(_) | Named::Unnamable(_) | Named::NoNumber | Named::Nothing => None,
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
    Message {
        file: &'a [u8],
        line: &'a [u8],
        column: &'a [u8],
    },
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
                    Some((column, message)) if message.starts_with(b" - error TS") => {
                        Place::Message {
                            file,
                            line: number,
                            column,
                        }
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
            (b'(', Some((b',', rest))) => {
                if let Some((column, message)) = digits(rest)
                    && message.starts_with(b"): error TS")
                {
                    return Some(Place::Message {
                        file,
                        line: number,
                        column,
                    });
                }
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

/// What `line` names, which may be the reason of a failed selection where it
/// stands `below_failed`, the heading of one.
fn named(line: &Written, searched: &HashSet<&[u8]>, below_failed: bool) -> Named {
    let plain = &*line.plain;
    if let Some(frame) = frame(plain) {
        return frame.named();
    }
    // The lines after a message, and the source that it quotes.
    if plain.starts_with(b" ") || plain.starts_with(b"\t") || line.raw.starts_with(b"\x1b[7m") {
        return Named::Nothing;
    }
    if !is_row(plain) && (below_failed || is_about_an_answer(plain)) {
        return said(line, searched);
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
                Choice::Line { .. } | Choice::Row { .. } | Choice::Site(Site::At { .. }) => true,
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

/// What a line that an answer of this tool may have names: the place of a hit,
/// which prints the text there.
fn said(line: &Written, searched: &HashSet<&[u8]>) -> Named {
    let Some(Named::Selections(selections)) = printed(line, searched) else {
        return Named::Nothing;
    };
    let hit = selections.into_iter().find(|selection| {
        let choice = &selection.choice;
        matches!(choice, Choice::Line { text: Some(_), .. })
    });
    hit.map_or(Named::Nothing, Named::Said)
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
    let mut at = None;
    let (file, number, text) = match place(&line.plain, searched)? {
        Place::Context => return Some(Named::Nothing),
        Place::Message { file, line, column } => {
            at = self::number(column);
            (file, line, None)
        }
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
            let text;
            (row, text) = match self::row(rest) {
                Some(Row::Occurrence(text)) => (None, text),
                row => (row, text_of(rest)),
            };
            (file, number, Some(text))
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
    match row {
        Some(Row::Declaration {
            column,
            member,
            counted,
            changed,
        }) => {
            let at = |file: &str, place: &str, name: Option<String>| {
                let selections = selector::listed(file, place)?;
                let Selection { label, choice } = selections.into_iter().next()?;
                let Choice::Site(Site::At { file, position }) = choice else {
                    return None;
                };
                let choice = Choice::Row {
                    file,
                    position,
                    name,
                };
                Some(Selection { label, choice })
            };
            let (name, declared) = counted.map_or((None, None), |(name, declared)| {
                (Some(name.to_owned()), declared)
            });
            let place = format!("{number}:{column}");
            let Some(row) = at(file, &place, name.clone()) else {
                return Some(Named::Nothing);
            };
            let declared = declared.and_then(|declared| {
                // Its name may have a `:` too.
                let (rest, column) = declared.rsplit_once(':')?;
                let (file, line) = rest.rsplit_once(':')?;
                at(file, &format!("{line}:{column}"), name.clone()).map(Box::new)
            });
            return Some(Named::Row(
                row,
                HitRow {
                    member,
                    name,
                    changed: changed.map(str::to_owned),
                },
                declared,
            ));
        }
        Some(Row::Nameless) => return Some(Named::Nothing),
        Some(Row::Occurrence(_)) | None => {}
    }
    Some(match selector::number(number) {
        Some(line) => Named::Selections(vec![Selection {
            label: format!("{file}:{number}"),
            choice: Choice::Line {
                file: file.into(),
                line,
                text,
                column: at,
            },
        }]),
        None => Named::Nothing,
    })
}

/// A line of a stack trace, whose place is of a file unless it is one of the
/// runtime's own.
struct Frame<'a> {
    /// As the path that a URL stands for.
    file: Cow<'a, [u8]>,
    line: &'a [u8],
    column: &'a [u8],
}

/// `line` as one of a stack trace: `at NAME (PLACE)` and `at PLACE` as V8 and
/// Bun print it, the second only indented, and `❯ NAME PLACE` as Vitest does.
/// A PLACE is `FILE:LINE:COLUMN`, with a path or a `file:` URL, and a path may
/// hold parentheses. A line of this form without a place, such as one of `eval`,
/// is of none.
fn frame(line: &[u8]) -> Option<Frame<'_>> {
    let called = line.trim_ascii_start();
    let is_indented = called.len() < line.len();
    let place = if let Some(called) = called.strip_prefix(b"at ") {
        let argument = called.windows(2).position(|pair| pair == b" (");
        match (argument, called.strip_suffix(b")")) {
            (Some(at), Some(called)) => &called[at + 2..],
            _ if is_indented => called.strip_prefix(b"async ").unwrap_or(called),
            _ => return None,
        }
    } else {
        let called = called.strip_prefix("❯ ".as_bytes())?;
        // A name has no space, and one in a path cannot be told from it.
        called.rsplit(|&byte| byte == b' ').next()?
    };
    let number = |place: &'_ [u8]| -> Option<usize> {
        let digits = place.iter().rev().take_while(|byte| byte.is_ascii_digit());
        let at = place.len() - digits.count();
        (at < place.len() && at > 1 && place[at - 1] == b':').then_some(at)
    };
    let column = number(place)?;
    let line = number(&place[..column - 1])?;
    let file = &place[..line - 1];
    Some(Frame {
        file: match file.strip_prefix(b"file://") {
            Some(path) => Cow::Owned(path_of_url(path)),
            None => Cow::Borrowed(file),
        },
        line: &place[line..column - 1],
        column: &place[column..],
    })
}

impl Frame<'_> {
    /// The line of its file, unless that is a dependency's: a trace has many of
    /// those, and none is about the code that its reader works on.
    fn named(&self) -> Named {
        let file = &*self.file;
        let segments = file.split(|byte| matches!(byte, b'/' | b'\\'));
        if !navigable(file) || segments.into_iter().any(|name| name == b"node_modules") {
            return Named::Nothing;
        }
        let Ok(file) = str::from_utf8(file) else {
            return Named::Unnamable(file.to_owned());
        };
        let Some(line) = number(self.line) else {
            return Named::Nothing;
        };
        Named::Selections(vec![Selection {
            label: format!("{file}:{line}"),
            choice: Choice::Line {
                file: file.into(),
                line,
                text: None,
                column: number(self.column),
            },
        }])
    }
}

/// The path that the rest of a URL after `file://` names: without its query and
/// fragment, and with each `%XX` as the byte that it stands for.
fn path_of_url(url: &[u8]) -> Vec<u8> {
    let end = url.iter().position(|byte| matches!(byte, b'?' | b'#'));
    let mut rest = &url[..end.unwrap_or(url.len())];
    let mut path = Vec::with_capacity(rest.len());
    while let Some((&byte, after)) = rest.split_first() {
        let digits = after.get(..2).filter(|_| byte == b'%');
        let digits = digits.filter(|digits| digits.iter().all(u8::is_ascii_hexdigit));
        let escaped = digits.and_then(|digits| str::from_utf8(digits).ok());
        match escaped.and_then(|digits| u8::from_str_radix(digits, 16).ok()) {
            Some(escaped) => {
                path.push(escaped);
                rest = &after[2..];
            }
            None => {
                path.push(byte);
                rest = after;
            }
        }
    }
    path
}

/// The number that `digits` spell, if a line or a column can have it.
fn number(digits: &[u8]) -> Option<usize> {
    selector::number(str::from_utf8(digits).ok()?)
}

/// A row that this tool prints, which begins `FILE:LINE:COLUMN WORD` and
/// carries no text of its line.
enum Row<'a> {
    /// Of `--outline`, of `--show -`, of `--references --summary` or of
    /// `--type --expand`: the declaration there.
    Declaration {
        column: &'a str,
        /// What a row of `--type --expand` says is there. One of `--outline`
        /// may read as such a row: it names what its position selects.
        member: Option<TypeRowLabel>,
        /// What a row of `--references --summary` calls it, and where it is
        /// declared if that is elsewhere.
        counted: Option<(&'a str, Option<&'a str>)>,
        changed: Option<&'a str>,
    },
    /// Of `--type --expand`, of what is no declaration: an expression.
    Nameless,
    /// Of `--references`, `--definition`, `--constructs` or `--check`, which asks
    /// for the code around it; so does the row of an import or export, whose position
    /// may be one of its names. The text is what is at the column.
    Occurrence(LineText),
}

/// The name of a default export, and the word that makes one.
const DEFAULT: &str = "default";

/// The row that goes on with `rest` after `FILE:LINE:`, by the words that
/// follow its column.
fn row(rest: &[u8]) -> Option<Row<'_>> {
    let (column, words) = digits(rest)?;
    let column = str::from_utf8(column).expect("digits are text");
    let words = str::from_utf8(words).ok()?.strip_prefix(' ')?;
    if let Some(changed) = super::editing::changed_row(words) {
        return Some(match changed {
            Some(label) => Row::Declaration {
                column,
                member: None,
                counted: None,
                changed: Some(label),
            },
            None => Row::Nameless,
        });
    }
    if let Some(name) = summary::name_in_row(words) {
        return Some(match name {
            // A default export without a name is no declaration that has one, so
            // the row asks for the code around the word.
            DEFAULT => {
                let column = selector::number(column)?;
                Row::Occurrence(LineText::at(column, vec![name.to_owned()]))
            }
            _ => Row::Declaration {
                column,
                member: None,
                counted: Some((name, summary::declared_in_row(words))),
                changed: None,
            },
        });
    }
    if let Some(there) = check::there(words) {
        return Some(match there {
            There::Token(name) => {
                let column = selector::number(column)?;
                Row::Occurrence(LineText::at(column, vec![name]))
            }
            There::Statement => {
                let words = ["import", "export"].map(str::to_owned);
                Row::Occurrence(LineText::new(words.into()))
            }
        });
    }
    let word = |words: &str| Value::from(words.split([' ', ',']).next().unwrap_or_default());
    let occurrence = match constructs::is_site(words) {
        true => Some(Occurrence::Named(vec![constructs::SITE.to_owned()])),
        false => occurrence(words),
    };
    if let Some(occurrence) = occurrence {
        let column = selector::number(column)?;
        return Some(Row::Occurrence(match occurrence {
            Occurrence::Named(names) => LineText::at(column, names),
            Occurrence::Declared(name) => LineText::declared(column, name),
        }));
    }
    let member = TypeRowLabel::read(words);
    let is_declared = match (&member, Kind::deserialize(&word(words))) {
        (Some(member), _) => member.is_declared(),
        (None, Ok(_)) => true,
        (None, Err(_)) if words.starts_with(EditNotice::NO_DECLARATION) => true,
        (None, Err(_)) => return None,
    };
    Some(match is_declared {
        true => Row::Declaration {
            column,
            member,
            counted: None,
            changed: None,
        },
        false => Row::Nameless,
    })
}

/// What the row of an occurrence says is at its position.
enum Occurrence {
    /// One of these.
    Named(Vec<String>),
    /// What `LineText::declared` reads.
    Declared(String),
}

/// The row that goes on with `words` after its position: `ROLES NAME` and
/// `ROLES (HERE) NAME` of `references::row_text`, whose names are whole, and
/// `import NAME, NAME from "m"`, `export NAME` and `export export = VALUE` of an
/// outline, which has a list. A row of a search for a name may begin as one of
/// the last does, and so may the first line about the type of an import, so
/// those have every reading.
fn occurrence(words: &str) -> Option<Occurrence> {
    let mut roles = Vec::new();
    let mut rest = words;
    let mut is_last = false;
    while !is_last {
        // An editor may have dropped the space before an empty name.
        let (role, after) = rest.split_once(' ').unwrap_or((rest, ""));
        is_last = !role.ends_with(',');
        roles.push(Role::deserialize(&Value::from(role.trim_end_matches(','))).ok()?);
        rest = after;
    }
    if roles.contains(&Role::Declaration) {
        return Some(Occurrence::Declared(rest.to_owned()));
    }
    let here = || Some(rest.strip_prefix('(')?.split_once(") ")?.0);
    let mut names = vec![rest];
    if let Some(here) = here() {
        names.push(here);
    } else if matches!(roles[..], [Role::Import | Role::Export]) {
        let listed = rest.split_once(" from ").map_or(rest, |(names, _)| names);
        names.extend(listed.split([' ', ',']).filter(|name| !name.is_empty()));
    }
    let mut names: Vec<_> = names.into_iter().map(str::to_owned).collect();
    let of_type = TypeRowLabel::read(words);
    names.extend(of_type.and_then(|label| Some(label.other_name()?.to_owned())));
    Some(Occurrence::Named(names))
}

/// Whether `line` is a row, of a file that navigation reads.
fn is_row(line: &[u8]) -> bool {
    match place(line, &HashSet::new()) {
        Some(Place::Hit { file, rest, .. }) => navigable(file) && row(rest).is_some(),
        Some(Place::Message { .. } | Place::Context) | None => false,
    }
}

/// Whether `line` heads the reason why one of several selections failed.
fn is_failed(line: &[u8]) -> bool {
    str::from_utf8(line).is_ok_and(delivery::is_failed)
}

/// Whether `line` belongs to an answer of this tool without being a row: one
/// that `delivery::several` writes around the answers to several selections,
/// or one that `references`, `constructs`, `call_paths`, `gaps` or `navigation`
/// writes about its rows, or for want of them,
/// - `CONFIG: …`, the header, a failure or a notice; a configuration is JSON;
/// - `SELECTOR: N …, the first M shown; …`, the notice of one of several;
/// - `gap: … (PLACES)`, what could not be searched;
/// - `group N: …`, the heading of a symbol;
/// - `target TYPE, declared at FILE:LINE:COLUMN`;
/// - `NAME at FILE:LINE:COLUMN  … under modeled dispatch`, the target of paths;
/// - `… N more …; see all with: …`, the end of a list that was cut;
/// - `FILE:LINE:COLUMN: …`, what `--definition` does not follow there;
/// - `FILE:LINE: no declaration covers this line; …`;
/// - `FILE: no row contains …; N rows searched`, and `FILE: no rows; …`;
/// - `read one with: …` and `… find its declaration with: …`, of `--show`;
/// - `FILE: …`, that the project does not search it or that it cannot be read;
/// - `DIR: --no-tests left out …`, of `--outline`;
/// - `- KIND NAME: TYPE`, a member of a type that no searched file declares;
/// - `SELECTOR  not found: …`, a row of `--summary` that counts nothing;
/// - `- NAME  N uses: …`, one of a symbol that no searched file names.
///
/// What such a line goes on with stands indented below it (`named`).
///
/// Each form is whole, since the name of a file may begin with its words.
fn is_about_an_answer<'a>(line: &'a [u8]) -> bool {
    let Ok(line) = str::from_utf8(line) else {
        return false;
    };
    let of_project = || {
        let (config, _) = line.split_once(": ")?;
        Some(config.ends_with(".json") && place(config.as_bytes(), &HashSet::new()).is_none())
    };
    let after_place = |line: &'a str| match place(line.as_bytes(), &HashSet::new())? {
        Place::Hit { rest, .. } => str::from_utf8(digits(rest)?.1).ok(),
        Place::Message { .. } | Place::Context => None,
    };
    // Whether a message can be about what stands before it. A hit has its text
    // there, which may quote a message.
    let is_file = |name: &str| place(format!("{name}:").as_bytes(), &HashSet::new()).is_none();
    let is_selector = |name: &str| match place(format!("{name}:").as_bytes(), &HashSet::new()) {
        Some(Place::Hit { rest, .. }) => {
            rest.is_empty() || after_column(rest).is_some_and(<[u8]>::is_empty)
        }
        Some(Place::Message { .. } | Place::Context) => false,
        None => true,
    };
    let target = || {
        let (name, place) = match call_paths::target(line) {
            Some((name, place)) => (Some(name), place),
            None => (None, constructs::declared_target(line)?),
        };
        Some(name.is_none_or(is_selector) && after_place(place)?.is_empty())
    };
    let of_file = || {
        let named = Missed::noticed(line).or_else(|| delivery::not_searched(line));
        let absent = || {
            let mut ends = line.match_indices(": ");
            let (end, _) = ends.find(|(end, _)| is_absent_at_commit(&line[end + 2..]))?;
            Some(&line[..end])
        };
        Some(is_file(
            named.or_else(|| delivery::unread(line)).or_else(absent)?,
        ))
    };
    let notice = || Cap::noticed(line).map(is_selector);
    let left_out = || LeftOut::noticed(line).map(is_file);
    let not_there = || {
        let Place::Hit { rest, .. } = place(line.as_bytes(), &HashSet::new())? else {
            return None;
        };
        let rest = str::from_utf8(rest).ok()?;
        Some(
            match after_place(line).and_then(|rest| rest.strip_prefix(": ")) {
                Some(message) => references::is_not_followed(message),
                None => navigation::is_not_covered(rest.strip_prefix(' ')?),
            },
        )
    };
    let group = || {
        let (_, name) = digits(line.strip_prefix("group ")?.as_bytes())?;
        Some(name.starts_with(b": "))
    };
    delivery::is_around_several(line)
        || selections::is_unreached(line)
        || summary::is_failed(line)
        || summary::is_without_place(line)
        || gaps::is_line(line)
        || Cap::ended(line)
        || navigation::is_command(line)
        || member_table::is_without_place(line)
        || [
            of_project(),
            of_file(),
            notice(),
            left_out(),
            not_there(),
            group(),
            target(),
        ]
        .contains(&Some(true))
}

/// The text that follows `FILE:LINE:`: all of it, or what follows a column.
fn text_of(rest: &[u8]) -> LineText {
    let text = LineText::new(readings(rest));
    let column = digits(rest).and_then(|(column, _)| number(column));
    match (column, after_column(rest)) {
        (Some(column), Some(after)) => text.or_after_column(column, readings(after)),
        (Some(_) | None, _) => text,
    }
}

/// What `text` may be, also without ripgrep's mark of an omission.
fn readings(text: &[u8]) -> Vec<String> {
    let text = match str::from_utf8(text) {
        Ok(text) => text,
        // It ends inside a character.
        Err(error) if error.error_len().is_none() => {
            str::from_utf8(&text[..error.valid_up_to()]).expect("text up to there")
        }
        // No source that navigation reads holds it.
        Err(_) => return Vec::new(),
    };
    let mut readings = vec![text.to_owned()];
    readings.extend(before_omission(text).map(str::to_owned));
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
            // The rows of a type's members, whose position is a declaration's.
            ("a.ts:3:4 property x?: string", Some("a.ts:3:4")),
            ("a.ts:3:4 getter private x: string", Some("a.ts:3:4")),
            ("a.ts:3:4 call <T>(x: T): T", Some("a.ts:3:4")),
            ("a.ts:3:4 construct (x: T): T", Some("a.ts:3:4")),
            ("a.ts:3:4 index readonly [x: string]: T", Some("a.ts:3:4")),
            ("a.ts:3:4 alternative Base", Some("a.ts:3:4")),
            ("a.ts:3:4 expression x: string", None),
            ("- property x: string", None),
            ("- call (x: b.ts): string", None),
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
            ("a.ts:3:4 setter x: string", Some("a.ts:3:4")),
            ("a.ts:3:4 parameter x: string", Some("a.ts:3:4")),
            ("a.ts:3:4 expression x: string", None),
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
