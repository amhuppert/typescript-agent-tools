//! The rows of `--references --summary` (`docs/agent-reading-design.md`, "4.
//! Who uses these"): one for each symbol that the selections of a request
//! name, as text or as `--jsonl`, in the order of the selections. The library
//! counts (`typescript_parser::uses`); this file words the counts and says once
//! what the rows share.
//!
//! A row begins as every row of this tool does, `FILE:LINE:COLUMN NAME`, so
//! that it is input for `--show -` and `--references -` (`name_in_row`,
//! `declared_in_row`).

use super::delivery::{self, Delivered, Ended, Stream};
use super::gaps;
use super::navigation::on_one_line;
use super::paths;
use super::references::{count, file_text, filtered, location_text, spelled};
use super::registry::{FlagId, SYMBOLS};
use super::request::Query;
use super::selections::{self, Answered, Reply};
use super::selector;
use serde::Serialize;
use std::fmt::Write as _;
use std::path::Path;
use typescript_parser::file_class::FileClass;
use typescript_parser::navigation::ShowOutcome;
use typescript_parser::project::ProjectResponse;
use typescript_parser::references::{
    Location, ReferenceAnchor, ReferenceBaseline, ReferenceCoverage, ReferenceFilters,
    ReferenceOutcome, ReferenceSelectionFailure,
};
use typescript_parser::selections::Site;
use typescript_parser::uses::{CountedUses, SymbolUses, UnsearchedMember, Uses, UsesAnswer};

/// How many selections or files a notice names.
const NAMED: usize = 5;

/// How many places a row lists of a selection that has several.
const PLACES: usize = 3;

/// What a row has for a count where the filters leave no file to search.
const NO_FILE: &str = "no file searched: ";

/// What stands before the place of a declaration that a row does not begin
/// with.
const DECLARED: [&str; 2] = ["re-exports ", "declared at "];

/// What stands for the place of a symbol that no searched file names, as in a
/// member table.
const NO_PLACE: &str = "-";

/// What the row of a symbol says where every name of it is one of another too.
const NOT_ALONE: &str = "no position selects it alone";

/// One row.
enum Row<'a> {
    Counted(&'a CountedUses, &'a SymbolUses),
    Failed(Failed),
}

/// A selection without a count.
struct Failed {
    label: String,
    state: State,
    /// On one line.
    why: String,
}

/// What became of it, in the words of its row and of the first line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    NotFound,
    Failed,
    Unsearched,
}

impl State {
    const ALL: [Self; 3] = [Self::NotFound, Self::Failed, Self::Unsearched];

    fn word(self) -> &'static str {
        match self {
            Self::NotFound => "not found",
            Self::Failed => "failed",
            Self::Unsearched => "not searched",
        }
    }
}

impl Failed {
    /// `SELECTOR  STATE: WHY`.
    fn text(&self) -> String {
        format!("{}  {}: {}", self.label, self.state.word(), self.why)
    }
}

/// Whether `line` is the row of a selection without a count.
pub(super) fn is_failed(line: &str) -> bool {
    State::ALL.into_iter().any(|state| {
        let words = format!("  {}: ", state.word());
        let row = line.split_once(&words);
        row.is_some_and(|(label, _)| selector::selections(label).is_ok())
    })
}

/// Deliver the rows of `answered`, below the `notices` of the selections that
/// have none.
pub(super) fn deliver(
    query: &Query,
    filters: &ReferenceFilters,
    answered: &[Answered],
    notices: Vec<String>,
) -> Result<(), Delivered> {
    match stream(query, filters, answered, notices) {
        Ok(stream) => stream.end(),
        Err(Ended(end)) => end,
    }
}

