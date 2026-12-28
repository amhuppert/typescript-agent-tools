//! Captured file identity and the replacement lifecycle of one file: the
//! paths a request names, the regular file they resolve to, that file's
//! identity, and its exact bytes. Preparation binds edits to these
//! captures, and plans record them; application checks them again before
//! it replaces anything. No other code decides what makes a file the same
//! file.

use super::{FileAction, FileState, PreparedFile};
use crate::analysis::{InputError, InputErrorKind};
use crate::input::{Case, InputKind};
use std::io;
use std::path::{Path, PathBuf};

/// A file as captured for editing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Captured {
    /// The first path a request named the file by, made absolute without
    /// resolving links: analysis names the file by it.
    pub(super) path: PathBuf,
    /// The other paths the request named the same file by, each checked
    /// again as `path` is.
    pub(super) aliases: Vec<PathBuf>,
    /// The regular file the paths resolve to, canonical.
    pub(super) referent: PathBuf,
    pub(super) identity: Option<Identity>,
    image: Vec<u8>,
}

/// What identifies a file's contents as the same file, besides its bytes:
/// its device and inode, the permission mode replacement gives the new
/// file, and its link count, which is one: a file with other hard links is
/// not edited. Nothing else about a file is kept or compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Identity {
    pub(super) device: u64,
    pub(super) inode: u64,
    pub(super) mode: u32,
    pub(super) links: u64,
}

fn failure(kind: InputErrorKind, message: impl Into<String>, path: &Path) -> InputError {
    InputError {
        kind,
        message: message.into(),
        path: Some(path.to_path_buf()),
        position: None,
    }
}

/// A name `admit` refuses: for the file's kind, by the product policy that
/// only TypeScript files are edited, or for how it names the file.
#[derive(Debug)]
pub(super) struct Refused {
    pub(super) error: InputError,
    pub(super) file_kind: bool,
}

impl From<Refused> for InputError {
    fn from(refused: Refused) -> Self {
        refused.error
    }
}

/// The name an editable file is analyzed by: `path` exactly, which must be
/// absolute and name a TypeScript file under the case policy. Capturing a
/// file and replaying a recorded one both admit their names here.
pub(super) fn admit(path: &Path) -> Result<&str, Refused> {
    let name = absolute_name(path)?;
    match InputKind::of(name, Case::detect()) {
        InputKind::TypeScript => Ok(name),
        kind => Err(Refused {
            error: failure(
                InputErrorKind::Unsupported,
                format!(
                    "{} files cannot be edited; editing needs a .ts, .tsx, .mts, or .cts file",
                    kind.label()
                ),
                path,
            ),
            file_kind: true,
        }),
    }
}

fn absolute_name(path: &Path) -> Result<&str, Refused> {
    let named = |error| Refused {
        error,
        file_kind: false,
    };
    if !path.is_absolute() {
        return Err(named(failure(
            InputErrorKind::Unsupported,
            "an edited file is named by an absolute path",
            path,
        )));
    }
    crate::input::exact_path(path).map_err(named)
}

/// Resolve the nearest existing parent, keeping every component still to
/// create. Even a dangling symlink occupies the requested name.
fn vacant(path: &Path) -> io::Result<PathBuf> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "path already exists",
            ));
        }
        Err(error) if crate::input::is_absence(&error) => {}
        Err(error) => return Err(error),
    }
    for parent in path.ancestors().skip(1) {
        match std::fs::canonicalize(parent) {
            Ok(base) => {
                if !std::fs::metadata(&base)?.is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotADirectory,
                        "parent is not a directory",
                    ));
                }
                let tail = path.strip_prefix(parent).expect("ancestor");
                if tail
                    .components()
                    .any(|c| !matches!(c, std::path::Component::Normal(_)))
                {
                    break;
                }
                return Ok(base.join(tail));
            }
            Err(error) if crate::input::is_absence(&error) => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidInput,
        "expected a file below an existing directory",
    ))
}

