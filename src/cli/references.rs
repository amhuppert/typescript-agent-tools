//! The forms of a reference answer: its JSON document, and its text (design,
//! step 4: "References in text"), the one owner of that text. The renderer
//! lays out a library answer, whose fields `typescript_parser::references`
//! defines; it makes no selection, grouping, or coverage decision, and
//! `super::delivery` decides where each form goes.
//!
//! Text names files as every operation's does (`super::paths`), so each
//! printed `FILE:LINE:COLUMN` in a searched file is an operand from the
//! directory the command ran in. A selected answer is a result, on
//! stdout or `-o`; an ambiguous or missing selection is a diagnostic on
//! stderr.
//!
//! A result shows at most its cap of occurrences, counted across groups in
//! the result's order (`super::delivery::Cap`), and of its gaps what
//! `super::gaps` does; every group, declaration, and the member hint are
//! always shown, and the header counts every occurrence.

use super::command_line;
use super::delivery::{self, Cap, Delivery, Display, Text, write_displayed, write_document};
use super::gaps;
use super::missed_members::{self, Following};
use super::navigation::on_one_line;
use super::paths::{self, place};
use super::registry::{CANDIDATES, FlagId, OCCURRENCES};
use super::selector;
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use typescript_parser::references::{
    DefinitionAnswer, DefinitionResult, DefinitionSelection, DefinitionSelectionFailure, Location,
    MemberSuggestion, NamedLocation, Occurrence, ReferenceAnchor, ReferenceAnswer,
    ReferenceFilters, ReferenceGroup, ReferenceOutcome, ReferenceQuery, ReferenceResult,
    ReferenceSelection, ReferenceSelectionFailure, Role, SomeAlternatives, SpelledNames,
};
use typescript_parser::source::SourcePosition;

/// A reference answer. Without `--json` its form is its text, unless
/// `pretty`: `--pretty` alone keeps the indented document references have
/// always written, analysis failures staying diagnostics (decisions.md,
/// step 4).
pub(crate) fn answer<'a>(
    answer: &'a ReferenceAnswer,
    config: &'a str,
    pretty: bool,
    display: &'a Display,
) -> Delivery<'a> {
    match answer {
        ReferenceAnswer::Selected(selected) => result(selected, config, pretty, display),
        ReferenceAnswer::Unselected(selection) => unselected(selection, config, pretty, display),
    }
}

/// A selection of no symbol, or of several, in the forms of [`answer`].
pub(super) fn unselected<'a>(
    selection: &'a ReferenceSelection,
    config: &'a str,
    pretty: bool,
    display: &'a Display,
) -> Delivery<'a> {
    let cap = display.cap(&CANDIDATES);
    let text = move || unselected_text(selection, config, cap).into();
    Delivery {
        code: delivery::UNSELECTED,
        text_is_result: false,
        document: Box::new(move |writer, pretty| {
            write_unselected(writer, selection, config, cap, pretty)
        }),
        text: (!pretty).then_some(Box::new(text)),
    }
}

/// A result of `Project::find_references`, which always selects, in the
/// forms of [`answer`].
pub(crate) fn result<'a>(
    result: &'a ReferenceResult,
    config: &'a str,
    pretty: bool,
    display: &'a Display,
) -> Delivery<'a> {
    let cap = display.cap(&OCCURRENCES);
    let text = move || result_text(result, config, display);
    Delivery {
        code: code(result),
        text_is_result: true,
        document: Box::new(move |writer, pretty| write_result(writer, result, cap, pretty)),
        text: (!pretty).then_some(Box::new(text)),
    }
}

/// How many of each group's occurrences a result shows: the first ones of
/// the result's order, up to its cap, and the total and number shown.
fn kept(result: &ReferenceResult, cap: Cap) -> (Vec<usize>, usize, usize) {
    let total = result
        .groups
        .iter()
        .map(|group| group.occurrences.len())
        .sum();
    let returned = cap.shown(total);
    let mut remaining = returned;
    let groups = result
        .groups
        .iter()
        .map(|group| {
            let shown = group.occurrences.len().min(remaining);
            remaining -= shown;
            shown
        })
        .collect();
    (groups, total, returned)
}

