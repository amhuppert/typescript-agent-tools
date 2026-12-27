//! Several selections answered in one request. Each selection is answered
//! as it would be alone: a file is read and parsed once for all that ask
//! about it, a project answers them all as one request, from one state of
//! its files, and one that fails hides no other. A failure of the whole
//! call is reported once, as the failure of one selection is.

use super::command_line;
use super::delivery::{self, Base, Delivered, Delivery, Display, Format, Read, Section, Skipped};
use super::failure::Failure;
use super::hits;
use super::navigation::{self, Depth, Layout};
use super::query::{self, Answer, Form};
use super::registry::{FlagId, OperationId};
use super::request::{Asked, Query, Selections};
use super::revisions;
use super::selector;
use super::summary;
use crate::process_limits::Environment;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::{AnalysisError, QueryErrorKind};
use typescript_parser::navigation::{
    FileAnswer, FileQuestion, Hit, LineText, NameSelector, Selector, answer_files,
};
use typescript_parser::project::{Progress, ProjectRequest, ProjectResponse};
use typescript_parser::references::{
    ReferenceAnswer, ReferenceFilters, ReferenceSelection, ReferenceSelectionFailure,
};
use typescript_parser::selections::{Choice, Question, SelectionsRequest, Site, Unanswered};
use typescript_parser::uses::UsesAnswer;

/// The answer to each selection that the operation can ask about, in
/// request order, or the failure of the whole call, which answered none.
type Answers = Result<Vec<Reported>, Box<Answer>>;

/// One of them, as the project reports it.
type Reported = Result<ProjectResponse, AnalysisError>;

/// Answer each selection of `query`, in request order.
pub(super) fn run(
    query: &Query,
    selections: &Selections,
    environment: &Environment,
) -> Result<(), Delivered> {
    match &selections.project {
        Some((config, direct)) => {
            let answers = |answers| deliver(query, selections, answers);
            let mut request = request(selections);
            let spelled = match request.make_absolute() {
                Ok(spelled) => spelled,
                Err(error) => return answers(Err(Box::new(Ok(Err(error))))),
            };
            let restored = |mut answer| {
                spelled.restore(&mut answer);
                match answer {
                    Ok(ProjectResponse::Selections(answers)) => Ok(answers),
                    Ok(_) => unreachable!("selections are answered by selections"),
                    Err(_) => Err(Box::new(Ok(answer))),
                }
            };
            let progress = Progress::default();
            let ask = |direct| {
                query::project_with(config, request, direct, &progress, |answer| match answer {
                    Ok(answer) => restored(answer),
                    Err(failure) => Err(Box::new(Err(failure))),
                })
            };
            if selections.asked.iter().all(|asked| asked.choice.is_err()) {
                return answers(Ok(Vec::new()));
            }
            match direct {
                // The service guards its own process.
                false => answers(ask(false)),
                true => query::guarded_with(
                    query,
                    environment,
                    |error| {
                        let stopped = ProjectResponse::Selections(progress.stopped(error)?);
                        Some(answers(restored(Ok(stopped))))
                    },
                    |finish| {
                        let asked = ask(true);
                        finish()?;
                        Ok(answers(asked))
                    },
                )?,
            }
        }
        None => query::guarded(query, environment, |finish| {
            let answers = files(selections);
            finish()?;
            Ok(deliver(query, selections, Ok(answers)))
        })?,
    }
}

/// The question about every selection in one request, which a project answers
/// from one snapshot.
fn request(selections: &Selections) -> ProjectRequest {
    ProjectRequest::Selections(SelectionsRequest {
        question: selections.question.clone(),
        selections: choices(selections).cloned().collect(),
        once: selections.lines.is_some() || matches!(selections.question, Question::Uses(_)),
    })
}

/// The selections that the operation can ask about.
fn choices(selections: &Selections) -> impl Iterator<Item = &Choice> {
    selections
        .asked
        .iter()
        .filter_map(|asked| asked.choice.as_ref().ok())
}

