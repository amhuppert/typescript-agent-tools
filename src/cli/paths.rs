//! How text names a file: the one owner of that decision for every
//! operation. A file under the working directory is named relative to it and
//! any other absolutely, so a printed name is short and is an operand from
//! the directory the command ran in. One that is read at a commit says that
//! first (`named`), but not in a command, whose `--rev` does (`operand`). JSON
//! keeps absolute names, and names relative to a project's configuration
//! (`super::navigation`), so documents never depend on the working directory.

use super::revisions;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use typescript_parser::types::at_commit;

/// A result file's absolute name: the project's directory joined with a
/// project result's relative file, whose `..` segments are resolved
/// lexically, which is exact because that directory is canonical; or the
/// file as file navigation names it, which is absolute already.
pub(crate) fn absolute(project: Option<&Path>, file: &str) -> PathBuf {
    let Some(directory) = project.and_then(Path::parent) else {
        return PathBuf::from(file);
    };
    resolved(&directory.join(file))
}

/// `path` with its `.` and `..` segments resolved lexically.
pub(crate) fn resolved(path: &Path) -> PathBuf {
    let mut resolved = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir
                if matches!(
                    resolved.components().next_back(),
                    Some(Component::Normal(_))
                ) =>
            {
                resolved.pop();
            }
            Component::CurDir => {}
            component => resolved.push(component),
        }
    }
    resolved
}

/// A result file as text names it (`absolute`, then `shown`).
pub(crate) fn place(project: Option<&Path>, file: &str) -> String {
    named(&operand(project, file))
}

/// `path` as text names it.
pub(crate) fn shown(path: &Path) -> String {
    named(&spelled(path))
}

/// A result file as a command names it, whose own flags say where it is read.
pub(crate) fn operand(project: Option<&Path>, file: &str) -> String {
    spelled(&absolute(project, file))
}

/// `file`, an operand, as text names it: with the commit that it is read at.
pub(crate) fn named(file: &str) -> String {
    match revisions::current() {
        Some(revision) => at_commit(revision.short(), file),
        None => file.to_owned(),
    }
}

/// `path` relative to the working directory where it is under it, and as given
/// otherwise. A name that would begin with `-` begins with `./` instead, as
/// every command reads a leading `-` as an option.
fn spelled(path: &Path) -> String {
    match directories()
        .iter()
        .find_map(|under| below(Path::new(under), path))
    {
        Some(relative) if relative.to_string_lossy().starts_with('-') => {
            Path::new(".").join(relative).display().to_string()
        }
        Some(relative) => relative.display().to_string(),
        None => path.display().to_string(),
    }
}

/// The configuration `config` as a project's results name it, whose
/// directory has no symbolic links, for an answer that has no result to take
/// it from. One whose directory cannot be resolved keeps the name it was
/// given: the failure to read it is what its request reports.
pub(crate) fn project(config: &str) -> PathBuf {
    let Ok(absolute) = std::path::absolute(config) else {
        return PathBuf::from(config);
    };
    match (
        absolute.parent().map(Path::canonicalize),
        absolute.file_name(),
    ) {
        (Some(Ok(directory)), Some(name)) => directory.join(name),
        (Some(Err(_)) | None, _) | (_, None) => absolute,
    }
}

/// `message`, which a library words with the absolute names of files, with
/// each name under the working directory as `shown` gives it.
pub(crate) fn message(message: &str) -> String {
    directories()
        .iter()
        .fold(message.to_owned(), |text, directory| {
            shortened(text, directory)
        })
}

/// `text` with each name under `directory` relative to it. A name begins
/// where the text begins, or after a space, a quote or a bracket, so no part
/// of a longer path is taken for one.
fn shortened(mut text: String, directory: &str) -> String {
    let prefix = format!("{}/", directory.trim_end_matches('/'));
    let mut from = 0;
    while let Some(found) = text[from..].find(&prefix) {
        let at = from + found;
        let after = at + prefix.len();
        let begins = text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || "'\"`([{<,:".contains(c));
        let relative = &text[after..];
        let names = relative
            .chars()
            .next()
            .is_some_and(|c| c != '/' && !c.is_whitespace());
        if begins && names && !relative.starts_with("../") {
            let dash = if relative.starts_with('-') { "./" } else { "" };
            text.replace_range(at..after, dash);
            from = at + dash.len();
        } else {
            from = after;
        }
    }
    text
}

