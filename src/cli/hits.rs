//! `--show -`, `--outline -` and `--references -`: the answer to the lines of a
//! search on stdin (`super::search_line`). Every selection comes from one
//! state of the files it reads: a project gives their captured text in one
//! request, and each is projected here, once for all its hits, as a file
//! without a project is. So the service, a project loaded here, and file mode
//! answer alike, whatever the search found. References alone are searched by
//! the project, as those of several operands are (`super::selections`).
//!
//! What the hits of `--show -` select is printed whole while it is short
//! (`UNSELECTED_LINES`), and otherwise as rows, from which the reader
//! chooses. Lines that name nothing, and hits that are gone, are said on
//! stderr before either.

use super::Failure;
use super::command_line;
use super::delivery::{self, Base, Delivered, Display, Ended, Format, Section, Skipped, Stream};
use super::failure::Code;
use super::navigation::{self, Depth, Layout, first_level, row_of};
use super::outlines::{self, LeftOut};
use super::paths;
use super::query;
use super::registry::{FlagId, HITS, OperationId};
use super::request::{
    Asked, Lines, Outlines, Query, Search, Selections, Wanted, has_lines, no_symbol,
};
use super::revisions;
use super::search_line::{self, Lacks};
use super::selections;
use super::selector::Selection;
use crate::process_limits::Environment;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::io::{self, IsTerminal, Read};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::{iter, mem};
use typescript_parser::analysis::{AnalysisError, InputError, InputErrorKind};
use typescript_parser::navigation::{
    FileHits, Hit, HitSelection, LineFilter, ShowOutcome, SourceRange, UNSELECTED_LINES,
    hits_in_file,
};
use typescript_parser::project::{CapturedFiles, FilesOf, ProjectResponse};
use typescript_parser::selections::{Choice, Question, Site};

/// The most bytes of a search that are read: far more than a reader of its
/// answer could use, and few enough to hold.
const INPUT_LIMIT: usize = 16 << 20;

pub(super) fn run(
    query: &Query,
    search: &Search,
    environment: &Environment,
) -> Result<(), Delivered> {
    let mut found = input(&search.wanted)
        .and_then(|input| named(&input, &search.wanted))
        .map_err(|failure| delivery::fail(query.route(), failure))?;
    let mut names = revisions::Names::new(&query.display);
    for (at, selection) in found.selections.iter_mut().enumerate() {
        names
            .select(selection, found.said.contains(&at))
            .map_err(|failure| delivery::fail(query.route(), failure))?;
    }
    let given = found.lines;
    let nothing = || nothing(given, search.wanted.id());
    let is_text = query.format == Format::Text;
    let (lines, by) = match &search.wanted {
        &Wanted::Outlines { no_tests } => {
            unsaid(&mut found);
            if is_text && found.selections.is_empty() && found.unnamable.is_empty() {
                return Err(nothing());
            }
            return outlines_of(query, search, found, no_tests, environment);
        }
        Wanted::References(question) => {
            let selections = of_references(search, question, found);
            return selections::run(query, &selections, environment);
        }
        Wanted::Source { lines, by } => (lines, *by),
    };
    for (at, declared) in mem::take(&mut found.declared) {
        found.selections[at] = declared;
    }
    for selection in &found.selections {
        has_lines(selection, by).map_err(|failure| delivery::fail(query.route(), failure))?;
    }
    let (mut answered, skipped) = answered(query, search, lines, found, environment)?;
    if is_text && answered.is_empty() {
        return Err(nothing());
    }
    let skipped = Skipped {
        count: skipped,
        notice: self::skipped(given, skipped),
    };
    answered.sort_by_key(|one| one.order);
    // A reason why one failed is as long as a line, and so is the heading of
    // one without a line that the filter asks for. No limit of the request
    // counts here, so that lifting it shows more of the same answer.
    let outermost = || answered.iter().filter(|one| one.within.is_none());
    let short = outermost().map(|one| one.length).sum::<usize>() <= UNSELECTED_LINES
        && outermost().count() <= UNSELECTED_LINES;
    if short || query.format == Format::Json || query.display.prints_all() {
        let around = around(query, &answered, short);
        return printed(query, folded(answered, &around), skipped);
    }
    let filtered = by.is_some_and(|flag| flag != FlagId::Uses);
    match listed(query, &answered, filtered, &skipped) {
        Ok(stream) => stream.end(),
        Err(Ended(end)) => end,
    }
}

