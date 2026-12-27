//! The rows of an outline: one line for each declaration, complete in
//! itself, `[FILE:]LINE:COLUMN KIND SIGNATURE`, so that a filter, a sort or
//! a cut between commands leaves every line it keeps readable
//! (`docs/agent-reading-design.md`, "Output that survives a pipe").
//!
//! A row is laid out whole first, as `--all` prints it. `--match` reads that
//! text, and only then do the limits on literals and names withhold parts of
//! it, never one that matched.

use super::super::command_line;
use super::super::delivery::{Cap, Display, Text};
use super::super::paths;
use super::super::registry::{ENTRIES, FlagId, LITERAL_CHARS};
use super::super::revisions;
use super::super::selector;
use super::{Depth, inline_json, shown, split_literal};
use serde::Serialize;
use std::fmt::Write as _;
use std::ops::Range;
use typescript_parser::navigation::{
    Declaration, Kind, Needle, Outline, Revision, SourceRange, push_on_one_line,
};

/// What an outline's rows show, besides the limits of its display.
#[derive(Clone, Default)]
pub(crate) struct Layout {
    pub(crate) depth: Depth,
    /// Only the rows it matches.
    pub(crate) needle: Option<Needle>,
    /// Every name of an import declaration, not the first `IMPORT_NAMES`.
    pub(crate) every_name: bool,
    /// Each row begins with its file.
    pub(crate) with_file: bool,
    /// Rows of JSON, one for each name of an import, which no limit
    /// shortens.
    pub(crate) jsonl: bool,
}

/// The most names of an import declaration that its row lists; a long one
/// would otherwise fill the row with names an agent rarely needs.
const IMPORT_NAMES: usize = 8;

/// The rows that a request asks for of one operand, a file or the files of a
/// directory, which share its limit, and what they leave out.
pub(crate) struct Rows<'a> {
    /// The operand, as its notice names it.
    name: String,
    display: &'a Display,
    lines: Vec<String>,
    /// Rows shown, those that were taken among them.
    returned: usize,
    /// Rows of the levels shown, and those of them that match.
    searched: usize,
    matching: usize,
    /// Rows of the levels that the depth hides.
    hidden: usize,
    /// Rows shown of which a limit withholds a part, and whether it is a
    /// part of a literal of one, or names of one.
    shortened: usize,
    literals: bool,
    names: bool,
}

/// What is searched of a request and has no row that `--match` asks for, which
/// one line says.
#[derive(Default)]
pub(crate) struct Missed {
    count: usize,
    /// The first of them.
    name: String,
    searched: usize,
    hidden: usize,
}

impl Missed {
    /// Count a file, or an operand, whose `rows` missed (`Rows::missed`).
    pub(crate) fn add(&mut self, rows: &Rows) {
        if self.count == 0 {
            self.name.clone_from(&rows.name);
        }
        self.count += 1;
        self.searched += rows.searched;
        self.hidden += rows.hidden;
    }

    /// The line, unless nothing missed: one is named, and more are counted
    /// among the `files` that a search names. `layout` is that of their rows.
    pub(crate) fn notice(&self, layout: &Layout, files: usize) -> Option<String> {
        let literals = layout.needle.as_ref()?.literals().iter();
        let literals = literals.map(inline_json).collect::<Vec<_>>().join(" or ");
        let mut text = match self.count {
            0 => return None,
            1 => format!("{}{NO_ROW}{literals}", self.name),
            count => format!("-{NO_ROW}{literals} in {count} of {files} files"),
        };
        let _ = write!(text, "; {}{SEARCHED}", rows(self.searched));
        if let (1.., Depth::Levels(levels)) = (self.hidden, layout.depth) {
            let _ = write!(
                text,
                ", not the {} that {} {levels} hides",
                self.hidden,
                FlagId::Depth
            );
        }
        Some(text)
    }

    /// The file of which `line` is such a line, or says that it has no rows at
    /// all; `None` for another line.
    pub(crate) fn noticed(line: &str) -> Option<&str> {
        if let Some(file) = line.strip_suffix(NO_ROWS) {
            return Some(file);
        }
        let (file, said) = line.split_once(NO_ROW)?;
        let (literals, end) = said.rsplit_once("; ")?;
        let (searched, hidden) = end.split_once(SEARCHED)?;
        let (count, _) = searched.split_once(' ')?;
        let is_count = searched == rows(count.parse().ok()?);
        let is_end = hidden.is_empty() || hidden.starts_with(", not the ");
        (literals.starts_with('"') && is_count && is_end).then_some(file)
    }
}

