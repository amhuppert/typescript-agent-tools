//! Answering a query: file navigation in this process, or a project request
//! through the project's service or a project loaded here. Both project
//! entries answer through `ProjectSession::execute_then`, the one boundary that
//! refreshes a generation before any operation; the service keeps that
//! session between requests. Every answer, and a failure that leaves none,
//! goes to the one delivery policy.

use super::Failure;
use super::delivery::{self, Base, Delivered, Delivery, Display, Route};
use super::failure::Code;
use super::navigation;
use super::request::{FileOperation, Names, Outlines, Query, Search, Target};
use super::{check, hits, outlines, revisions, selections};
use crate::process_limits::{Context, Environment};
use std::io;
use std::path::Path;
use typescript_parser::analysis::AnalysisError;
use typescript_parser::navigation::{
    outline_file_at, show_file_lines, show_files, test_outline_file,
};
use typescript_parser::project::{Progress, ProjectRequest, ProjectResponse, ProjectSession};
use typescript_parser::uses::UsesAnswer;

/// An answer, or the failure that left none.
pub(crate) type Answer = Result<Result<ProjectResponse, AnalysisError>, Failure>;

pub(crate) fn run(mut query: Query) -> Result<(), Delivered> {
    // Every query reads the environment before anything else, whichever
    // entry answers it, so an invalid value fails alike in both.
    let environment = match Environment::read() {
        Ok(environment) => environment,
        Err(failure) => return Err(delivery::fail(query.route(), failure)),
    };
    revisions::enter(&mut query).map_err(|failure| delivery::fail(query.route(), failure))?;
    outlines::refuse_directory(&query).map_err(|failure| delivery::fail(query.route(), failure))?;
    // The service protects its own process. Direct/file reads protect this one;
    // edit application has a separate entry and must never be killed mid-write.
    match &query.target {
        Target::Selections(selected) => selections::run(&query, selected, &environment),
        Target::Outlines(asked) => outlines::run(&query, asked, &environment),
        Target::Search(search) => hits::run(&query, search, &environment),
        Target::Names(names) => check::run(&query, names, &environment),
        Target::Project {
            config,
            request,
            direct: false,
        } => project_then(config, request.clone(), false, |answer| {
            deliver_answer(&query, answer)
        }),
        Target::File { .. } | Target::Project { .. } => {
            guarded(&query, &environment, |finish| {
                answer(&query.target, |answer| {
                    finish()?;
                    let delivered = deliver_answer(&query, answer);
                    if matches!(
                        query.target,
                        Target::Project {
                            request: ProjectRequest::CallPaths(_) | ProjectRequest::ValueFlow(_),
                            ..
                        }
                    ) {
                        // The only request in this process. Delivery has flushed or
                        // reported its failure. As for the one-shot session below,
                        // the OS can reclaim this heap without running destructors.
                        std::process::exit(delivered.map_or_else(|d| d.code().into(), |()| 0));
                    }
                    Ok(delivered)
                })
            })?
        }
    }
}

