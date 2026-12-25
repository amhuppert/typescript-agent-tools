//! Navigation output: the text and JSON forms of outline and show results,
//! for file navigation and project navigation alike, and of the test view,
//! which only file navigation gives. Renderers lay out library results;
//! they make no declaration or selection decisions, and `super::delivery`
//! decides where each form goes.
//!
//! A project result names its configuration in `project` and its files
//! relative to that configuration's directory, as the library does; JSON
//! keeps that form. Text names a file as every operation does
//! (`super::paths`), so a printed `FILE:LINE:COLUMN` is an operand from the
//! directory the command ran in.
//!
//! An outline shows at most its cap of the rows (`rows`), or in JSON of the
//! entries, that `--depth` shows, the test view at most its cap of its
//! entries, show at most its cap of a declaration's selected lines, and of
//! an ambiguous selection's candidates (`super::delivery::Cap`). The library
//! decides whether a show that selects no one declaration gives source; one
//! that does shows every candidate, each cut as its own show would be.

mod excerpt;
mod rows;

use super::command_line;
use super::delivery::{self, Base, Cap, Delivery, Display, Text, write_document};
use super::paths::{self, place};
use super::registry::{
    self, Bounded, ENTRIES, FlagId, LINES, LITERAL_CHARS, TEST_ENTRIES, UNPRINTED_CANDIDATES,
};
use super::selector;
use excerpt::Excerpt;
pub(crate) use rows::{Layout, Rows, first_level, on_one_line, row_of};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::{AnalysisError, InputError};
use typescript_parser::navigation::{
    self, Candidate, CloseName, Declaration, DeclarationSource, FileShow, Found, Kind,
    NameSelector, Outline, Selector, ShowOutcome, Specifier, TestOutline,
};
use typescript_parser::project::nearest_config;

/// How many outline levels to display; parsing and the catalog never
/// depend on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Depth {
    Levels(usize),
    All,
}

impl Default for Depth {
    fn default() -> Self {
        Self::Levels(2)
    }
}

/// An outline result, shown as `display` lays its rows out and to its cap of
/// them; in a document, to its cap of entries, of which an import declaration
/// has one for each name. Without a row that has what `--match` asks for,
/// the outcome is a selection of nothing.
pub(crate) fn outline<'a>(outline: &'a Outline, display: &'a Display) -> Delivery<'a> {
    let rows = || {
        let file = place(outline.project.as_deref(), &outline.file);
        let mut rows = Rows::new(file.clone(), display);
        rows.add(outline, &file);
        rows
    };
    // What matches decides how the outcome is delivered. Only text has rows,
    // and takes --match.
    let matched = display.layout.needle.is_some().then(rows);
    let missed = matched.as_ref().is_some_and(Rows::missed);
    Delivery {
        code: if missed { delivery::UNSELECTED } else { 0 },
        text_is_result: !missed,
        document: Box::new(move |writer, pretty| {
            let depth = display.layout.depth;
            let (cap, literals) = (display.cap(&ENTRIES), display.cap(&LITERAL_CHARS));
            let kept = Kept::new(outline, depth, cap, literals);
            let mut document = json!({
                "operation": "outline",
                "outcome": "ok",
                "file": outline.file,
                "entries": nested(&outline.entries, depth, &kept.entries),
            });
            project(&mut document, outline.project.as_deref());
            let (cut, total, returned) = kept.budget(cap, literals);
            if let Some(display) = cut.display(total, returned) {
                document["display"] = display;
            }
            write_document(writer, &document, pretty)
        }),
        text: Some(Box::new(move || matched.unwrap_or_else(rows).text())),
    }
}

/// A whole file, selected as `FILE`: its outline to the first level, and the
/// command that reads one of the entries it lists. `file` and `config` are
/// the request's spellings. `alone`, the rows are all of stdout, as
/// `--outline` prints them, and the command stands on stderr; among several
/// selections it ends the file's section, and the notice, which is about the
/// source shown there, begins it.
pub(crate) fn contents<'a>(
    outline: &'a Outline,
    file: &'a Path,
    config: Option<&'a str>,
    display: &'a Display,
    alone: bool,
) -> Delivery<'a> {
    let mut delivery = self::outline(outline, display);
    let text = delivery.text.take().expect("an outline has a text");
    delivery.text = Some(Box::new(move || {
        let Text { notice, body } = text();
        let next = one_of(outline, &file.to_string_lossy()).map_or_else(String::new, |one| {
            let mut argv = show_in(config);
            argv.push(one);
            format!("read one with: {}", command_line::render(&argv))
        });
        if alone {
            Text {
                notice: delivery::lines([notice, next]),
                body,
            }
        } else {
            delivery::lines([notice, body, next]).into()
        }
    }));
    delivery
}