fn stream<'a>(
    query: &'a Query,
    filters: &ReferenceFilters,
    answered: &[Answered],
    notices: Vec<String>,
) -> Result<Stream<'a>, Ended> {
    let config = query.target.project().expect("a project is searched");
    let name = paths::shown(&paths::project(config));
    let is_json = query.display.layout.jsonl;
    let mut rows = Vec::new();
    let mut stars = Vec::new();
    let mut code = 0;
    for one in answered {
        match &one.answer {
            Reply::Answer(Ok(ProjectResponse::Uses(uses)))
                if let UsesAnswer::Counted(uses) = &**uses =>
            {
                if uses.coverage.status == ReferenceOutcome::Partial {
                    code = code.max(delivery::PARTIAL);
                }
                rows.extend(uses.symbols.iter().map(|symbol| Row::Counted(uses, symbol)));
            }
            Reply::Answer(Ok(ProjectResponse::Exports(exports))) => {
                if exports.stars > 0 {
                    stars.push((exports.stars, &*one.asked.label));
                }
                if exports.count == 0 {
                    code = code.max(delivery::UNSELECTED);
                    let by_name = if exports.stars > 0 { " by name" } else { "" };
                    rows.push(Row::Failed(Failed {
                        label: one.asked.label.clone(),
                        state: State::NotFound,
                        why: format!("the file exports nothing{by_name}"),
                    }));
                }
            }
            _ => {
                let (exit, failed) = failed(query, &name, one);
                code = code.max(exit);
                rows.push(Row::Failed(failed));
            }
        }
    }
    let shared = Shared::of(&rows);
    let mut head = first_line(&name, filters, &rows, &shared);
    let mut gaps_cut = String::new();
    if let Some((project, coverage)) = shared.coverage {
        let (gaps, cut) = gaps::text(project, &coverage.gaps, &query.display);
        head.push_str(&gaps);
        gaps_cut = cut;
    }
    let cap = query.display.cap(&SYMBOLS);
    let listed: Vec<&Row> = match is_json {
        true => rows
            .iter()
            .filter(|row| matches!(row, Row::Counted(..)))
            .collect(),
        false => rows.iter().collect(),
    };
    let shown = &listed[..cap.shown(listed.len())];
    let mut stream = Stream::new(query.route());
    let mut notices = notices;
    notices.extend([
        stars_text(&name, &stars),
        gaps_cut,
        cap.notice(&name, listed.len(), shown.len()),
    ]);
    let mut lines: Vec<String> = Vec::with_capacity(shown.len() + 1);
    if is_json {
        for row in &rows {
            if let Row::Failed(failed) = row {
                stream.notice(&failed.text());
            }
        }
        // The rows of JSON say that they are partial, and not why.
        if code != 0 && shared.is_partial {
            stream.notice(&head);
        }
    } else {
        lines.push(head);
    }
    for notice in notices.iter().filter(|notice| !notice.is_empty()) {
        stream.notice(notice);
    }
    stream.exits(code);
    lines.extend(shown.iter().map(|row| match row {
        Row::Counted(uses, symbol) if is_json => json(uses, symbol),
        Row::Counted(uses, symbol) => text(uses, symbol, &shared),
        Row::Failed(failed) => failed.text(),
    }));
    if !lines.is_empty() {
        stream.lines(&lines)?;
    }
    Ok(stream)
}

/// Why `one` has no count, and its exit code.
fn failed(query: &Query, config: &str, one: &Answered) -> (u8, Failed) {
    let delivery = selections::unanswered(query, one);
    let code = delivery.code;
    let message = delivery.text.map_or_else(String::new, |text| {
        let delivery::Text { notice, body } = text();
        if body.is_empty() { notice } else { body }
    });
    let mut lines = message.lines();
    let first = lines.next().unwrap_or_default();
    let mut why = first
        .strip_prefix(&format!("{config}: "))
        .unwrap_or(first)
        .to_owned();
    let state = match &one.answer {
        Reply::Unreached(_) => {
            // The notice of all such selections says which limit it was.
            "a limit ended the request first".clone_into(&mut why);
            State::Unsearched
        }
        Reply::Answer(Ok(ProjectResponse::Uses(uses))) => match &**uses {
            UsesAnswer::Unselected(selection) => match &selection.outcome {
                ReferenceSelectionFailure::NotFound { .. } => State::NotFound,
                ReferenceSelectionFailure::Ambiguous { candidates } => {
                    let places: Vec<&str> = lines.take(PLACES).map(str::trim).collect();
                    let more = if candidates.len() > PLACES {
                        ", …"
                    } else {
                        ""
                    };
                    let _ = write!(why, ": {}{more}", places.join(", "));
                    State::Failed
                }
            },
            UsesAnswer::Counted(_) => unreachable!("it has a count"),
        },
        Reply::Answer(Ok(ProjectResponse::Show(show)))
            if matches!(show.outcome, ShowOutcome::NotFound { .. }) =>
        {
            State::NotFound
        }
        Reply::Refused(_) | Reply::Answer(_) => State::Failed,
    };
    let label = one.asked.label.clone();
    (code, Failed { label, state, why })
}