/// What stands between the name of what missed and the texts that it lacks, and
/// after the count of its rows.
const NO_ROW: &str = ": no row contains ";
const SEARCHED: &str = " searched";

/// What follows the name of a file without declarations.
const NO_ROWS: &str = ": no rows; export * and imports for side effects have none";

impl<'a> Rows<'a> {
    pub(crate) fn new(name: String, display: &'a Display) -> Self {
        Rows {
            name,
            display,
            lines: Vec::new(),
            returned: 0,
            searched: 0,
            matching: 0,
            hidden: 0,
            shortened: 0,
            literals: false,
            names: false,
        }
    }

    /// Lay out the rows of `outline`, whose file is the operand `file`, as far as
    /// the limit reaches, and count the others.
    pub(crate) fn add(&mut self, outline: &Outline, file: &str) {
        let layout = &self.display.layout;
        let limit = self.display.cap(&ENTRIES);
        let literals = self.display.cap(&LITERAL_CHARS);
        let within = |row: usize| limit.shown(row) == row;
        let (sites, hidden) = sites(&outline.entries, layout);
        self.hidden += hidden;
        self.searched += sites.iter().map(|site| site.rows).sum::<usize>();
        let mut around: Vec<Name> = Vec::new();
        for site in &sites {
            if layout.needle.is_none() && !within(self.matching + 1) {
                // Every row matches, so the others are only counted.
                self.matching = self.searched;
                break;
            }
            let depth = outline.entries[site.entries.start].depth;
            while around
                .last()
                .is_some_and(|name| outline.entries[name.index].depth >= depth)
            {
                around.pop();
            }
            let name = Name::new(outline, site.entries.start, around.last());
            let row = |raw| Row::new(outline, site, &name, around.last(), layout, literals, raw);
            let text = row(false);
            if layout.needle.as_ref().is_none_or(|n| n.matches(&text.text)) {
                let first = self.matching + 1;
                self.matching += site.rows;
                if layout.jsonl {
                    let row = if text.escaped { row(true) } else { text };
                    let entries = site.entries.clone().zip(first..);
                    for (index, _) in entries.take_while(|&(_, row)| within(row)) {
                        self.lines
                            .push(json(outline, file, index, &row, around.last()));
                        self.returned += 1;
                    }
                } else if within(first) {
                    self.show(&text, file);
                }
            }
            around.push(name);
        }
    }

    fn show(&mut self, row: &Row, file: &str) {
        let layout = &self.display.layout;
        let gaps = row.gaps(layout.needle.as_ref());
        self.shortened += usize::from(!gaps.is_empty());
        for gap in &gaps {
            match gap.names {
                0 => self.literals = true,
                _ => self.names = true,
            }
        }
        let mut line = String::new();
        if layout.with_file {
            let _ = write!(line, "{}:", paths::named(file));
        }
        row.print(&gaps, &mut line);
        self.lines.push(line);
        self.returned += 1;
    }

    /// Whether `--match` was asked for, and no row has its text.
    pub(crate) fn missed(&self) -> bool {
        self.display.layout.needle.is_some() && self.matching == 0
    }