/// A result's document: exactly the result when it shows every occurrence,
/// and otherwise the result with each group's occurrences cut, and
/// `display` after its fields.
fn write_result(
    writer: &mut dyn std::io::Write,
    result: &ReferenceResult,
    cap: Cap,
    pretty: bool,
) -> std::io::Result<()> {
    let (groups, total, returned) = kept(result, cap);
    let Some(display) = cap.display(total, returned) else {
        return write_document(writer, result, pretty);
    };
    let mut shown = result.clone();
    for (group, kept) in shown.groups.iter_mut().zip(groups) {
        group.occurrences.truncate(kept);
    }
    write_displayed(writer, &shown, Some(display), pretty)
}

/// A miss's or an ambiguity's document: as the library gives it, with the
/// command of a miss (`next.argv`), and with the candidates its cap keeps.
fn write_unselected(
    writer: &mut dyn std::io::Write,
    selection: &ReferenceSelection,
    config: &str,
    cap: Cap,
    pretty: bool,
) -> std::io::Result<()> {
    if let ReferenceSelectionFailure::Ambiguous { candidates } = &selection.outcome {
        let returned = cap.shown(candidates.len());
        let display = cap.display(candidates.len(), returned);
        let mut shown = selection.clone();
        if let ReferenceSelectionFailure::Ambiguous { candidates } = &mut shown.outcome {
            candidates.truncate(returned);
        }
        return write_displayed(writer, &shown, display, pretty);
    }
    #[derive(Serialize)]
    struct Next<'a> {
        #[serde(flatten)]
        selection: &'a ReferenceSelection,
        #[serde(skip_serializing_if = "Option::is_none")]
        next: Option<serde_json::Value>,
    }
    let absolute = |file: &str| {
        paths::absolute(Some(&selection.project), file)
            .display()
            .to_string()
    };
    let next = nearer(selection, config, absolute).into_iter().next();
    let next = next.map(|(_, argv)| serde_json::json!({ "argv": argv }));
    write_document(writer, &Next { selection, next }, pretty)
}

/// A complete result exits 0, and a partial one 1.
fn code(result: &ReferenceResult) -> u8 {
    match result.outcome {
        ReferenceOutcome::Complete => 0,
        ReferenceOutcome::Partial => delivery::PARTIAL,
    }
}

/// The header, `CONFIG: SELECTION N groups, M occurrences in K files`, with
/// the FILE operand that narrowed the candidates, the filters that bounded
/// the occurrences, and the coverage; then what the answer leaves out, its
/// gaps and the members a bare name did not search, where a reader who stops
/// early still sees it; then each group, with the occurrences its cap keeps.
/// A cut is a notice, which no filter of the rows removes.
fn result_text(result: &ReferenceResult, config: &str, display: &Display) -> Text {
    let cap = display.cap(&OCCURRENCES);
    let project = &result.project;
    let occurrences = || result.groups.iter().flat_map(|group| &group.occurrences);
    let mut files: Vec<&str> = occurrences()
        .map(|occurrence| occurrence.location.file.as_str())
        .collect();
    files.sort_unstable();
    files.dedup();
    let mut text = format!(
        "{}: {}{}, {} in {}{}{}{}; coverage {}, {}",
        paths::shown(project),
        match &result.selected_member {
            Some(member) => only_member(project, &result.selection, member),
            None => subject(project, &result.selection, &result.alternatives),
        },
        count(result.groups.len(), "group", "groups"),
        count(occurrences().count(), "occurrence", "occurrences"),
        count(files.len(), "file", "files"),
        unsearched(result),
        narrowed(project, &result.selection),
        filtered(project, &result.filters),
        spelled(result.coverage.baseline),
        spelled(result.coverage.status),
    );
    let (gaps, gaps_cut) = gaps::text(project, &result.coverage.gaps, display);
    text.push_str(&gaps);
    member_text(&mut text, result, config);
    let (kept, total, returned) = kept(result, cap);
    for (index, (group, kept)) in result.groups.iter().zip(kept).enumerate() {
        group_text(&mut text, project, index + 1, group, kept);
    }
    Text {
        notice: delivery::lines([
            gaps_cut,
            cap.notice(&paths::shown(project), total, returned),
        ]),
        body: text,
    }
}

