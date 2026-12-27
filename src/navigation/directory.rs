//! The files that a directory stands for in file navigation: a product rule,
//! which TypeScript has none of, as it takes files from a configuration.
//!
//! In a repository git decides: the files that it tracks or would track in
//! the directory. Where git has no say, which is outside a repository,
//! without a git to run, or in a directory that it ignores, the directory is
//! walked, skipping `node_modules` and names that begin with a dot. Any other
//! failure of git is a failure: a walk would list files that git ignores.
//! A repository that git or a walk meets on the way, a submodule or not,
//! answers for its own files.
//!
//! Either way the files are those with a name navigation reads
//! (`is_input_name`), ordered by the bytes of their paths, as `git ls-files`
//! and `LC_ALL=C sort` order them. A link to a directory is not followed.

use super::{git, is_input_name, unreadable};
use crate::analysis::InputError;
use crate::input::is_absence;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Output;

/// The files of a directory, and what of it could not be read.
#[derive(Debug, Default)]
pub struct DirectoryFiles {
    /// Absolute paths, each once. One may still not be readable.
    pub files: Vec<PathBuf>,
    /// What in it could not be read, for which files are missing from `files`
    /// or are there that git ignores.
    pub unread: Vec<InputError>,
    /// What git said of the user's own configuration, as lines, each once.
    pub said: Vec<String>,
    /// Whether git decided for any of it, so that it may ignore others.
    pub by_git: bool,
}

/// A repository, and what git lists there: paths below it, that of a
/// repository inside it with a final `/`.
type Listed = (PathBuf, Vec<OsString>);

/// The files of `directory`, which may itself be a link and have any name. It
/// fails when the directory itself cannot be read.
pub fn directory_files(directory: &Path) -> Result<DirectoryFiles, InputError> {
    let directory = std::path::absolute(directory)
        .map_err(|error| unreadable(directory, &error.to_string()))?;
    let mut found = DirectoryFiles::default();
    let mut repositories: Vec<Listed> = Vec::new();
    match git_files(&directory, &mut found)? {
        Some(names) => repositories.push((directory, names)),
        None => walk(&directory, &mut repositories, &mut found)?,
    }
    while let Some((repository, names)) = repositories.pop() {
        entries(&repository, names, &mut repositories, &mut found);
    }
    found.files.sort_unstable_by(|a, b| path_order(a, b));
    // A file with a merge conflict is listed once for each version.
    found.files.dedup();
    Ok(found)
}

/// The order in which a directory's files are answered, of a project too:
/// that of their paths' bytes.
pub(crate) fn path_order(a: &Path, b: &Path) -> Ordering {
    a.as_os_str().as_bytes().cmp(b.as_os_str().as_bytes())
}

/// Whether a file of this name is listed. The lossy form of a name that is
/// not Unicode has its extension, and reading the file reports the name.
fn is_input(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| is_input_name(&name.to_string_lossy()))
}

/// Add the files of what git lists in `repository` to `found`, and to
/// `repositories` those among it, which git leaves to themselves.
fn entries(
    repository: &Path,
    names: Vec<OsString>,
    repositories: &mut Vec<Listed>,
    found: &mut DirectoryFiles,
) {
    let mut links = Links {
        repository,
        lead: HashMap::new(),
    };
    let mut closed: Vec<PathBuf> = Vec::new();
    for name in names {
        let path = repository.join(OsStr::from_bytes(trim(name.as_bytes())));
        if path == repository || path.parent().is_some_and(|around| links.lead(around)) {
            continue;
        }
        match fs::symlink_metadata(&path) {
            // Tracked, and deleted since.
            Err(error) if is_absence(&error) => {}
            Ok(metadata) if metadata.is_dir() => {
                // One that does not answer is a submodule that is not
                // checked out.
                answers(path, repositories, found);
            }
            // It may be a repository, whose files nothing else would miss.
            // Reading a file says so itself.
            Err(error) if !is_input(&path) => {
                let around = path.parent().unwrap_or(repository);
                if !closed.iter().any(|closed| around.starts_with(closed)) {
                    found.unread.push(unreadable(around, &error.to_string()));
                    closed.push(around.to_path_buf());
                }
            }
            Ok(_) | Err(_) => add(path, found),
        }
    }
}

/// Which directories below a repository are links or lie below one. Git
/// tracks nothing beyond a link, so a path that leads through one names
/// another file than the tracked one.
struct Links<'a> {
    repository: &'a Path,
    lead: HashMap<PathBuf, bool>,
}

impl Links<'_> {
    /// Whether `directory`, in the repository, leads through a link.
    fn lead(&mut self, directory: &Path) -> bool {
        if directory == self.repository {
            return false;
        }
        if let Some(&leads) = self.lead.get(directory) {
            return leads;
        }
        let around = directory.parent().is_some_and(|around| self.lead(around));
        let leads = around
            || match fs::symlink_metadata(directory) {
                Ok(metadata) => metadata.is_symlink(),
                // What is in it cannot be told either, and says so.
                Err(_) => false,
            };
        self.lead.insert(directory.to_owned(), leads);
        leads
    }
}