/// Answer every selection of file navigation, reading each file once.
fn files(selections: &Selections) -> Vec<Reported> {
    let Question::Show(lines) = &selections.question else {
        unreachable!("only show reads a file without a project");
    };
    let questions: Vec<(PathBuf, FileQuestion)> = choices(selections)
        .map(|choice| {
            let file = choice.file();
            let file = file.expect("a name without a file is refused without a project");
            let question = match hit(choice) {
                Some(hit) => FileQuestion::Show(Box::new(hit), lines.clone()),
                None => FileQuestion::Outline,
            };
            (file.to_owned(), question)
        })
        .collect();
    answer_files(&questions, revisions::current())
        .into_iter()
        .map(|answer| {
            answer.map(|answer| match answer {
                FileAnswer::Outline(outline) => ProjectResponse::Outline(*outline),
                FileAnswer::Show(show) => ProjectResponse::Show(show),
            })
        })
        .collect()
}

/// What `choice` selects by in its file, or `None` for a whole file.
pub(super) fn hit(choice: &Choice) -> Option<Hit> {
    match choice {
        Choice::File(_) => None,
        Choice::Line { line, text, .. } => Some(Hit {
            selector: Selector::Line(*line),
            text: text.clone(),
            row: None,
        }),
        Choice::Row { position, .. } | Choice::Site(Site::At { position, .. }) => {
            Some(Selector::At(*position).into())
        }
        Choice::Site(Site::Name { name, .. }) => {
            Some(Selector::Name(NameSelector::from(name.clone())).into())
        }
    }
}

impl Selections {
    /// What a failure of the whole request is relative to: the project, or
    /// the file of its only selection.
    pub(super) fn base(&self) -> Base<'_> {
        let project = self.project.as_ref().map(|(config, _)| &**config);
        match (project, &self.asked[..]) {
            (project, [only]) => base(project, only),
            (Some(config), _) => Base::Project(config),
            (None, _) => Base::Files,
        }
    }
}

/// What one selection's failure is relative to.
fn base<'a>(project: Option<&'a str>, asked: &'a Asked) -> Base<'a> {
    if let Some(config) = project {
        return Base::Project(config);
    }
    match asked.choice.as_ref().ok().and_then(Choice::file) {
        Some(file) => Base::File(file),
        None => Base::Files,
    }
}

/// One or several selections with one answer.
pub(super) struct Answered<'a> {
    /// How the first is asked for, by a label that selects what it did.
    pub(super) asked: Asked,
    /// The labels of the others.
    others: Vec<String>,
    pub(super) answer: Reply<'a>,
}

pub(super) enum Reply<'a> {
    Refused(&'a Failure),
    Answer(Result<ProjectResponse, AnalysisError>),
    /// A limit ended the request before it was searched for, which this
    /// failure says.
    Unreached(Result<ProjectResponse, AnalysisError>),
}

/// Each answer of a request with the selections that have it, in the order of
/// the first of them, and how many lines that an answer of this tool may have
/// (`Lines::said`) turned out to be no hits.
fn answered(selections: &Selections, answers: Vec<Reported>) -> (Vec<Answered<'_>>, usize) {
    let mut answers = answers.into_iter();
    let is_said = |at: usize| match &selections.lines {
        Some(lines) => lines.said.contains(&at),
        None => false,
    };
    let mut gathered = Gathered::default();
    for (at, asked) in selections.asked.iter().enumerate() {
        let choice = match &asked.choice {
            Ok(choice) => choice,
            Err(refusal) => {
                gathered.answered.push(Answered {
                    asked: Asked {
                        label: asked.label.clone(),
                        choice: Err(refusal.clone()),
                    },
                    others: Vec::new(),
                    answer: Reply::Refused(refusal),
                });
                continue;
            }
        };
        let answer = answers.next().expect("one answer for each selection");
        // Those of the exports of a file follow it.
        let exports = match &answer {
            Ok(ProjectResponse::Exports(exports)) => exports.count,
            Ok(_) | Err(_) => 0,
        };
        gathered.add(&asked.label, choice, answer, is_said(at));
        for _ in 0..exports {
            let answer = answers.next().expect("one answer for each export");
            let export = export(choice, &answer);
            gathered.add(&asked.label, &export, answer, false);
        }
    }
    (gathered.answered, gathered.skipped)
}