pub(super) fn patch_target(path: &Path, create: bool) -> Result<Captured, InputError> {
    let absolute = std::path::absolute(path)
        .map_err(|error| failure(InputErrorKind::Io, error.to_string(), path))?;
    absolute_name(&absolute)?;
    if create {
        let referent = vacant(&absolute).map_err(|error| {
            let kind = match error.kind() {
                io::ErrorKind::AlreadyExists
                | io::ErrorKind::NotADirectory
                | io::ErrorKind::InvalidInput => InputErrorKind::Unsupported,
                _ => InputErrorKind::Io,
            };
            failure(kind, error.to_string(), path)
        })?;
        crate::input::exact_path(&referent)?;
        return Ok(Captured {
            path: absolute,
            aliases: vec![],
            referent,
            identity: None,
            image: vec![],
        });
    }
    let metadata = std::fs::symlink_metadata(&absolute).map_err(|e| {
        let kind = if crate::input::is_absence(&e) {
            InputErrorKind::Unsupported
        } else {
            InputErrorKind::Io
        };
        failure(kind, e.to_string(), path)
    })?;
    if !metadata.is_file() {
        return Err(failure(
            InputErrorKind::Unsupported,
            "expected a regular file",
            path,
        ));
    }
    read_regular(absolute)
}

/// Capture the file `path` names for editing: a TypeScript file by its
/// name (`admit`), resolving to a regular file with one link and no flags,
/// whose contents are UTF-8 after an optional byte order mark
/// (`source::decode`).
pub(super) fn capture(path: &Path) -> Result<Captured, InputError> {
    let absolute = std::path::absolute(path)
        .map_err(|error| failure(InputErrorKind::Io, error.to_string(), path))?;
    admit(&absolute)?;
    read_regular(absolute)
}

fn read_regular(absolute: PathBuf) -> Result<Captured, InputError> {
    let io = |error: io::Error| failure(InputErrorKind::Io, error.to_string(), &absolute);
    let referent = std::fs::canonicalize(&absolute).map_err(io)?;
    let metadata = std::fs::metadata(&referent).map_err(io)?;
    if !metadata.is_file() {
        return Err(failure(
            InputErrorKind::Unsupported,
            "not a regular file",
            &absolute,
        ));
    }
    let identity = identity(&metadata, &absolute)?;
    let image = std::fs::read(&referent).map_err(io)?;
    if crate::source::decode(&image).is_err() {
        return Err(failure(
            InputErrorKind::Io,
            "stream did not contain valid UTF-8",
            &absolute,
        ));
    }
    Ok(Captured {
        path: absolute,
        aliases: Vec::new(),
        referent,
        identity: Some(identity),
        image,
    })
}

#[cfg(unix)]
fn identity(metadata: &std::fs::Metadata, path: &Path) -> Result<Identity, InputError> {
    use std::os::unix::fs::MetadataExt;
    if metadata.nlink() != 1 {
        return Err(failure(
            InputErrorKind::Unsupported,
            format!(
                "the file has {} hard links; replacing it would separate them",
                metadata.nlink()
            ),
            path,
        ));
    }
    let flags = flags(metadata);
    if flags != 0 {
        return Err(failure(
            InputErrorKind::Unsupported,
            format!(
                "the file has flags ({flags:#x}, such as hidden or uchg) that replacing it would drop"
            ),
            path,
        ));
    }
    Ok(Identity {
        device: metadata.dev(),
        inode: metadata.ino(),
        mode: metadata.mode(),
        links: metadata.nlink(),
    })
}

/// A file's macOS flags (`chflags`), which a new file would not keep, so a
/// file with any is not edited; elsewhere not inspected.
#[cfg(target_os = "macos")]
fn flags(metadata: &std::fs::Metadata) -> u32 {
    std::os::macos::fs::MetadataExt::st_flags(metadata)
}

#[cfg(all(unix, not(target_os = "macos")))]
fn flags(_: &std::fs::Metadata) -> u32 {
    0
}

