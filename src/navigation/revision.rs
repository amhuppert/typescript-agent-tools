//! A commit whose files navigation reads in place of those on disk: what
//! `git show COMMIT:FILE` prints, the text without the conversions of a
//! checkout, except that a link is followed as one on disk is. TypeScript reads
//! no commits, so that all of this is a product rule.
//!
//! A file has the name that it has or would have on disk, and need not be
//! there. Its directories are those on disk as far as they exist, so that a link
//! to one leads where it does for a file on disk. Git resolves the commit once,
//! and one `git cat-file --batch` reads all files, each when it is asked for.

use super::{git, is_input_name, unreadable};
use crate::analysis::{InputError, InputErrorKind};
use crate::input::is_absence;
use crate::source;
use std::cmp::Reverse;
use std::ffi::OsStr;
use std::fmt;
use std::io::{self, BufRead, BufReader, Read as _, Write as _};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A commit of a repository.
pub struct Revision {
    commit: String,
    short: String,
    /// The top of its working tree, without symbolic links.
    top: PathBuf,
    /// The process that reads its files, from the first of them on.
    batch: Mutex<Option<Batch>>,
}

/// `git cat-file --batch`, which answers one name at a time.
struct Batch {
    process: Child,
    names: ChildStdin,
    answers: BufReader<ChildStdout>,
}

/// What a commit has at a path.
enum Object {
    File(Vec<u8>),
    Directory,
    /// A link that leads to no file of the commit.
    Link,
    None,
}

/// What a file that a commit lacks fails with, before what may be meant.
const ABSENT: &str = "no such file at this commit";

/// The most files that an absent one may be, which its failure names.
const NEAR: usize = 3;

/// Whether `message`, which stands after the name of a file, says that a commit
/// lacks it.
pub fn is_absent_at_commit(message: &str) -> bool {
    message
        .strip_prefix(ABSENT)
        .is_some_and(|rest| rest.starts_with("; "))
}

impl fmt::Debug for Revision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {}", self.commit, self.top.display())
    }
}

impl Revision {
    /// The commit that `rev` names, in the repository of the nearest directory
    /// around `file` that exists, or else in that of the working directory. It
    /// fails with a sentence that names `--rev`, the flag that gives `rev`.
    pub fn resolve(rev: &str, file: &Path) -> Result<Self, String> {
        let cannot = |directory: &Path, why: &str| {
            format!(
                "git cannot say which commit --rev {rev} is in {}: {why}",
                directory.display()
            )
        };
        let around = |file: &Path| {
            std::path::absolute(file)
                .and_then(|file| existing(&file))
                .map_err(|error| format!("--rev cannot find {}: {error}", file.display()))
        };
        let (directory, _) = around(file)?;
        // Never an option, whatever it begins with, and only a commit.
        let named = format!("{rev}^{{commit}}");
        let resolve = |directory: &Path| {
            let asked = [
                "rev-parse",
                "--show-toplevel",
                "--verify",
                "--quiet",
                "--end-of-options",
                &named,
            ];
            git::output(directory, &asked)
                .map_err(|error| cannot(directory, &error.to_string()))?
                .ok_or_else(|| "--rev needs git, and none was found to run".to_owned())
        };
        let mut found = resolve(&directory)?;
        // `--quiet` leaves this code to a name that is no commit.
        let is_answer = |code: Option<i32>| matches!(code, Some(0 | 1));
        if !is_answer(found.status.code()) {
            git::in_no_repository(&directory, &found).map_err(|why| cannot(&directory, &why))?;
            // The file is outside the repository that the request is made in.
            let (here, _) = around(Path::new("file"))?;
            found = resolve(&here)?;
            if !is_answer(found.status.code()) {
                git::in_no_repository(&here, &found).map_err(|why| cannot(&here, &why))?;
                return Err(format!(
                    "--rev needs a git repository, and {} is in none",
                    directory.display()
                ));
            }
        }
        let mut lines = found.stdout.split(|&byte| byte == b'\n');
        let top = PathBuf::from(OsStr::from_bytes(lines.next().unwrap_or_default()));
        if !found.status.success() {
            let why = match &found.stderr[..] {
                b"" => String::new(),
                _ => format!(": {}", git::said(&found)),
            };
            return Err(format!(
                "--rev {rev} names no commit of the repository {}{why}",
                top.display()
            ));
        }
        let commit = String::from_utf8_lossy(lines.next().unwrap_or_default()).into_owned();
        let short = git::output(&top, &["rev-parse", "--short", &commit])
            .map_err(|error| cannot(&top, &error.to_string()))?
            .ok_or_else(|| cannot(&top, "it is gone"))?;
        if !short.status.success() {
            return Err(cannot(&top, &git::said(&short)));
        }
        let short = String::from_utf8_lossy(&short.stdout).trim().to_owned();
        Ok(Self {
            commit,
            short,
            top,
            batch: Mutex::new(None),
        })
    }

