//! Several selections answered in one request. Each selection is answered
//! as it would be alone: a file is read and parsed once for all that ask
//! about it, a project answers them all as one request, from one state of
//! its files, and one that fails hides no other. A failure of the whole
//! call is reported once, as the failure of one selection is.

use super::delivery::{self, Base, Delivered, Display, Read, Section, Skipped};
use super::navigation::{self, Depth, Layout};
use super::query::{self, Answer, Form};
use super::registry::FlagId;
use super::request::{Asked, Query, Selections};
use crate::process_limits::Environment;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::{AnalysisError, QueryErrorKind};
use typescript_parser::navigation::{
    FileAnswer, FileQuestion, Hit, NameSelector, Selector, answer_files,
};
use typescript_parser::project::{ProjectRequest, ProjectResponse};
use typescript_parser::references::ReferenceAnswer;
use typescript_parser::selections::{Choice, Question, SelectionsRequest, Site};

/// The answer to each selection that the operation can ask about, in
/// request order, or the failure of the whole call, which answered none.
type Answers = Result<Vec<Result<ProjectResponse, AnalysisError>>, Answer>;

/// Answer each selection of `query`, in request order.
pub(super) fn run(
    query: &Query,
    selections: &Selections,
    environment: &Environment,
) -> Result<(), Delivered> {
    match &selections.project {
        // The service guards its own process.
        Some((config, false)) => project(config, selections, false, |answers| {
            deliver(query, selections, answers)
        }),
        Some((config, true)) => query::guarded(query, environment, |finish| {
            project(config, selections, true, |answers| {
                finish()?;
                Ok(deliver(query, selections, answers))
            })
        })?,
        None => query::guarded(query, environment, |finish| {
            let answers = files(selections);
            finish()?;
            Ok(deliver(query, selections, Ok(answers)))
        })?,
    }
}

/// Ask the project about every selection in one request, which it answers
/// from one snapshot.
fn project<T>(
    config: &str,
    selections: &Selections,
    direct: bool,
    deliver: impl FnOnce(Answers) -> T,
) -> T {
    let asked: Vec<Choice> = choices(selections).cloned().collect();
    if asked.is_empty() {
        return deliver(Ok(Vec::new()));
    }
    let request = ProjectRequest::Selections(SelectionsRequest {
        question: selections.question.clone(),
        selections: asked,
    });
    query::project_then(config, request, direct, |answer: Answer| {
        deliver(match answer {
            Ok(Ok(ProjectResponse::Selections(answers))) => Ok(answers),
            Ok(Ok(_)) => unreachable!("selections are answered by selections"),
            Ok(Err(_)) | Err(_) => Err(answer),
        })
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
fn files(selections: &Selections) -> Vec<Result<ProjectResponse, AnalysisError>> {
    let Question::Show(lines) = &selections.question else {
        unreachable!("only show reads a file without a project");
    };
    let questions: Vec<(PathBuf, FileQuestion)> = choices(selections)
        .map(|choice| {
            let file = choice.file();
            let file = file.expect("a name without a file is refused without a project");
            let question = match hit(choice) {
                Some(hit) => FileQuestion::Show(hit, lines.clone()),
                None => FileQuestion::Outline,
            };
            (file.to_owned(), question)
        })
        .collect();
    answer_files(&questions)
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
        }),
        Choice::Site(Site::At { position, .. }) => Some(Selector::At(*position).into()),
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

/// Deliver one selection as its request alone would be, and several as one
/// result. A failure of the whole call says nothing about any selection, so
/// it is delivered once, as any request's is, and leaves out those that were
/// refused beforehand.
fn deliver(query: &Query, selections: &Selections, answers: Answers) -> Result<(), Delivered> {
    let answers = match answers {
        Ok(answers) => answers,
        Err(failure) => return query::deliver_answer(query, failure),
    };
    let alone = selections.asked.len() == 1;
    let displays: Vec<Display> = selections
        .asked
        .iter()
        .map(|asked| display(query, asked, alone))
        .collect();
    let operation = query.target.operation();
    let mut answers = answers.iter();
    let mut sections: Vec<Section> = selections
        .asked
        .iter()
        .zip(&displays)
        .map(|(asked, display)| match &asked.choice {
            Err(refusal) => Section {
                label: &asked.label,
                exact: true,
                hits: &[],
                empty: false,
                unselected: true,
                delivery: delivery::unanswered(operation, refusal),
                display,
            },
            Ok(_) => {
                let answer = answers.next().expect("one answer for each selection");
                section(query, asked, answer, display, alone)
            }
        })
        .collect();
    let delivery = if alone {
        sections.pop().expect("one selection").delivery
    } else {
        delivery::several(operation, sections, Skipped::default())
    };
    delivery::deliver(query.route(), Ok(delivery))
}

/// Whether an answer found no declaration of a name, which a reference
/// search reports as a result without groups.
fn selects_nothing(answer: &Result<ProjectResponse, AnalysisError>) -> bool {
    match answer {
        Ok(ProjectResponse::ReferenceSearch(answer)) => match &**answer {
            ReferenceAnswer::Selected(result) => result.groups.is_empty(),
            ReferenceAnswer::Unselected(_) => false,
        },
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
        Ok(Choice::Site(_)) | Err(_) => {}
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
    if json {
        give(FlagId::Json, None);
    }
    if let Some(output) = query.output.as_deref().filter(|_| alone) {
        give(FlagId::Output, Some(output));
    }
    display.argument(&file.to_string_lossy(), Read::Operand);
    // A document names its file once.
    match alone || json {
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
        exact: true,
        hits: &[],
        empty: selects_nothing(answer),
        unselected: matches!(answer, Ok(ProjectResponse::Show(show)) if !navigation::selects(show)),
        // It says that a search is out of date, and nothing to read.
        delivery: match answer {
            Err(AnalysisError::Query(error)) if error.kind == QueryErrorKind::LineMismatch => {
                delivery.aside()
            }
            _ => delivery,
        },
        display,
    }
}