/// What most rows have, which is said once.
struct Shared<'a> {
    /// The coverage of the most of them, and the project that names its files;
    /// `None` where nothing was counted.
    coverage: Option<(&'a Path, &'a ReferenceCoverage)>,
    /// How many rows have another.
    others: usize,
    /// The searches that the rows come from, in the order of their names.
    baselines: Vec<ReferenceBaseline>,
    /// Whether any row is partial.
    is_partial: bool,
}

/// Whether two coverages say the same: a search for a member is complete as
/// one for another name is.
fn is_same(a: &ReferenceCoverage, b: &ReferenceCoverage) -> bool {
    a.status == b.status && a.gaps == b.gaps
}

impl<'a> Shared<'a> {
    fn of(rows: &[Row<'a>]) -> Self {
        let mut known: Vec<(&'a CountedUses, usize)> = Vec::new();
        let mut baselines = Vec::new();
        for row in rows {
            let Row::Counted(uses, _) = row else { continue };
            for baseline in [ReferenceBaseline::Lexical, ReferenceBaseline::Member] {
                if uses.coverage.baseline == baseline && !baselines.contains(&baseline) {
                    baselines.push(baseline);
                }
            }
            match known
                .iter_mut()
                .find(|(other, _)| is_same(&other.coverage, &uses.coverage))
            {
                Some((_, count)) => *count += 1,
                None => known.push((*uses, 1)),
            }
        }
        baselines.sort_by_key(|baseline| *baseline == ReferenceBaseline::Member);
        let all: usize = known.iter().map(|(_, count)| count).sum();
        let is_partial = known
            .iter()
            .any(|(uses, _)| uses.coverage.status == ReferenceOutcome::Partial);
        // The first of those that the most rows have.
        let most = known.into_iter().rev().max_by_key(|(_, count)| *count);
        Self {
            coverage: most.map(|(uses, _)| (&*uses.project, &uses.coverage)),
            others: most.map_or(0, |(_, count)| all - count),
            baselines,
            is_partial,
        }
    }
}

/// `CONFIG: N symbols: A without uses, B not found; coverage …`. N counts the
/// rows, also those of selections that failed.
fn first_line(config: &str, filters: &ReferenceFilters, rows: &[Row], shared: &Shared) -> String {
    let uses = if filters.calls { "calls" } else { "uses" };
    let none = |status: ReferenceOutcome| {
        let is_none = |row: &&Row| {
            matches!(row, Row::Counted(uses, symbol)
                if symbol.uses.count() == 0
                    && symbol.uses.is_searched()
                    && uses.coverage.status == status)
        };
        rows.iter().filter(is_none).count()
    };
    let in_state = |state: State| {
        let is_in = |row: &&Row| match row {
            Row::Failed(failed) => failed.state == state,
            Row::Counted(_, symbol) => state == State::Unsearched && !symbol.uses.is_searched(),
        };
        (rows.iter().filter(is_in).count(), state.word().to_owned())
    };
    let parts = [
        (none(ReferenceOutcome::Complete), format!("without {uses}")),
        (
            none(ReferenceOutcome::Partial),
            format!("with no {uses} found"),
        ),
    ];
    let parts: Vec<String> = parts
        .into_iter()
        .chain(State::ALL.map(in_state))
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| format!("{count} {what}"))
        .collect();
    let mut text = format!("{config}: {}", count(rows.len(), "symbol", "symbols"));
    if !parts.is_empty() {
        let _ = write!(text, ": {}", parts.join(", "));
    }
    if let Some((project, coverage)) = shared.coverage {
        let baselines: Vec<String> = shared.baselines.iter().map(spelled).collect();
        let _ = write!(
            text,
            "{}; coverage {}, {}",
            filtered(project, filters),
            baselines.join(" and "),
            spelled(coverage.status),
        );
        if shared.others > 0 {
            let _ = write!(text, ", except {}", count(shared.others, "row", "rows"));
        }
    }
    text
}

/// `FILE:LINE:COLUMN NAME  N uses: 1 own, …; 2 imports, …; …`, one line that
/// `name_in_row` and `declared_in_row` read.
fn text(answer: &CountedUses, symbol: &SymbolUses, shared: &Shared) -> String {
    let CountedUses {
        project,
        filters,
        coverage,
        ..
    } = answer;
    let uses = &symbol.uses;
    let is_partial = coverage.status == ReferenceOutcome::Partial;
    let (one, many) = match filters.calls {
        true => ("call", "calls"),
        false => ("use", "uses"),
    };
    let mut parts = vec![match uses.count() {
        _ if !uses.is_searched() => format!("{NO_FILE}{}", left_out(project, filters)),
        0 if is_partial => format!("no {many} found, partial"),
        0 => format!("no {many}"),
        all => {
            let counts = uses.by_file().into_iter().filter_map(|(class, count)| {
                let count = count.filter(|&count| count > 0)?;
                Some(format!("{count} {}", class.map_or("own", word)))
            });
            let counts: Vec<String> = counts.collect();
            format!("{}: {}", count(all, one, many), counts.join(", "))
        }
    }];
    let others = [
        (uses.imports, "import", "imports"),
        (uses.re_exports, "re-export", "re-exports"),
        (uses.literals, "literal", "literals"),
    ];
    let others: Vec<String> = others
        .into_iter()
        .filter_map(|(found, one, many)| {
            let found = found.filter(|&found| found > 0)?;
            Some(count(found, one, many))
        })
        .collect();
    parts.push(others.join(", "));
    if uses.is_searched() {
        parts.push(unsearched(project, filters, uses));
    }
    parts.extend(
        symbol
            .unsearched
            .as_ref()
            .map(|member| members(project, member)),
    );
    if let Some((_, common)) = shared.coverage
        && !is_same(common, coverage)
    {
        let how = differs(project, coverage, common);
        parts.push(match (is_partial, uses.count()) {
            (true, 1..) => format!("partial by {how}"),
            // It says that it is partial, or is complete.
            (true, 0) | (false, _) => how,
        });
    }
    if symbol.location.is_none() && symbol.selectors.is_empty() {
        parts.push(NOT_ALONE.to_owned());
    }
    // It comes last, where `declared_in_row` looks for it.
    for (what, declared) in DECLARED
        .iter()
        .zip([&symbol.re_export_of, &symbol.declared_at])
    {
        let declared = declared.as_ref();
        parts.extend(declared.map(|at| format!("{what}{}", location_text(project, at))));
    }
    parts.retain(|part| !part.is_empty());
    let place = match &symbol.location {
        Some(location) => location_text(project, location),
        None => NO_PLACE.to_owned(),
    };
    format!(
        "{place} {}  {}",
        on_one_line(&symbol.name),
        parts.join("; ")
    )
}

/// Which filter leaves out the one file that another names.
fn left_out(project: &Path, filters: &ReferenceFilters) -> String {
    let file = filters.file.as_ref();
    let file = file.map_or_else(String::new, |file| file_text(project, file));
    format!("{} leaves out {file}", FlagId::NoTests)
}

/// The members with the name of a symbol that are not counted, and what selects
/// one, as the search for its references says of them.
fn members(project: &Path, members: &UnsearchedMember) -> String {
    let which = match operand(project, &members.selectors) {
        Some(operand) => operand,
        None => {
            let ReferenceAnchor { file, position } = &members.declared_at;
            let place = selector::at(&paths::place(Some(project), file), *position);
            format!("a shorthand property at {place}")
        }
    };
    let which = match members.count {
        1 => which,
        _ => format!("{which}, …"),
    };
    let name = on_one_line(&members.name);
    let count = count(members.count, "member", "members");
    format!("{count} named {name} not searched: {which}")
}

/// The first of `selectors` that is an operand.
fn operand(project: &Path, selectors: &[Site]) -> Option<String> {
    selectors.iter().find_map(|site| {
        let mut site = site.clone();
        if let Site::At { file, .. }
        | Site::Name {
            file: Some(file), ..
        } = &mut site
        {
            *file = file_text(project, file).into();
        }
        selector::operand(&site)
    })
}

/// Where no use was looked for: `tests, stories not searched` for what a filter
/// left out, `own file not searched` for a declaration in a package, whose files
/// no search reads, or everything but one file.
fn unsearched(project: &Path, filters: &ReferenceFilters, uses: &Uses) -> String {
    if let Some(file) = &filters.file {
        return format!("only {} searched", file_text(project, file));
    }
    let left_out: Vec<&str> = uses
        .by_file()
        .into_iter()
        .filter(|(_, count)| count.is_none())
        .map(|(class, _)| class.map_or("own file", word))
        .collect();
    match &left_out[..] {
        [] => String::new(),
        left_out => format!("{} not searched", left_out.join(", ")),
    }
}

/// How the coverage of a row differs from the `common` one, which the first
/// line states with its gaps.
fn differs(project: &Path, coverage: &ReferenceCoverage, common: &ReferenceCoverage) -> String {
    if coverage.status == ReferenceOutcome::Complete {
        return "complete".to_owned();
    }
    let mut own = coverage
        .gaps
        .iter()
        .filter(|gap| !common.gaps.contains(gap));
    let Some(first) = own.next() else {
        let gaps = count(coverage.gaps.len(), "gap", "gaps");
        return format!("{gaps} of those above");
    };
    let more = if common.gaps.is_empty() { "" } else { "more " };
    let own = 1 + own.count();
    let gaps = if own == 1 { "gap" } else { "gaps, the first" };
    let place = location_text(project, &first.location);
    format!("{own} {more}{gaps} at {place}")
}

fn word(class: FileClass) -> &'static str {
    match class {
        FileClass::Production => "production",
        FileClass::Tests => "tests",
        FileClass::Stories => "stories",
        FileClass::Scripts => "scripts",
    }
}