/// The selector of one top-level entry of `outline`, the first that a name
/// selects alone, or else the first by its position; a declaration rather
/// than an import or export of one, where there is any.
fn one_of(outline: &Outline, file: &str) -> Option<String> {
    let top = || {
        let entries = outline.entries.iter().enumerate();
        entries.filter(|(_, entry)| entry.depth == 1)
    };
    top()
        .find_map(|(index, _)| selector::named(file, outline.unique_name(index)?))
        .or_else(|| {
            let (index, _) = top()
                .find(|(_, entry)| !matches!(entry.kind, Kind::Import | Kind::Export))
                .or_else(|| top().next())?;
            Some(selector::at(file, outline.position(index)))
        })
}

/// The entries an outline's document displays: those `--depth` shows, in
/// source order, up to its cap.
struct Kept<'a> {
    /// Displayed signature or label, absent for hidden entries.
    entries: Vec<Option<Cow<'a, str>>>,
    total: usize,
    returned: usize,
    /// Literal characters in displayed entries only, before and after cuts.
    chars: usize,
    shown_chars: usize,
}

impl<'a> Kept<'a> {
    fn new(outline: &'a Outline, depth: Depth, cap: Cap, literals: Cap) -> Self {
        let mut kept = Self {
            entries: Vec::with_capacity(outline.entries.len()),
            total: 0,
            returned: 0,
            chars: 0,
            shown_chars: 0,
        };
        for (index, entry) in outline.entries.iter().enumerate() {
            let mut row = None;
            if shown(depth, entry.depth) {
                kept.total += 1;
                if cap.shown(kept.total) == kept.total {
                    kept.returned += 1;
                    let text = entry.signature.as_deref().unwrap_or(&entry.label);
                    row = Some(kept.preview(text, outline.literal_ranges(index), literals));
                }
            }
            kept.entries.push(row);
        }
        kept
    }

    fn budget<'d>(&self, rows: Cap<'d>, literals: Cap<'d>) -> (Cap<'d>, usize, usize) {
        if self.shown_chars < self.chars {
            (
                literals.with_entries(self.total, self.returned),
                self.chars,
                self.shown_chars,
            )
        } else {
            (rows, self.total, self.returned)
        }
    }

    /// Copy only rows with cuts, keeping the original boundaries even
    /// when a literal contains escaped quotes or comment delimiters.
    fn preview(
        &mut self,
        text: &'a str,
        ranges: &[std::ops::Range<usize>],
        cap: Cap,
    ) -> Cow<'a, str> {
        let mut preview = String::new();
        let mut from = 0;
        for range in ranges {
            let (kept, withheld) = split_literal(&text[range.clone()], cap);
            let shown = kept.chars().count();
            self.chars += shown + withheld.chars().count();
            self.shown_chars += shown;
            if !withheld.is_empty() {
                preview.push_str(&text[from..range.start]);
                preview.push_str(kept);
                from = range.end;
                if &text[from..] != "…" {
                    preview.push('…');
                }
            }
        }
        if from == 0 {
            Cow::Borrowed(text)
        } else {
            preview.push_str(&text[from..]);
            Cow::Owned(preview)
        }
    }
}

/// The start of a literal that its limit shows, and the rest.
fn split_literal<'a>(literal: &'a str, limit: Cap) -> (&'a str, &'a str) {
    let shown = limit.shown(literal.chars().count());
    let end = literal
        .char_indices()
        .nth(shown)
        .map_or(literal.len(), |(at, _)| at);
    literal.split_at(end)
}

/// Keep even ECMAScript line separators on the same diagnostic line.
/// JSON already escapes LF and CR. These two escapes also round-trip.
fn inline_json(value: impl serde::Serialize) -> String {
    serde_json::to_string(&value)
        .expect("strings and test paths serialize")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

/// A test view, shown to its cap of entries: the file, then per entry
/// `LINE:COLUMN call[ name]  --test-path JSON`, indented two spaces per level, and nested by
/// containment in JSON. The cap keeps a prefix in source order, so every
/// shown entry's parent is shown.
pub(crate) fn test_outline<'a>(outline: &'a TestOutline, display: &'a Display) -> Delivery<'a> {
    let cap = display.cap(&TEST_ENTRIES);
    let total = outline.entries.len();
    let returned = cap.shown(total);
    let shown = &outline.entries[..returned];
    Delivery {
        code: 0,
        text_is_result: true,
        document: Box::new(move |writer, pretty| {
            let mut document = json!({
                "operation": "test-outline",
                "outcome": "ok",
                "file": outline.file,
                "entries": test_entries(outline, returned),
            });
            if let Some(display) = cap.display(total, returned) {
                document["display"] = display;
            }
            write_document(writer, &document, pretty)
        }),
        text: delivery::text(move || {
            let mut text = place(None, &outline.file);
            for (entry, path) in shown.iter().zip(outline.paths()) {
                let indent = "  ".repeat(entry.depth - 1);
                let anchor = entry.anchor;
                let _ = write!(
                    text,
                    "\n{indent}{}:{} {}",
                    anchor.line, anchor.column, entry.call
                );
                if let Some(name) = &entry.name {
                    let _ = write!(text, " {name}");
                }
                let _ = write!(
                    text,
                    "  {}",
                    command_line::render(&[FlagId::TestPath.to_string(), inline_json(path)])
                );
            }
            cap.end(&mut text, total, returned, None, None);
            text
        }),
    }
}

/// A show result: a found declaration exits 0, and an ambiguous or missing
/// selection exits 1, as a result too when it gives source. `config` is the
/// request's `--project` spelling, which the commands a missed name gives
/// repeat, or `None` in file mode.
pub(crate) fn show<'a>(
    show: &'a navigation::Show,
    display: &'a Display,
    config: Option<&'a str>,
) -> Delivery<'a> {
    Delivery {
        text_is_result: selects(show) || !show.sources.is_empty(),
        code: show_status(show).1,
        document: Box::new(move |writer, pretty| {
            write_document(writer, &show_json(show, display, config), pretty)
        }),
        text: delivery::text(move || show_text(show, display, config)),
    }
}