/// How a result's header names its selection: `` `NAME` ``, with how many
/// alternatives of a union have what it names, or `at FILE:LINE:COLUMN:`, each
/// followed by a space.
fn subject(
    project: &Path,
    selection: &ReferenceQuery,
    alternatives: &[SomeAlternatives],
) -> String {
    match selection {
        ReferenceQuery::Name { name, .. } => match missed_members::some(name, alternatives) {
            Some(some) => format!("`{name}`{some}: "),
            None => format!("`{name}` "),
        },
        ReferenceQuery::At { file, position } => {
            format!("at {}: ", position_text(project, file, *position))
        }
    }
}

/// How a result's header names the one member that has the name asked for, by
/// the position that selects it: `` `NAME` names one member, SELECTOR at
/// FILE:LINE:COLUMN: ``.
fn only_member(project: &Path, selection: &ReferenceQuery, member: &MemberSuggestion) -> String {
    let ReferenceQuery::Name { name, .. } = selection else {
        unreachable!("only a name selects a member without its position");
    };
    let selector = match &member.selector {
        Some(selector) => format!("{selector} at "),
        None => "at ".to_owned(),
    };
    let search = member.search.as_ref();
    let place = anchor_text(project, search.expect("a position selects the member"));
    format!("{} names one member, {selector}{place}: ", named(name))
}

/// `group N: NAME, declared at FILE:LINE:COLUMN, …`, then the first `kept`
/// of its occurrences. A group is named by its first declaration, or
/// without one by its first occurrence.
fn group_text(
    text: &mut String,
    project: &Path,
    number: usize,
    group: &ReferenceGroup,
    kept: usize,
) {
    let name = match (group.declarations.first(), group.occurrences.first()) {
        (Some(declaration), _) => declaration.name.as_str(),
        (None, Some(occurrence)) => occurrence.name.as_str(),
        (None, None) => "",
    };
    let shown = on_one_line(name);
    let _ = write!(text, "\ngroup {number}: {shown}");
    for (index, declaration) in group.declarations.iter().enumerate() {
        text.push_str(if index == 0 { ", declared at " } else { ", " });
        text.push_str(&location_text(project, &declaration.location));
    }
    occurrences_text(text, project, name, &group.occurrences[..kept]);
}

/// The rows of a group's occurrences, those its cap keeps: those of each file
/// together in the order the result first names the file, and each file's in
/// the result's order.
fn occurrences_text(text: &mut String, project: &Path, name: &str, occurrences: &[Occurrence]) {
    let mut files: Vec<Vec<&Occurrence>> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    for occurrence in occurrences {
        let at = *index
            .entry(occurrence.location.file.as_str())
            .or_insert_with(|| {
                files.push(Vec::new());
                files.len() - 1
            });
        files[at].push(occurrence);
    }
    for occurrence in files.into_iter().flatten() {
        let Occurrence {
            location,
            roles,
            name: here,
            ..
        } = occurrence;
        row_text(text, project, location, roles, here, name);
    }
}

/// `FILE:LINE:COLUMN ROLES NAME`, a place where the symbol of a group is
/// named, with the spelling there in parentheses before the name of the group
/// when it has another. A filter of several groups tells their rows apart by
/// that name. This is the only place these rows are written, so that
/// `super::search_line` reads those of every operation.
fn row_text(
    text: &mut String,
    project: &Path,
    location: &Location,
    roles: &[Role],
    here: &str,
    name: &str,
) {
    let roles: Vec<String> = roles.iter().map(spelled).collect();
    let place = location_text(project, location);
    let _ = write!(text, "\n{place} {}", roles.join(", "));
    if here != name {
        let _ = write!(text, " ({})", on_one_line(here));
    }
    let _ = write!(text, " {}", on_one_line(name));
}