    /// The rows laid out since they were last taken.
    pub(crate) fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }

    /// The rows, and apart from them what they leave out.
    pub(super) fn text(mut self) -> Text {
        Text {
            notice: self.notice().unwrap_or_default(),
            body: self.take().join("\n"),
        }
    }

    /// What the rows do not say themselves: that some are cut or shortened,
    /// with the command that prints them whole, or that there are none.
    pub(crate) fn notice(&self) -> Option<String> {
        let (name, returned) = (&self.name, self.returned);
        let layout = &self.display.layout;
        if self.missed() {
            let mut missed = Missed::default();
            missed.add(self);
            return missed.notice(layout, 1);
        }
        if self.searched == 0 {
            return Some(format!("{name}{NO_ROWS}"));
        }
        let cut = returned < self.matching;
        // A row of text says itself how many are hidden in it, and one of
        // JSON cannot. Levels that the request names are no surprise.
        let inside = match layout.depth {
            Depth::Levels(levels) if layout.jsonl && !self.display.gives_depth() => {
                (self.hidden > 0).then_some(levels)
            }
            Depth::Levels(_) | Depth::All => None,
        };
        if !cut && self.shortened == 0 && inside.is_none() {
            return None;
        }
        self.display.mark_cut();
        let mut expand = Vec::new();
        // All levels may be more rows than the limit lets through, though
        // those of this answer are not.
        let every = self.matching + self.hidden;
        if cut || inside.is_some() && self.display.cap(&ENTRIES).shown(every) < every {
            expand.push(FlagId::Limit);
        }
        if self.literals {
            expand.push(FlagId::LiteralLimit);
        }
        if self.names {
            expand.push(FlagId::All);
        }
        if inside.is_some() {
            expand.push(FlagId::Depth);
        }
        let command = command_line::render(&self.display.reveal(&expand));
        if let Some(levels) = inside {
            let shown = match cut {
                true => format!("{}, the first {returned} shown", rows(self.matching)),
                false => rows(self.matching),
            };
            return Some(format!(
                "{name}: {shown}, not the {} that {} {levels} hides; see all with: {command}",
                self.hidden,
                FlagId::Depth
            ));
        }
        Some(match (cut, self.shortened) {
            (true, shortened) => {
                let matching = match layout.needle {
                    Some(_) => " match",
                    None => "",
                };
                let some = match shortened {
                    0 => String::new(),
                    count => format!(", {count} of them shortened"),
                };
                format!(
                    "{name}: {}{matching}, the first {returned} shown{some}; see all with: {command}",
                    rows(self.matching)
                )
            }
            (false, 1) => format!("{name}: 1 row shortened; see it whole with: {command}"),
            (false, count) => {
                format!("{name}: {count} rows shortened; see them whole with: {command}")
            }
        })
    }
}

/// One row of `--jsonl`: every field, whether it applies or not, so that a
/// filter can read any of them from any row.
#[derive(Serialize)]
struct JsonRow<'a> {
    file: &'a str,
    /// The commit that the file is read at, whole; none for the disk.
    rev: Option<&'a str>,
    /// The position that finds the declaration in every operation.
    line: usize,
    column: usize,
    /// The last line of the declaration, which for a name of an import or an
    /// export list is the whole list's.
    end: usize,
    kind: Kind,
    /// Its qualified name, as its text row writes it, for reading.
    name: Option<String>,
    exported: bool,
    /// What its text row prints after the kind, or none for a name alone.
    signature: Option<&'a str>,
    module: Option<&'a str>,
    /// The operand that selects it and nothing else, in every operation that
    /// takes one.
    selector: String,
}

/// The JSON row of the entry `index`, which `row` is the text row of, alone
/// or with the other names of its import.
fn json(outline: &Outline, file: &str, index: usize, row: &Row, parent: Option<&Name>) -> String {
    let row = json_row(outline, file, index, row, parent);
    serde_json::to_string(&row).expect("strings and numbers serialize")
}

fn json_row<'a>(
    outline: &'a Outline,
    file: &'a str,
    index: usize,
    row: &'a Row,
    parent: Option<&Name>,
) -> JsonRow<'a> {
    let entry = &outline.entries[index];
    let position = outline.position(index);
    let unique = outline.unique_name(index);
    JsonRow {
        file,
        rev: revisions::current().map(Revision::commit),
        line: position.line,
        column: position.column,
        end: entry.range.end.line,
        kind: entry.kind,
        name: Name::new(outline, index, parent).qualified,
        exported: outline.exported(index),
        signature: row.signature.clone().map(|part| &row.text[part]),
        module: outline.module_name(index),
        selector: unique
            .and_then(|name| selector::named(file, name))
            .unwrap_or_else(|| selector::at(file, position)),
    }
}

/// The JSON row of the entry `index` alone, as `--outline --jsonl` has it.
pub(super) fn json_of(
    outline: &Outline,
    index: usize,
    file: &str,
    display: &Display,
) -> serde_json::Value {
    let around = around(outline, index);
    let row = alone(outline, index, around.last(), display, true);
    let row = json_row(outline, file, index, &row, around.last());
    serde_json::to_value(row).expect("strings and numbers serialize")
}

fn rows(count: usize) -> String {
    format!("{count} {}", if count == 1 { "row" } else { "rows" })
}

