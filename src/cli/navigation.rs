//! Navigation output: the text and JSON forms of outline and show results,
//! for file navigation and project navigation alike, and of the test view,
//! which only file navigation gives. Renderers lay out library results;
//! they make no declaration or selection decisions, and `super::delivery`
//! decides where each form goes.
//!
//! A project result names its configuration in `project` and its files
//! relative to that configuration's directory, as the library does; JSON
//! keeps that form. Text names every file absolutely, the configuration's
//! directory joined with the relative file, as file navigation names its
//! file, so a printed `FILE:LINE:COLUMN` is an operand for `--at` from any
//! working directory.
//!
//! An outline shows at most its cap of the entries `--depth` shows, the
//! test view at most its cap of its entries, show at most its cap of a
//! declaration's selected lines, and of an ambiguous selection's
//! candidates (`super::delivery::Cap`).

mod excerpt;

use super::command_line;
use super::delivery::{self, Base, Cap, Delivery, Display, write_document};
use super::registry::{self, CANDIDATES, ENTRIES, FlagId, LINES, LITERAL_CHARS, TEST_ENTRIES};
use excerpt::Excerpt;
use serde_json::{Value, json};
use std::borrow::Cow;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};
use typescript_parser::navigation::{
    self, Candidate, Declaration, FileShow, Kind, Outline, Selector, ShowOutcome, Specifier,
    TestOutline,
};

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

/// An outline result, shown to `depth` and to its cap of entries.
pub(crate) fn outline<'a>(
    outline: &'a Outline,
    depth: Depth,
    display: &'a Display,
) -> Delivery<'a> {
    let cap = display.cap(&ENTRIES);
    let literals = display.cap(&LITERAL_CHARS);
    Delivery {
        code: 0,
        text_is_result: true,
        document: Box::new(move |writer, pretty| {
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
        text: Some(Box::new(move || {
            let kept = Kept::new(outline, depth, cap, literals);
            let mut text = outline_text(
                &place(outline.project.as_deref(), &outline.file),
                &outline.entries,
                depth,
                &kept.entries,
            );
            let (cut, total, returned) = kept.budget(cap, literals);
            cut.end(&mut text, total, returned, None, None);
            text
        })),
    }
}

/// The entries an outline displays: those `--depth` shows, in source order,
/// up to its cap.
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
            let literal = &text[range.clone()];
            let total = literal.chars().count();
            let shown = cap.shown(total);
            self.chars += total;
            self.shown_chars += shown;
            if shown < total {
                preview.push_str(&text[from..range.start]);
                preview.extend(literal.chars().take(shown));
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
        text: Some(Box::new(move || {
            let mut text = outline.file.clone();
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
        })),
    }
}

/// A show result: a found declaration exits 0, and an ambiguous or missing
/// selection exits 1. `config` is the request's `--project` spelling, which
/// the commands a missed name's specifiers name repeat, or `None` in file
/// mode.
pub(crate) fn show<'a>(
    show: &'a navigation::Show,
    display: &'a Display,
    config: Option<&'a str>,
) -> Delivery<'a> {
    Delivery {
        text_is_result: matches!(show.outcome, ShowOutcome::Found(_)),
        code: show_status(show).1,
        document: Box::new(move |writer, pretty| {
            write_document(writer, &show_json(show, display, config), pretty)
        }),
        text: Some(Box::new(move || show_text(show, display, config))),
    }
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
        text: Some(Box::new(move || {
            let mut text = format!("{found} of {} selections found", items.len());
            for (index, item) in items.iter().enumerate() {
                let (outcome, body) = match &item.result {
                    Ok(show) => (
                        show_status(show).0,
                        show_text(show, &selection_display(display, show, false), None),
                    ),
                    Err(error) => (
                        "error",
                        delivery::failure_text(Base::File(&item.file), error),
                    ),
                };
                let _ = write!(text, "\n\n[{}] {outcome}\n{body}", index + 1);
            }
            text
        })),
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

fn describe_name(selector: &navigation::NameSelector) -> String {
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
    }
    argv.push(scope(show));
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

/// A result file as text names it: absolute, the project's directory joined
/// with a project result's relative file, whose `..` segments are resolved
/// lexically, which is exact because that directory is canonical.
pub(crate) fn place(project: Option<&Path>, file: &str) -> String {
    let Some(directory) = project.and_then(Path::parent) else {
        return file.to_owned();
    };
    let mut path = PathBuf::new();
    for component in directory.join(file).components() {
        match component {
            Component::ParentDir
                if matches!(path.components().next_back(), Some(Component::Normal(_))) =>
            {
                path.pop();
            }
            Component::CurDir => {}
            component => path.push(component),
        }
    }
    path.display().to_string()
}

