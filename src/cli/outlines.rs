//! The rows of `--outline`, as text or as `--jsonl`, of the files and
//! directories that a request names. Each operand is answered as it would be
//! alone, and one file is read, laid out and let go at a time, so that what a
//! request holds grows with the paths of its files and not with their source
//! or rows: with a limit it holds at most that many rows of each operand, and
//! without one it writes the rows of a file before it reads the next
//! (`delivery::Stream`).
//!
//! With a limit the notices, and what failed, come before the first row,
//! since only the last file completes their counts. Without one, that some
//! rows of a directory are shortened is said after them.

use super::Failure;
use super::delivery::{self, Base, Delivered, Display, Ended, Format, Stream};
use super::failure::Code;
use super::navigation::Rows;
use super::paths;
use super::query::{self, Answer};
use super::registry::{ENTRIES, FlagId, OperationId};
use super::request::{FileOperation, Outlines, Query, Target};
use crate::process_limits::Environment;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::{AnalysisError, InputError, InputErrorKind};
use typescript_parser::navigation::{DirectoryFiles, Outline, directory_files, outline_file};
use typescript_parser::project::{
    CapturedFile, CapturedFiles, FilesOf, ProjectRequest, ProjectResponse,
};

/// What an operand stands for, found when it is answered.
struct Operand<'a> {
    /// As the request spells it.
    label: &'a str,
    directory: bool,
    display: Display,
}

/// The files of one operand, or why it has none.
enum Files<'a> {
    /// To be read, each when its turn comes.
    Named(Vec<PathBuf>),
    /// Captured by the project whose configuration comes first.
    Captured(&'a Path, &'a [CapturedFile]),
    /// It failed.
    None(AnalysisError),
}

pub(super) fn run(
    query: &Query,
    outlines: &Outlines,
    environment: &Environment,
) -> Result<(), Delivered> {
    run_after(query, outlines, environment, |_| {})
}

/// `run`, whose stream `begin` begins, once the project has loaded.
pub(super) fn run_after(
    query: &Query,
    outlines: &Outlines,
    environment: &Environment,
    begin: impl FnOnce(&mut Stream),
) -> Result<(), Delivered> {
    match answered(query, outlines, environment, begin) {
        Ok(stream) => stream.end(),
        Err(Ended(end)) => end,
    }
}

/// Answer each operand in turn.
fn answered<'a>(
    query: &'a Query,
    outlines: &Outlines,
    environment: &'a Environment,
    begin: impl FnOnce(&mut Stream),
) -> Result<Stream<'a>, Ended> {
    let alone = outlines.operands.len() == 1 && !outlines.searched;
    let operands: Vec<Operand> = outlines
        .operands
        .iter()
        .map(|label| {
            // One that cannot be read says so when it is read as a file.
            let directory = Path::new(label).is_dir();
            Operand {
                label,
                directory,
                display: display(query, label, directory, alone),
            }
        })
        .collect();
    let captured = match &outlines.project {
        Some(project) if !operands.is_empty() => {
            let asked = operands.iter().map(|operand| match operand.directory {
                true => FilesOf::Directory(operand.label.into()),
                false => FilesOf::File(operand.label.into()),
            });
            Some(captured(query, project, asked.collect(), environment)?)
        }
        Some(_) | None => None,
    };
    let mut stream = Stream::new(query.route());
    begin(&mut stream);
    let mut answer = Answering {
        query,
        environment,
        stream,
        held: Vec::new(),
        found: false,
        streams: query.display.cap(&ENTRIES).unbounded(),
    };
    for (index, operand) in operands.iter().enumerate() {
        match &captured {
            None => answer.read(operand)?,
            Some(files) => {
                let files = match &files.operands[index] {
                    Ok(found) => Files::Captured(&files.project, found),
                    Err(error) => Files::None(error.clone()),
                };
                answer.operand(operand, files)?;
            }
        }
    }
    if answer.found && !answer.streams {
        answer.stream.lines(&answer.held)?;
    }
    Ok(answer.stream)
}