/// The selection of one of the exports of the file that `whole` is, whose
/// `answer` says where that is. One that a limit ended before it was selected
/// is asked about again with the whole file.
fn export(whole: &Choice, answer: &Reported) -> Choice {
    match (whole, answer) {
        (
            Choice::File(file),
            Ok(ProjectResponse::Unanswered {
                site: Some(Site::At { position, .. }),
                ..
            }),
        ) => Choice::Row {
            file: file.clone(),
            position: *position,
            name: None,
        },
        _ => whole.clone(),
    }
}

#[derive(Default)]
struct Gathered<'a> {
    answered: Vec<Answered<'a>>,
    /// Where in `answered` the answer of each choice that was asked about is,
    /// unless no hit has it so far.
    places: Vec<Result<usize, AnalysisError>>,
    skipped: usize,
}

impl Gathered<'_> {
    /// Add the `answer` to `choice`, asked for by `given`, which a line of an
    /// answer of this tool may be where `is_said`.
    fn add(&mut self, given: &str, choice: &Choice, answer: Reported, is_said: bool) {
        let Self {
            answered,
            places,
            skipped,
        } = self;
        // What an earlier answer has some of is labelled there too.
        let mut also = Vec::new();
        let answer = match answer {
            Ok(ProjectResponse::Rest { answer, same_as }) => {
                also = same_as;
                Ok(*answer)
            }
            answer => answer,
        };
        let (site, answer) = match answer {
            Ok(ProjectResponse::Unanswered { site, why }) => {
                let answer = match why {
                    Unanswered::Failed(error) => Reply::Answer(Err(error)),
                    Unanswered::Unreached(limit) => Reply::Unreached(Err(unreached(limit))),
                    Unanswered::SameAs(same_as) => {
                        let label = label(given, choice, site.as_ref());
                        let mut place = None;
                        for first in same_as {
                            match &places[first] {
                                Ok(first) => {
                                    answered[*first].others.push(label.clone());
                                    place.get_or_insert(Ok(*first));
                                }
                                Err(error) => {
                                    place.get_or_insert(Err(error.clone()));
                                }
                            }
                        }
                        match place.expect("an answer that has it") {
                            Ok(first) => {
                                places.push(Ok(first));
                                return;
                            }
                            Err(error) => Reply::Answer(Err(error)),
                        }
                    }
                };
                (site, answer)
            }
            Ok(ProjectResponse::ReferenceSearch(answer)) => {
                let selection = match &*answer {
                    ReferenceAnswer::Selected(result) => &result.selection,
                    ReferenceAnswer::Unselected(selection) => &selection.selection,
                };
                let site = Some(Site::from(selection.clone()));
                (
                    site,
                    Reply::Answer(Ok(ProjectResponse::ReferenceSearch(answer))),
                )
            }
            Ok(ProjectResponse::Uses(answer)) => {
                let site = match &*answer {
                    UsesAnswer::Unselected(selection) => {
                        Some(Site::from(selection.selection.clone()))
                    }
                    UsesAnswer::Counted(_) => None,
                };
                (site, Reply::Answer(Ok(ProjectResponse::Uses(answer))))
            }
            answer => (None, Reply::Answer(answer)),
        };
        if let Reply::Answer(Err(error)) = &answer
            && is_said
            && (is_mismatch(error) || is_elsewhere(error))
        {
            *skipped += 1;
            places.push(Err(error.clone()));
            return;
        }
        let label = label(given, choice, site.as_ref());
        for first in also {
            if let Ok(first) = places[first] {
                answered[first].others.push(label.clone());
            }
        }
        places.push(Ok(answered.len()));
        answered.push(Answered {
            asked: Asked {
                label,
                choice: Ok(choice.clone()),
            },
            others: Vec::new(),
            answer,
        });
    }
}

/// What `limit` says of a selection that it left without a search.
fn unreached(mut limit: AnalysisError) -> AnalysisError {
    let message = match &mut limit {
        AnalysisError::Input(error) => &mut error.message,
        AnalysisError::Semantic(error) => &mut error.message,
        AnalysisError::Query(error) => &mut error.message,
    };
    *message = format!("{NOT_SEARCHED}{message}");
    limit
}