/// `; N members named NAME not searched` in the header, when members have the
/// name of the declarations that a search is about.
fn unsearched(result: &ReferenceResult) -> String {
    let members = match &result.unsearched_members.count {
        0 => return String::new(),
        members => count(*members, "member", "members"),
    };
    let named = match &result.selection {
        ReferenceQuery::Name { name, .. } => format!(" named {}", on_one_line(name)),
        ReferenceQuery::At { .. } => String::new(),
    };
    format!("; {members}{named} not searched")
}

/// The command that searches one of those members with the request's filters,
/// the first that has a selector to call it by, and then those that no position
/// on them selects. Each stands on a line of its own, indented as all are that
/// name a place without being a row.
fn member_text(text: &mut String, result: &ReferenceResult, config: &str) {
    let members = &result.unsearched_members.selectors;
    let project = &result.project;
    let searched: Vec<_> = members
        .iter()
        .filter_map(|member| Some((member.search.as_ref()?, member.selector.as_deref())))
        .collect();
    let named = searched.iter().find(|(_, selector)| selector.is_some());
    if let Some((anchor, selector)) = named.or(searched.first()) {
        let called = match (selector, searched.len()) {
            (Some(selector), _) => on_one_line(selector),
            (None, 1) => "it".to_owned(),
            (None, _) => "one".to_owned(),
        };
        let shown = |file: &str| place(Some(project), file);
        let at = At(&anchor.file, anchor.position);
        let argv = search(config, at, &result.filters, shown);
        let command = command_line::render(&argv);
        let _ = write!(text, "\n  search {called} with: {command}");
    }
    if let ReferenceQuery::Name { name, .. } = &result.selection {
        shorthand_text(text, project, name, members, config, &result.filters);
    }
}

/// `  a shorthand property declares NAME at FILE:LINE:COLUMN; …`: which of
/// `members` no position on them selects, and what does. The name of one is a use
/// of its value there, so the command names the first whose object has a name.
fn shorthand_text(
    text: &mut String,
    project: &Path,
    name: &str,
    members: &[MemberSuggestion],
    config: &str,
    filters: &ReferenceFilters,
) {
    let mut shorthand = members.iter().filter(|member| member.search.is_none());
    let Some(first) = shorthand.next() else {
        return;
    };
    let place = anchor_text(project, &first.anchor);
    let name = on_one_line(name);
    let (declare, one) = match 1 + shorthand.count() {
        1 => (format!("a shorthand property declares {name} at"), "it"),
        count => (
            format!("{count} shorthand properties declare {name}, the first at"),
            "one",
        ),
    };
    let _ = write!(text, "\n  {declare} {place}; ");
    let selected = members
        .iter()
        .find_map(|member| Some((member.named.as_deref()?, &member.file)));
    let _ = match selected {
        Some((dotted, file)) => {
            let argv = search(config, In(file, dotted), filters, |file| {
                paths::place(Some(project), file)
            });
            let called = on_one_line(dotted);
            write!(
                text,
                "search {called} with: {}",
                command_line::render(&argv)
            )
        }
        None => write!(text, "{}, searches it", on_a_use(&name, one)),
    };
}

/// The position that selects `one` shorthand property.
pub(super) fn on_a_use(name: &str, one: &str) -> String {
    format!("a position on a use of {one}, such as x.{name}")
}

