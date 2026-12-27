//! Running git, whose answers decide what a directory stands for
//! (`super::directory`) and what a file was at a commit (`super::revision`):
//! the one owner of its environment, and of how it says that it failed.

use crate::input::is_absence;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// `git` in `directory`. It speaks English, for its words are read, and finds
/// the repository of the directory itself, whatever repository a hook that runs
/// this process is for.
pub(super) fn command(directory: &Path) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(directory)
        .env("LC_ALL", "C")
        // It asks only, beside the user's own git.
        .env("GIT_OPTIONAL_LOCKS", "0")
        .stdin(Stdio::null());
    for variable in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_PREFIX",
    ] {
        command.env_remove(variable);
    }
    command
}

/// What `git ARGS` in `directory` says, or `None` without a git to run.
pub(super) fn output(directory: &Path, args: &[impl AsRef<OsStr>]) -> io::Result<Option<Output>> {
    ran(command(directory).args(args).output())
}

/// What running git gave, or `None` where there is none to run.
pub(super) fn ran<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(ran) => Ok(Some(ran)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!("cannot run git: {error}"),
        )),
    }
}

/// Why git failed: what it said, on one line, or how it ended.
pub(super) fn said(output: &Output) -> String {
    let said = String::from_utf8_lossy(&output.stderr);
    match said.trim() {
        "" => output.status.to_string(),
        said => said.replace('\n', "; "),
    }
}

/// Whether git was `refused` in `directory` because that is in no repository,
/// or else why. `setup_git_directory_gently` words a directory without a
/// repository around it so, and one whose `.git` leads nowhere otherwise.
pub(super) fn in_no_repository(directory: &Path, refused: &Output) -> Result<(), String> {
    if !refused
        .stderr
        .starts_with(b"fatal: not a git repository (or any")
    {
        return Err(said(refused));
    }
    match unreadable_repository(directory, usize::MAX) {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// Why git passed over a repository at `directory` or above it, within
/// `levels` directories, that is one but cannot be read. `is_git_directory`
/// takes a `.git` for none unless it can use these three in it, whatever
/// keeps it from that, and `setup_git_directory_gently` then looks further up.
pub(super) fn unreadable_repository(directory: &Path, levels: usize) -> Option<String> {
    let real = directory.canonicalize();
    let real = real.as_deref().unwrap_or(directory);
    for around in real.ancestors().take(levels) {
        let repository = around.join(".git");
        if !fs::symlink_metadata(&repository).is_ok_and(|metadata| metadata.is_dir()) {
            continue;
        }
        let head = fs::File::open(repository.join("HEAD")).map(drop);
        let inside = |name: &str| fs::symlink_metadata(repository.join(name)).map(drop);
        for used in [head, inside("objects/."), inside("refs/.")] {
            if let Err(error) = used
                && !is_absence(&error)
            {
                return Some(format!("{}: {error}", repository.display()));
            }
        }
    }
    None
}