impl Captured {
    /// A capture recorded earlier, such as in a plan, which `current`
    /// compares with the file on disk. Its names must be admitted as a
    /// capture's are.
    pub(super) fn recorded(
        path: PathBuf,
        aliases: Vec<PathBuf>,
        referent: PathBuf,
        identity: Option<Identity>,
        image: Vec<u8>,
        patch: bool,
    ) -> Result<Self, Refused> {
        for name in std::iter::once(&path).chain(&aliases) {
            if patch {
                absolute_name(name)?;
            } else {
                admit(name)?;
            }
        }
        if !referent.is_absolute() || (!patch && identity.is_none() && !image.is_empty()) {
            return Err(Refused {
                error: failure(
                    InputErrorKind::Unsupported,
                    "a recorded file resolves to an absolute path",
                    &referent,
                ),
                file_kind: false,
            });
        }
        Ok(Self {
            path,
            aliases,
            referent,
            identity,
            image,
        })
    }

    /// The name analysis parses the file by.
    pub(super) fn name(&self) -> &str {
        self.path.to_str().expect("capture names files exactly")
    }

    /// The exact bytes captured.
    pub(super) fn image(&self) -> &[u8] {
        &self.image
    }

    /// The analyzed text of the captured bytes (`source::decode`).
    pub(super) fn text(&self) -> Result<&str, crate::analysis::AnalysisError> {
        crate::source::decode(&self.image).map_err(|_| {
            failure(
                InputErrorKind::Io,
                "stream did not contain valid UTF-8",
                &self.path,
            )
            .into()
        })
    }

    /// The bytes whose analyzed text is `text`, encoded as the captured
    /// bytes are (`source::encode_like`).
    pub(super) fn image_of(&self, text: &str) -> Vec<u8> {
        crate::source::encode_like(&self.image, text)
    }

    /// Whether the captured bytes begin with an encoding prefix
    /// (`source::prefix`), as a plan records.
    pub(super) fn byte_order_mark(&self) -> bool {
        !crate::source::prefix(&self.image).is_empty()
    }

    /// Take `other`, a capture of this file by another name, as one of its
    /// names, if it parses the same way, so that one captured source serves
    /// both and both names are checked again.
    pub(super) fn merge(&mut self, other: Captured) -> Result<(), InputError> {
        let options = |name: &str| {
            let options = crate::ParseOptions::for_file(name);
            (options.jsx, options.declaration_file())
        };
        if self.image != other.image {
            return Err(failure(
                InputErrorKind::Io,
                "the file changed while the request read it",
                &other.path,
            ));
        }
        if options(self.name()) != options(other.name()) {
            return Err(failure(
                InputErrorKind::Unsupported,
                format!(
                    "{} and {} name the same file but would parse differently; name it one way",
                    self.path.display(),
                    other.path.display()
                ),
                &other.path,
            ));
        }
        if other.path != self.path && !self.aliases.contains(&other.path) {
            self.aliases.push(other.path);
        }
        Ok(())
    }
}

/// Which of `names` names the file creating `output`, which must not exist,
/// would create. A name that resolves to a file now is not it. For the
/// others, rather than repeat the file system's rules for which spellings
/// name one file (links, case, Unicode forms), this asks it: `output` is
/// created empty, a name that now resolves to a file names it, since
/// nothing else writes meanwhile, and `output` is removed again. An
/// `output` that cannot be created creates no file, so no name is it;
/// writing the result reports why. Only absence (`input::is_absence`) means
/// a name names nothing; a failure to look one up, naming it, or to remove
/// `output`, saying it is left, is an error, never an answer.
pub(super) fn would_create<'a>(output: &Path, names: &[&'a Path]) -> io::Result<Option<&'a Path>> {
    let resolves = |name: &Path| match std::fs::metadata(name) {
        Ok(_) => Ok(true),
        Err(error) if crate::input::is_absence(&error) => Ok(false),
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!("cannot look up {}: {error}", name.display()),
        )),
    };
    let mut absent = Vec::new();
    for name in names {
        if !resolves(name)? {
            absent.push(*name);
        }
    }
    if absent.is_empty() {
        return Ok(None);
    }
    if std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .is_err()
    {
        return Ok(None);
    }
    let mut found = Ok(None);
    for name in absent {
        match resolves(name) {
            Ok(false) => {}
            Ok(true) => {
                found = Ok(Some(name));
                break;
            }
            Err(error) => {
                found = Err(error);
                break;
            }
        }
    }
    match (std::fs::remove_file(output), found) {
        (Ok(()), found) => found,
        (Err(error), found) => {
            let named = match found {
                Ok(Some(name)) => format!(" (it names {})", name.display()),
                _ => String::new(),
            };
            Err(io::Error::new(
                error.kind(),
                format!(
                    "was created to compare it with the files the command names{named}, and is left there, empty, since it cannot be removed: {error}"
                ),
            ))
        }
    }
}