/// The lines on stdin, whole or not at all.
fn input(wanted: &Wanted) -> Result<Vec<u8>, Failure> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        let operation = wanted.operation();
        return Err(Failure::new(
            Code::Operands,
            format!(
                "{operation} - reads the lines of a search from stdin, which is a terminal; pipe them in, as in {}",
                piped(wanted)
            ),
        ));
    }
    let mut input = Vec::new();
    stdin
        .lock()
        .take(INPUT_LIMIT as u64 + 1)
        .read_to_end(&mut input)
        .map_err(|error| Failure::new(Code::Read, format!("-: {error}")))?;
    if input.len() > INPUT_LIMIT {
        return Err(Failure::new(
            Code::Read,
            format!(
                "-: the input is over {} MiB, so none of it is answered; narrow the search",
                INPUT_LIMIT >> 20
            ),
        ));
    }
    Ok(input)
}

/// A command whose output the operation reads.
fn piped(wanted: &Wanted) -> String {
    let search = match wanted {
        Wanted::Source { .. } | Wanted::References(_) => "rg -n",
        Wanted::Outlines { .. } => "rg -l",
    };
    format!("{search} PATTERN DIR | {}", reader(wanted.id()))
}

/// The command of `operation` that reads a search.
fn reader(operation: OperationId) -> String {
    let project = match operation {
        OperationId::References => format!(" {} TSCONFIG", FlagId::Project),
        _ => String::new(),
    };
    format!("tsparse {}{project} -", operation.operation())
}

/// What the lines name, or the flag that their search lacks.
fn named(input: &[u8], wanted: &Wanted) -> Result<search_line::Search, Failure> {
    search_line::read(input).map_err(|lacks| {
        let (what, line, add) = match &lacks {
            Lacks::Number { line } => ("files but no line numbers", line, "add -n to the search"),
            Lacks::File {
                line,
                heading: false,
            } => ("line numbers but no files", line, "add -H to the search"),
            Lacks::File {
                line,
                heading: true,
            } => (
                "their files on lines of their own",
                line,
                "add --no-heading to the search",
            ),
        };
        Failure::new(
            Code::Operands,
            format!(
                "{} - was given lines with {what}, such as {}; {add} or give it one FILE:LINE:TEXT a line",
                wanted.operation(),
                quoted(line)
            ),
        )
    })
}

/// The start of a line of the input, as a message shows it.
fn quoted(line: &str) -> String {
    const SHOWN: usize = 60;
    let mut start: String = line.chars().take(SHOWN).collect();
    if start.len() < line.len() {
        start.push('…');
    }
    serde_json::to_string(&start).expect("a string serializes")
}

pub(super) fn skipped(lines: usize, skipped: usize) -> String {
    let (name, were) = match skipped {
        0 => return String::new(),
        1 => ("names", "was"),
        _ => ("name", "were"),
    };
    format!(
        "-: {skipped} of {lines} lines {name} nothing in a TypeScript or JavaScript file and {were} skipped"
    )
}

/// Why input without a selection has none, and what to pipe in. A list of names
/// alone is none, since a word of a message reads as one: a search for
/// references takes those as operands.
pub(super) fn nothing(lines: usize, operation: OperationId) -> Delivered {
    let why = match lines {
        0 => "the input is empty".to_owned(),
        1 => "its one line names nothing in a TypeScript or JavaScript file".to_owned(),
        lines => {
            format!("none of its {lines} lines names anything in a TypeScript or JavaScript file")
        }
    };
    let reader = reader(operation);
    let mut why = format!(
        "-: nothing is selected: {why}; pipe in a search, as in rg -n PATTERN DIR | {reader}"
    );
    if lines > 0
        && operation == OperationId::References
        && let Some(command) = reader.strip_suffix('-')
    {
        why.push_str(&format!(
            "; names go on the command line, as in {command}NAME…"
        ));
    }
    // Lines of a source are such an input.
    let operation = operation.operation();
    if lines > 0 && operation.accepts(FlagId::Rev) {
        why.push_str(&format!(
            "; to read a file of a commit, tsparse {operation} {} REV FILE",
            FlagId::Rev
        ));
    }
    delivery::diagnostic(delivery::UNSELECTED, &why)
}