/// Whether a show selected one declaration, whatever source it gives.
pub(crate) fn selects(show: &navigation::Show) -> bool {
    matches!(show.outcome, ShowOutcome::Found(_))
}

/// The wire name and exit code of a selection, alone or in a batch.
fn show_status(show: &navigation::Show) -> (&'static str, u8) {
    match show.outcome {
        ShowOutcome::Found(_) => ("found", 0),
        ShowOutcome::Ambiguous(_) => ("ambiguous", delivery::UNSELECTED),
        ShowOutcome::NotFound { .. } => ("not_found", delivery::UNSELECTED),
    }
}

/// Every valid batch is one result, even when every selection failed.
/// Keep diagnostics beside the corresponding excerpts on the result
/// channel. No later success can mask an earlier failure.
pub(crate) fn show_batch<'a>(items: &'a [FileShow], display: &'a Display) -> Delivery<'a> {
    let mut code = 0;
    let mut found = 0;
    for item in items {
        let status = match &item.result {
            Ok(show) => show_status(show).1,
            Err(error) => delivery::failure_code(error),
        };
        code = code.max(status);
        found += usize::from(status == 0);
    }
    Delivery {
        code,
        text_is_result: true,
        document: Box::new(move |writer, pretty| {
            let results = items
                .iter()
                .map(|item| {
                    let mut result = match &item.result {
                        Ok(show) => show_json(show, &selection_display(display, show, true), None),
                        Err(error) => {
                            delivery::failure_json("show", Base::File(&item.file), error, &[])
                        }
                    };
                    result["query"] = json!(item.selector);
                    result
                })
                .collect::<Vec<_>>();
            let mut document = json!({
                "operation": "show-batch",
                "outcome": if code == 0 { "ok" } else { "partial" },
                "found": found,
            });
            document["results"] = results.into();
            write_document(writer, &document, pretty)
        }),
        text: delivery::text(move || {
            let mut text = String::new();
            let mut cut = Vec::new();
            for (index, item) in items.iter().enumerate() {
                let number = index + 1;
                let (outcome, body) = match &item.result {
                    Ok(show) => {
                        let display = selection_display(display, show, false);
                        let body = show_text(show, &display, None);
                        cut.extend(display.was_cut().then(|| number.to_string()));
                        (show_status(show).0, body)
                    }
                    Err(error) => (
                        "error",
                        delivery::failure_text(Base::File(&item.file), error),
                    ),
                };
                let _ = write!(text, "\n\n[{number}] {outcome}\n{body}");
            }
            let mut first = format!("{found} of {} selections found", items.len());
            if !cut.is_empty() {
                let _ = write!(first, "; cut: {}", cut.join(", "));
            }
            first + &text
        }),
    }
}

fn filter_args(filter: navigation::NameFilter) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(kind) = filter.kind {
        args.extend([FlagId::Kind.to_string(), kind.to_string()]);
    }
    if filter.top_level {
        args.push(FlagId::TopLevel.to_string());
    }
    args
}

fn describe_name(selector: &NameSelector) -> String {
    let mut text = format!("`{}`", selector.name);
    for arg in filter_args(selector.filter) {
        let _ = write!(text, " {arg}");
    }
    text
}