/// A show result's document, with at most its cap of the declaration's
/// lines or of the candidates, and a missed name's `specifiers`, each with
/// its command as `next` only where `config` completes it.
pub(crate) fn show_json(show: &navigation::Show, display: &Display, config: Option<&str>) -> Value {
    let mut document = json!({ "operation": "show", "outcome": show_status(show).0 });
    project(&mut document, show.project.as_deref());
    // The searched file; absent when a name searched every file.
    let scope = |document: &mut Value| {
        if let Some(file) = &show.file {
            document["file"] = json!(file);
        }
    };
    let candidate_json = |candidate: &Candidate| {
        let mut value = json!(candidate);
        if display.is_show() {
            value["next"] = json!({"argv": retry(show, candidate, config)});
        }
        value
    };
    match &show.outcome {
        ShowOutcome::Found(found) => {
            Excerpt::new(found, display).add_json(&mut document);
        }
        ShowOutcome::Ambiguous(candidates) => {
            let cap = display.cap(&CANDIDATES);
            let returned = cap.shown(candidates.len());
            scope(&mut document);
            document["query"] = json!(show.query);
            let list: Vec<Value> = candidates[..returned].iter().map(candidate_json).collect();
            document["candidates"] = list.into();
            if let Some(display) = cap.display(candidates.len(), returned) {
                document["display"] = display;
            }
        }
        ShowOutcome::NotFound { specifiers } => {
            scope(&mut document);
            document["query"] = json!(show.query);
            if !show.suggestions.is_empty() {
                document["suggestions"] = show.suggestions.iter().map(candidate_json).collect();
            }
            if !specifiers.is_empty() {
                let list: Vec<Value> = specifiers
                    .iter()
                    .map(|specifier| {
                        let mut value = json!(specifier);
                        if let Some(config) = config {
                            value["next"] = json!({
                                "argv": definition_at(show, specifier, config),
                            });
                        }
                        value
                    })
                    .collect();
                document["specifiers"] = list.into();
            }
        }
    }
    document
}

/// Keep the requested project spelling, as in definition_at. The loaded
/// path can normalize away `..` and key a different service on retry.
fn retry(show: &navigation::Show, candidate: &Candidate, config: Option<&str>) -> Vec<String> {
    let mut argv = vec!["tsparse".to_owned(), FlagId::Show.to_string()];
    if let Some(config) = config {
        argv.extend([FlagId::Project.to_string(), config.to_owned()]);
    }
    let file = place(show.project.as_deref(), &candidate.file);
    argv.extend([
        FlagId::At.to_string(),
        format!(
            "{file}:{}:{}",
            candidate.anchor.line, candidate.anchor.column
        ),
    ]);
    argv
}

/// The definition that a specifier a name missed denotes: `tsparse
/// --definition --project CONFIG --at FILE:LINE:COLUMN` at its name, its
/// file absolute, naming no transport, so the service's and a direct answer
/// print the same command.
fn definition_at(show: &navigation::Show, specifier: &Specifier, config: &str) -> Vec<String> {
    vec![
        "tsparse".to_owned(),
        FlagId::Definition.to_string(),
        FlagId::Project.to_string(),
        config.to_owned(),
        FlagId::At.to_string(),
        specifier_place(show, specifier),
    ]
}

/// A specifier's anchor as an `--at` operand, in the show's file, absolute.
fn specifier_place(show: &navigation::Show, specifier: &Specifier) -> String {
    format!(
        "{}:{}:{}",
        scope(show),
        specifier.anchor.line,
        specifier.anchor.column
    )
}