/// Do the work of `query` that this process does under its limits, which
/// deliver the query's failure and exit when it exceeds one. `work` calls
/// the function it is given before it delivers anything.
pub(super) fn guarded<T>(
    query: &Query,
    environment: &Environment,
    work: impl FnOnce(Box<dyn FnOnce() -> io::Result<()> + '_>) -> io::Result<T>,
) -> Result<T, Delivered> {
    guarded_with(query, environment, |_| None, work)
}

/// `guarded`, where `partly` delivers what the work has done when it exceeds a
/// limit, if that says more than the failure.
pub(super) fn guarded_with<T>(
    query: &Query,
    environment: &Environment,
    partly: impl Fn(&AnalysisError) -> Option<Result<(), Delivered>> + Sync,
    work: impl FnOnce(Box<dyn FnOnce() -> io::Result<()> + '_>) -> io::Result<T>,
) -> Result<T, Delivered> {
    crate::process_limits::run(
        environment,
        |failure| {
            let error = failure.into_error(&environment.limits(), Context::Direct);
            if let Some(delivered) = partly(&error) {
                return delivered.map_or_else(|delivered| delivered.code().into(), |()| 0);
            }
            // The process exits as its query's failure does.
            let code = delivery::failure_code(&error);
            let answer = Err(error);
            match delivery::deliver(query.route(), Ok(delivery(query.form(), &answer))) {
                Ok(()) => code.into(),
                Err(delivered) => delivered.code().into(),
            }
        },
        work,
    )
    .map_err(|error| {
        delivery::fail(
            query.route(),
            Failure::new(Code::Watchdog, error.to_string()),
        )
    })
}

pub(super) fn deliver_answer(query: &Query, answer: Answer) -> Result<(), Delivered> {
    match answer {
        Ok(answer) => delivery::deliver(query.route(), Ok(delivery(query.form(), &answer))),
        Err(failure) => delivery::deliver(query.route(), Err(failure)),
    }
}

/// Deliver the failure of a whole query.
pub(super) fn deliver_error(query: &Query, error: AnalysisError) -> Delivered {
    match deliver_answer(query, Ok(Err(error))) {
        Err(delivered) => delivered,
        Ok(()) => unreachable!("every analysis failure has an exit code"),
    }
}

/// Do `work`, which reads one file or lists one directory, under the limits
/// of a query: a request may ask for any number of them, and the time that a
/// reader takes for what they print is not theirs.
pub(super) fn limited<T>(
    query: &Query,
    environment: &Environment,
    work: impl FnOnce() -> T,
) -> Result<T, Delivered> {
    guarded(query, environment, |finish| {
        let done = work();
        finish()?;
        Ok(done)
    })
}

impl Query {
    /// Where this query's outcomes go: its documents name its operation.
    pub(super) fn route(&self) -> Route<'_> {
        Route {
            format: self.format,
            pretty: self.pretty,
            output: self.output.as_deref(),
            new_file: false,
            operation: Some(self.target.operation()),
            fields: &[],
        }
    }

    /// The form of this query's one answer.
    fn form(&self) -> Form<'_> {
        Form {
            operation: self.target.operation(),
            pretty: self.pretty,
            display: &self.display,
            project: self.target.project(),
            base: match &self.target {
                Target::File { file, .. } => Base::File(file),
                Target::Project { config, .. } | Target::Names(Names { config, .. }) => {
                    Base::Project(config)
                }
                Target::Selections(selected) => selected.base(),
                Target::Outlines(Outlines { project, .. })
                | Target::Search(Search { project, .. }) => match project {
                    Some((config, _)) => Base::Project(config),
                    None => Base::Files,
                },
            },
        }
    }
}

/// How one answer is laid out, whether it is its request's only one.
#[derive(Clone, Copy)]
pub(super) struct Form<'a> {
    /// The operation its documents name.
    pub(super) operation: &'static str,
    pub(super) pretty: bool,
    pub(super) display: &'a Display,
    /// The request's `--project` spelling.
    pub(super) project: Option<&'a str>,
    pub(super) base: Base<'a>,
}

impl<'a> Form<'a> {
    /// The `--project` of a request that only a project answers.
    fn config(&self) -> &'a str {
        self.project.expect("only a project answers this request")
    }
}

fn answer<T>(target: &Target, deliver: impl FnOnce(Answer) -> T) -> T {
    match target {
        Target::File { file, operation } => deliver(match operation {
            FileOperation::Outline => {
                Ok(outline_file_at(file, revisions::current()).map(ProjectResponse::Outline))
            }
            FileOperation::Show(selector, lines) => {
                let show = show_file_lines(file, selector, lines, revisions::current());
                Ok(show.map(|show| ProjectResponse::Show(Box::new(show))))
            }
            FileOperation::TestOutline => {
                Ok(test_outline_file(file).map(ProjectResponse::TestOutline))
            }
            FileOperation::ShowBatch => super::batch::selections(file)
                .map(|selections| Ok(ProjectResponse::ShowBatch(show_files(selections)))),
        }),
        Target::Project {
            config,
            request,
            direct,
        } => project_then(config, request.clone(), *direct, deliver),
        Target::Selections(_) | Target::Outlines(_) | Target::Search(_) | Target::Names(_) => {
            unreachable!("cli::selections, cli::outlines, cli::hits and cli::check answer them")
        }
    }
}