/// A cut in a batch points to a complete, standalone read of just that
/// selection. Replaying it never consumes stdin or overwrites the batch.
fn selection_display(display: &Display, show: &navigation::Show, json: bool) -> Display {
    let mut argv = vec!["tsparse".into(), FlagId::Show.to_string()];
    match &show.query {
        Selector::Name(name) => {
            argv.extend([FlagId::Name.to_string(), name.name.clone()]);
            argv.extend(filter_args(name.filter));
        }
        Selector::TestPath(path) => argv.extend([FlagId::TestPath.to_string(), inline_json(path)]),
        Selector::At(at) => {
            argv.extend([FlagId::At.to_string(), format!("{}:{}", at.line, at.column)])
        }
        Selector::Line(_) => unreachable!("a batch selects by name, position or test path"),
    }
    argv.push(if json {
        absolute_scope(show)
    } else {
        scope(show)
    });
    if json {
        argv.push(FlagId::Json.to_string());
    }
    display.selection(argv)
}

/// A project result's configuration, the base of its relative files.
fn project(document: &mut Value, project: Option<&Path>) {
    if let Some(project) = project {
        document["project"] = json!(project.to_str());
    }
}

/// The excerpt of the declaration a show selects.
fn excerpt<'a>(found: &'a Found, display: &'a Display) -> Excerpt<'a> {
    let range = found.declaration.range;
    Excerpt::new(
        range,
        &found.source,
        display,
        display.lines(),
        display.focus,
    )
}

/// The excerpt of a declaration that a failed show lists with its source:
/// what the command that shows it alone displays, but around `focus`, the
/// missed line that it contains, where a limit cuts it.
fn listed<'a>(
    source: &'a DeclarationSource,
    display: &'a Display,
    focus: Option<usize>,
) -> Excerpt<'a> {
    Excerpt::new(source.range, &source.source, display, &LINES, focus)
}

/// The line a missed position or line is on.
fn missed_line(query: &Selector) -> Option<usize> {
    match query {
        Selector::At(at) => Some(at.line),
        Selector::Line(line) => Some(*line),
        Selector::Name(_) | Selector::TestPath(_) => None,
    }
}

/// A show result's document, with at most its cap of the declaration's
/// lines or of the candidates, or every candidate with its source; and for
/// a missed name the names close to it, its `specifiers` and the search of
/// a project for it, each with its command as `next` only where it is
/// complete.
pub(crate) fn show_json(show: &navigation::Show, display: &Display, config: Option<&str>) -> Value {
    let mut document = json!({ "operation": display.operation(), "outcome": show_status(show).0 });
    project(&mut document, show.project.as_deref());
    // The searched file; absent when a name searched every file.
    let scope = |document: &mut Value| {
        if let Some(file) = &show.file {
            document["file"] = json!(file);
        }
    };
    let file = |candidate: &Candidate| {
        let file = paths::absolute(show.project.as_deref(), &candidate.file);
        file.to_string_lossy().into_owned()
    };
    let candidate_json = |candidate: &Candidate| {
        let mut value = json!(candidate);
        if display.is_show() {
            value["next"] = json!({"argv": retry(&file(candidate), candidate, config)});
        }
        value
    };
    let sourced_json = |candidate: &Candidate, source: &DeclarationSource, focus| {
        let mut value = candidate_json(candidate);
        value["range"] = json!(source.range);
        listed(source, display, focus).add_json(&mut value);
        value
    };
    match &show.outcome {
        ShowOutcome::Found(found) => {
            let excerpt = excerpt(found, display);
            let decl = &found.declaration;
            document["file"] = json!(found.file);
            document["declaration"] = if excerpt.selected() {
                // A signature or statement label can repeat excluded source.
                json!({
                    "kind": decl.kind, "anchor": decl.anchor, "range": decl.range,
                })
            } else {
                declaration(decl, None)
            };
            excerpt.add_json(&mut document);
        }
        ShowOutcome::Ambiguous(candidates) if show.sources.is_empty() => {
            let cap = display.cap(&UNPRINTED_CANDIDATES);
            let returned = cap.shown(candidates.len());
            scope(&mut document);
            document["query"] = json!(show.query);
            let list: Vec<Value> = candidates[..returned].iter().map(candidate_json).collect();
            document["candidates"] = list.into();
            if let Some(display) = cap.display(candidates.len(), returned) {
                document["display"] = display;
            }
        }
        ShowOutcome::Ambiguous(candidates) => {
            scope(&mut document);
            document["query"] = json!(show.query);
            document["candidates"] = candidates
                .iter()
                .zip(&show.sources)
                .map(|(candidate, source)| sourced_json(candidate, source, None))
                .collect();
        }
        ShowOutcome::NotFound { specifiers } => {
            scope(&mut document);
            document["query"] = json!(show.query);
            let mut suggestions: Vec<Value> = match around(show) {
                (rows, Some((candidate, source))) => {
                    let mut enclosing = sourced_json(candidate, source, missed_line(&show.query));
                    enclosing["contains"] = json!(true);
                    rows.iter().map(candidate_json).chain([enclosing]).collect()
                }
                (rows, None) => rows.iter().map(candidate_json).collect(),
            };
            suggestions.extend(show.close.iter().map(|close| {
                let mut value = json!(close.candidate);
                // A selector is a handle, so one of several is left out; the
                // key and the label still say the name.
                if !close.unique {
                    value
                        .as_object_mut()
                        .expect("a candidate")
                        .remove("selector");
                }
                value["next"] = json!({
                    "argv": close_retry(&file(&close.candidate), close, config),
                });
                value
            }));
            if !suggestions.is_empty() {
                document["suggestions"] = suggestions.into();
            }
            let elsewhere = Elsewhere::of(show, display, config);
            let config = elsewhere.config(|path| path.display().to_string());
            if !specifiers.is_empty() {
                let list: Vec<Value> = specifiers
                    .iter()
                    .map(|specifier| {
                        let mut value = json!(specifier);
                        if let Some(config) = &config {
                            value["next"] = json!({
                                "argv": definition_at(&absolute_scope(show), specifier, config),
                            });
                        }
                        value
                    })
                    .collect();
                document["specifiers"] = list.into();
            }
            if let (Selector::Name(name), Some(config)) = (&show.query, &config) {
                document["next"] = json!({ "argv": search(name, config) });
            }
            if let Elsewhere::Unknown(error) = elsewhere {
                document["next"] = json!({ "failure": error.to_string() });
            }
        }
    }
    document
}

