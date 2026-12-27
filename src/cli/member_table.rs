//! The rows of `--type --expand`: the first is the selection itself, and each
//! other one a member, or an alternative of a union above the members of it.
//! A row begins with the position that selects its declaration, or with `-`,
//! and is complete by itself, so that a filter may take any of them.
//!
//! The library's table is whole (`TypeDescription::table`). This shows at most
//! the cap of its rows and of the characters of each type, and tells on stderr
//! of what it left out and of what could not be established.

use super::command_line;
use super::delivery::{Display, NESTED, Text, lines};
use super::navigation::on_one_line;
use super::paths;
use super::references::{self, Selecting, count};
use super::registry::{MEMBERS, TYPE_CHARS};
use std::cell::Cell;
use typescript_parser::references::ReferenceFilters;
use typescript_parser::types::{
    CUT, NOT_ESTABLISHED, TYPE_BYTES, TYPE_NESTING, TypeIssue, TypeResult, TypeRow, TypeRowLabel,
    TypeTable, WHOLE_TYPE_NESTING,
};

/// `of_alternatives` says how many alternatives of a union have the selected
/// member, where not all do.
pub(super) fn text(
    result: &TypeResult,
    table: &TypeTable,
    of_alternatives: Option<String>,
    config: &str,
    display: &Display,
) -> Text {
    let project = &result.project;
    let place = |row: &TypeRow| match &row.anchor {
        Some(anchor) => format!(
            "{}:{}:{}",
            paths::place(Some(project), &anchor.file),
            anchor.line,
            anchor.column
        ),
        None => "-".to_owned(),
    };
    let located = |issue: &TypeIssue| {
        format!(
            "{} ({}:{}:{})",
            on_one_line(&issue.message),
            paths::place(Some(project), &issue.location.file),
            issue.location.start.line,
            issue.location.start.column
        )
    };
    let characters = display.cap(&TYPE_CHARS);
    let is_cut = Cell::new(false);
    // How many types lack a part for each other reason (`TypeCuts`).
    let (long, nested, recursive) = (Cell::new(0), Cell::new(0), Cell::new(0));
    let add = |to: &Cell<usize>, is_so| to.set(to.get() + usize::from(is_so));
    let line = |row: &TypeRow| {
        let spelled = match &row.spelled {
            Ok(spelled) => {
                add(&nested, row.cuts.nesting);
                add(&recursive, row.cuts.recursion);
                let spelled = on_one_line(spelled);
                let shown = characters.shown(usize::MAX);
                let end = spelled.char_indices().nth(shown).map(|(end, _)| end);
                let shown = &spelled[..end.unwrap_or(spelled.len())];
                // Of a part that was left out behind the shown ones, `characters`
                // says that more follows.
                add(&long, row.cuts.size && shown.contains(CUT));
                match end {
                    Some(_) => {
                        is_cut.set(true);
                        format!("{shown}{CUT}")
                    }
                    None => spelled,
                }
            }
            Err(issue) => format!("{NOT_ESTABLISHED}{}", located(issue)),
        };
        let label = on_one_line(&row.label.to_string());
        format!("{} {label} {spelled}", place(row))
    };
    let mut first = line(&table.heading);
    let nullish: String = table
        .nullish
        .iter()
        .map(|name| format!(" | {name}"))
        .collect();
    if !first.ends_with(&nullish) && table.heading.spelled.is_ok() {
        first.push_str(&nullish);
    }
    if let Some(some) = of_alternatives {
        first.push_str(" — ");
        first.push_str(&some);
    }
    if let Some(issue) = table.missing.first() {
        first.push_str(" — members may be missing");
        // Once on the line.
        if table.heading.spelled.as_ref().err() != Some(issue) {
            first.push_str(": ");
            first.push_str(&located(issue));
        }
    }
    let members = display.cap(&MEMBERS);
    let total = table.rows.len();
    let returned = members.shown(total);
    let shown = table.rows[..returned].iter().map(&line);
    let body = std::iter::once(first).chain(shown).collect::<Vec<_>>();
    // What messages are about, which is a name where the member has no place.
    let name = match &result.target.undeclared {
        Some(name) => on_one_line(name),
        None => place(&table.heading),
    };
    let is_whole = characters.unbounded();
    let each: Vec<_> = [
        is_cut
            .get()
            .then(|| count(characters.shown(usize::MAX), "character", "characters")),
        (nested.get() > 0 && !is_whole).then(|| format!("{TYPE_NESTING} {NESTED}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let each = (!each.is_empty()).then(|| each.join(" and "));
    let cut = match total {
        0 => characters.notice_of_each(&name, 1, 1, each),
        _ => members.notice_of_each(&name, total, returned, each),
    };
    let mut notices = vec![cut];
    let shown = paths::shown(project);
    let label = display.selected().unwrap_or(&name);
    let more = format!("see all with: {}", characters.command());
    let no_more = || "no --limit shows more".to_owned();
    for (cut, why, more) in [
        (
            long.get(),
            format!("a type has more than {TYPE_BYTES} bytes"),
            more,
        ),
        (
            if is_whole { nested.get() } else { 0 },
            format!("more than {WHOLE_TYPE_NESTING} types are nested"),
            no_more(),
        ),
        (
            recursive.get(),
            "a type without a name contains itself".to_owned(),
            no_more(),
        ),
    ] {
        if cut > 0 {
            display.mark_cut();
            notices.push(format!(
                "{shown}: {label}: {} cut at `{CUT}`, where {why}; {more}",
                count(cut, "type is", "types are"),
            ));
        }
    }
    if let Some(selected) = shorthands(result, &table.rows[..returned], config) {
        notices.push(format!("{shown}: {label}: {selected}"));
    }
    let failed: Vec<_> = table
        .rows
        .iter()
        .filter_map(|row| row.spelled.as_ref().err())
        .collect();
    if !failed.is_empty() {
        notices.push(format!(
            "{shown}: partial: {label}: {} of {} without an established type",
            failed.len(),
            count(total, "row", "rows"),
        ));
    }
    // Inside a type that has a spelling, which says `unsupported` there.
    let inside = result.issues.iter().filter(|issue| !failed.contains(issue));
    for issue in inside {
        notices.push(format!(
            "{shown}: partial: {label}: {}:{}:{}: {}",
            paths::place(Some(project), &issue.location.file),
            issue.location.start.line,
            issue.location.start.column,
            on_one_line(&issue.message)
        ));
    }
    Text {
        notice: lines(notices),
        body: body.join("\n"),
    }
}

/// What selects the shorthand properties of `rows`, whose positions select the
/// values instead. `config` is the request's `--project` spelling.
fn shorthands(result: &TypeResult, rows: &[TypeRow], config: &str) -> Option<String> {
    let mut shorthands = rows
        .iter()
        .filter_map(|row| Some((row.shorthand.as_ref()?, row.anchor.as_ref()?)));
    let (first, _) = shorthands.clone().next()?;
    let (which, one) = match shorthands.clone().count() {
        1 => (
            "the position of a shorthand property selects its value".to_owned(),
            "it",
        ),
        count => (
            format!("the positions of {count} shorthand properties select their values"),
            "one",
        ),
    };
    let file = |file: &str| paths::place(Some(&result.project), file);
    let named = shorthands
        .find_map(|(shorthand, anchor)| Some((shorthand.named.as_deref()?, &anchor.file)));
    Some(match named {
        Some((dotted, of)) => {
            let filters = ReferenceFilters::default();
            let argv = references::search(config, Selecting::In(of, dotted), &filters, file);
            let command = command_line::render(&argv);
            format!("{which}; search {} with: {command}", on_one_line(dotted))
        }
        None => {
            let on_a_use = references::on_a_use(&on_one_line(&first.name), one);
            format!("{which}; {on_a_use}, searches it")
        }
    })
}

/// Whether `line` is a row whose member no searched file declares.
pub(super) fn is_without_place(line: &str) -> bool {
    line.strip_prefix("- ")
        .is_some_and(|words| TypeRowLabel::read(words).is_some())
}