/// A document is of one file, which a directory is not, and only the file
/// system tells.
pub(super) fn refuse_directory(query: &Query) -> Result<(), Failure> {
    let file = match &query.target {
        Target::File {
            file,
            operation: FileOperation::Outline,
        } => file,
        Target::Project {
            request: ProjectRequest::Outline { file },
            ..
        } => file,
        Target::File { .. }
        | Target::Project { .. }
        | Target::Selections(_)
        | Target::Outlines(_)
        | Target::Search(_) => return Ok(()),
    };
    if query.format == Format::Json && file.is_dir() {
        return Err(one_document(", not a directory"));
    }
    Ok(())
}

/// The refusal of a document for what is `not` one file.
pub(super) fn one_document(not: &str) -> Failure {
    Failure::new(
        Code::Operands,
        format!(
            "{} {} takes one FILE{not}; {} prints one row of JSON for each declaration of files and directories",
            OperationId::Outline.operation(),
            FlagId::Json,
            FlagId::Jsonl
        ),
    )
}

/// How the rows of one operand are shown: as the request was given when it
/// is `alone`, and otherwise as a request for it alone that names its file
/// would, which is what the command of a cut repeats.
fn display(query: &Query, label: &str, directory: bool, alone: bool) -> Display {
    let mut display = match alone {
        true => query.display.clone(),
        false => query.display.of(label),
    };
    if directory || display.layout.jsonl {
        // Its rows name their files without being asked to.
        display.layout.with_file = true;
        return display;
    }
    match alone {
        true => display,
        false => display.naming_file(),
    }
}

/// The files that a project, its configuration and whether it answers
/// directly, searches of each of those `asked` for, from one state of it,
/// through its service or loaded here. A failure of the whole request is
/// delivered.
pub(super) fn captured(
    query: &Query,
    (config, direct): &(String, bool),
    asked: Vec<FilesOf>,
    environment: &Environment,
) -> Result<CapturedFiles, Delivered> {
    let request = ProjectRequest::Files(asked);
    let answer: Answer = match direct {
        // The service guards its own process.
        false => query::project_then(config, request, false, std::convert::identity),
        true => query::guarded(query, environment, |finish| {
            query::project_then(config, request, true, |answer| {
                finish()?;
                Ok(answer)
            })
        })?,
    };
    match answer {
        Ok(Ok(ProjectResponse::Files(files))) => Ok(files),
        Ok(Ok(_)) => unreachable!("files are answered by files"),
        Ok(Err(error)) => Err(query::deliver_error(query, error)),
        Err(failure) => Err(delivery::fail(query.route(), failure)),
    }
}

/// The failure of an operand that the file system does not give.
fn unreadable(path: PathBuf, error: &std::io::Error) -> AnalysisError {
    let named = match std::path::absolute(&path) {
        Ok(named) => named,
        // Without a working directory it is named as it was given.
        Err(_) => path,
    };
    AnalysisError::Input(InputError {
        kind: InputErrorKind::Io,
        message: error.to_string(),
        path: Some(named),
        position: None,
    })
}

/// The answer being written.
struct Answering<'a> {
    query: &'a Query,
    environment: &'a Environment,
    stream: Stream<'a>,
    /// The rows that wait for the counts of the last file.
    held: Vec<String>,
    /// Whether any operand has a result, which may be without rows.
    found: bool,
    /// Whether nothing waits.
    streams: bool,
}