/// What a missed position or line lists: the sites around it, and apart
/// from them the declaration that contains it, with its source.
fn around(show: &navigation::Show) -> (&[Candidate], Option<(&Candidate, &DeclarationSource)>) {
    match (show.suggestions.split_last(), show.sources.first()) {
        (Some((enclosing, rows)), Some(source)) => (rows, Some((enclosing, source))),
        (_, None) | (None, _) => (&show.suggestions, None),
    }
}

/// The project in which a name that a file does not declare can be searched
/// for next.
enum Elsewhere<'a> {
    /// The request's, as it spells it.
    Requested(&'a str),
    /// The nearest above the file, which nothing has loaded.
    Nearest(PathBuf),
    /// Every directory above the file was looked in, and none has one.
    Absent,
    /// One above the file could not be looked for.
    Unknown(InputError),
    /// No file missed a name that `--show` can search for.
    Nowhere,
}

impl<'a> Elsewhere<'a> {
    fn of(show: &navigation::Show, display: &Display, config: Option<&'a str>) -> Self {
        let (Selector::Name(_), Some(file), true) = (&show.query, &show.file, display.is_show())
        else {
            return Self::Nowhere;
        };
        match config {
            Some(config) => Self::Requested(config),
            None => match nearest_config(Path::new(file)) {
                Ok(Some(path)) => Self::Nearest(path),
                Ok(None) => Self::Absent,
                Err(error) => Self::Unknown(error),
            },
        }
    }

    /// The configuration a command names, one that was looked for as
    /// `spell` gives it.
    fn config(&self, spell: impl Fn(&Path) -> String) -> Option<String> {
        match self {
            Self::Requested(config) => Some((*config).to_owned()),
            Self::Nearest(path) => Some(spell(path)),
            Self::Absent | Self::Unknown(_) | Self::Nowhere => None,
        }
    }
}

/// The command that searches the project `config` for a name missed in one
/// file.
fn search(name: &NameSelector, config: &str) -> Vec<String> {
    let mut argv = vec![
        "tsparse".to_owned(),
        FlagId::Show.to_string(),
        FlagId::Project.to_string(),
        config.to_owned(),
        FlagId::Name.to_string(),
        name.name.clone(),
    ];
    argv.extend(filter_args(name.filter));
    argv
}

/// The command that shows a declaration whose name is close to a missed
/// one, in `file`: by its name where that selects it alone.
fn close_retry(file: &str, close: &CloseName, config: Option<&str>) -> Vec<String> {
    let name = close.candidate.selector.as_deref();
    let Some(operand) = name
        .filter(|_| close.unique)
        .and_then(|name| selector::named(file, name))
    else {
        return retry(file, &close.candidate, config);
    };
    let mut argv = show_in(config);
    argv.push(operand);
    argv
}

/// The start of a command that shows a declaration, in `config` if any.
/// Keep the requested project spelling, as in definition_at. The loaded path
/// can normalize away `..` and key a different service on retry.
fn show_in(config: Option<&str>) -> Vec<String> {
    let mut argv = vec!["tsparse".to_owned(), FlagId::Show.to_string()];
    if let Some(config) = config {
        argv.extend([FlagId::Project.to_string(), config.to_owned()]);
    }
    argv
}

/// The command that shows `candidate`, in `file`.
fn retry(file: &str, candidate: &Candidate, config: Option<&str>) -> Vec<String> {
    let mut argv = show_in(config);
    argv.extend([
        FlagId::At.to_string(),
        format!(
            "{file}:{}:{}",
            candidate.anchor.line, candidate.anchor.column
        ),
    ]);
    argv
}

