//! `--rev`: which commit a request reads its files at, and which names of files
//! say one. The library reads the commit (`navigation::Revision`), and
//! `types::row` owns the form `COMMIT:FILE`.
//!
//! This process answers one request, so its commit is resolved once, as soon as
//! the first file is known, whose repository it is of. `super::paths` then names
//! each file with it, and `super::delivery::Display` repeats it in each command
//! by its own name, which moves with no branch.
//!
//! A name that says a commit is a row of such an answer, a line of `git grep` or
//! the operand of `git show`. It is never read as another file: where the commit
//! is not that of the request, the request is refused.

use super::Failure;
use super::command_line;
use super::delivery::Display;
use super::failure::Code;
use super::registry::FlagId;
use super::request::{FileOperation, Query, Target};
use super::selector::Selection;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use typescript_parser::navigation::{Revision, is_input_name};
use typescript_parser::selections::Choice;
use typescript_parser::types::{at_commit, of_commit};

static CURRENT: OnceLock<Revision> = OnceLock::new();

/// The commit at which the request reads its files; `None` for those on disk.
pub(super) fn current() -> Option<&'static Revision> {
    CURRENT.get()
}

/// Say in `document`, which names a file, at which commit that was read.
pub(super) fn name_in(document: &mut Value) {
    if let Some(revision) = current() {
        document["rev"] = revision.commit().into();
    }
}

/// Resolve the commit of `query`, if it names one, and leave out what its
/// operands say of it. Those of a search on stdin are known later (`Names`).
pub(super) fn enter(query: &mut Query) -> Result<(), Failure> {
    let mut names = Names::new(&query.display);
    match &mut query.target {
        Target::File {
            file,
            operation: FileOperation::Outline | FileOperation::Show(..),
        } => names.read(file).map(drop),
        Target::Project { request, .. } => request
            .operands()
            .into_iter()
            .try_for_each(|file| names.read(file).map(drop)),
        Target::Selections(selections) => {
            let mut asked = selections.asked.iter_mut();
            asked.try_for_each(|asked| match &mut asked.choice {
                Ok(choice) => names.choose(choice, &mut asked.label),
                Err(_) => Ok(()),
            })
        }
        Target::Outlines(outlines) => outlines.operands.iter_mut().try_for_each(|operand| {
            operand.drain(..names.commit(Path::new(&*operand))?);
            Ok(())
        }),
        // A batch and a test view are of files on disk.
        Target::File { .. } | Target::Search(_) | Target::Names(_) => Ok(()),
    }?;
    let left_out = names.left_out;
    query.display.leave_out(&left_out);
    Ok(())
}

/// The names of files in a request, read one by one.
pub(super) struct Names<'a> {
    display: &'a Display,
    rev: Option<&'a str>,
    /// What stood before a `:` in one, and the commit that git says it is.
    known: HashMap<String, Option<String>>,
    /// What was left out of them, each with its `:`.
    left_out: Vec<String>,
}

impl<'a> Names<'a> {
    pub(super) fn new(display: &'a Display) -> Self {
        Self {
            display,
            rev: display.given(FlagId::Rev),
            known: HashMap::new(),
            left_out: Vec::new(),
        }
    }

    /// Read the file of a `selection` on stdin. A line that an answer may have
    /// (`Search::said`) refuses nothing, as only its text shows that it is a hit.
    pub(super) fn select(
        &mut self,
        selection: &mut Selection,
        is_said: bool,
    ) -> Result<(), Failure> {
        match self.choose(&mut selection.choice, &mut selection.label) {
            // No file is read before the commit is known.
            Err(failure) if !is_said || self.rev.is_some() && current().is_none() => Err(failure),
            Ok(()) | Err(_) => Ok(()),
        }
    }

    /// Read the file of `choice`, with which its `label` begins.
    fn choose(&mut self, choice: &mut Choice, label: &mut String) -> Result<(), Failure> {
        let Some(file) = choice.file_mut() else {
            return Ok(());
        };
        let given = file.to_string_lossy().into_owned();
        let length = self.read(file)?;
        if let Some(rest) = label.strip_prefix(&given[..length]) {
            *label = rest.to_owned();
        }
        Ok(())
    }

    /// Leave out what `file` says of the commit, and say how long that was.
    fn read(&mut self, file: &mut PathBuf) -> Result<usize, Failure> {
        let length = self.commit(file)?;
        if let Some(name) = file.to_str().filter(|_| length > 0) {
            *file = name[length..].into();
        }
        Ok(length)
    }