/// What a search asks for the references of. A whole file is no symbol, and
/// stands for its exports where they are counted.
fn of_references(search: &Search, question: &Question, found: search_line::Search) -> Selections {
    let asked = |Selection { label, choice }| Asked {
        choice: match choice {
            Choice::File(file) if !matches!(question, Question::Uses(_)) => {
                Err(no_symbol(question, &file.to_string_lossy()))
            }
            choice => Ok(choice),
        },
        label,
    };
    Selections {
        question: question.clone(),
        project: search.project.clone(),
        asked: found.selections.into_iter().map(asked).collect(),
        lines: Some(Lines {
            count: found.lines,
            skipped: found.skipped,
            said: found.said,
            unnamable: found.unnamable,
        }),
    }
}

/// The failure of a file name that no request can spell.
pub(super) fn unnamable(file: &[u8]) -> AnalysisError {
    AnalysisError::Input(InputError {
        kind: InputErrorKind::Unsupported,
        message: "the file name is not Unicode, so it cannot be named exactly".into(),
        path: Some(OsStr::from_bytes(file).into()),
        position: None,
    })
}

/// Whether `asked` has such a name, which no line that is text gives.
fn is_unnamable(asked: &Asked) -> bool {
    matches!(&asked.choice, Ok(Choice::File(file)) if file.to_str().is_none())
}

/// Skip in `found` what lines of an answer may name (`said`). An outline is of
/// a file, whatever is on its lines, so nothing shows that one is a hit.
fn unsaid(found: &mut search_line::Search) {
    let selections = mem::take(&mut found.selections).into_iter();
    let of_hits = selections
        .enumerate()
        .filter(|(index, _)| !found.said.contains(index));
    found.selections = of_hits.map(|(_, selection)| selection).collect();
    found.skipped += mem::take(&mut found.said).len();
}

/// The outline of each file that a line names, once, in the order of its
/// first line, but for those that `no_tests` leaves out.
fn outlines_of(
    query: &Query,
    search: &Search,
    found: search_line::Search,
    no_tests: bool,
    environment: &Environment,
) -> Result<(), Delivered> {
    let skipped = skipped(found.lines, found.skipped);
    let mut files = by_file(found.selections);
    let left_out = LeftOut::of(no_tests, &mut files, |file| {
        outlines::class_of(search.project.as_ref(), &file.name)
    });
    let name = |file: &InFile| {
        let name = file.name.to_str().expect("a line's file is text");
        name.to_owned()
    };
    let outlines = Outlines {
        project: search.project.clone(),
        operands: files.iter().map(name).collect(),
        searched: true,
        no_tests,
    };
    outlines::run_after(query, &outlines, environment, |stream| {
        if !skipped.is_empty() {
            stream.notice(&skipped);
        }
        left_out.say(stream, "-");
        for file in &found.unnamable {
            let error = unnamable(file);
            stream.failed(
                delivery::failure_code(&error),
                &delivery::failure_text(Base::Files, &error),
            );
        }
    })
}

/// The selections that a search asks for in one file.
struct InFile {
    /// As the first line that names it spells it.
    name: PathBuf,
    /// Each with its place among the selections of all files.
    asked: Vec<(usize, Selection)>,
}

/// `selections` by their files, in the order of the first of each.
fn by_file(selections: Vec<Selection>) -> Vec<InFile> {
    let mut files: Vec<InFile> = Vec::new();
    let mut known: HashMap<PathBuf, usize> = HashMap::new();
    for (order, mut selection) in selections.into_iter().enumerate() {
        let name = selection.choice.file_mut().expect("a line names its file");
        let name = name.clone();
        let absolute = match std::path::absolute(&name) {
            Ok(absolute) => absolute,
            // Reading it reports what is wrong with it.
            Err(_) => name.clone(),
        };
        let at = *known.entry(absolute).or_insert_with(|| {
            files.push(InFile {
                name,
                asked: Vec::new(),
            });
            files.len() - 1
        });
        files[at].asked.push((order, selection));
    }
    files
}

/// One selection of a search with its answer.
struct Answered {
    asked: Asked,
    answer: Result<ProjectResponse, AnalysisError>,
    /// The place of its first hit among all selections.
    order: usize,
    /// The lines of its hits, ascending.
    hits: Vec<usize>,
    /// How many of its lines were asked for, or of the source that a failed
    /// one prints; the rows of a whole file.
    length: usize,
    /// Its row, without its hits; empty when it failed.
    row: String,
    /// The `order` of the innermost selection whose source contains its own.
    within: Option<usize>,
}