/// The definition that a specifier a name missed in `file` denotes: `tsparse
/// --definition --project CONFIG --at FILE:LINE:COLUMN` at its name, naming
/// no transport, so the service's and a direct answer print the same
/// command.
fn definition_at(file: &str, specifier: &Specifier, config: &str) -> Vec<String> {
    vec![
        "tsparse".to_owned(),
        FlagId::Definition.to_string(),
        FlagId::Project.to_string(),
        config.to_owned(),
        FlagId::At.to_string(),
        specifier_place(file, specifier),
    ]
}

/// A specifier's anchor in `file` as an `--at` operand.
fn specifier_place(file: &str, specifier: &Specifier) -> String {
    format!(
        "{file}:{}:{}",
        specifier.anchor.line, specifier.anchor.column
    )
}

/// A show result's text, with at most its cap of the declaration's lines,
/// numbered as the whole declaration is, or of the candidates. Where the
/// result gives source, each declaration it is of follows the first line,
/// under its own heading. A missed name adds the names close to it, one line
/// per specifier that spells it, naming the command that finds its
/// declaration, and the command that searches a project for it, with
/// `--project`'s placeholder where neither the request nor a directory above
/// the file gives one.
pub(crate) fn show_text(
    show: &navigation::Show,
    display: &Display,
    config: Option<&str>,
) -> String {
    let place = |file: &str| place(show.project.as_deref(), file);
    let row = |text: &mut String, candidate: &Candidate, argv: Option<Vec<String>>| {
        let _ = write!(text, "\n{}", heading(&place(&candidate.file), candidate));
        if let Some(argv) = argv {
            let _ = write!(text, "  {}", command_line::render(&argv));
        }
    };
    let append = |text: &mut String, candidate: &Candidate| {
        let next = display
            .is_show()
            .then(|| retry(&place(&candidate.file), candidate, config));
        row(text, candidate, next);
    };
    // The answer to a missed position, called `position` in the heading of
    // the declaration that contains it.
    let missed = |mut text: String, position: &str| {
        let (rows, enclosing) = around(show);
        let enclosing = enclosing.map(|(candidate, source)| {
            (candidate, listed(source, display, missed_line(&show.query)))
        });
        if enclosing.as_ref().is_some_and(|(_, excerpt)| excerpt.cut()) {
            text.push_str("; the source that follows is cut");
        }
        for candidate in rows {
            append(&mut text, candidate);
        }
        if let Some((candidate, excerpt)) = enclosing {
            let file = place(&candidate.file);
            let _ = write!(
                text,
                "\n\n{} contains {position}",
                heading(&file, candidate)
            );
            excerpt.add_text(&file, &mut text);
        }
        text
    };
    match &show.outcome {
        ShowOutcome::Found(found) => {
            let excerpt = excerpt(found, display);
            let decl = &found.declaration;
            let file = place(&found.file);
            let mut text = String::new();
            if !excerpt.places_itself() {
                let anchor = decl.anchor;
                let _ = write!(
                    text,
                    "{file}:{}:{} {}",
                    anchor.line, anchor.column, decl.kind
                );
                if !excerpt.selected() || decl.key.is_some() {
                    let _ = write!(text, " {}", decl.label);
                }
                // One inside another also has the name that says so, or else the
                // nearest name around it: the reader may want to select what it
                // is in, so only a name that selects as `FILE:NAME` will do.
                let selects = |name: &&String| selector::named(&found.file, name).is_some();
                match decl.selector.as_ref().filter(selects) {
                    Some(own) if decl.key.as_ref() == Some(own) => {}
                    Some(own) => {
                        let _ = write!(text, " ({own})");
                    }
                    None => {
                        if let Some(around) = found.enclosing.iter().find(selects) {
                            let _ = write!(text, " in {around}");
                        }
                    }
                }
            }
            excerpt.add_text(&file, &mut text);
            text
        }
        ShowOutcome::Ambiguous(candidates) => {
            let excerpts: Vec<Excerpt> = show
                .sources
                .iter()
                .map(|source| listed(source, display, None))
                .collect();
            let cut = excerpts.iter().filter(|excerpt| excerpt.cut()).count();
            let how = |select: &str| match (excerpts.len(), cut) {
                (0, _) => select.to_owned(),
                (_, 0) => "; the source of each follows".to_owned(),
                (count, cut) => format!("; the source of each follows, {cut} of {count} cut"),
            };
            let count = candidates.len();
            let mut text = unselected(show);
            text.push_str(&match &show.query {
                Selector::Name(_) | Selector::TestPath(_) => how(&format!(
                    "; select one with {} FILE:LINE:COLUMN",
                    FlagId::At
                )),
                Selector::At(_) => how(""),
                Selector::Line(_) => how("; select one with FILE:LINE:COLUMN"),
            });
            if excerpts.is_empty() {
                let cap = display.cap(&UNPRINTED_CANDIDATES);
                let returned = cap.shown(count);
                for candidate in &candidates[..returned] {
                    append(&mut text, candidate);
                }
                cap.end(&mut text, count, returned, None, None);
            }
            for (candidate, excerpt) in candidates.iter().zip(&excerpts) {
                let file = place(&candidate.file);
                let _ = write!(text, "\n\n{}", heading(&file, candidate));
                excerpt.add_text(&file, &mut text);
            }
            text
        }
        ShowOutcome::NotFound { specifiers } => match &show.query {
            Selector::Name(name) => {
                let mut text = unselected(show);
                if !show.close.is_empty() {
                    text.push_str("; names close to it:");
                }
                for close in &show.close {
                    let next = close_retry(&place(&close.candidate.file), close, config);
                    row(&mut text, &close.candidate, Some(next));
                }
                let elsewhere = Elsewhere::of(show, display, config);
                let config = elsewhere
                    .config(paths::shown)
                    .unwrap_or_else(|| project_placeholder().to_owned());
                for specifier in specifiers {
                    let how = match (specifier.kind, &specifier.module) {
                        (Kind::Export, None) => "exported locally".to_owned(),
                        (Kind::Export, Some(module)) => {
                            format!("re-exported from {}", inline_json(module))
                        }
                        (_, Some(module)) => format!("imported from {}", inline_json(module)),
                        (_, None) => "imported".to_owned(),
                    };
                    let _ = write!(
                        text,
                        "\n`{}` is {how} at {}; find its declaration with: {}",
                        name.name,
                        specifier_place(&scope(show), specifier),
                        command_line::render(&definition_at(&scope(show), specifier, &config))
                    );
                }
                let whose = match elsewhere {
                    Elsewhere::Nowhere => return text,
                    Elsewhere::Requested(_) => "search the whole project".to_owned(),
                    Elsewhere::Nearest(_) => "search the nearest project".to_owned(),
                    Elsewhere::Absent => "search a project".to_owned(),
                    Elsewhere::Unknown(error) => format!(
                        "cannot look for the nearest tsconfig.json: {}; search a project",
                        delivery::failure_text(Base::Files, &AnalysisError::Input(error))
                    ),
                };
                let _ = write!(
                    text,
                    "\n{whose} for it with: {}",
                    command_line::render(&search(name, &config))
                );
                text
            }
            Selector::TestPath(_) => unselected(show),
            // A test declares no name, and only show has commands for the
            // sites around the line.
            Selector::Line(line) if !display.is_show() => format!(
                "{}:{line}: no declaration covers this line; select a name in it with FILE:LINE:COLUMN",
                scope(show)
            ),
            Selector::Line(line) => missed(unselected(show), &format!("line {line}")),
            Selector::At(at) => missed(unselected(show), &format!("{}:{}", at.line, at.column)),
        },
    }
}

