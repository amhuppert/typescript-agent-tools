//! The operand grammar: how the command line spells what a request selects.
//!
//! | Operand | Selects |
//! | --- | --- |
//! | `FILE:NAME` | the declaration of that name in FILE |
//! | `FILE:LINE:COLUMN` | the declaration named or anchored there |
//! | `FILE:LINE` | the declaration, test or hook around that line |
//! | `FILE:ITEM,ITEM` | each of several names, lines or positions in FILE |
//! | `FILE` | the file's top-level declarations |
//! | `NAME` | the declaration of that name in any of a project's files |
//!
//! This module is the one owner of that grammar, of the location `--at` and
//! a batch's `at` give, and of whether an operand is a file; the lines that
//! a search prints, one of which may be pasted as an operand, have their own
//! (`super::search_line`). It reads
//! spellings only: `super::request` words what it refuses and decides which
//! forms an operation takes, and the library finds what each selects.

use super::registry::FlagId;
use std::path::{MAIN_SEPARATOR, PathBuf};
use typescript_parser::identifier_character;
use typescript_parser::navigation::is_input_name;
use typescript_parser::selections::{Choice, Site};
use typescript_parser::source::SourcePosition;

/// One selection an operand asks for, and its own spelling, which labels
/// its answer: an operand that lists several items asks for as many.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Selection {
    pub(crate) label: String,
    pub(crate) choice: Choice,
}

/// Why an operand selects nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    Empty,
    /// `-`, which stands for stdin.
    Stdin,
    /// What follows `FILE:` is no list of names, lines and positions.
    Items {
        file: String,
    },
    /// Items without the file they are in.
    NoFile,
}