/// What a command of [`search`] selects by.
pub(super) enum Selecting<'a> {
    At(&'a str, SourcePosition),
    Name(&'a str),
    /// The name in a file.
    In(&'a str, &'a str),
}
use Selecting::{At, In, Name};

/// The reference search of a selection with the filters of a request, as it
/// spelled `--project` and naming no transport, so that the service's and a
/// direct answer print the same command. `named` gives a file its name.
pub(super) fn search(
    config: &str,
    selecting: Selecting,
    filters: &ReferenceFilters,
    named: impl Fn(&str) -> String,
) -> Vec<String> {
    let mut argv = vec![
        "tsparse".to_string(),
        FlagId::References.to_string(),
        FlagId::Project.to_string(),
        config.to_string(),
    ];
    match selecting {
        At(file, SourcePosition { line, column }) => argv.extend([
            FlagId::At.to_string(),
            format!("{}:{line}:{column}", named(file)),
        ]),
        Name(name) => argv.extend([FlagId::Name.to_string(), name.to_string()]),
        In(file, name) => argv.extend(selector::naming(&named(file), name)),
    }
    for (flag, value) in filter_flags(filters, named) {
        argv.push(flag.to_string());
        argv.extend(value);
    }
    argv
}

/// The searches that find more than a miss did, the nearest first, each with
/// what it is for: the symbol at the first place that has the name, and the
/// name without the file that lacks it.
fn nearer(
    selection: &ReferenceSelection,
    config: &str,
    named: impl Fn(&str) -> String + Copy,
) -> Vec<(String, Vec<String>)> {
    let ReferenceSelectionFailure::NotFound {
        spelled,
        declared_elsewhere,
        member,
        ..
    } = &selection.outcome
    else {
        return Vec::new();
    };
    if let (Some(member), ReferenceQuery::Name { name, file }) = (member, &selection.selection) {
        let following = following(selection, config, name, file.as_deref());
        return missed_members::commands(member, &following, named);
    }
    let mut searches = Vec::new();
    if let Some(anchor) = spelled.as_ref().and_then(|spelled| spelled.search.as_ref()) {
        searches.push((
            "search the symbol at the first".to_owned(),
            search(
                config,
                At(&anchor.file, anchor.position),
                &selection.filters,
                named,
            ),
        ));
    }
    if let ReferenceQuery::Name {
        name,
        file: Some(file),
    } = &selection.selection
        && *declared_elsewhere
    {
        searches.push((
            format!(
                "another file declares it; search without {}",
                file_text(&selection.project, file)
            ),
            search(config, Name(name), &selection.filters, named),
        ));
    }
    searches
}

/// What the commands after a miss of `name` in `file` repeat of the request.
fn following<'a>(
    selection: &'a ReferenceSelection,
    config: &'a str,
    name: &'a str,
    file: Option<&'a Path>,
) -> Following<'a> {
    Following {
        operation: FlagId::References,
        project: &selection.project,
        config,
        name,
        file,
        filters: &selection.filters,
    }
}