/// The answer to `request`, a part of `query`, under its limits where this
/// process answers it.
pub(super) fn asked(
    query: &Query,
    config: &str,
    direct: bool,
    request: ProjectRequest,
    environment: &Environment,
) -> Result<Answer, Delivered> {
    if !direct {
        // The service guards its own process.
        return Ok(project(config, request, false));
    }
    guarded(query, environment, |finish| {
        project_then(config, request, true, |answer| {
            finish()?;
            Ok(answer)
        })
    })
}

/// A project request through the service, unless `direct`. Either way,
/// the request's file operand is made absolute here, and diagnostics that
/// name it get the caller's spelling back (`ProjectRequest::make_absolute`),
/// so the two entries answer alike from any working directory.
pub(crate) fn project(config: &str, request: ProjectRequest, direct: bool) -> Answer {
    project_then(config, request, direct, std::convert::identity)
}

/// `project`, delivering the answer while a project loaded here holds what
/// it answered from.
pub(super) fn project_then<T>(
    config: &str,
    request: ProjectRequest,
    direct: bool,
    deliver: impl FnOnce(Answer) -> T,
) -> T {
    project_with(config, request, direct, &Progress::default(), deliver)
}

/// `project_then`, where a project loaded here keeps in `progress` what a list
/// has answered. The service keeps its own.
pub(super) fn project_with<T>(
    config: &str,
    mut request: ProjectRequest,
    direct: bool,
    progress: &Progress,
    deliver: impl FnOnce(Answer) -> T,
) -> T {
    let spelled = match request.make_absolute() {
        Ok(spelled) => spelled,
        Err(error) => return deliver(Ok(Err(error))),
    };
    let done = |mut answer: Answer| {
        if let Ok(answer) = &mut answer {
            spelled.restore(answer);
        }
        deliver(answer)
    };
    if !direct {
        return done(service(config, request));
    }
    // Edits also enter here without going through run's preflight.
    if let Err(failure) = Environment::read() {
        return done(Err(failure));
    }
    // This process exits after its only request. The session holds no
    // external resources and the OS reclaims its memory at exit.
    match ProjectSession::for_one_request(Path::new(config)) {
        Ok(session) => {
            let mut session = std::mem::ManuallyDrop::new(session);
            session.execute_with(request, progress, |result| done(Ok(result)))
        }
        Err(error) => done(Ok(Err(error.into()))),
    }
}

fn service(config: &str, request: ProjectRequest) -> Answer {
    match crate::service::execute(config, request) {
        Ok(response) => Ok(Ok(response)),
        Err(crate::service::Error::Analysis(error)) => Ok(Err(error)),
        Err(crate::service::Error::Unanswered(failure)) => Err(failure),
    }
}