/// Why a file on disk is no longer the captured file, or could not be
/// inspected.
#[derive(Debug)]
pub(super) enum Mismatch {
    /// It is absent, another file, or has another identity or other bytes.
    Stale(String),
    /// It could not be read or inspected.
    Io(io::Error),
}

/// Why a file with another identity than the captured file's, or with flags
/// it was captured without, is stale.
const CHANGED: &str = "it was replaced, or its permissions or flags changed";

impl Captured {
    /// Check that `path` still resolves to the captured file with the
    /// captured bytes and identity, linked `links` times (one, or two while a
    /// backup link exists), and still without flags. Timestamps are not
    /// identity; bytes are compared in full.
    fn check(&self, links: u64) -> Result<(), Mismatch> {
        let stale = |reason: &str| Err(Mismatch::Stale(reason.into()));
        let Some(original) = self.identity else {
            return match vacant(&self.path) {
                Ok(path) if path == self.referent => Ok(()),
                Ok(_) => stale("its parent now resolves elsewhere"),
                Err(error)
                    if error.kind() == io::ErrorKind::AlreadyExists
                        || crate::input::is_absence(&error) =>
                {
                    stale("the destination is no longer available")
                }
                Err(error) => Err(Mismatch::Io(error)),
            };
        };
        for name in std::iter::once(&self.path).chain(&self.aliases) {
            let resolved = match std::fs::canonicalize(name) {
                Ok(resolved) => resolved,
                Err(error) if crate::input::is_absence(&error) => {
                    return Err(Mismatch::Stale(format!("{} was removed", name.display())));
                }
                Err(error) => return Err(Mismatch::Io(error)),
            };
            if resolved != self.referent {
                return Err(Mismatch::Stale(format!(
                    "{} now resolves to another file",
                    name.display()
                )));
            }
        }
        let metadata = match std::fs::metadata(&self.referent) {
            Ok(metadata) => metadata,
            Err(error) if crate::input::is_absence(&error) => return stale("it was removed"),
            Err(error) => return Err(Mismatch::Io(error)),
        };
        if !metadata.is_file() {
            return stale("it is no longer a regular file");
        }
        match current_identity(&metadata, links) {
            Ok(identity) if identity == original => {}
            Ok(_) => return stale(CHANGED),
            Err(mismatch) => return Err(mismatch),
        }
        match std::fs::read(&self.referent) {
            Ok(bytes) if bytes == self.image => Ok(()),
            Ok(_) => stale("its contents changed"),
            Err(error) if crate::input::is_absence(&error) => stale("it was removed"),
            Err(error) => Err(Mismatch::Io(error)),
        }
    }

    /// Check that the file is still the captured file (`check`).
    pub(super) fn current(&self) -> Result<(), Mismatch> {
        self.check(1)
    }
}