/// The row of one declaration alone, beginning with `file`: that of its
/// `entry`, the first name of an import, as the rows of every level have it,
/// or one like it for a statement without an entry. What the limits withhold
/// of it is not said: its source has it.
pub(crate) fn row_of(
    outline: &Outline,
    entry: Option<usize>,
    declaration: &Declaration,
    file: &str,
    display: &Display,
) -> String {
    let Some(index) = entry else {
        let Declaration {
            anchor,
            kind,
            label,
            range,
            ..
        } = declaration;
        let mut line = format!("{file}:{}:{} {kind} ", anchor.line, anchor.column);
        push_on_one_line(&mut line, label);
        line.push_str(&spanned(range).unwrap_or_default());
        return line;
    };
    let around = around(outline, index);
    let row = alone(outline, index, around.last(), display, false);
    let mut line = format!("{file}:");
    row.print(&row.gaps(None), &mut line);
    line
}

/// The declarations around the entry `index`, the innermost last.
fn around(outline: &Outline, index: usize) -> Vec<Name> {
    let entries = &outline.entries;
    let mut outer = Vec::new();
    let mut depth = entries[index].depth;
    for (at, entry) in entries[..index].iter().enumerate().rev() {
        if depth == 1 {
            break;
        }
        if entry.depth < depth {
            depth = entry.depth;
            outer.push(at);
        }
    }
    let mut around: Vec<Name> = Vec::with_capacity(outer.len());
    for &at in outer.iter().rev() {
        around.push(Name::new(outline, at, around.last()));
    }
    around
}

/// The row of the entry `index` inside `parent`, whatever the levels shown.
fn alone(
    outline: &Outline,
    index: usize,
    parent: Option<&Name>,
    display: &Display,
    raw: bool,
) -> Row {
    let site = Site {
        entries: index..index + names(&outline.entries, index),
        rows: 1,
        inside: 0,
    };
    let name = Name::new(outline, index, parent);
    let literals = display.cap(&LITERAL_CHARS);
    Row::new(
        outline,
        &site,
        &name,
        parent,
        &display.layout,
        literals,
        raw,
    )
}

/// How many rows `outline` has at its first level.
pub(crate) fn first_level(outline: &Outline) -> usize {
    let layout = Layout {
        depth: Depth::Levels(1),
        ..Layout::default()
    };
    sites(&outline.entries, &layout).0.len()
}

/// What one row stands for.
struct Site {
    /// Its entries: those of all names of an import declaration, which share
    /// its range, and otherwise one.
    entries: Range<usize>,
    /// How many rows it has: one, or in JSON one for each entry.
    rows: usize,
    /// How many rows inside it the depth hides. Each is counted once, in the
    /// row of the deepest level shown.
    inside: usize,
}

/// The sites of the levels that `layout` shows, in source order, and how
/// many rows it hides.
fn sites(entries: &[Declaration], layout: &Layout) -> (Vec<Site>, usize) {
    let mut sites: Vec<Site> = Vec::new();
    let mut hidden = 0;
    let mut index = 0;
    while index < entries.len() {
        let entry = &entries[index];
        let names = names(entries, index);
        let rows = if layout.jsonl { names } else { 1 };
        if shown(layout.depth, entry.depth) {
            sites.push(Site {
                entries: index..index + names,
                rows,
                inside: 0,
            });
        } else {
            // The outermost level is always shown.
            hidden += rows;
            sites.last_mut().expect("a site around it").inside += 1;
        }
        index += names;
    }
    (sites, hidden)
}

/// What a row says of a declaration of several lines.
fn spanned(range: &SourceRange) -> Option<String> {
    let lines = range.end.line - range.start.line + 1;
    (lines > 1).then(|| format!("  {lines} lines"))
}

/// How many entries from `index` on are the names of one import declaration;
/// any other entry is one.
fn names(entries: &[Declaration], index: usize) -> usize {
    let entry = &entries[index];
    match entry.kind {
        Kind::Import => entries[index..]
            .iter()
            .take_while(|next| next.kind == Kind::Import && next.range == entry.range)
            .count(),
        _ => 1,
    }
}

/// How a declaration is named in its own row and in those inside it.
struct Name {
    index: usize,
    /// Its qualified name, which its own syntax declares the last part of.
    qualified: Option<String>,
    /// What stands before a name declared in it: the names around that one
    /// which `--name` selects by, as in `Declaration::selector`.
    prefix: String,
    /// Its qualified name, or that of the nearest declaration around it that
    /// has one.
    nearest: Option<String>,
}