/// Why a show selected no one declaration, in a sentence: what names several
/// or none, and where.
pub(crate) fn unselected(show: &navigation::Show) -> String {
    let scope = scope(show);
    let several = match &show.outcome {
        ShowOutcome::Ambiguous(candidates) => Some(candidates.len()),
        ShowOutcome::NotFound { .. } => None,
        ShowOutcome::Found(_) => unreachable!("it selected one"),
    };
    match (&show.query, several) {
        (Selector::Name(name), Some(count)) => format!(
            "{scope}: {} matches {count} declarations",
            describe_name(name)
        ),
        (Selector::Name(name), None) => {
            format!("{scope}: no declaration matches {}", describe_name(name))
        }
        (Selector::TestPath(path), Some(count)) => format!(
            "{scope}: test path {} matches {count} statements",
            inline_json(path)
        ),
        (Selector::TestPath(path), None) => {
            format!("{scope}: no test statement matches {}", inline_json(path))
        }
        (Selector::At(at), Some(count)) => format!(
            "{scope}:{}:{}: {count} declarations are named or anchored at this position",
            at.line, at.column
        ),
        (Selector::At(at), None) => format!(
            "{scope}:{}:{}: no declaration is named or anchored at this position",
            at.line, at.column
        ),
        (Selector::Line(line), Some(count)) => {
            format!("{scope}:{line}: {count} declarations match this line")
        }
        (Selector::Line(line), None) => {
            format!("{scope}:{line}: no declaration, test or hook covers this line")
        }
    }
}

/// What a listed declaration is, under the name of its file: `FILE:LINE:COLUMN
/// kind label`, and the selector of one that has a name.
fn heading(file: &str, candidate: &Candidate) -> String {
    let mut text = format!(
        "{file}:{}:{} {} {}",
        candidate.anchor.line, candidate.anchor.column, candidate.kind, candidate.label
    );
    if let Some(selector) = &candidate.selector {
        let _ = write!(text, " ({selector})");
    }
    text
}