impl Answering<'_> {
    /// Answer one operand from the file system.
    fn read(&mut self, operand: &Operand) -> Result<(), Ended> {
        let path = PathBuf::from(operand.label);
        if !operand.directory {
            // Reading a file asks first whether its name is that of one,
            // which a directory that does not exist need not have.
            let files = match std::fs::metadata(&path) {
                Ok(_) => Files::Named(vec![path]),
                Err(error) => Files::None(unreadable(path, &error)),
            };
            return self.operand(operand, files);
        }
        let DirectoryFiles {
            files,
            unread,
            said,
            by_git,
        } = match self.limited(|| directory_files(&path))? {
            Ok(listed) => listed,
            Err(error) => return self.operand(operand, Files::None(error.into())),
        };
        for line in said {
            self.stream.notice(&line);
        }
        for error in &unread {
            self.failed_in(operand, &error.clone().into());
        }
        if files.is_empty() && unread.is_empty() {
            let by_git = match by_git {
                true => " that git tracks or would track",
                false => "",
            };
            let label = operand.label;
            self.stream.failed(
                delivery::UNSELECTED,
                &format!("{label}: no TypeScript or JavaScript files{by_git}"),
            );
            return Ok(());
        }
        self.operand(operand, Files::Named(files))
    }

    /// Answer one operand from its files.
    fn operand(&mut self, operand: &Operand, files: Files) -> Result<(), Ended> {
        let mut rows = Rows::new(self.name(operand), &operand.display);
        let mut found = false;
        match files {
            Files::None(error) => {
                let code = delivery::failure_code(&error);
                self.stream.failed(code, &self.failure(&error));
            }
            Files::Named(files) => {
                for file in files {
                    let answer = self.limited(|| outline_file(&file))?;
                    found |= self.file(operand, answer, &mut rows)?;
                }
            }
            Files::Captured(_, []) => {
                let config = self.query.target.project().expect("a project's files");
                self.stream.failed(
                    delivery::UNSELECTED,
                    &format!(
                        "{}: none of the project's searched files{}",
                        operand.label,
                        delivery::searched_by(config)
                    ),
                );
            }
            Files::Captured(project, files) => {
                for file in files {
                    let answer = self.limited(|| file.outline(project))?;
                    found |= self.file(operand, answer, &mut rows)?;
                }
            }
        }
        if !found {
            return Ok(());
        }
        if let Some(notice) = rows.notice() {
            match rows.missed() {
                true => self.stream.failed(delivery::UNSELECTED, &notice),
                false => self.stream.notice(&notice),
            }
        }
        if rows.missed() {
            return Ok(());
        }
        self.found = true;
        if self.streams {
            return self.stream.lines(&rows.take());
        }
        self.held.append(&mut rows.take());
        Ok(())
    }

    /// Lay out the rows of one file of `operand`, and write those of a
    /// directory's at once unless they wait. Those of a file that is the
    /// whole operand follow its notice. Returns whether it was read.
    fn file(
        &mut self,
        operand: &Operand,
        answer: Result<Outline, AnalysisError>,
        rows: &mut Rows,
    ) -> Result<bool, Ended> {
        match answer {
            Ok(outline) => {
                let file = paths::place(outline.project.as_deref(), &outline.file);
                rows.add(&outline, &file);
                if operand.directory && self.streams {
                    let lines = rows.take();
                    if !lines.is_empty() {
                        self.stream.lines(&lines)?;
                    }
                }
                Ok(true)
            }
            Err(error) if operand.directory => {
                self.failed_in(operand, &error);
                Ok(false)
            }
            Err(error) => {
                let code = delivery::failure_code(&error);
                self.stream.failed(code, &self.failure(&error));
                Ok(false)
            }
        }
    }

    /// Report what failed in a directory, which is otherwise answered: its
    /// rows are not complete, whatever kept this part from being read.
    fn failed_in(&mut self, operand: &Operand, error: &AnalysisError) {
        debug_assert!(operand.directory);
        self.stream.failed(delivery::PARTIAL, &self.failure(error));
    }

    fn failure(&self, error: &AnalysisError) -> String {
        let base = match self.query.target.project() {
            Some(config) => Base::Project(config),
            None => Base::Files,
        };
        delivery::failure_text(base, error)
    }

    /// The name of an operand in its notice: a file's as its rows name it,
    /// and a directory's as the request spells it.
    fn name(&self, operand: &Operand) -> String {
        match (operand.directory, std::path::absolute(operand.label)) {
            (false, Ok(file)) => paths::shown(&file),
            (true, _) | (false, Err(_)) => operand.label.to_owned(),
        }
    }

    /// `query::limited` for this request.
    fn limited<T>(&self, work: impl FnOnce() -> T) -> Result<T, Delivered> {
        query::limited(self.query, self.environment, work)
    }
}