/// What stands before the limit that left a selection without a search.
const NOT_SEARCHED: &str = "not searched, since a limit ended the request first: ";

/// What is said of the selections that no search was left for, which `labels`
/// select: why, as each `failure` says (`unreached`), and the command that
/// searches them. Nothing for none.
fn rest(query: &Query, labels: &[&str], failure: Option<&AnalysisError>) -> String {
    let Some(failure) = failure else {
        return String::new();
    };
    let (selections, them) = match labels {
        [_] => ("1 selection was".to_owned(), "it"),
        _ => (format!("{} selections were", labels.len()), "them"),
    };
    let command = command_line::render(&query.display.of_each(labels).reveal(&[]));
    format!("{selections} {}; search {them} with: {command}", failure)
}

/// Whether `line` is what `rest` says.
pub(super) fn is_unreached(line: &str) -> bool {
    line.split_once(NOT_SEARCHED).is_some_and(|(count, _)| {
        let count = count
            .strip_suffix(" selection was ")
            .or_else(|| count.strip_suffix(" selections were "));
        count.is_some_and(|count| count.parse::<usize>().is_ok())
    })
}

/// What `choice` is called: as it was `given`, but for a line with a column, or
/// a row, by the position on that line that it was searched by, `site`. The
/// line alone may select another declaration.
fn label(given: &str, choice: &Choice, site: Option<&Site>) -> String {
    let (file, line) = match choice {
        Choice::Line {
            file,
            line,
            text,
            column,
        } if column.is_some() || text.as_ref().is_some_and(LineText::may_have_column) => {
            (file, *line)
        }
        // It may be read as another position, or as a name.
        Choice::Row { name: Some(_), .. } => {
            let read = site.map(|site| match (site, choice.file()) {
                (Site::At { position, .. }, Some(file)) => Site::At {
                    file: file.to_owned(),
                    position: *position,
                },
                (Site::Name { name, .. }, file) => Site::Name {
                    name: name.clone(),
                    file: file.map(Path::to_owned),
                },
                (Site::At { .. }, None) => site.clone(),
            });
            let operand = read.as_ref().and_then(selector::operand);
            return operand.unwrap_or_else(|| given.to_owned());
        }
        Choice::Row { file, position, .. } => (file, position.line),
        Choice::Line { .. } | Choice::File(_) | Choice::Site(_) => return given.to_owned(),
    };
    match site {
        Some(Site::At { position, .. }) if position.line == line => {
            format!("{}:{line}:{}", file.display(), position.column)
        }
        Some(Site::At { .. } | Site::Name { .. }) | None => given.to_owned(),
    }
}