/// What stands for the configuration in a command that the caller has to
/// complete.
fn project_placeholder() -> &'static str {
    match FlagId::Project.flag().kind {
        registry::Kind::Value(placeholder) => placeholder,
        registry::Kind::Boolean => unreachable!("--project takes a value"),
    }
}

/// What a selection searched, for its diagnostics: the file it named, or
/// the project whose searched files a name searched.
fn scope(show: &navigation::Show) -> String {
    match (&show.file, &show.project) {
        (Some(file), project) => place(project.as_deref(), file),
        (None, Some(project)) => paths::shown(project),
        (None, None) => String::new(),
    }
}

/// `scope` as documents name it, absolutely.
fn absolute_scope(show: &navigation::Show) -> String {
    let path = match (&show.file, &show.project) {
        (Some(file), project) => paths::absolute(project.as_deref(), file),
        (None, Some(project)) => project.clone(),
        (None, None) => return String::new(),
    };
    path.display().to_string()
}

/// One declaration's public fields, without its depth, which nesting shows.
fn declaration(declaration: &Declaration, row: Option<&str>) -> Value {
    let mut value = match &declaration.signature {
        Some(signature) => {
            json!({"label": declaration.label, "signature": row.unwrap_or(signature)})
        }
        None => json!({"label": row.unwrap_or(&declaration.label)}),
    };
    optional(&mut value, "key", &declaration.key);
    optional(&mut value, "selector", &declaration.selector);
    value["kind"] = json!(declaration.kind);
    value["anchor"] = json!(declaration.anchor);
    value["range"] = json!(declaration.range);
    value
}

fn optional(value: &mut Value, field: &str, text: &Option<String>) {
    if let Some(text) = text {
        value[field] = json!(text);
    }
}

/// The parent of each entry and its number of children, from the
/// pre-order depths.
fn structure<T>(entries: &[T], depth: impl Fn(&T) -> usize) -> (Vec<Option<usize>>, Vec<usize>) {
    let mut parents = Vec::with_capacity(entries.len());
    let mut children = vec![0; entries.len()];
    let mut open: Vec<usize> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        while open
            .last()
            .is_some_and(|&last| depth(&entries[last]) >= depth(entry))
        {
            open.pop();
        }
        let parent = open.last().copied();
        if let Some(parent) = parent {
            children[parent] += 1;
        }
        parents.push(parent);
        open.push(index);
    }
    (parents, children)
}

fn shown(depth: Depth, level: usize) -> bool {
    match depth {
        Depth::All => true,
        Depth::Levels(levels) => level <= levels,
    }
}

/// The `kept` entries nested under `children`, built bottom-up without
/// recursion. An entry at the display limit reports its `omitted_children`;
/// those its cap withholds are counted in `display`. Every kept entry's
/// parent is kept, as the cap keeps a prefix of the entries in source order.
fn nested(entries: &[Declaration], depth: Depth, kept: &[Option<Cow<'_, str>>]) -> Value {
    let (parents, counts) = structure(entries, |entry| entry.depth);
    let mut lists: Vec<Vec<Value>> = vec![Vec::new(); entries.len()];
    let mut roots = Vec::new();
    for index in (0..entries.len()).rev() {
        let entry = &entries[index];
        let Some(row) = &kept[index] else {
            continue;
        };
        let mut value = declaration(entry, Some(row));
        let mut children = std::mem::take(&mut lists[index]);
        children.reverse();
        let omitted = if shown(depth, entry.depth + 1) {
            0
        } else {
            counts[index]
        };
        value["children"] = Value::Array(children);
        if omitted > 0 {
            value["omitted_children"] = json!(omitted);
        }
        match parents[index] {
            Some(parent) => lists[parent].push(value),
            None => roots.push(value),
        }
    }
    roots.reverse();
    Value::Array(roots)
}

/// The test view's `entries`, each nested under its parent's `children`,
/// built bottom-up without recursion, as `nested` builds an outline's.
fn test_entries(outline: &TestOutline, returned: usize) -> Value {
    let entries = &outline.entries[..returned];
    let paths: Vec<_> = outline.paths().take(returned).collect();
    let (parents, _) = structure(entries, |entry| entry.depth);
    let mut lists: Vec<Vec<Value>> = vec![Vec::new(); entries.len()];
    let mut roots = Vec::new();
    for (index, entry) in entries.iter().enumerate().rev() {
        let mut children = std::mem::take(&mut lists[index]);
        children.reverse();
        let mut value = json!({
            "anchor": entry.anchor,
            "call": entry.call,
            "test_path": paths[index],
            "children": children,
        });
        optional(&mut value, "name", &entry.name);
        match parents[index] {
            Some(parent) => lists[parent].push(value),
            None => roots.push(value),
        }
    }
    roots.reverse();
    Value::Array(roots)
}