/// The name in `words`, which follow a position, if they are the rest of a row of
/// a symbol (`text`).
pub(super) fn name_in_row(words: &str) -> Option<&str> {
    let is_counted = |counts: &str| {
        if counts.starts_with(NO_FILE) {
            return true;
        }
        let first = counts.split("; ").next().unwrap_or_default();
        ["use", "call"].iter().any(|one| {
            let none = first
                .strip_prefix("no ")
                .and_then(|rest| rest.strip_prefix(one));
            let none = none.and_then(|rest| rest.strip_prefix('s'));
            let some = first
                .split_once(' ')
                .filter(|(number, _)| number.parse::<usize>().is_ok())
                .and_then(|(_, rest)| rest.strip_prefix(one));
            none.is_some_and(|rest| matches!(rest, "" | " found, partial"))
                || some.is_some_and(|rest| rest.trim_start_matches('s').starts_with(": "))
        })
    };
    let mut gaps = words.match_indices("  ");
    let (end, _) = gaps.find(|(at, gap)| *at > 0 && is_counted(&words[at + gap.len()..]))?;
    Some(&words[..end])
}

/// Where a row of a symbol says that it is declared, if it does not begin with
/// that: `words` as `name_in_row` has them.
pub(super) fn declared_in_row(words: &str) -> Option<&str> {
    let last = words.rsplit("; ").next()?;
    DECLARED.iter().find_map(|what| last.strip_prefix(what))
}