/// A show result's text, with at most its cap of the declaration's lines,
/// numbered as the whole declaration is, or of the candidates; a missed
/// name adds one line per specifier that spells it, naming the command that
/// finds its declaration, with `--project`'s placeholder where `config` is
/// `None`.
pub(crate) fn show_text(
    show: &navigation::Show,
    display: &Display,
    config: Option<&str>,
) -> String {
    let place = |file: &str| place(show.project.as_deref(), file);
    let append = |text: &mut String, candidate: &Candidate| {
        let _ = write!(
            text,
            "\n{}:{}:{} {} {}",
            place(&candidate.file),
            candidate.anchor.line,
            candidate.anchor.column,
            candidate.kind,
            candidate.label
        );
        if let Some(selector) = &candidate.selector {
            let _ = write!(text, " ({selector})");
        }
        if display.is_show() {
            let _ = write!(
                text,
                "  {}",
                command_line::render(&retry(show, candidate, config))
            );
        }
    };
    match &show.outcome {
        ShowOutcome::Found(found) => Excerpt::new(found, display).text(&place(&found.file)),
        ShowOutcome::Ambiguous(candidates) => {
            let cap = display.cap(&CANDIDATES);
            let returned = cap.shown(candidates.len());
            let mut text = match &show.query {
                Selector::Name(name) => format!(
                    "{}: {} matches {} declarations; select one with {} FILE:LINE:COLUMN",
                    scope(show),
                    describe_name(name),
                    candidates.len(),
                    FlagId::At
                ),
                Selector::TestPath(path) => format!(
                    "{}: test path {} matches {} statements; select one with {} FILE:LINE:COLUMN",
                    scope(show),
                    inline_json(path),
                    candidates.len(),
                    FlagId::At
                ),
                Selector::At(at) => format!(
                    "{}:{}:{}: {} declarations are named or anchored at this position",
                    scope(show),
                    at.line,
                    at.column,
                    candidates.len()
                ),
            };
            for candidate in &candidates[..returned] {
                append(&mut text, candidate);
            }
            cap.end(&mut text, candidates.len(), returned, None, None);
            text
        }
        ShowOutcome::NotFound { specifiers } => match &show.query {
            Selector::Name(name) => {
                let mut text = format!(
                    "{}: no declaration matches {}",
                    scope(show),
                    describe_name(name)
                );
                let name = &name.name;
                let config = config.unwrap_or(match FlagId::Project.flag().kind {
                    registry::Kind::Value(placeholder) => placeholder,
                    registry::Kind::Boolean => unreachable!("--project takes a value"),
                });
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
                        "\n`{name}` is {how} at {}; find its declaration with: {}",
                        specifier_place(show, specifier),
                        command_line::render(&definition_at(show, specifier, config))
                    );
                }
                text
            }
            Selector::TestPath(path) => format!(
                "{}: no test statement matches {}",
                scope(show),
                inline_json(path)
            ),
            Selector::At(at) => {
                let mut text = format!(
                    "{}:{}:{}: no declaration is named or anchored at this position",
                    scope(show),
                    at.line,
                    at.column
                );
                for candidate in &show.suggestions {
                    append(&mut text, candidate);
                }
                text
            }
        },
    }
}

/// What a selection searched, for its diagnostics: the file it named, or
/// the project whose searched files a name searched.
fn scope(show: &navigation::Show) -> String {
    match (&show.file, &show.project) {
        (Some(file), project) => place(project.as_deref(), file),
        (None, Some(project)) => project.display().to_string(),
        (None, None) => String::new(),
    }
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

/// The most imported names one outline line lists; a long import
/// declaration would otherwise fill a line with names an agent rarely needs.
const IMPORT_NAMES: usize = 8;

/// The file, then `LINE:COLUMN kind signature-or-label` per shown entry,
/// indented two spaces per level, with a count line where depth cuts. An
/// import declaration's entries, one per imported name, share its range
/// and take one line, at the first name's anchor, which `--at` selects,
/// listing their labels: `1:8 import def, alias, Only`. A declaration with
/// more than `IMPORT_NAMES` names lists that many and counts the rest. This
/// is presentation only; the entries and JSON keep one per name. Only the
/// `kept` entries are shown: where the cap ends inside an import
/// declaration, its line lists the names before the cut and counts the
/// declaration's others, as it counts those past the eighth, so it never
/// reads as the whole declaration.
fn outline_text(
    file: &str,
    entries: &[Declaration],
    depth: Depth,
    kept: &[Option<Cow<'_, str>>],
) -> String {
    let (_, counts) = structure(entries, |entry| entry.depth);
    let mut text = file.to_owned();
    let mut index = 0;
    while index < entries.len() {
        let entry = &entries[index];
        let declaration = if entry.kind == Kind::Import {
            entries[index..]
                .iter()
                .take_while(|next| next.kind == Kind::Import && next.range == entry.range)
                .count()
        } else {
            1
        };
        let at = index;
        let group = &entries[index..index + declaration];
        // The cap keeps a prefix of the entries, so a prefix of the group.
        let displayed = kept[index..index + declaration]
            .iter()
            .take_while(|row| row.is_some())
            .count();
        index += declaration;
        if displayed == 0 {
            continue;
        }
        let indent = "  ".repeat(entry.depth - 1);
        let _ = write!(
            text,
            "\n{indent}{}:{} {} ",
            entry.anchor.line, entry.anchor.column, entry.kind,
        );
        if group.len() == 1 {
            text.push_str(kept[at].as_deref().expect("displayed entry"));
        } else {
            let listed = displayed.min(IMPORT_NAMES);
            for (position, name) in group[..listed].iter().enumerate() {
                if position > 0 {
                    text.push_str(", ");
                }
                text.push_str(&name.label);
            }
            if group.len() > listed {
                let _ = write!(text, ", … {} more", group.len() - listed);
            }
        }
        let omitted = counts[at];
        if omitted > 0 && !shown(depth, entry.depth + 1) {
            let noun = if omitted == 1 { "child" } else { "children" };
            let _ = write!(text, "\n{indent}  … {omitted} more {noun}");
        }
    }
    text
}