impl Name {
    fn new(outline: &Outline, index: usize, parent: Option<&Name>) -> Self {
        let entry = &outline.entries[index];
        let before = parent.map_or("", |parent| &parent.prefix);
        let qualified = outline.name_range(index).map(|range| {
            let written = &headline(entry)[range];
            qualify(before, segment(entry, written, before.is_empty()))
        });
        Self {
            index,
            prefix: match (&qualified, &entry.key) {
                (Some(qualified), Some(_)) => qualified.clone(),
                (_, _) => before.to_owned(),
            },
            nearest: qualified
                .clone()
                .or_else(|| parent.and_then(|parent| parent.nearest.clone())),
            qualified,
        }
    }
}

/// An entry's signature, or its label when that says more.
fn headline(entry: &Declaration) -> &str {
    entry.signature.as_deref().unwrap_or(&entry.label)
}

fn qualify(before: &str, segment: &str) -> String {
    match before {
        "" => segment.to_owned(),
        before => format!("{before}.{segment}"),
    }
}

/// The part of a qualified name that `entry` declares, `written` in its
/// signature: its key where an operand may spell it, and otherwise a form
/// that no operand has, a quoted name or a computed one in its brackets.
fn segment<'a>(entry: &'a Declaration, written: &'a str, first: bool) -> &'a str {
    match &entry.key {
        Some(key) if selector::is_segment(key, first) => key,
        None if written.starts_with('[') => written,
        Some(_) | None => &entry.label,
    }
}

/// One row as `--all` prints it, without its file, and what limits withhold
/// of it.
struct Row {
    text: String,
    /// Whether `text` keeps the control characters of the source, for a row
    /// whose writer escapes them itself, and otherwise whether it has any
    /// that were escaped.
    raw: bool,
    escaped: bool,
    /// The signature in it, or none where it has only names.
    signature: Option<Range<usize>>,
    /// The end of each literal longer than its limit.
    literals: Vec<Range<usize>>,
    /// The names of an import declaration after the first `IMPORT_NAMES`.
    names: Vec<Range<usize>>,
    /// What the depth hides, which `--all` hides none of.
    inside: String,
}

/// What a row leaves out.
struct Gap {
    range: Range<usize>,
    /// How many names it is, or none when it is a part of a literal.
    names: usize,
}

impl Row {
    fn new(
        outline: &Outline,
        site: &Site,
        name: &Name,
        parent: Option<&Name>,
        layout: &Layout,
        limit: Cap,
        raw: bool,
    ) -> Self {
        let index = site.entries.start;
        let entry = &outline.entries[index];
        let position = outline.position(index);
        let mut row = Row {
            text: format!("{}:{} {} ", position.line, position.column, entry.kind),
            raw,
            escaped: false,
            signature: None,
            literals: Vec::new(),
            names: Vec::new(),
            inside: String::new(),
        };
        let start = row.text.len();
        let headline = headline(entry);
        let literals = outline.literal_ranges(index);
        match (&entry.signature, outline.name_range(index)) {
            (Some(_), Some(range)) => {
                let before = parent.map_or("", |parent| &parent.prefix);
                row.write(headline, 0..range.start, literals, limit);
                let written = &headline[range.clone()];
                let qualified = name.qualified.as_deref().expect("a declared name");
                if written.starts_with('[') {
                    // A computed name keeps its literals, and their limit.
                    row.push(&qualify(before, ""));
                    row.write(headline, range.clone(), literals, limit);
                } else if entry.kind == Kind::Module && written.starts_with(['"', '\'']) {
                    // Without its quotes, `declare module "m"` would say it
                    // declares a namespace.
                    row.push(&qualify(before, written));
                } else {
                    row.push(qualified);
                }
                row.write(headline, range.end..headline.len(), literals, limit);
            }
            (None, Some(_)) => {
                for (position, index) in site.entries.clone().enumerate() {
                    if position > 0 {
                        row.push(", ");
                    }
                    let start = row.text.len();
                    let name = Name::new(outline, index, parent).qualified;
                    row.push(&name.expect("a declared name"));
                    if position >= IMPORT_NAMES && !layout.every_name {
                        row.names.push(start..row.text.len());
                    }
                }
            }
            (_, None) => {
                row.write(headline, 0..headline.len(), literals, limit);
                if let Some(parent) = parent {
                    row.push(" in ");
                    match &parent.nearest {
                        Some(name) => row.push(name),
                        None => {
                            let label = &outline.entries[parent.index].label;
                            let literals = match outline.entries[parent.index].signature {
                                Some(_) => &[],
                                None => outline.literal_ranges(parent.index),
                            };
                            // Its own row says that it is a callback.
                            let end = label.strip_suffix(" callback").unwrap_or(label).len();
                            row.write(label, 0..end, literals, limit);
                        }
                    }
                }
            }
        }
        if entry.signature.is_some() || name.qualified.is_none() {
            row.signature = Some(start..row.text.len());
        }
        let specifier =
            entry.signature.is_none() && matches!(entry.kind, Kind::Import | Kind::Export);
        let mut between = "  ";
        if let Some(module) = outline.module(index) {
            row.push(" from ");
            row.push(module);
        } else if let Some(lines) = spanned(&entry.range).filter(|_| !specifier) {
            // A specifier's lines are those of the whole list it is in.
            row.text.push_str(&lines);
            between = ", ";
        }
        if site.inside > 0 {
            row.inside = format!("{between}{} more inside", site.inside);
        }
        row
    }