/// A selection that selected no symbol or several, naming the selection.
/// Several are listed by the anchor that selects each, up to `cap`. A miss says
/// how often the searched files have the name, and the searches that find more.
fn unselected_text(selection: &ReferenceSelection, config: &str, cap: Cap) -> String {
    let project = &selection.project;
    let mut text = format!("{}: ", paths::shown(project));
    match &selection.outcome {
        ReferenceSelectionFailure::NotFound {
            spelled,
            declared_elsewhere,
            unsearched_members,
            member,
            ..
        } => {
            if let (Some(member), ReferenceQuery::Name { name, file }) =
                (member, &selection.selection)
            {
                let following = following(selection, config, name, file.as_deref());
                text.push_str(&missed_members::text(member, &following));
                return text;
            }
            text.push_str(&miss(project, &selection.selection, spelled.as_ref()));
            let is_name = matches!(&selection.selection, ReferenceQuery::Name { name, .. } if !name.contains('.'));
            if is_name && spelled.is_none() && !declared_elsewhere {
                text.push_str(", and no name in the searched files is spelled so");
            }
            if let Some(SpelledNames {
                tried: Some(tried),
                count,
                ..
            }) = spelled
            {
                let _ = write!(
                    text,
                    "\n  the first {tried} of {count} places select no symbol"
                );
            }
            let shown = |file: &str| place(Some(project), file);
            for (what, argv) in nearer(selection, config, shown) {
                let _ = write!(text, "\n  {what} with: {}", command_line::render(&argv));
            }
            if let ReferenceQuery::Name { name, .. } = &selection.selection {
                shorthand_text(
                    &mut text,
                    project,
                    name,
                    &unsearched_members.selectors,
                    config,
                    &selection.filters,
                );
            }
        }
        ReferenceSelectionFailure::Ambiguous { candidates } => {
            let subject = match &selection.selection {
                ReferenceQuery::Name { name, .. } => named(name),
                ReferenceQuery::At { file, position } => {
                    format!("at {}", position_text(project, file, *position))
                }
            };
            let placed = candidates.iter().filter(|one| one.anchor.is_some());
            let _ = write!(
                text,
                "{subject} matches {}{}; {}",
                count(candidates.len(), "symbol", "symbols"),
                narrowed(project, &selection.selection),
                missed_members::select_one(placed.count(), candidates.len()),
            );
            let shown = cap.shown(candidates.len());
            for candidate in &candidates[..shown] {
                let (place, selector) = match (&candidate.anchor, &candidate.selector) {
                    (Some(anchor), Some(selector)) => {
                        (anchor_text(project, anchor), on_one_line(selector))
                    }
                    (Some(anchor), None) => {
                        (anchor_text(project, anchor), "(position only)".to_owned())
                    }
                    (None, _) => {
                        let declared = candidate.declarations.first();
                        let place = match declared {
                            Some(declared) => location_text(project, &declared.location),
                            None => place(Some(project), &candidate.file),
                        };
                        // What a bare name lists without a position is one.
                        let what = match &selection.selection {
                            ReferenceQuery::Name { name, .. } if name.contains('.') => {
                                "no position on it"
                            }
                            _ => "shorthand property",
                        };
                        let last = declared.map(|declared| declared.name.as_str());
                        let selects = missed_members::selects(
                            project,
                            missed_members::in_file(candidate.named.as_ref()),
                            last.unwrap_or("member"),
                        );
                        (place, format!("({what}: {selects})"))
                    }
                };
                let _ = write!(text, "\n  {place} {selector}");
            }
            cap.end(&mut text, candidates.len(), shown, None, None);
        }
    }
    text
}

/// What a selection of no symbol says of itself.
fn miss(project: &Path, selection: &ReferenceQuery, spelled: Option<&SpelledNames>) -> String {
    let name = match selection {
        ReferenceQuery::At { file, position } => {
            return format!(
                "no name is at {}, so nothing was searched; give a position in the name of a symbol",
                position_text(project, file, *position)
            );
        }
        ReferenceQuery::Name { name, .. } => name,
    };
    // Only a declaration has a dotted name.
    let what = match name.contains('.') {
        true => "declaration",
        false => "declaration, import, or export",
    };
    let narrowed = narrowed(project, selection);
    let mut text = format!("no {what} matches {}{narrowed}", named(name));
    if let Some(SpelledNames {
        file,
        count: places,
        ..
    }) = spelled
    {
        let there = match file {
            Some(_) => "there",
            None => "in the searched files",
        };
        let places = count(*places, "place", "places");
        let which = match narrowed.is_empty() {
            true => ", which",
            false => "; the name",
        };
        let _ = write!(text, "{which} is spelled at {places} {there}");
    }
    text
}

/// `` `NAME` ``, on one line.
pub(super) fn named(name: &str) -> String {
    format!("`{}`", on_one_line(name))
}