/// Whether `directory` answers for its own files, as a repository, which adds
/// it to `repositories`, or by failing to, which adds that to `found`.
fn answers(directory: PathBuf, repositories: &mut Vec<Listed>, found: &mut DirectoryFiles) -> bool {
    let listed = match fs::symlink_metadata(directory.join(".git")) {
        Ok(_) => git_files(&directory, found),
        Err(error) if is_absence(&error) => Ok(None),
        Err(error) => Err(unreadable(&directory, &error.to_string())),
    };
    match listed {
        Ok(Some(names)) => repositories.push((directory, names)),
        // No `.git`, or one that is none.
        Ok(None) => return false,
        Err(error) => found.unread.push(error),
    }
    true
}

/// A path as git lists it, without the `/` that ends a repository's.
fn trim(name: &[u8]) -> &[u8] {
    name.strip_suffix(b"/").unwrap_or(name)
}

/// Add the file or link at `path`, unless its name is no input's, or it links
/// to a directory or to nothing. What cannot be told is left to reading it.
fn add(path: PathBuf, found: &mut DirectoryFiles) {
    if !is_input(&path) {
        return;
    }
    match fs::metadata(&path) {
        Ok(metadata) if !metadata.is_file() => {}
        Err(error) if is_absence(&error) => {}
        Ok(_) | Err(_) => found.files.push(path),
    }
}

/// Add every file below `root` to `found`, but those below a skipped name and
/// those of the repositories below it, which are added to `repositories`.
fn walk(
    root: &Path,
    repositories: &mut Vec<Listed>,
    found: &mut DirectoryFiles,
) -> Result<(), InputError> {
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        let mut read = || -> io::Result<()> {
            for entry in fs::read_dir(&directory)? {
                let entry = entry?;
                let name = entry.file_name();
                if name.as_bytes().starts_with(b".") || name == "node_modules" {
                    continue;
                }
                let path = entry.path();
                // Of a link itself, so that none to a directory is one.
                if !entry.file_type()?.is_dir() {
                    add(path, found);
                } else if !answers(path.clone(), repositories, found) {
                    directories.push(path);
                }
            }
            Ok(())
        };
        match read() {
            Ok(()) => {}
            Err(error) if directory == root => {
                return Err(unreadable(&directory, &error.to_string()));
            }
            // Deleted since its name was read.
            Err(error) if is_absence(&error) => {}
            Err(error) => found
                .unread
                .push(unreadable(&directory, &error.to_string())),
        }
    }
    Ok(())
}

/// `git ARGS` in `directory`, or `None` without a git to run.
fn asked(directory: &Path, args: &[&OsStr]) -> Result<Option<Output>, InputError> {
    git::output(directory, args).map_err(|error| unreadable(directory, &error.to_string()))
}

fn cannot(directory: &Path, why: &str) -> InputError {
    unreadable(directory, &format!("git cannot list the files here: {why}"))
}

/// Whether git has a say about the files of `directory`: it is in the work tree
/// of a repository that does not ignore it, and there is a git to run. What git
/// says beside its answer is added to `found`.
fn has_say(directory: &Path, found: &mut DirectoryFiles) -> Result<bool, InputError> {
    let git = |args: &[&OsStr]| asked(directory, args);
    let cannot = |why: &str| cannot(directory, why);
    let place = git(&["rev-parse", "--is-inside-work-tree", "--show-prefix"].map(OsStr::new))?;
    let Some(place) = place else {
        return Ok(false);
    };
    if !place.status.success() {
        return match git::in_no_repository(directory, &place) {
            Ok(()) => Ok(false),
            Err(why) => Err(cannot(&why)),
        };
    }
    // In a bare repository, or inside `.git`, there is no prefix.
    let Some(prefix) = place.stdout.strip_prefix(b"true\n") else {
        return Ok(false);
    };
    let prefix = trim(prefix.strip_suffix(b"\n").unwrap_or(prefix));
    if !prefix.is_empty() {
        let below = prefix.split(|&byte| byte == b'/').count();
        if let Some(why) = git::unreadable_repository(directory, below) {
            return Err(cannot(&why));
        }
        // Asked by its name from inside it, because `.` also counts as
        // ignored where only everything in the directory is.
        let name = prefix.rsplit(|&byte| byte == b'/').next().unwrap_or(prefix);
        let name = OsString::from_vec([b"../", name].concat());
        let ignored = git(&[
            OsStr::new("check-ignore"),
            OsStr::new("-q"),
            OsStr::new("--"),
            &name,
        ])?;
        match ignored {
            Some(output) => match output.status.code() {
                Some(0) => {
                    hear(directory, &output.stderr, found);
                    return Ok(false);
                }
                // The list below reads all that this did, and says the same.
                Some(1) => {}
                _ => return Err(cannot(&git::said(&output))),
            },
            None => return Ok(false),
        }
    }
    Ok(true)
}