#[cfg(unix)]
fn current_identity(metadata: &std::fs::Metadata, links: u64) -> Result<Identity, Mismatch> {
    use std::os::unix::fs::MetadataExt;
    if metadata.nlink() != links {
        return Err(Mismatch::Stale(format!(
            "it now has {} hard links",
            metadata.nlink() + 1 - links
        )));
    }
    // A file is captured without flags (`identity`).
    if flags(metadata) != 0 {
        return Err(Mismatch::Stale(CHANGED.into()));
    }
    Ok(Identity {
        device: metadata.dev(),
        inode: metadata.ino(),
        mode: metadata.mode(),
        // Its own link; a backup link is this process's.
        links: 1,
    })
}

/// Resources owned for one target. A deletion needs only a backup,
/// a creation only a staged file. A move is one of each. Take a path out
/// only when consumed by rename or handed to the recovery report.
pub(super) struct Replacement<'c> {
    file: &'c PreparedFile,
    temporary: Option<PathBuf>,
    backup: Option<PathBuf>,
    staged: Option<(u64, u64)>,
    directories: Vec<PathBuf>,
}

/// A temporary or backup file that could not be removed.
#[derive(Debug)]
pub(super) struct Leftover {
    pub(super) path: PathBuf,
    pub(super) error: io::Error,
}