/// A definition answer (design, "Result" and "Member positions"): a result
/// is text on stdout or `-o`, exiting 0; a missing selection or a member
/// position is a diagnostic on stderr, or its document, exiting 1, so that a
/// selection of nothing never reads as no declaration. `config` is the request's
/// `--project` spelling, which the command a member position names repeats.
pub(crate) fn definition<'a>(answer: &'a DefinitionAnswer, config: &'a str) -> Delivery<'a> {
    Delivery {
        code: match answer {
            DefinitionAnswer::Selected(_) => 0,
            DefinitionAnswer::Unselected(_) => delivery::UNSELECTED,
        },
        text_is_result: matches!(answer, DefinitionAnswer::Selected(_)),
        document: Box::new(move |writer, pretty| match answer {
            DefinitionAnswer::Selected(result) => write_document(writer, result, pretty),
            DefinitionAnswer::Unselected(selection) => match &selection.outcome {
                DefinitionSelectionFailure::Member { .. } => {
                    #[derive(Serialize)]
                    struct Next<'a> {
                        #[serde(flatten)]
                        selection: &'a DefinitionSelection,
                        next: serde_json::Value,
                    }
                    let next = Next {
                        selection,
                        next: serde_json::json!({
                            "argv": member_search(selection, config, |file| {
                                paths::absolute(Some(&selection.project), file)
                                    .display()
                                    .to_string()
                            }),
                        }),
                    };
                    write_document(writer, &next, pretty)
                }
                DefinitionSelectionFailure::NotFound => write_document(writer, selection, pretty),
            },
        }),
        text: delivery::text(move || match answer {
            DefinitionAnswer::Selected(result) => definition_text(result),
            DefinitionAnswer::Unselected(selection) => {
                unselected_definition_text(selection, config)
            }
        }),
    }
}

/// The header, `CONFIG: SELECTION N groups, M declarations` with the FILE
/// operand that narrowed the candidates, then each group, named by its first
/// declaration, with one `FILE:LINE:COLUMN` per declaration and, where a
/// declaration is spelled otherwise, that spelling in parentheses. Every
/// group and declaration is shown.
fn definition_text(result: &DefinitionResult) -> String {
    let project = &result.project;
    let declarations = result
        .groups
        .iter()
        .map(|group| group.declarations.len())
        .sum();
    let mut text = format!(
        "{}: {}{}, {}{}",
        paths::shown(project),
        subject(project, &result.selection, &[]),
        count(result.groups.len(), "group", "groups"),
        count(declarations, "declaration", "declarations"),
        narrowed(project, &result.selection),
    );
    for (index, group) in result.groups.iter().enumerate() {
        let name = group
            .declarations
            .first()
            .map_or("", |declaration| declaration.name.as_str());
        let _ = write!(text, "\ngroup {}: {}", index + 1, on_one_line(name));
        for declaration in &group.declarations {
            let NamedLocation {
                location,
                name: here,
            } = declaration;
            row_text(
                &mut text,
                project,
                location,
                &[Role::Declaration],
                here,
                name,
            );
        }
    }
    text
}

/// The diagnostic of a definition that selected no declaration: at a
/// member position, the member and the search that finds its declarations;
/// at a position in no identifier, what a definition follows; and for a name,
/// what it searched.
fn unselected_definition_text(selection: &DefinitionSelection, config: &str) -> String {
    let project = &selection.project;
    let at = match &selection.selection {
        ReferenceQuery::At { file, position } => position_text(project, file, *position),
        ReferenceQuery::Name { .. } => paths::shown(project),
    };
    match (&selection.outcome, &selection.selection) {
        (DefinitionSelectionFailure::Member { name }, _) => format!(
            "{at}: `{name}{}{}",
            is_a_member(),
            command_line::render(&member_search(selection, config, |file| {
                place(Some(project), file)
            }))
        ),
        (DefinitionSelectionFailure::NotFound, ReferenceQuery::At { .. }) => {
            format!("{at}: {}", no_identifier())
        }
        (DefinitionSelectionFailure::NotFound, ReferenceQuery::Name { name, .. }) => format!(
            "{at}: no declaration, import, or export matches `{name}`{}",
            narrowed(project, &selection.selection)
        ),
    }
}

fn no_identifier() -> String {
    format!(
        "no identifier is at this position; {} follows identifiers, not keywords or string literals",
        FlagId::Definition
    )
}

/// What follows the name of a member in the message about its position.
fn is_a_member() -> String {
    format!(
        "` is a member, which {} does not follow; find its declarations with: ",
        FlagId::Definition
    )
}