/// What an operand names, as spelled.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Operand<'a> {
    File(&'a str),
    Items { file: &'a str, items: Vec<Item<'a>> },
    Name(&'a str),
}

/// One item after `FILE:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item<'a> {
    Name(&'a str),
    Line(usize),
    At(SourcePosition),
}

/// The selections `operand` asks for, in the order it lists them.
pub(crate) fn selections(operand: &str) -> Result<Vec<Selection>, Refused> {
    Ok(match read(operand)? {
        Operand::File(file) => vec![Selection {
            label: operand.to_owned(),
            choice: Choice::File(file.into()),
        }],
        Operand::Name(name) => vec![Selection {
            label: operand.to_owned(),
            choice: Choice::Site(Site::Name {
                name: name.to_owned(),
                file: None,
            }),
        }],
        Operand::Items { file, items } => in_file(file, items, &operand[file.len() + 1..]),
    })
}

/// The selections of `FILE:LIST`, whose FILE is known, or `None` when `list`
/// is no list of items.
pub(crate) fn listed(file: &str, list: &str) -> Option<Vec<Selection>> {
    Some(in_file(file, items(list)?, list))
}

/// `items` of `file`, which `list` spells, as selections.
fn in_file(file: &str, items: Vec<Item>, list: &str) -> Vec<Selection> {
    items
        .into_iter()
        .zip(list.split(','))
        .map(|(item, spelled)| Selection {
            label: format!("{file}:{spelled}"),
            choice: match item {
                Item::Name(name) => Choice::Site(Site::Name {
                    name: name.to_owned(),
                    file: Some(file.into()),
                }),
                Item::Line(line) => Choice::Line {
                    file: file.into(),
                    line,
                    text: None,
                    column: None,
                },
                Item::At(position) => Choice::Site(Site::At {
                    file: file.into(),
                    position,
                }),
            },
        })
        .collect()
}

/// The file of an operand that selects in it, `FILE:ITEM`, for an operation
/// or a flag that takes a FILE alone.
pub(crate) fn selects_in(operand: &str) -> Option<&str> {
    match read(operand) {
        Ok(Operand::Items { file, .. }) => Some(file),
        Ok(Operand::File(_) | Operand::Name(_)) => None,
        // No selector: the operation reads or refuses it as the FILE it
        // stands for.
        Err(Refused::Empty | Refused::Stdin | Refused::Items { .. } | Refused::NoFile) => None,
    }
}

/// The arguments that select `name` in `file`, whatever that is: `FILE:NAME`,
/// or `--name NAME FILE` for a key that no operand can hold, such as one with a
/// `:` or a space. The one owner of what a command or an answer selects a
/// declaration by where only its name does.
pub(crate) fn naming(file: &str, name: &str) -> Vec<String> {
    match named(file, name) {
        Some(operand) => vec![operand],
        None => vec![FlagId::Name.to_string(), name.to_owned(), file.to_owned()],
    }
}

/// `FILE:NAME`, when it reads back as that name in that file.
pub(crate) fn named(file: &str, name: &str) -> Option<String> {
    let operand = format!("{file}:{name}");
    let reads_back = match read(&operand) {
        Ok(Operand::Items { file: read, items }) => read == file && items == [Item::Name(name)],
        Ok(Operand::File(_) | Operand::Name(_)) | Err(_) => false,
    };
    reads_back.then_some(operand)
}

/// The operand that selects `site`, unless none can hold its name.
pub(crate) fn operand(site: &Site) -> Option<String> {
    match site {
        Site::At { file, position } => Some(at(&file.to_string_lossy(), *position)),
        Site::Name {
            name,
            file: Some(file),
        } => named(&file.to_string_lossy(), name),
        Site::Name { name, file: None } => {
            matches!(read(name), Ok(Operand::Name(read)) if read == name).then(|| name.clone())
        }
    }
}

/// What a message calls the selection of `site`: the operand that selects it,
/// but for a name that none can hold.
pub(crate) fn selecting(site: &Site) -> String {
    match site {
        Site::At { file, position } => at(&file.to_string_lossy(), *position),
        Site::Name { name, file } => match file {
            Some(file) => format!("{}:{name}", file.display()),
            None => name.clone(),
        },
    }
}

/// `FILE:LINE:COLUMN`, which reads back whatever a file that navigation
/// reads is named: what follows an earlier `:` of it ends in its extension
/// before the position, and so is no item.
pub(crate) fn at(file: &str, position: SourcePosition) -> String {
    format!("{file}:{}:{}", position.line, position.column)
}

/// FILE ends at the first `:` after a name navigation reads whose remainder
/// is a list of items, so that FILE may contain `:`, as `C:\x.ts` does. An
/// operand without such a `:` is a file when it ends in an extension
/// navigation reads or has a path separator, and otherwise a name.
fn read(operand: &str) -> Result<Operand<'_>, Refused> {
    if operand.is_empty() {
        return Err(Refused::Empty);
    }
    if operand == "-" {
        return Err(Refused::Stdin);
    }
    let mut unlisted = None;
    for file in files(operand.as_bytes()) {
        let (file, list) = operand.split_at(file.len());
        match items(&list[1..]) {
            Some(items) => return Ok(Operand::Items { file, items }),
            None => {
                unlisted.get_or_insert(file);
            }
        }
    }
    if is_input_name(operand) {
        return Ok(Operand::File(operand));
    }
    if let Some(file) = unlisted {
        return Err(Refused::Items {
            file: file.to_owned(),
        });
    }
    if operand.contains(['/', MAIN_SEPARATOR]) {
        return Ok(Operand::File(operand));
    }
    if operand.contains([':', ',']) || operand.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Refused::NoFile);
    }
    Ok(Operand::Name(operand))
}

/// Each start of `line` that names a file navigation reads and that a `:`
/// follows, the shortest first: where the FILE of an operand may end, and of
/// a line that a search prints, which need not be text.
pub(super) fn files(line: &[u8]) -> impl Iterator<Item = &[u8]> {
    let colons = line.iter().enumerate().filter(|(_, byte)| **byte == b':');
    colons
        .map(|(colon, _)| &line[..colon])
        .filter(|file| navigable(file))
}

/// Whether navigation reads a file of this name, whose extension decides it
/// even where the rest is no text.
pub(super) fn navigable(file: &[u8]) -> bool {
    is_input_name(&String::from_utf8_lossy(
        &file[file.len().saturating_sub(8)..],
    ))
}

/// Whether `text` is what follows `FILE:` in an operand.
pub(super) fn is_list(text: &str) -> bool {
    items(text).is_some()
}

/// The items `list` spells, separated by `,`, or `None` when it is not a
/// list of them.
fn items(list: &str) -> Option<Vec<Item<'_>>> {
    list.split(',').map(item).collect()
}