/// What `path` is below `directory`, unless it is the directory itself or
/// its `..` segments leave it.
fn below<'a>(directory: &Path, path: &'a Path) -> Option<&'a Path> {
    // The one error is a path with another prefix.
    let relative = path.strip_prefix(directory).ok()?;
    let mut depth = 0usize;
    for component in relative.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::ParentDir => depth = depth.checked_sub(1)?,
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }
    (depth > 0).then_some(relative)
}

/// The names of the working directory: the one the system gives, which has
/// no symbolic links, and the one the shell entered it by, `PWD`, where that
/// names the same directory. A `PWD` that is relative, has `.` or `..`
/// segments, or names another directory, as after a program changed
/// directory without setting it, is not used. A working directory that
/// cannot be determined, or whose name is not Unicode, shortens nothing: no
/// file under the latter can be read by name, and the failure that says so
/// is about the directory a relative name would leave out.
fn directories() -> &'static [String] {
    static DIRECTORIES: OnceLock<Vec<String>> = OnceLock::new();
    DIRECTORIES.get_or_init(|| {
        let Ok(current) = std::env::current_dir() else {
            return Vec::new();
        };
        let entered = std::env::var_os("PWD")
            .map(PathBuf::from)
            .filter(|entered| {
                entered.is_absolute()
                    && *entered != current
                    && entered.components().all(|component| {
                        !matches!(component, Component::CurDir | Component::ParentDir)
                    })
                    && matches!(
                        (entered.canonicalize(), current.canonicalize()),
                        (Ok(entered), Ok(current)) if entered == current
                    )
            });
        std::iter::once(current)
            .chain(entered)
            .filter_map(|directory| directory.to_str().map(str::to_owned))
            .collect()
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::{absolute, below, shortened};
    use std::path::Path;

    #[test]
    fn a_name_is_relative_only_below_the_directory() {
        for (directory, path, expected) in [
            ("/work", "/work/src/a.ts", Some("src/a.ts")),
            ("/work", "/work/src/../a.ts", Some("src/../a.ts")),
            ("/work", "/work/src/../../a.ts", None),
            ("/work", "/work/../work/a.ts", None),
            ("/work", "/workshop/a.ts", None),
            ("/work", "/work", None),
            ("/work", "/work/src/..", None),
            ("/work", "/a.ts", None),
            ("/work", "a.ts", None),
            ("/", "/a.ts", Some("a.ts")),
        ] {
            assert_eq!(
                below(Path::new(directory), Path::new(path)),
                expected.map(Path::new),
                "{path}"
            );
        }
    }

    #[test]
    fn a_result_file_joins_the_configuration_directory() {
        for (project, file, expected) in [
            (Some("/work/tsconfig.json"), "src/a.ts", "/work/src/a.ts"),
            (
                Some("/work/app/tsconfig.json"),
                "../lib/a.ts",
                "/work/lib/a.ts",
            ),
            (Some("/tsconfig.json"), "../a.ts", "/../a.ts"),
            (None, "/work/src/../a.ts", "/work/src/../a.ts"),
        ] {
            assert_eq!(
                absolute(project.map(Path::new), file),
                Path::new(expected),
                "{file}"
            );
        }
    }

    #[test]
    fn a_message_names_files_from_the_directory() {
        for (text, expected) in [
            ("/work/a.ts: gone", "a.ts: gone"),
            (
                "cannot read '/work/src/a.ts' or /work/b.ts",
                "cannot read 'src/a.ts' or b.ts",
            ),
            ("(it names /work/my a.ts)", "(it names my a.ts)"),
            ("/work/-a.ts", "./-a.ts"),
            // The directory itself, a part of a longer path, another
            // directory that begins alike, and a name that leaves it.
            ("in /work", "in /work"),
            ("in /work/", "in /work/"),
            ("in /work/ too", "in /work/ too"),
            ("/home/work/a.ts", "/home/work/a.ts"),
            ("/workshop/a.ts", "/workshop/a.ts"),
            ("/work/../a.ts", "/work/../a.ts"),
        ] {
            assert_eq!(shortened(text.into(), "/work"), expected, "{text}");
        }
        assert_eq!(shortened("/a.ts and b//c".into(), "/"), "a.ts and b//c");
    }
}