/// Whether `message`, which stands after a position, is that of a definition
/// that did not follow what is there (`unselected_definition_text`).
pub(super) fn is_not_followed(message: &str) -> bool {
    let of_member = || message.strip_prefix('`')?.split_once(&is_a_member());
    message == no_identifier() || of_member().is_some()
}

/// The reference search of the member at the position of a selection that a
/// definition did not follow. `named` gives a file its name.
fn member_search(
    selection: &DefinitionSelection,
    config: &str,
    named: impl Fn(&str) -> String,
) -> Vec<String> {
    let ReferenceQuery::At { file, position } = &selection.selection else {
        unreachable!("a name selects no member of a definition");
    };
    let at = At(&file.to_string_lossy(), *position);
    search(config, at, &ReferenceFilters::default(), named)
}

/// `; candidates narrowed to FILE` when the FILE operand narrowed a name's
/// candidates, so no group cannot read as no reference.
fn narrowed(project: &Path, selection: &ReferenceQuery) -> String {
    match selection {
        ReferenceQuery::Name {
            file: Some(file), ..
        } => format!("; candidates narrowed to {}", file_text(project, file)),
        ReferenceQuery::Name { file: None, .. } | ReferenceQuery::At { .. } => String::new(),
    }
}

/// What `--no-tests` leaves out (`FileClass::NO_TESTS`), as text says it.
pub(super) const NO_TESTS: &str = "tests and stories";

/// `; filtered by FLAGS`, naming each reporting filter the result echoes,
/// so that an occurrence count it bounded cannot read as every occurrence.
pub(super) fn filtered(project: &Path, filters: &ReferenceFilters) -> String {
    let flags: Vec<String> = filter_flags(filters, |file| place(Some(project), file))
        .into_iter()
        .map(|(flag, value)| match (flag, value) {
            (_, Some(value)) => format!("{flag} {value}"),
            (FlagId::NoTests, None) => format!("{flag} ({NO_TESTS})"),
            (_, None) => flag.to_string(),
        })
        .collect();
    if flags.is_empty() {
        String::new()
    } else {
        format!("; filtered by {}", flags.join(", "))
    }
}

/// The flags, each with its value, that ask for `filters`, in the order
/// help lists them. `named` gives a file its name.
fn filter_flags(
    filters: &ReferenceFilters,
    named: impl Fn(&str) -> String,
) -> Vec<(FlagId, Option<String>)> {
    let mut flags = Vec::new();
    if filters.calls {
        flags.push((FlagId::Calls, None));
    }
    if filters.writes {
        flags.push((FlagId::Writes, None));
    }
    if filters.exclude_tests {
        flags.push((FlagId::NoTests, None));
    }
    if let Some(file) = &filters.file {
        flags.push((FlagId::File, Some(named(&file.to_string_lossy()))));
    }
    flags
}

/// A selection's or filter's file, which the library echoes as `Location::file` names
/// files: text, so this conversion is exact.
pub(super) fn file_text(project: &Path, file: &Path) -> String {
    place(Some(project), &file.to_string_lossy())
}

/// A selection's `FILE:LINE:COLUMN`.
fn position_text(project: &Path, file: &Path, position: SourcePosition) -> String {
    format!(
        "{}:{}:{}",
        file_text(project, file),
        position.line,
        position.column
    )
}

/// The `FILE:LINE:COLUMN` that selects what `anchor` is.
fn anchor_text(project: &Path, anchor: &ReferenceAnchor) -> String {
    position_text(project, Path::new(&anchor.file), anchor.position)
}

pub(super) fn location_text(project: &Path, location: &Location) -> String {
    format!(
        "{}:{}:{}",
        place(Some(project), &location.file),
        location.start.line,
        location.start.column
    )
}

/// `N noun`, singular for one.
pub(super) fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
}

/// The name the document gives `value`, a unit variant, so that text and
/// JSON spell it alike.
pub(super) fn spelled(value: impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        other => unreachable!("a unit variant serializes as its name: {other:?}"),
    }
}