/// `LINE`, `LINE:COLUMN`, or a name.
fn item(text: &str) -> Option<Item<'_>> {
    if let Some((line, column)) = text.split_once(':') {
        return Some(Item::At(SourcePosition {
            line: number(line)?,
            column: number(column)?,
        }));
    }
    if text.starts_with(|c: char| c.is_ascii_digit()) {
        return number(text).map(Item::Line);
    }
    text.split('.')
        .enumerate()
        .all(|(index, segment)| is_segment(segment, index == 0))
        .then_some(Item::Name(text))
}

/// Whether `segment` may stand between the `.` of a name after `FILE:`: an
/// identifier or private name, in which `-` may also stand, as in a quoted
/// key, or, after the first, an index. A name of other characters is
/// selected with `--name`, or by its line or position.
pub(crate) fn is_segment(segment: &str, first: bool) -> bool {
    if !first && !segment.is_empty() && segment.bytes().all(|byte| byte.is_ascii_digit()) {
        return true;
    }
    let mut name = segment.strip_prefix('#').unwrap_or(segment).chars();
    name.next().is_some_and(|c| identifier_character(c, true))
        && name.all(|c| c == '-' || identifier_character(c, false))
}

/// A one-based line or column. Text that is no positive number is none,
/// which each caller answers for its own spelling.
pub(super) fn number(text: &str) -> Option<usize> {
    text.parse().ok().filter(|&number| number > 0)
}

/// Why an `at` and a file name no location (`locate`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unlocated {
    /// `at` is neither `LINE:COLUMN` nor `FILE:LINE:COLUMN`.
    Malformed,
    /// `at` is `FILE:LINE:COLUMN`, and a file is given beside it.
    FileTwice,
    /// `at` is `LINE:COLUMN`, and no file is given.
    NoFile,
}