    /// Its name, whole.
    pub fn commit(&self) -> &str {
        &self.commit
    }

    /// Its name as git abbreviates it.
    pub fn short(&self) -> &str {
        &self.short
    }

    /// Whether `file` is a directory at the commit. One that is absent is none.
    pub fn is_directory(&self, file: &Path) -> Result<bool, InputError> {
        let file = absolute(file)?;
        let name = self.below(&file)?;
        Ok(matches!(self.object(&file, &name)?, Object::Directory))
    }

    /// The text of `file`, an absolute path, as a file on disk is read
    /// (`source::read_text`).
    pub(super) fn text(&self, file: &Path) -> Result<String, InputError> {
        let name = self.below(file)?;
        match self.object(file, &name)? {
            Object::File(bytes) => {
                source::decode_text(bytes).map_err(|error| unreadable(file, &error.to_string()))
            }
            Object::Directory => Err(unreadable(file, "it is a directory at this commit")),
            Object::Link => Err(unreadable(
                file,
                "it is a symbolic link that leads to no file of this commit",
            )),
            Object::None => Err(self.absent(file, &name)),
        }
    }

    /// The path of `file` from the top of the repository.
    fn below(&self, file: &Path) -> Result<PathBuf, InputError> {
        let (directory, rest) =
            existing(file).map_err(|error| unreadable(file, &error.to_string()))?;
        let path = directory.join(rest);
        let name = path.strip_prefix(&self.top).map_err(|_| {
            unreadable(
                file,
                &format!(
                    "it is outside the repository {}, whose files --rev reads",
                    self.top.display()
                ),
            )
        })?;
        if name.as_os_str().as_bytes().contains(&b'\n') {
            return Err(InputError {
                kind: InputErrorKind::Unsupported,
                ..unreadable(file, "--rev reads no file whose name has a line break")
            });
        }
        Ok(name.to_owned())
    }

    /// The process that reads files. A reader that panicked holds nothing that
    /// another could not use.
    fn running(&self) -> MutexGuard<'_, Option<Batch>> {
        self.batch.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What the commit has at `name`, which `file` is.
    fn object(&self, file: &Path, name: &Path) -> Result<Object, InputError> {
        let failed = |why: &str| unreadable(file, &format!("git cannot read it: {why}"));
        let mut batch = self.running();
        if batch.is_none() {
            let started = Batch::start(&self.top).map_err(|error| failed(&error.to_string()))?;
            *batch = Some(started.ok_or_else(|| failed("it is gone"))?);
        }
        let running = batch.as_mut().expect("it was started");
        let object = [self.commit.as_bytes(), b":", name.as_os_str().as_bytes()].concat();
        match running.ask(&object) {
            Ok(Ok(object)) => Ok(object),
            Ok(Err(answer)) => Err(failed(&answer)),
            // It says why it ended, and the next file starts another.
            Err(error) => {
                let ended = batch.take().expect("it was started");
                Err(failed(&ended.end().unwrap_or_else(|| error.to_string())))
            }
        }
    }

    /// Why there is no `file`, which would be `name`, and which file is meant by
    /// it: one in its directory with a name like it, or those of its name
    /// elsewhere. A new name leads to neither, and git knows the old one.
    fn absent(&self, file: &Path, name: &Path) -> InputError {
        let near = match self.near(name) {
            Ok(Some(near)) if near.is_empty() => format!(
                "if it was renamed since, its old name is in git log --follow --name-status --format=%h {}.. -- {}",
                self.short,
                file.display()
            ),
            Ok(Some(near)) => {
                let near: Vec<String> = near
                    .iter()
                    .map(|name| self.top.join(name).display().to_string())
                    .collect();
                let are = if near.len() == 1 { "is" } else { "are" };
                format!("near it {are} {}", near.join(", "))
            }
            Ok(None) => {
                // The one that lacks it may have said why, which only its end
                // completes.
                let ended = self.running().take().and_then(Batch::end);
                let why = ended.map_or_else(String::new, |why| format!(": {why}"));
                return unreadable(
                    file,
                    &format!("git lists it at this commit, but cannot read it{why}"),
                );
            }
            Err(why) => format!("git cannot say what is near it: {why}"),
        };
        unreadable(file, &format!("{ABSENT}; {near}"))
    }