/// Deliver one selection as its request alone would be, and several as one
/// result, as what the lines of a search select always is. A failure of the
/// whole call says nothing about any selection, so it is delivered once, as any
/// request's is, and leaves out those that were refused beforehand.
fn deliver(query: &Query, selections: &Selections, answers: Answers) -> Result<(), Delivered> {
    let answers = match answers {
        Ok(answers) => answers,
        Err(failure) => return query::deliver_answer(query, *failure),
    };
    let alone = selections.asked.len() == 1 && selections.lines.is_none();
    let (answered, unsaid) = answered(selections, answers);
    if let Question::Uses(filters) = &selections.question {
        return summary(query, selections, filters, answered, unsaid);
    }
    let displays: Vec<Display> = answered
        .iter()
        .map(|one| display(query, &one.asked, alone))
        .collect();
    let operation = query.target.operation();
    let unnamable: Vec<(String, Reported)>;
    let mut sections: Vec<Section> = Vec::with_capacity(answered.len());
    for (one, display) in answered.iter().zip(&displays) {
        let section = match &one.answer {
            Reply::Refused(refusal) => Section {
                label: &one.asked.label,
                others: &[],
                exact: true,
                hits: &[],
                empty: false,
                unselected: true,
                unreached: false,
                delivery: delivery::unanswered(operation, refusal),
                display,
            },
            Reply::Answer(answer) => section(query, &one.asked, answer, display, alone),
            Reply::Unreached(answer) => Section {
                unreached: true,
                ..section(query, &one.asked, answer, display, alone)
            },
        };
        sections.push(Section {
            others: &one.others,
            ..section
        });
    }
    if alone {
        let delivery = sections.pop().expect("one selection").delivery;
        return delivery::deliver(query.route(), Ok(delivery));
    }
    let mut skipped = Skipped::default();
    if let Some(lines) = &selections.lines {
        let count = lines.skipped + unsaid;
        skipped = Skipped {
            count,
            notice: hits::skipped(lines.count, count),
        };
        let files = lines.unnamable.iter();
        let failed = |file: &Vec<u8>| {
            let name = String::from_utf8_lossy(file).into_owned();
            (name, Err(hits::unnamable(file)))
        };
        unnamable = files.map(failed).collect();
        if query.format == Format::Text && sections.is_empty() && unnamable.is_empty() {
            return Err(hits::nothing(lines.count, OperationId::References));
        }
        for (label, failed) in &unnamable {
            let form = Form {
                operation,
                pretty: query.pretty,
                display: &query.display,
                project: query.target.project(),
                base: selections.base(),
            };
            sections.push(Section {
                label,
                others: &[],
                exact: false,
                hits: &[],
                empty: false,
                unselected: true,
                unreached: false,
                delivery: query::delivery(form, failed).aside(),
                display: &query.display,
            });
        }
    }
    let rest = not_searched(query, &answered);
    let several = delivery::several(operation, sections, skipped, rest);
    delivery::deliver(query.route(), Ok(several))
}

/// Deliver one row for each symbol, whatever selects it.
fn summary(
    query: &Query,
    selections: &Selections,
    filters: &ReferenceFilters,
    mut answered: Vec<Answered>,
    unsaid: usize,
) -> Result<(), Delivered> {
    let mut notices = Vec::new();
    if let Some(lines) = &selections.lines {
        notices.push(hits::skipped(lines.count, lines.skipped + unsaid));
        answered.extend(lines.unnamable.iter().map(|file| Answered {
            asked: Asked {
                label: String::from_utf8_lossy(file).into_owned(),
                choice: Ok(Choice::File(OsStr::from_bytes(file).into())),
            },
            others: Vec::new(),
            answer: Reply::Answer(Err(hits::unnamable(file))),
        }));
        if answered.is_empty() {
            return Err(hits::nothing(lines.count, OperationId::References));
        }
    }
    let config = query.target.project().expect("a project is searched");
    // A selection of several symbols may be with several answers.
    let mut others: Vec<String> = Vec::new();
    for one in &mut answered {
        one.others.retain(|label| !others.contains(label));
        others.append(&mut one.others);
    }
    notices.push(summary::merged(config, others));
    notices.push(not_searched(query, &answered));
    summary::deliver(query, filters, &answered, notices)
}

/// The forms of a selection that has no answer of its own.
pub(super) fn unanswered<'a>(query: &'a Query, one: &'a Answered) -> Delivery<'a> {
    let answer = match &one.answer {
        Reply::Refused(refusal) => {
            return delivery::unanswered(query.target.operation(), refusal);
        }
        Reply::Answer(answer) | Reply::Unreached(answer) => answer,
    };
    let form = Form {
        operation: query.target.operation(),
        pretty: query.pretty,
        display: &query.display,
        project: query.target.project(),
        base: base(query.target.project(), &one.asked),
    };
    query::delivery(form, answer)
}

/// What is said of those of `answered` that no search was left for (`rest`).
fn not_searched(query: &Query, answered: &[Answered]) -> String {
    let (mut unreached, failures): (Vec<&str>, Vec<_>) = answered
        .iter()
        .filter_map(|one| match &one.answer {
            Reply::Unreached(answer) => Some((&*one.asked.label, answer.as_ref().err())),
            Reply::Refused(_) | Reply::Answer(_) => None,
        })
        .unzip();
    // Exports of one file may be asked about as that file.
    unreached.dedup();
    rest(query, &unreached, failures.into_iter().flatten().next())
}