/// Names beside `referent` for this process's resources, never reused.
fn beside(referent: &Path, suffix: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = referent
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    referent.with_file_name(format!(
        ".{name}.tsparse-{}-{}.{suffix}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

/// The most names tried for one resource before giving up.
const ATTEMPTS: usize = 64;

/// Make a resource beside `referent` with `make`, which must fail with
/// `AlreadyExists` when its name is taken: such a name is left alone, never
/// removed, and another is tried.
fn make_beside<T>(
    referent: &Path,
    suffix: &str,
    mut make: impl FnMut(&Path) -> io::Result<T>,
) -> io::Result<(T, PathBuf)> {
    let mut last = None;
    for _ in 0..ATTEMPTS {
        let path = beside(referent, suffix);
        match make(&path) {
            Ok(made) => return Ok((made, path)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => last = Some(error),
            Err(error) => return Err(error),
        }
    }
    Err(last.expect("an attempt was made"))
}

impl<'c> Replacement<'c> {
    pub(super) fn new(file: &'c PreparedFile) -> Self {
        Self {
            file,
            temporary: None,
            backup: None,
            staged: None,
            directories: vec![],
        }
    }

    /// Make only the missing parents, recording each one immediately so
    /// even a failure partway up the path is reversible.
    fn parents(&mut self, path: &Path) -> io::Result<()> {
        let mut missing = Vec::new();
        for parent in path.ancestors().skip(1) {
            match std::fs::metadata(parent) {
                Ok(_) => break,
                Err(error) if crate::input::is_absence(&error) => missing.push(parent),
                Err(error) => return Err(error),
            }
        }
        for directory in missing.into_iter().rev() {
            std::fs::create_dir(directory)?;
            self.directories.push(directory.to_owned());
        }
        Ok(())
    }

    pub(super) fn stage(&mut self, link: impl FnOnce() -> io::Result<()>) -> Result<(), Mismatch> {
        let captured = &self.file.captured;
        captured.current()?;
        let path = &captured.referent;
        let mode = match self.file.action {
            FileAction::Create { mode } => {
                self.parents(path).map_err(Mismatch::Io)?;
                mode
            }
            FileAction::Replace | FileAction::Delete => captured.identity.map(|id| id.mode),
        };
        if self.file.action != FileAction::Delete {
            let (file, temporary) = make_beside(path, "new", |p| {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(p)
            })
            .map_err(Mismatch::Io)?;
            self.temporary = Some(temporary);
            self.staged =
                Some(write_staged(mode, &self.file.proposed, file).map_err(Mismatch::Io)?);
        }
        if captured.identity.is_some() {
            let (_, backup) = link()
                .and_then(|()| make_beside(path, "orig", |p| std::fs::hard_link(path, p)))
                .map_err(|error| {
                    Mismatch::Io(io::Error::new(
                        error.kind(),
                        format!("cannot link the original for restoration: {error}"),
                    ))
                })?;
            self.backup = Some(backup);
        }
        Ok(())
    }

    pub(super) fn recheck(&self) -> Result<(), Mismatch> {
        self.file.captured.check(2)
    }

    /// Install a creation with link, whose no-clobber guarantee also
    /// covers a destination that appeared after recheck.
    pub(super) fn install(&mut self) -> Result<FileState, Mismatch> {
        let path = &self.file.captured.referent;
        let temporary = || self.temporary.as_ref().expect("staged contents");
        match self.file.action {
            FileAction::Create { .. } => {
                std::fs::hard_link(temporary(), path).map_err(|error| {
                    if error.kind() == io::ErrorKind::AlreadyExists {
                        Mismatch::Stale("the destination already exists".into())
                    } else {
                        Mismatch::Io(error)
                    }
                })?;
                Ok(FileState::Created)
            }
            FileAction::Delete => {
                std::fs::remove_file(path).map_err(Mismatch::Io)?;
                Ok(FileState::Deleted)
            }
            FileAction::Replace => {
                std::fs::rename(temporary(), path).map_err(Mismatch::Io)?;
                self.temporary = None;
                Ok(FileState::Replaced)
            }
        }
    }

    fn installed(&self, path: &Path) -> io::Result<bool> {
        match (self.staged, std::fs::symlink_metadata(path)) {
            (None, Err(e)) if crate::input::is_absence(&e) => Ok(true),
            (None, Ok(_)) => Ok(false),
            (Some(id), Ok(meta)) => {
                Ok(file_id(&meta) == id && std::fs::read(path)? == self.file.proposed)
            }
            (_, Err(error)) => Err(error),
        }
    }

    pub(super) fn restore(&mut self, fault: io::Result<()>) -> FileState {
        let path = &self.file.captured.referent;
        let observed = match self.installed(path) {
            Ok(true) => match fault.and_then(|()| match self.backup.as_ref() {
                Some(backup) => std::fs::rename(backup, path),
                None => std::fs::remove_file(path),
            }) {
                Ok(()) => {
                    self.backup = None;
                    return FileState::Restored;
                }
                Err(e) => format!("the installed change, which could not be undone: {e}"),
            },
            Ok(false) => {
                "neither the installed change nor the original: another writer changed it".into()
            }
            Err(e) => format!("a path that cannot be inspected: {e}"),
        };
        match self.backup.take() {
            Some(original) => FileState::RecoveryRequired { observed, original },
            None => FileState::RemovalRequired { observed },
        }
    }

    pub(super) fn release(self, rollback: bool, fault: io::Result<()>) -> Vec<Leftover> {
        let mut fault = Some(fault);
        let mut leftovers = Vec::new();
        for path in self.temporary.into_iter().chain(self.backup) {
            let result = fault
                .take()
                .unwrap_or(Ok(()))
                .and_then(|()| std::fs::remove_file(&path));
            if let Err(error) = result {
                leftovers.push(Leftover { path, error });
            }
        }
        if rollback {
            for path in self.directories.into_iter().rev() {
                if let Err(error) = std::fs::remove_dir(&path) {
                    leftovers.push(Leftover { path, error });
                }
            }
        }
        leftovers
    }
}

/// A file's device and inode.
#[cfg(unix)]
fn file_id(metadata: &std::fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (metadata.dev(), metadata.ino())
}

/// Write `proposed` to `file`, a new temporary file, give it the captured
/// file's permission mode, verify that mode, and return the file's device
/// and inode once its bytes are on disk.
#[cfg(unix)]
fn write_staged(
    mode: Option<u32>,
    proposed: &[u8],
    mut file: std::fs::File,
) -> io::Result<(u64, u64)> {
    use std::io::Write;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    file.write_all(proposed)?;
    if let Some(mode) = mode {
        file.set_permissions(std::fs::Permissions::from_mode(mode & 0o7777))?;
    }
    let metadata = file.metadata()?;
    if mode.is_some_and(|mode| metadata.mode() != mode) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "cannot give the new file the original's permissions",
        ));
    }
    file.sync_all()?;
    Ok(file_id(&metadata))
}