/// What git tracks or would track in `directory`, or `None` where it has no
/// say. Git reads the directory it is started in by its real path, so a link
/// to one is answered for where it leads. What it says beside its answer is
/// added to `found`.
fn git_files(
    directory: &Path,
    found: &mut DirectoryFiles,
) -> Result<Option<Vec<OsString>>, InputError> {
    if !has_say(directory, found)? {
        return Ok(None);
    }
    let listed = asked(
        directory,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ]
        .map(OsStr::new),
    )?;
    match listed {
        Some(output) if output.status.success() => {
            found.by_git = true;
            hear(directory, &output.stderr, found);
            let names = output.stdout.split(|&byte| byte == 0);
            Ok(Some(
                names
                    .filter(|name| !name.is_empty())
                    .map(|name| OsStr::from_bytes(name).to_owned())
                    .collect(),
            ))
        }
        Some(output) => Err(cannot(directory, &git::said(&output))),
        None => Ok(None),
    }
}

/// The files of a repository that differ from its last commit.
#[derive(Debug, Default)]
pub struct Changes {
    /// Those that are there, staged or not, and those that git does not track
    /// and would: absolute paths in the order of their bytes.
    pub files: Vec<PathBuf>,
    /// Those that are not there, deleted or known by another name now.
    pub gone: Vec<PathBuf>,
}

/// What `git status` reports of the whole repository around `directory`, or
/// `None` where git has no say.
pub fn changed_files(directory: &Path) -> Result<Option<Changes>, InputError> {
    let mut found = DirectoryFiles::default();
    if !has_say(directory, &mut found)? {
        return Ok(None);
    }
    let git =
        |args: &[&str]| match asked(directory, &args.iter().map(OsStr::new).collect::<Vec<_>>())? {
            Some(output) if output.status.success() => Ok(output),
            Some(output) => Err(cannot(directory, &git::said(&output))),
            None => Err(cannot(directory, "it is gone")),
        };
    let top = git(&["rev-parse", "--show-toplevel"])?.stdout;
    let top = Path::new(OsStr::from_bytes(top.strip_suffix(b"\n").unwrap_or(&top)));
    let status = git(&["status", "--porcelain=v2", "-z", "--untracked-files=all"])?;
    hear(directory, &status.stderr, &mut found);
    if let Some(unread) = found.unread.into_iter().next() {
        return Err(unread);
    }
    let mut changes = Changes::default();
    let mut entries = status.stdout.split(|&byte| byte == 0);
    while let Some(entry) = entries.next() {
        // The fields before the path, which may hold spaces itself.
        let fields = match entry.first() {
            Some(b'1') => 8,
            Some(b'2') => 9,
            Some(b'u') => 10,
            Some(b'?') => 1,
            Some(_) | None => continue,
        };
        let path = entry.splitn(fields + 1, |&byte| byte == b' ').last();
        // The other name of a renamed file is an entry of its own.
        let other = (fields == 9).then(|| entries.next()).flatten();
        for name in path.into_iter().chain(other) {
            let path = top.join(OsStr::from_bytes(name));
            // What is staged and what is there may differ, and a file that is
            // there is one that changed. Of one that cannot be read its reader
            // says so.
            match fs::symlink_metadata(&path) {
                Err(error) if is_absence(&error) => changes.gone.push(path),
                Ok(metadata) if metadata.is_dir() => {}
                Ok(_) | Err(_) => changes.files.push(path),
            }
        }
    }
    for paths in [&mut changes.files, &mut changes.gone] {
        paths.sort_unstable_by(|a, b| path_order(a, b));
        paths.dedup();
    }
    Ok(Some(changes))
}

/// Keep what git `said` beside its answer about `directory`. It answers in
/// spite of what it cannot read there, listing too much without the rules of
/// a `.gitignore` or too little without a directory, so that each line is a
/// failure unless it is about the user's own configuration.
fn hear(directory: &Path, said: &[u8], found: &mut DirectoryFiles) {
    for line in said.split(|&byte| byte == b'\n') {
        let text = String::from_utf8_lossy(line).into_owned();
        if text.is_empty() {
            continue;
        }
        if is_of_user(&text) {
            if !found.said.contains(&text) {
                found.said.push(text);
            }
            continue;
        }
        let what = text.strip_prefix("warning: ").unwrap_or(&text);
        found.unread.push(unreadable(
            directory,
            &format!("git warns about the files here: {what}"),
        ));
    }
}

/// Whether git says in `line` that it cannot read a file that the user's
/// configuration names, which a sandbox may well withhold. The form of the
/// path tells (`warn_on_fopen_errors`): that of a file with a repository's own
/// rules begins at its top, and that of a file from the configuration at the
/// root.
fn is_of_user(line: &str) -> bool {
    line.strip_prefix("warning: unable to access '")
        .is_some_and(|rest| rest.starts_with('/') && rest.contains("': "))
}