/// Whether a reference search selected no symbol, which is a miss of the
/// project rather than of what one file declares.
fn selects_nothing(answer: &Result<ProjectResponse, AnalysisError>) -> bool {
    match answer {
        Ok(ProjectResponse::ReferenceSearch(answer)) => matches!(
            &**answer,
            ReferenceAnswer::Unselected(ReferenceSelection {
                outcome: ReferenceSelectionFailure::NotFound { .. },
                ..
            })
        ),
        Ok(_) | Err(_) => false,
    }
}

/// What one selection displays: `alone`, as the request was given, and
/// otherwise as the request for it alone would, so that the command a cut
/// names reads only that selection.
pub(super) fn display(query: &Query, asked: &Asked, alone: bool) -> Display {
    let mut display = if alone {
        query.display.clone()
    } else {
        query.display.of(&asked.label)
    };
    match &asked.choice {
        Ok(Choice::File(file)) => display = contents_display(query, file, alone),
        Ok(Choice::Line { line, .. }) => display.focus = Some(*line),
        Ok(Choice::Row { .. } | Choice::Site(_)) | Err(_) => {}
    }
    display
}

/// A whole file is displayed as its outline to the first level, so a cut
/// names the outline that shows the rest, in the request's `-o` file when it
/// is the whole request. Among several selections its rows name it, as those
/// of several files do.
fn contents_display(query: &Query, file: &Path, alone: bool) -> Display {
    let json = query.format == delivery::Format::Json;
    let mut display = query.display.outline(Layout {
        depth: Depth::Levels(1),
        every_name: query.display.layout.every_name,
        // Each row says its commit, which is a part of the file's name.
        with_file: revisions::current().is_some(),
        ..Layout::default()
    });
    let mut give = |flag: FlagId, value: Option<&str>| {
        display.argument(flag.short(), Read::Flag(flag));
        if let Some(value) = value {
            display.argument(value, Read::Value(flag));
        }
    };
    give(FlagId::Outline, None);
    give(FlagId::Depth, Some("1"));
    if let Some(config) = query.target.project() {
        give(FlagId::Project, Some(config));
    }
    if let Some(revision) = revisions::current() {
        give(FlagId::Rev, Some(revision.short()));
    }
    if json {
        give(FlagId::Json, None);
    }
    if let Some(output) = query.output.as_deref().filter(|_| alone) {
        give(FlagId::Output, Some(output));
    }
    display.argument(&file.to_string_lossy(), Read::Operand);
    // A document names its file once.
    match alone || json || display.layout.with_file {
        true => display,
        false => display.naming_file(),
    }
}

/// One selection with the forms of its answer.
pub(super) fn section<'a>(
    query: &'a Query,
    asked: &'a Asked,
    answer: &'a Result<ProjectResponse, AnalysisError>,
    display: &'a Display,
    alone: bool,
) -> Section<'a> {
    let project = query.target.project();
    let delivery = match (&asked.choice, answer) {
        (Ok(Choice::File(file)), Ok(ProjectResponse::Outline(outline))) => {
            navigation::contents(outline, file, project, display, alone)
        }
        _ => query::delivery(
            Form {
                operation: query.target.operation(),
                pretty: query.pretty,
                display,
                project,
                base: base(project, asked),
            },
            answer,
        ),
    };
    Section {
        label: &asked.label,
        others: &[],
        exact: true,
        hits: &[],
        empty: selects_nothing(answer),
        unreached: false,
        unselected: matches!(answer, Ok(ProjectResponse::Show(show)) if !navigation::selects(show)),
        // It says that a search is out of date, and nothing to read.
        delivery: match matches!(answer, Err(error) if is_mismatch(error)) {
            true => delivery.aside(),
            false => delivery,
        },
        display,
    }
}

/// Whether a selection is in no file that the project searches.
fn is_elsewhere(error: &AnalysisError) -> bool {
    matches!(error, AnalysisError::Query(error) if error.kind == QueryErrorKind::OutsideProject)
}

/// Whether the text of a hit is not on its line.
pub(super) fn is_mismatch(error: &AnalysisError) -> bool {
    matches!(error, AnalysisError::Query(error) if error.kind == QueryErrorKind::LineMismatch)
}