/// The file and position `at` and `file` name together: `LINE:COLUMN` with
/// `file`, or `FILE:LINE:COLUMN`, the form results print, without one, read
/// from the right so that FILE may contain `:`, as a Windows path does. LINE
/// is one-based and COLUMN a one-based count of UTF-16 units. For `--at`
/// with the FILE operand and for a batch selection's `at` with its `file`;
/// each words its refusals for its own spelling. FILE may have any name
/// here, as nothing else can stand before a position.
pub(crate) fn locate(
    at: &str,
    file: Option<PathBuf>,
) -> Result<(PathBuf, SourcePosition), Unlocated> {
    let mut parts = at.rsplitn(3, ':');
    let column = parts.next().and_then(number).ok_or(Unlocated::Malformed)?;
    let line = parts.next().and_then(number).ok_or(Unlocated::Malformed)?;
    let position = SourcePosition { line, column };
    match (parts.next(), file) {
        (Some(""), _) => Err(Unlocated::Malformed),
        (Some(_), Some(_)) => Err(Unlocated::FileTwice),
        (Some(named), None) => Ok((PathBuf::from(named), position)),
        (None, Some(file)) => Ok((file, position)),
        (None, None) => Err(Unlocated::NoFile),
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Refused, Selection, Site, named, selections, selects_in};
    use typescript_parser::source::SourcePosition;

    fn name(label: &str, file: Option<&str>, name: &str) -> Selection {
        Selection {
            label: label.into(),
            choice: Choice::Site(Site::Name {
                name: name.into(),
                file: file.map(Into::into),
            }),
        }
    }

    fn at(label: &str, file: &str, line: usize, column: usize) -> Selection {
        Selection {
            label: label.into(),
            choice: Choice::Site(Site::At {
                file: file.into(),
                position: SourcePosition { line, column },
            }),
        }
    }

    fn line(label: &str, file: &str, line: usize) -> Selection {
        Selection {
            label: label.into(),
            choice: Choice::Line {
                file: file.into(),
                line,
                text: None,
                column: None,
            },
        }
    }

    fn file(name: &str) -> Selection {
        Selection {
            label: name.into(),
            choice: Choice::File(name.into()),
        }
    }

    #[test]
    fn an_operand_reads_as_its_selections() {
        for (operand, expected) in [
            ("a.ts:x", vec![name("a.ts:x", Some("a.ts"), "x")]),
            (
                "a.ts:x,12,3:4,Store.read",
                vec![
                    name("a.ts:x", Some("a.ts"), "x"),
                    line("a.ts:12", "a.ts", 12),
                    at("a.ts:3:4", "a.ts", 3, 4),
                    name("a.ts:Store.read", Some("a.ts"), "Store.read"),
                ],
            ),
            // Every name an identifier, a private name or a hyphenated key
            // spells; an index only after the first segment.
            ("a.ts:$_1", vec![name("a.ts:$_1", Some("a.ts"), "$_1")]),
            ("a.ts:été", vec![name("a.ts:été", Some("a.ts"), "été")]),
            ("a.ts:A.#x", vec![name("a.ts:A.#x", Some("a.ts"), "A.#x")]),
            (
                "a.ts:s.display-name.0",
                vec![name(
                    "a.ts:s.display-name.0",
                    Some("a.ts"),
                    "s.display-name.0",
                )],
            ),
            // FILE ends at the first `:` whose remainder is a list.
            ("a:b.ts:x", vec![name("a:b.ts:x", Some("a:b.ts"), "x")]),
            ("C:\\x.ts:1", vec![line("C:\\x.ts:1", "C:\\x.ts", 1)]),
            (
                "a.ts:b c.ts:1:2",
                vec![at("a.ts:b c.ts:1:2", "a.ts:b c.ts", 1, 2)],
            ),
            ("a.ts:b.ts", vec![name("a.ts:b.ts", Some("a.ts"), "b.ts")]),
            // Files, by extension or separator, and names.
            ("a.ts", vec![file("a.ts")]),
            ("a:b.ts", vec![file("a:b.ts")]),
            ("a.ts:1/b.ts", vec![file("a.ts:1/b.ts")]),
            ("src/a", vec![file("src/a")]),
            ("./a.json", vec![file("./a.json")]),
            ("x", vec![name("x", None, "x")]),
            ("Store.read", vec![name("Store.read", None, "Store.read")]),
            ("a.json", vec![name("a.json", None, "a.json")]),
        ] {
            assert_eq!(selections(operand), Ok(expected), "{operand}");
        }
        for extension in ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs", "d.ts"] {
            let named = format!("a.{extension}");
            assert_eq!(selections(&named), Ok(vec![file(&named)]));
            let operand = format!("{named}:x");
            assert_eq!(
                selections(&operand),
                Ok(vec![name(&operand, Some(&named), "x")])
            );
        }
    }

    #[test]
    fn an_operand_that_is_no_selector_says_why() {
        for operand in [
            "a.ts:",
            "a.ts:,x",
            "a.ts:x,",
            "a.ts:x,,y",
            "a.ts:0",
            "a.ts:1:0",
            "a.ts:0:1",
            "a.ts:1:2:3",
            "a.ts:1-2",
            "a.ts:1x",
            "a.ts:x y",
            "a.ts:x y,z",
            "a.ts:.x",
            "a.ts:x.",
            "a.ts:x..y",
            "a.ts:#",
            "a.ts:-x",
            "a.ts:{x",
            "a.ts:99999999999999999999999",
        ] {
            assert_eq!(
                selections(operand),
                Err(Refused::Items {
                    file: "a.ts".into()
                }),
                "{operand}"
            );
        }
        for operand in ["12", "12:3", "x,y", "a.json:x", ":"] {
            assert_eq!(selections(operand), Err(Refused::NoFile), "{operand}");
        }
        assert_eq!(selections(""), Err(Refused::Empty));
        assert_eq!(selections("-"), Err(Refused::Stdin));
    }

    #[test]
    fn a_printed_name_reads_back_or_is_not_printed() {
        assert_eq!(named("src/a.ts", "S.r"), Some("src/a.ts:S.r".into()));
        assert_eq!(named("a:b.ts", "x"), Some("a:b.ts:x".into()));
        for (file, name) in [
            ("a.ts", "a b"),
            ("a.ts", "1"),
            ("a.ts", "x,y"),
            ("a.json", "x"),
            // Read as the name `b.ts` in `a.ts`, and no list.
            ("a.ts:b.ts", "x,"),
        ] {
            assert_eq!(named(file, name), None, "{file} {name}");
        }
    }

    #[test]
    fn only_a_file_with_items_selects_in_it() {
        assert_eq!(selects_in("a.ts:x"), Some("a.ts"));
        assert_eq!(selects_in("a.ts:1:2"), Some("a.ts"));
        for operand in ["a.ts", "a.ts:", "x", "-", "", "src/a", "12:3"] {
            assert_eq!(selects_in(operand), None, "{operand}");
        }
    }
}