    /// The paths of files that the absent `name` may be, or `None` where the
    /// commit has that name itself.
    fn near(&self, name: &Path) -> Result<Option<Vec<PathBuf>>, String> {
        let listed = git::output(
            &self.top,
            &[
                "ls-tree",
                "-r",
                "-z",
                "--name-only",
                "--full-tree",
                &self.commit,
            ],
        )
        .map_err(|error| error.to_string())?
        .ok_or("it is gone")?;
        if !listed.status.success() {
            return Err(git::said(&listed));
        }
        let files: Vec<&Path> = listed
            .stdout
            .split(|&byte| byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| Path::new(OsStr::from_bytes(path)))
            .collect();
        if files.contains(&name) {
            return Ok(None);
        }
        let own = name.file_name().and_then(OsStr::to_str).unwrap_or_default();
        let beside = files
            .iter()
            .filter(|path| path.parent() == name.parent())
            .filter_map(|path| path.file_name()?.to_str())
            .filter(|name| is_input_name(name));
        if let Some(like) = crate::spelling_suggestion(own, beside) {
            return Ok(Some(vec![name.with_file_name(like)]));
        }
        let mut moved: Vec<&Path> = files
            .into_iter()
            .filter(|path| path.file_name() == name.file_name())
            .collect();
        // Those first that share the most of its path, from its end.
        moved.sort_by_key(|path| {
            let pairs = path.components().rev().zip(name.components().rev());
            Reverse(pairs.take_while(|(one, other)| one == other).count())
        });
        moved.truncate(NEAR);
        Ok(Some(moved.into_iter().map(Path::to_owned).collect()))
    }
}

impl Batch {
    /// Start it in `top`, or `None` without a git to run.
    fn start(top: &Path) -> io::Result<Option<Self>> {
        let started = git::command(top)
            .args(["cat-file", "--batch", "--follow-symlinks"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        Ok(git::ran(started)?.map(|mut process| Self {
            names: process.stdin.take().expect("a pipe"),
            answers: BufReader::new(process.stdout.take().expect("a pipe")),
            process,
        }))
    }

    /// What `object`, a `COMMIT:PATH`, is, or the answer that says neither. It
    /// fails when git has ended.
    fn ask(&mut self, object: &[u8]) -> io::Result<Result<Object, String>> {
        self.names.write_all(&[object, b"\n"].concat())?;
        self.names.flush()?;
        let mut answer = Vec::new();
        self.answers.read_until(b'\n', &mut answer)?;
        if answer.pop() != Some(b'\n') {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if answer.strip_suffix(b" missing") == Some(object) {
            return Ok(Ok(Object::None));
        }
        // `OID TYPE SIZE`, or `REASON SIZE` for a link that is not followed.
        let text = String::from_utf8_lossy(&answer).into_owned();
        let words: Vec<&str> = text.split(' ').collect();
        let Some(size) = words.last().and_then(|size| size.parse::<u64>().ok()) else {
            return Ok(Err(text));
        };
        let mut content = Vec::new();
        self.answers
            .by_ref()
            .take(size + 1)
            .read_to_end(&mut content)?;
        if content.pop() != Some(b'\n') || content.len() as u64 != size {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(match words[..] {
            [_, "blob", _] => Ok(Object::File(content)),
            [_, "tree", _] => Ok(Object::Directory),
            ["dangling" | "loop" | "symlink", _] => Ok(Object::Link),
            // A file stands where its name has a directory.
            ["notdir", _] => Ok(Object::None),
            _ => Err(text),
        })
    }

    /// What it says about its end, if it does.
    fn end(self) -> Option<String> {
        let Self {
            process,
            names,
            answers,
        } = self;
        drop((names, answers));
        let output = process.wait_with_output().ok()?;
        (!output.stderr.is_empty()).then(|| git::said(&output))
    }
}

fn absolute(file: &Path) -> Result<PathBuf, InputError> {
    std::path::absolute(file).map_err(|error| unreadable(file, &error.to_string()))
}

/// The nearest directory around `file`, an absolute path, that exists, without
/// symbolic links, and the rest of the path.
fn existing(file: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let components: Vec<Component> = file.components().collect();
    let mut length = components.len().saturating_sub(1).max(1);
    loop {
        let directory: PathBuf = components[..length].iter().collect();
        match directory.canonicalize() {
            Ok(mut directory) if directory.is_dir() => {
                let mut rest = PathBuf::new();
                for component in &components[length..] {
                    if !matches!(component, Component::ParentDir) {
                        rest.push(component);
                    } else if !rest.pop() {
                        directory.pop();
                    }
                }
                return Ok((directory, rest));
            }
            Ok(_) => {}
            Err(error) if is_absence(&error) => {}
            Err(error) => return Err(error),
        }
        if length == 1 {
            return Err(io::ErrorKind::NotFound.into());
        }
        length -= 1;
    }
}