/// The answer to each selection of `found`, each declaration once, and how
/// many lines name nothing, or what keeps a file from being read once for all
/// its hits. A line that an answer may have (`said`) names nothing unless its
/// text is on its line, which a file that fails does not show.
fn answered(
    query: &Query,
    search: &Search,
    lines: &LineFilter,
    found: search_line::Search,
    environment: &Environment,
) -> Result<(Vec<Answered>, usize), Delivered> {
    let count = found.selections.len();
    let mut skipped = found.skipped;
    let files = by_file(found.selections);
    let captured = match &search.project {
        Some(project) if !files.is_empty() => {
            let asked = files.iter().map(|file| FilesOf::File(file.name.clone()));
            let asked = asked.collect();
            Some(outlines::captured(query, project, asked, environment)?)
        }
        Some(_) | None => None,
    };
    let mut answered = Vec::new();
    for (index, file) in files.into_iter().enumerate() {
        let hits: Vec<Hit> = file
            .asked
            .iter()
            .filter_map(|(order, selection)| {
                let hit = selections::hit(&selection.choice)?;
                let row = found.rows.get(order).cloned();
                Some(Hit { row, ..hit })
            })
            .collect();
        let read = query::limited(query, environment, || match &captured {
            None => hits_in_file(&file.name, &hits, lines, revisions::current()),
            Some(CapturedFiles { project, operands }) => match &operands[index] {
                Ok(files) => {
                    let [captured] = &files[..] else {
                        unreachable!("a file is captured or fails")
                    };
                    captured.hits(project, &file.name, &hits, lines)
                }
                Err(error) => Err(error.clone()),
            },
        })?;
        skipped += in_file(query, file, read, lines, &found.said, &mut answered);
    }
    let unnamable = found.unnamable.into_iter().zip(count..);
    answered.extend(unnamable.map(|(file, order)| Answered {
        answer: Err(self::unnamable(&file)),
        asked: Asked {
            choice: Ok(Choice::File(OsStr::from_bytes(&file).into())),
            label: String::from_utf8_lossy(&file).into_owned(),
        },
        order,
        hits: Vec::new(),
        length: 0,
        row: String::new(),
        within: None,
    }));
    Ok((answered, skipped))
}

/// Add to `answered` what `file` was `read` to answer, and count the selections
/// among those `said` that are no hits.
fn in_file(
    query: &Query,
    file: InFile,
    read: Result<FileHits, AnalysisError>,
    lines: &LineFilter,
    said: &HashSet<usize>,
    answered: &mut Vec<Answered>,
) -> usize {
    let asked = |selection: &Selection| Asked {
        label: selection.label.clone(),
        choice: Ok(selection.choice.clone()),
    };
    let FileHits {
        outline,
        selections,
    } = match read {
        Ok(read) => read,
        Err(error) => {
            let (no_hits, hits): (Vec<_>, Vec<_>) = file
                .asked
                .iter()
                .partition(|(order, _)| said.contains(order));
            if let Some((order, first)) = hits.first() {
                answered.push(Answered {
                    asked: asked(first),
                    answer: Err(error),
                    order: *order,
                    hits: hit_lines(hits.iter().map(|(_, selection)| selection)),
                    length: 0,
                    row: String::new(),
                    within: None,
                });
            }
            return no_hits.len();
        }
    };
    let (whole, places): (Vec<_>, Vec<_>) = file
        .asked
        .into_iter()
        .partition(|(_, selection)| matches!(selection.choice, Choice::File(_)));
    let name = paths::place(outline.project.as_deref(), &outline.file);
    let display = query.display.outline(Layout {
        depth: Depth::All,
        ..Layout::default()
    });
    let orders: Vec<usize> = selections
        .iter()
        .map(|selection| places[selection.hits[0]].0)
        .collect();
    let mut skipped = 0;
    for selection in selections {
        let HitSelection {
            mut hits,
            answer,
            entry,
            within,
        } = selection;
        if matches!(&answer, Err(error) if selections::is_mismatch(error)) {
            let all = hits.len();
            hits.retain(|&hit| !said.contains(&places[hit].0));
            skipped += all - hits.len();
        }
        let Some(&first) = hits.first() else { continue };
        let count =
            |range: SourceRange, source: &str| lines.count(source, range.start.line, usize::MAX);
        let (length, row) = match &answer {
            Ok(show) => match &show.outcome {
                ShowOutcome::Found(found) => (
                    count(found.declaration.range, &found.source),
                    row_of(&outline, entry, &found.declaration, &name, &display),
                ),
                ShowOutcome::Ambiguous(_) | ShowOutcome::NotFound { .. } => {
                    let sources = show.sources.iter();
                    let lengths = sources.map(|listed| count(listed.range, &listed.source));
                    (lengths.sum(), String::new())
                }
            },
            Err(_) => (0, String::new()),
        };
        answered.push(Answered {
            asked: asked(&places[first].1),
            answer: answer.map(|show| ProjectResponse::Show(Box::new(show))),
            order: places[first].0,
            hits: hit_lines(hits.iter().map(|&hit| &places[hit].1)),
            length,
            row,
            within: within.map(|outer| orders[outer]),
        });
    }
    if let Some((order, first)) = whole.first() {
        let length = first_level(&outline);
        answered.push(Answered {
            asked: asked(first),
            answer: Ok(ProjectResponse::Outline(outline)),
            order: *order,
            hits: Vec::new(),
            length,
            row: format!("{name}  {}", count(length, "declaration")),
            within: None,
        });
    }
    skipped
}