    /// Add `text`, on one line unless the row is raw.
    fn push(&mut self, text: &str) {
        if self.raw {
            return self.text.push_str(text);
        }
        self.escaped |= push_on_one_line(&mut self.text, text);
    }

    /// Add `part` of `text`, marking what `limit` withholds of the literals
    /// in it.
    fn write(&mut self, text: &str, part: Range<usize>, literals: &[Range<usize>], limit: Cap) {
        let mut from = part.start;
        for literal in literals {
            if literal.start < from || literal.end > part.end {
                continue;
            }
            let (kept, withheld) = split_literal(&text[literal.clone()], limit);
            self.push(&text[from..literal.start]);
            self.push(kept);
            let start = self.text.len();
            self.push(withheld);
            if !withheld.is_empty() {
                self.literals.push(start..self.text.len());
            }
            from = literal.end;
        }
        self.push(&text[from..part.end]);
    }

    /// What the limits leave out of the row when `needle` selects it. Each
    /// name that it matches stays. A literal keeps the first match of each
    /// of the needle's literals that the row shows nowhere else, so that a
    /// long text with many matches stays short.
    fn gaps(&self, needle: Option<&Needle>) -> Vec<Gap> {
        let overlap = |a: &Range<usize>, b: &Range<usize>| a.start < b.end && b.start < a.end;
        let mut gaps: Vec<Gap> = Vec::new();
        let places: Vec<Range<usize>> = match needle {
            Some(needle) if !self.names.is_empty() => {
                needle.occurrences(&self.text).flatten().collect()
            }
            _ => Vec::new(),
        };
        let mut continues = false;
        for name in &self.names {
            let matched = places.iter().any(|place| overlap(place, name));
            match gaps.last_mut() {
                _ if matched => {}
                // Names without one shown between them are one gap.
                Some(gap) if continues => {
                    gap.range.end = name.end;
                    gap.names += 1;
                }
                _ => gaps.push(Gap {
                    range: name.clone(),
                    names: 1,
                }),
            }
            continues = !matched;
        }
        if self.literals.is_empty() {
            return gaps;
        }
        let withheld =
            |place: &Range<usize>| self.literals.iter().any(|literal| overlap(place, literal));
        let mut kept: Vec<Range<usize>> = needle
            .into_iter()
            .flat_map(|needle| needle.occurrences(&self.text))
            .filter_map(|mut places| {
                let first = places.next()?;
                (withheld(&first) && places.all(|place| withheld(&place))).then_some(first)
            })
            .collect();
        kept.sort_by_key(|place| place.start);
        for literal in &self.literals {
            let mut from = literal.start;
            for place in kept.iter().filter(|place| overlap(place, literal)) {
                if from < place.start {
                    gaps.push(Gap {
                        range: from..place.start,
                        names: 0,
                    });
                }
                from = from.max(place.end);
            }
            if from < literal.end {
                gaps.push(Gap {
                    range: from..literal.end,
                    names: 0,
                });
            }
        }
        gaps
    }

    /// Add the row to `line`, with `…` for each gap.
    fn print(&self, gaps: &[Gap], line: &mut String) {
        let mut from = 0;
        for Gap { range, names } in gaps {
            line.push_str(&self.text[from..range.start]);
            match names {
                // The signature itself may end here, and says so.
                0 if self.text[range.end..].starts_with('…') => {}
                0 => line.push('…'),
                names => {
                    let _ = write!(line, "… {names} more");
                }
            }
            from = range.end;
        }
        line.push_str(&self.text[from..]);
        line.push_str(&self.inside);
    }
}
