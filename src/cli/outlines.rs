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
use super::navigation::{Missed, Rows};
use super::paths;
use super::query;
use super::references::NO_TESTS;
use super::registry::{ENTRIES, FlagId, OperationId};
use super::request::{FileOperation, Outlines, Query, Target};
use super::revisions;
use crate::process_limits::Environment;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::{AnalysisError, InputError, InputErrorKind};
use typescript_parser::file_class::FileClass;
use typescript_parser::navigation::{DirectoryFiles, Outline, directory_files, outline_file_at};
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

/// How many of the files of a directory or a search `--no-tests` leaves out.
pub(super) struct LeftOut {
    count: usize,
    of: usize,
}

impl LeftOut {
    /// Take from `files` those whose class it leaves out, if `no_tests`.
    pub(super) fn of<T>(
        no_tests: bool,
        files: &mut Vec<T>,
        class: impl Fn(&T) -> FileClass,
    ) -> Self {
        let of = files.len();
        if no_tests {
            files.retain(|file| !FileClass::NO_TESTS.contains(&class(file)));
        }
        Self {
            count: of - files.len(),
            of,
        }
    }

    /// Say so of the files of `label`. Where none is left, nothing was
    /// selected.
    pub(super) fn say(&self, stream: &mut Stream, label: &str) {
        let files = match (self.count, self.of) {
            (0, _) => return,
            (1, 1) => "its one file".to_owned(),
            (count, of) if count == of => format!("all {of} files"),
            (count, of) => format!("{count} of {of} files"),
        };
        let notice = format!("{label}{LEFT_OUT}{files} ({NO_TESTS})");
        match self.count == self.of {
            true => stream.failed(delivery::UNSELECTED, &notice),
            false => stream.notice(&notice),
        }
    }

    /// The label of `line`, if it is what `say` says.
    pub(super) fn noticed(line: &str) -> Option<&str> {
        let (label, files) = line.split_once(LEFT_OUT)?;
        files.ends_with(&format!(" ({NO_TESTS})")).then_some(label)
    }
}

/// What `LeftOut::say` says after the label.
const LEFT_OUT: &str = ": --no-tests left out ";

/// The class of the file at `path`, as a request spells it: by its path from
/// the directory of the `project`, or without one from the working directory.
/// Outside that directory it counts from where the two paths part.
pub(super) fn class_of(project: Option<&(String, bool)>, path: &Path) -> FileClass {
    let from = match project {
        Some((config, _)) => paths::project(config).parent().map(Path::to_path_buf),
        None => std::env::current_dir().ok(),
    };
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let path = paths::resolved(&path);
    let mut from = from.iter().flat_map(|from| from.components());
    let apart = path
        .components()
        .skip_while(|&component| from.next() == Some(component));
    let segments: Vec<_> = apart
        .map(|component| component.as_os_str().to_string_lossy())
        .collect();
    FileClass::of(&segments.join("/"))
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
            // One that cannot be read says so when it is read as a file, and
            // one at a commit is refused before.
            let directory = revisions::current().is_none() && Path::new(label).is_dir();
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
        searched: outlines.searched.then(Default::default),
        no_tests: outlines.no_tests,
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
    let missed = answer.searched.take();
    let layout = &query.display.layout;
    if let Some(notice) = missed.and_then(|(files, missed)| missed.notice(layout, files)) {
        answer.stream.failed(delivery::UNSELECTED, &notice);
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
        | Target::Search(_)
        | Target::Names(_) => return Ok(()),
    };
    if query.format == Format::Json && revisions::current().is_none() && file.is_dir() {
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
    let answer = query::asked(query, config, *direct, request, environment)?;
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
    /// The files of a search that were read, and those without a row that
    /// `--match` asks for, which are said last; `None` for operands.
    searched: Option<(usize, Missed)>,
    /// Whether a directory is read without its tests and stories.
    no_tests: bool,
}

impl Answering<'_> {
    /// Answer one operand from the file system.
    fn read(&mut self, operand: &Operand) -> Result<(), Ended> {
        let path = PathBuf::from(operand.label);
        if !operand.directory {
            // Reading a file asks first whether its name is that of one,
            // which a directory that does not exist need not have.
            // At a commit git says so when it is read.
            let found = match revisions::current() {
                Some(_) => Ok(()),
                None => std::fs::metadata(&path).map(drop),
            };
            let files = match found {
                Ok(()) => Files::Named(vec![path]),
                Err(error) => Files::None(unreadable(path, &error)),
            };
            return self.operand(operand, files);
        }
        let DirectoryFiles {
            mut files,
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
        let left_out = LeftOut::of(self.no_tests, &mut files, |file| class_of(None, file));
        left_out.say(&mut self.stream, operand.label);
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
                    let answer = self.limited(|| outline_file_at(&file, revisions::current()))?;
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
                let mut files: Vec<&CapturedFile> = files.iter().collect();
                let left_out =
                    LeftOut::of(self.no_tests && operand.directory, &mut files, |file| {
                        FileClass::of(&file.file)
                    });
                left_out.say(&mut self.stream, operand.label);
                for file in files {
                    let answer = self.limited(|| file.outline(project))?;
                    found |= self.file(operand, answer, &mut rows)?;
                }
            }
        }
        if !found {
            return Ok(());
        }
        // They are one question, and a reader who sent it may not know them.
        if let (Some((files, missed)), false) = (&mut self.searched, operand.directory) {
            *files += 1;
            if rows.missed() {
                missed.add(&rows);
                return Ok(());
            }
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
                let file = paths::operand(outline.project.as_deref(), &outline.file);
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