/// The lines that `selections` name, ascending, each once.
fn hit_lines<'a>(selections: impl Iterator<Item = &'a Selection>) -> Vec<usize> {
    let mut lines: Vec<usize> = selections
        .filter_map(|selection| match &selection.choice {
            Choice::Line { line, .. } => Some(*line),
            Choice::Row { position, .. } | Choice::Site(Site::At { position, .. }) => {
                Some(position.line)
            }
            Choice::Site(Site::Name { .. }) | Choice::File(_) => None,
        })
        .collect();
    lines.sort_unstable();
    lines.dedup();
    lines
}

/// Which other of `answered`, all in their order, stands for each: the
/// outermost of those around it that is printed whole, and so is in no such
/// other itself. While the source is `short`, one that a limit cuts does too,
/// which says so and has little more to show.
fn around(query: &Query, answered: &[Answered], short: bool) -> Vec<Option<usize>> {
    let whole: Vec<bool> = answered
        .iter()
        .map(|one| {
            let display = selections::display(query, &one.asked, false);
            short || display.cap(display.lines()).shown(one.length) == one.length
        })
        .collect();
    let next = |at: &usize| {
        let order = answered[*at].within?;
        let at = answered.binary_search_by_key(&order, |one| one.order);
        Some(at.expect("a selection within another of those answered"))
    };
    (0..answered.len())
        .map(|at| {
            let around = iter::successors(next(&at), next);
            around.filter(|&at| whole[at]).last()
        })
        .collect()
}

/// `answered` without each that another prints (`around`), which takes its
/// hits, and its place when it comes first.
fn folded(answered: Vec<Answered>, around: &[Option<usize>]) -> Vec<Answered> {
    let mut folded: Vec<Option<Answered>> = answered.into_iter().map(Some).collect();
    for (at, around) in around.iter().enumerate() {
        let Some(around) = *around else { continue };
        let inner = folded[at].take().expect("its own turn");
        let outer = folded[around].as_mut().expect("one that is in no other");
        outer.order = outer.order.min(inner.order);
        outer.hits.extend(inner.hits);
        outer.hits.sort_unstable();
        outer.hits.dedup();
    }
    let mut folded: Vec<Answered> = folded.into_iter().flatten().collect();
    folded.sort_by_key(|one| one.order);
    folded
}

/// Deliver the source of each selection, as that of several operands.
fn printed(query: &Query, answered: Vec<Answered>, skipped: Skipped) -> Result<(), Delivered> {
    let displays: Vec<Display> = answered
        .iter()
        .map(|one| selections::display(query, &one.asked, false))
        .collect();
    let sections = answered
        .iter()
        .zip(&displays)
        .map(|(one, display)| {
            let section = selections::section(query, &one.asked, &one.answer, display, false);
            let unnamable = is_unnamable(&one.asked);
            Section {
                exact: !unnamable,
                hits: &one.hits,
                delivery: match unnamable {
                    true => section.delivery.aside(),
                    false => section.delivery,
                },
                ..section
            }
        })
        .collect();
    let operation = query.target.operation();
    let several = delivery::several(operation, sections, skipped, String::new());
    delivery::deliver(query.route(), Ok(several))
}