    /// How long the part of `name` is that says the commit of the request, with
    /// its `:`. The request is refused where that is another, where it reads no
    /// commit, and where the name is that of a directory.
    fn commit(&mut self, name: &Path) -> Result<usize, Failure> {
        let said = name.to_str().and_then(of_commit);
        let Some(rev) = self.rev else {
            return match said {
                Some((commit, file)) if matches!(name.try_exists(), Ok(false)) => {
                    self.unasked(commit, file)
                }
                Some(_) | None => Ok(0),
            };
        };
        let bare = said.map_or(name, |(_, file)| Path::new(file));
        let revision = match current() {
            Some(revision) => revision,
            None => {
                let resolved = Revision::resolve(rev, bare)
                    .map_err(|message| Failure::new(Code::Revision, message))?;
                CURRENT.get_or_init(|| resolved)
            }
        };
        let (file, length) = match said {
            Some((commit, file)) if self.is_of(revision, rev, commit, file)? => {
                let left_out = at_commit(commit, "");
                let length = left_out.len();
                if !self.left_out.contains(&left_out) {
                    self.left_out.push(left_out);
                }
                (bare, length)
            }
            Some(_) | None => (name, 0),
        };
        // Reading a file says itself what is wrong with its name.
        if !is_input_name(&file.to_string_lossy())
            && matches!(revision.is_directory(file), Ok(true))
        {
            return Err(self.directory(revision, file));
        }
        Ok(length)
    }

    /// Whether `commit` is a name of `revision`, which the request gives as
    /// `rev`, before `file`. One that names another commit refuses the request,
    /// and one that names none is a part of the name of a file.
    fn is_of(
        &mut self,
        revision: &Revision,
        rev: &str,
        commit: &str,
        file: &str,
    ) -> Result<bool, Failure> {
        if commit == rev || commit == revision.short() || commit == revision.commit() {
            return Ok(true);
        }
        match self.resolved(commit, file) {
            None => Ok(false),
            Some(same) if same == revision.commit() => Ok(true),
            Some(_) => Err(Failure::new(
                Code::Operands,
                format!(
                    "{} is not at the commit of {} {rev}, {}: one call reads one commit",
                    at_commit(commit, file),
                    FlagId::Rev,
                    revision.short()
                ),
            )),
        }
    }

    /// The commit that `name` stands for in the repository of `file`, if any.
    /// Where git fails there is none either: `name` is then a part of the name of
    /// a file that does not exist, and reading that is the failure to report.
    fn resolved(&mut self, name: &str, file: &str) -> Option<&str> {
        let known = self.known.entry(name.to_owned()).or_insert_with(|| {
            let resolved = Revision::resolve(name, Path::new(file)).ok()?;
            Some(resolved.commit().to_owned())
        });
        known.as_deref()
    }

    /// Refuse `file` at `commit` in a request that reads files on disk, unless
    /// that is no commit.
    fn unasked(&mut self, commit: &str, file: &str) -> Result<usize, Failure> {
        if self.resolved(commit, file).is_none() {
            return Ok(0);
        }
        let name = at_commit(commit, file);
        if self.display.given(FlagId::Project).is_some() {
            return Err(Failure::new(
                Code::Operands,
                format!(
                    "{name} is a file at a commit, and a project is read from disk: name {file} for the file that is there"
                ),
            ));
        }
        let reads = format!("{name} is a file at a commit, which {} reads", FlagId::Rev);
        Err(match self.display.at_commit(commit) {
            Some(command) => Failure::new(Code::Operands, reads).with_next(command),
            None => Failure::new(
                Code::Operands,
                format!(
                    "{reads}; one call reads all its files at one commit or on disk, so ask for the others apart"
                ),
            ),
        })
    }

    /// The refusal of a directory, whose files git lists.
    fn directory(&self, revision: &Revision, directory: &Path) -> Failure {
        let directory = directory.to_string_lossy();
        let commit = revision.short();
        let operation = match self.display.is_show() {
            true => FlagId::Show,
            false => FlagId::Outline,
        };
        Failure::new(
            Code::Operands,
            format!(
                "{directory} is a directory at {commit}, and {} reads files: git ls-tree -r --name-only {commit} {} lists those in it, for {}",
                FlagId::Rev,
                command_line::render(&[&*directory]),
                command_line::render(&[
                    "tsparse",
                    operation.flag().name,
                    FlagId::Rev.flag().name,
                    commit,
                    "-"
                ]),
            ),
        )
    }
}