/// The forms of one answer.
pub(super) fn delivery<'a>(
    form: Form<'a>,
    answer: &'a Result<ProjectResponse, AnalysisError>,
) -> Delivery<'a> {
    let display = form.display;
    match answer {
        Ok(ProjectResponse::References(result)) => {
            super::references::result(result, form.config(), form.pretty, display)
        }
        Ok(ProjectResponse::ReferenceSearch(answer)) => {
            super::references::answer(answer, form.config(), form.pretty, display)
        }
        Ok(ProjectResponse::Uses(answer)) => match &**answer {
            UsesAnswer::Unselected(selection) => {
                super::references::unselected(selection, form.config(), form.pretty, display)
            }
            UsesAnswer::Counted(_) => unreachable!("counts are delivered by cli::summary"),
        },
        Ok(ProjectResponse::Exports(_)) => {
            unreachable!("the exports of a file are delivered by cli::summary")
        }
        Ok(ProjectResponse::Outline(outline)) => navigation::outline(outline, display),
        Ok(ProjectResponse::Show(show)) => {
            let mut delivery = navigation::show(show, display, form.project);
            // `--pretty` without `--json` is `--references`'s, whose
            // unselected answers it makes documents too.
            if form.pretty && !display.is_show() {
                delivery.text = None;
            }
            delivery
        }
        Ok(ProjectResponse::ShowBatch(results)) => navigation::show_batch(results, display),
        Ok(ProjectResponse::TestOutline(outline)) => navigation::test_outline(outline, display),
        Ok(ProjectResponse::CallPaths(answer)) => super::call_paths::answer(answer, display),
        Ok(ProjectResponse::ValueFlow(answer)) => super::value_flow::answer(answer, display),
        Ok(ProjectResponse::Type(answer)) => super::types::answer(answer, form.config(), display),
        Ok(ProjectResponse::Definition(answer)) => {
            super::references::definition(answer, form.config())
        }
        Ok(ProjectResponse::Constructs(answer)) => super::constructs::answer(answer, display),
        Ok(ProjectResponse::Files(_)) => unreachable!("files are outlined by cli::outlines"),
        Ok(
            ProjectResponse::Selections(_)
            | ProjectResponse::Unanswered { .. }
            | ProjectResponse::Rest { .. },
        ) => {
            unreachable!("several selections are delivered by cli::selections")
        }
        Ok(ProjectResponse::CheckNames(_)) => unreachable!("names are delivered by cli::check"),
        Ok(
            ProjectResponse::Edit(_)
            | ProjectResponse::NamesBefore(_)
            | ProjectResponse::NewNames(_),
        ) => unreachable!("edit requests are delivered by cli::editing"),
        Ok(ProjectResponse::CheckLoad(_)) => {
            unreachable!("load checks are delivered by cli::doctor")
        }
        Err(error) => delivery::failure(form.operation, form.base, error),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::cli::delivery::{Display, Format, Limit};
    use crate::cli::registry::OperationId;
    use serde_json::{Value, json};
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;
    use typescript_parser::navigation::Selector;

    /// A path that is not Unicode: navigation reports it as unsupported
    /// input without reading it.
    fn not_unicode() -> PathBuf {
        PathBuf::from(std::ffi::OsString::from_vec(
            b"/navigation-\xff/x.ts".to_vec(),
        ))
    }

    fn query(operation: FileOperation, format: Format, output: Option<String>) -> Query {
        Query {
            target: Target::File {
                file: not_unicode(),
                operation,
            },
            format,
            pretty: false,
            display: Display::new(
                OperationId::Show.operation(),
                Limit::Default,
                output.is_some(),
                vec!["tsparse".into()],
            ),
            output,
        }
    }

    #[test]
    fn a_path_that_is_not_unicode_is_a_typed_failure_in_both_formats() {
        let outline = query(FileOperation::Outline, Format::Text, None);
        {
            // The diagnostic text mode writes to stderr.
            let Ok(answer) = answer(&outline.target, std::convert::identity) else {
                panic!("file navigation always answers");
            };
            let failure = delivery(outline.form(), &answer);
            assert!(!failure.text_is_result);
            assert_eq!(
                failure.text.unwrap()().body,
                "/navigation-\u{FFFD}/x.ts: the file name is not Unicode, so it cannot be named exactly"
            );
        }
        let result = run(outline);
        assert_eq!(result.map_err(|delivered| delivered.code()), Err(1));

        let directory = std::env::temp_dir().join(format!(
            "tsparse-navigation-delivery-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let output = directory.join("error.json");
        let result = run(query(
            FileOperation::Show(Selector::Name("x".into()), Default::default()),
            Format::Json,
            Some(output.to_str().unwrap().into()),
        ));
        assert_eq!(result.map_err(|delivered| delivered.code()), Err(1));
        let document: Value =
            serde_json::from_str(&std::fs::read_to_string(&output).unwrap()).unwrap();
        std::fs::remove_dir_all(&directory).unwrap();
        // Identity fields hold exact paths only; the lossy form is a message.
        assert_eq!(
            document,
            json!({
                "operation": "show",
                "outcome": "error",
                "file": null,
                "error": {
                    "kind": "Unsupported",
                    "message": "/navigation-\u{FFFD}/x.ts: the file name is not Unicode, so it cannot be named exactly",
                    "path": null,
                    "position": null,
                },
            })
        );
    }
}