/// Whether `line` is the row of a symbol that no searched file names.
pub(super) fn is_without_place(line: &str) -> bool {
    let words = line.strip_prefix(NO_PLACE);
    let words = words.and_then(|words| words.strip_prefix(' '));
    words.is_some_and(|words| name_in_row(words).is_some())
}

/// One row of `--jsonl`, flat and with every field. A count is `null` where
/// the search did not look for what it counts, and a place where no searched
/// file names the symbol.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Document<'a> {
    file: Option<&'a str>,
    line: Option<usize>,
    column: Option<usize>,
    name: &'a str,
    /// What selects the symbol, its name where that does.
    selector: Option<String>,
    outcome: &'static str,
    coverage: ReferenceOutcome,
    own: Option<usize>,
    production: Option<usize>,
    tests: Option<usize>,
    stories: Option<usize>,
    scripts: Option<usize>,
    imports: Option<usize>,
    re_exports: Option<usize>,
    literals: Option<usize>,
    /// The position of the declaration, if this is a re-export of it.
    re_export_of: Option<String>,
    /// The same, if this is neither.
    declared_at: Option<String>,
    /// How many members have the name, none of whose uses is counted, and what
    /// selects one.
    unsearched_members: usize,
    unsearched_member: Option<String>,
}

fn json(answer: &CountedUses, symbol: &SymbolUses) -> String {
    let CountedUses {
        project,
        filters,
        coverage,
        ..
    } = answer;
    let SymbolUses {
        location,
        name,
        selectors,
        re_export_of,
        declared_at,
        unsearched,
        uses,
    } = symbol;
    let file = location.as_ref();
    let file = file.map(|location| paths::place(Some(project), &location.file));
    let start = location.as_ref().map(|location| location.start);
    let place = |declared: &Option<Location>| {
        let declared = declared.as_ref();
        declared.map(|declared| location_text(project, declared))
    };
    let is_everywhere = uses.by_file().iter().all(|(_, count)| count.is_some());
    let document = Document {
        file: file.as_deref(),
        line: start.map(|start| start.line),
        column: start.map(|start| start.column),
        name,
        selector: operand(project, selectors),
        outcome: match (uses.count(), coverage.status, is_everywhere, filters.calls) {
            _ if !uses.is_searched() => "not_searched",
            (1.., ..) => "used",
            (0, ReferenceOutcome::Partial, _, false) => "no_uses_found",
            (0, ReferenceOutcome::Partial, _, true) => "no_calls_found",
            (0, ReferenceOutcome::Complete, true, false) => "no_uses",
            (0, ReferenceOutcome::Complete, true, true) => "no_calls",
            (0, ReferenceOutcome::Complete, false, false) => "no_uses_in_scope",
            (0, ReferenceOutcome::Complete, false, true) => "no_calls_in_scope",
        },
        coverage: coverage.status,
        own: uses.own,
        production: uses.production,
        tests: uses.tests,
        stories: uses.stories,
        scripts: uses.scripts,
        imports: uses.imports,
        re_exports: uses.re_exports,
        literals: uses.literals,
        re_export_of: place(re_export_of),
        declared_at: place(declared_at),
        unsearched_members: unsearched.as_ref().map_or(0, |members| members.count),
        unsearched_member: unsearched
            .as_ref()
            .and_then(|members| operand(project, &members.selectors)),
    };
    serde_json::to_string(&document).expect("counts and text are JSON")
}

/// How many `export *` the files among the selections have, which no row is of.
fn stars_text(config: &str, stars: &[(usize, &str)]) -> String {
    let all: usize = stars.iter().map(|(count, _)| count).sum();
    if all == 0 {
        return String::new();
    }
    let (have, names) = match all {
        1 => ("has", "it names"),
        _ => ("have", "they name"),
    };
    let files = stars
        .iter()
        .map(|(count, file)| format!("{count} in {file}"));
    format!(
        "{config}: {all} export * {have} no row, since {names} nothing: {}",
        some(files.collect())
    )
}

/// The first of `items`, and how many more there are.
fn some(items: Vec<String>) -> String {
    let shown = items.len().min(NAMED);
    let mut text = items[..shown].join(", ");
    if items.len() > shown {
        let _ = write!(text, " and {} more", items.len() - shown);
    }
    text
}

/// The selections, by `labels`, whose symbol has a row that another selection
/// comes first in.
pub(super) fn merged(config: &str, labels: Vec<String>) -> String {
    if labels.is_empty() {
        return String::new();
    }
    let selections = count(labels.len(), "selection names", "selections name");
    let name = paths::shown(&paths::project(config));
    format!(
        "{name}: {selections} the symbol of another row: {}",
        some(labels)
    )
}