/// List each selection in a row, up to the limit, and on stderr those that
/// failed. `filtered`, only some lines of each were asked for.
fn listed<'a>(
    query: &'a Query,
    answered: &[Answered],
    filtered: bool,
    skipped: &Skipped,
) -> Result<Stream<'a>, Ended> {
    let mut stream = Stream::new(query.route());
    let limit = query.display.cap(&HITS);
    let every = command_line::render(&query.display.reveal(&[FlagId::Limit]));
    let base = match query.target.project() {
        Some(config) => Base::Project(config),
        None => Base::Files,
    };
    let mut rows = Vec::new();
    let mut failures = Vec::new();
    for one in answered {
        match &one.answer {
            Ok(ProjectResponse::Show(show)) if !navigation::selects(show) => {
                failures.push((delivery::UNSELECTED, navigation::unselected(show)));
            }
            Ok(_) => rows.push(one),
            Err(error) => failures.push((
                delivery::failure_code(error),
                delivery::failure_text(base, error),
            )),
        }
    }
    let (named, others) = failures.split_at(limit.shown(failures.len()));
    for (code, reason) in named {
        stream.failed(*code, reason);
    }
    if let Some(code) = others.iter().map(|(code, _)| *code).max() {
        stream.failed(
            code,
            &format!(
                "-: {} selections failed, the first {} named; name {} too with the same input to: {every}",
                failures.len(),
                named.len(),
                rest(others.len())
            ),
        );
    }
    if !skipped.notice.is_empty() {
        stream.notice(&skipped.notice);
    }
    if rows.is_empty() {
        return Ok(stream);
    }
    let shown = &rows[..limit.shown(rows.len())];
    let have = match (rows.len() - shown.len(), shown.len()) {
        (0, 1) => "it has a row; ".to_owned(),
        (0, _) => "each has a row; ".to_owned(),
        (withheld, shown) => {
            let first = match shown {
                1 => "the first has a row".to_owned(),
                shown => format!("the first {shown} have a row"),
            };
            let rest = rest(withheld);
            format!("{first}; see {rest} too with the same input to: {every}\n-: ")
        }
    };
    let (found, printed) = contents(&rows, filtered);
    stream.notice(&format!(
        "-: {found}, and {have}print {printed} with the same input to: {}",
        command_line::render(&query.display.print_all())
    ));
    let lines: Vec<String> = shown
        .iter()
        .map(|one| {
            let hits: Vec<String> = one.hits.iter().map(usize::to_string).collect();
            match &hits[..] {
                [] => one.row.clone(),
                hits => format!("{}  hits {}", one.row, hits.join(", ")),
            }
        })
        .collect();
    stream.lines(&lines)?;
    Ok(stream)
}

/// What `rows` stand for, and what a command that prints it prints.
fn contents(rows: &[&Answered], filtered: bool) -> (String, &'static str) {
    let (files, declarations): (Vec<&Answered>, Vec<&Answered>) = rows
        .iter()
        .partition(|one| matches!(one.answer, Ok(ProjectResponse::Outline(_))));
    let have = |some: &[&Answered], one: &str| {
        let outer = some.iter().filter(|one| one.within.is_none());
        let length: usize = outer.map(|one| one.length).sum();
        let verb = if some.len() == 1 { "has" } else { "have" };
        (format!("{} {verb}", count(some.len(), one)), length)
    };
    let (some, length) = have(&declarations, "declaration");
    let selected = if filtered { "selected " } else { "" };
    let source = format!(
        "{some} {} of source",
        count(length, &format!("{selected}line"))
    );
    let (some, length) = have(&files, "file");
    let first_level = format!("{some} {}", count(length, "declaration"));
    match (&files[..], &declarations[..]) {
        ([], _) => (source, "all source"),
        (_, []) => (first_level, "them all"),
        (_, _) => (format!("{source} and {first_level}"), "it all"),
    }
}

/// The `count` that a cut withholds.
fn rest(count: usize) -> String {
    match count {
        1 => "the other one".to_owned(),
        count => format!("the other {count}"),
    }
}

/// `count` of what `one` names.
fn count(count: usize, one: &str) -> String {
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {one}{plural}")
}
