//! Directory operands of `--outline` (`docs/agent-reading-design.md`, "3.
//! Rows"): which files a directory stands for, inside a git repository,
//! outside one and in a project; how their rows are counted, cut and
//! written; and what becomes of files that fail and readers that leave.
//! Every case asserts what the command prints.
mod support;

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};
use support::Fixture;
use support::service::Service;

/// `tsparse` in `directory`, whose repository only its own `.git` decides.
fn command(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
    command.current_dir(directory).stdin(Stdio::null());
    command
}

fn tsparse(directory: &Path, args: &[&str]) -> Output {
    command(directory).args(args).output().unwrap()
}

/// What a command that exits with `code` writes: stdout and stderr.
fn written(output: &Output, code: i32) -> (String, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    (text(&output.stdout), text(&output.stderr))
}

/// The stdout of a command that succeeds and says nothing on stderr.
fn rows(output: &Output) -> String {
    let (rows, said) = written(output, 0);
    assert_eq!(said, "", "{output:?}");
    rows
}

/// The stderr of a command that exits with `code` and prints no result.
fn message(output: &Output, code: i32) -> String {
    let (rows, said) = written(output, code);
    assert_eq!(rows, "", "{output:?}");
    said
}

/// `git` in `directory`, with no configuration but the repository's own.
fn git(directory: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
        .args(["-c", "protocol.file.allow=always"])
        .args(args)
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

/// The files that the rows of `output` begin with, each once, in order.
fn files_of(rows: &str) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    for row in rows.lines() {
        let end = row.find(".ts:").map(|at| at + 3).expect(row);
        if files.last().map(String::as_str) != Some(&row[..end]) {
            files.push(row[..end].to_owned());
        }
    }
    files
}

/// The files `--outline DIRECTORY` has rows of, which must succeed.
fn listed(root: &Path, directory: &str) -> Vec<String> {
    files_of(&rows(&tsparse(root, &["--outline", directory])))
}

/// The exit code of `child`, which must end soon: one that waits for a pipe
/// that nobody writes would wait forever.
fn ended(child: &mut Child) -> Option<i32> {
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().unwrap() {
            return status.code();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.kill().unwrap();
    panic!("the command still runs");
}

/// `count` functions `f0`, `f1`, …, one per line.
fn functions(count: usize) -> String {
    (0..count)
        .map(|index| format!("function f{index}() {{}}\n"))
        .collect()
}

const ONE: &str = "export const one = 1;\n";

/// Git decides what a directory in a repository stands for: what it tracks
/// or would track there, in path order, whatever the names hold.
#[test]
fn a_directory_lists_the_files_git_tracks_or_would_track() {
    let fixture = Fixture::new(&[
        ("src/b.ts", ONE),
        ("src/a.ts", ONE),
        ("src/a/z.ts", ONE),
        ("src/a-b/z.ts", ONE),
        ("src/types.d.ts", ONE),
        ("src/view.tsx", "const x = 1;\n"),
        ("src/.hidden/h.ts", ONE),
        ("src/node_modules/m.ts", ONE),
        ("src/with space.ts", ONE),
        ("src/with\"quote.ts", ONE),
        ("src/é.ts", ONE),
        ("src/new\nline.ts", ONE),
        ("src/gone.ts", ONE),
        ("src/made.gen.ts", ONE),
        ("src/forced.gen.ts", ONE),
        ("src/readme.md", "# no"),
        ("src/data.json", "{}"),
        ("other/o.ts", ONE),
        (".gitignore", "*.gen.ts\n"),
    ]);
    let root = &fixture.root;
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["add", "-f", "src/forced.gen.ts"]);
    fs::remove_file(fixture.path("src/gone.ts")).unwrap();
    fs::write(fixture.path("src/untracked.ts"), ONE).unwrap();
    let shown = rows(&tsparse(root, &["--outline", "src"]));
    let files: Vec<&str> = shown
        .split(":1:14 variable export const one = 1\n")
        .collect();
    assert_eq!(
        files,
        [
            "src/.hidden/h.ts",
            "src/a-b/z.ts",
            "src/a.ts",
            "src/a/z.ts",
            "src/b.ts",
            "src/forced.gen.ts",
            "src/new\nline.ts",
            "src/node_modules/m.ts",
            "src/types.d.ts",
            "src/untracked.ts",
            "src/view.tsx:1:7 variable const x = 1\nsrc/with space.ts",
            "src/with\"quote.ts",
            "src/é.ts",
            "",
        ]
    );
    // From inside the directory, and by any spelling of it.
    let inside = rows(&tsparse(&fixture.path("src"), &["--outline", "."]));
    assert_eq!(inside, shown.replace("src/", ""));
    assert_eq!(rows(&tsparse(root, &["--outline", "src/"])), shown);
    assert_eq!(
        rows(&tsparse(
            root,
            &["--outline", root.join("src").to_str().unwrap()]
        )),
        shown
    );
    // The repository that a hook's environment names is not asked instead.
    let hooked = command(root)
        .args(["--outline", "src"])
        .env("GIT_DIR", "/nowhere")
        .env("GIT_WORK_TREE", "/")
        .env("GIT_INDEX_FILE", "/nowhere/index")
        .output()
        .unwrap();
    assert_eq!(rows(&hooked), shown);
}

/// A repository inside another, whether a submodule or not, is asked for its
/// own files. A submodule that is not checked out has none.
#[test]
fn a_repository_inside_a_directory_answers_for_its_own_files() {
    let fixture = Fixture::new(&[
        ("lib/s.ts", ONE),
        ("app/src/a.ts", ONE),
        ("app/src/nested/n.ts", ONE),
        ("app/src/nested/ignored.ts", ONE),
        ("app/src/nested/.gitignore", "ignored.ts\n"),
    ]);
    for repository in ["lib", "app", "app/src/nested"] {
        git(&fixture.path(repository), &["init", "-q"]);
    }
    git(&fixture.path("lib"), &["add", "."]);
    git(&fixture.path("lib"), &["commit", "-qm", "s"]);
    let app = fixture.path("app");
    let lib = fixture.path("lib");
    for path in ["src/sub", "src/unused"] {
        let from = lib.to_str().unwrap();
        git(&app, &["submodule", "add", "-q", from, path]);
    }
    git(&app, &["add", "src/a.ts"]);
    git(&app, &["commit", "-qm", "a"]);
    git(&app, &["submodule", "deinit", "-f", "-q", "src/unused"]);
    assert_eq!(
        listed(&app, "src"),
        ["src/a.ts", "src/nested/n.ts", "src/sub/s.ts"]
    );
    assert_eq!(listed(&app, "src/nested"), ["src/nested/n.ts"]);
    assert_eq!(listed(&app, "src/sub"), ["src/sub/s.ts"]);
    let said = message(&tsparse(&app, &["--outline", "src/unused"]), 1);
    assert!(said.starts_with("src/unused: no "), "{said}");
}

/// A repository that a walk meets answers through its own git, as one that
/// git lists does: outside a repository, and in a directory git ignores.
#[test]
fn a_repository_met_by_a_walk_answers_for_its_own_files() {
    let fixture = Fixture::new(&[
        ("out/plain.ts", ONE),
        ("out/deep/inner/kept.ts", ONE),
        ("out/deep/inner/made.ts", ONE),
        ("out/deep/inner/.dot.ts", ONE),
        ("out/deep/inner/.gitignore", "made.ts\nvendor/\n"),
        ("out/deep/inner/vendor/v.ts", ONE),
        ("out/deep/inner/again/a.ts", ONE),
        ("out/deep/inner/again/made.ts", ONE),
        ("out/none/n.ts", ONE),
        ("out/.skipped/s.ts", ONE),
        ("out/ignoring/i.ts", ONE),
        ("out/ignoring/.gitignore", "*\n"),
    ]);
    let root = &fixture.root;
    for repository in ["deep/inner", "deep/inner/again", ".skipped", "ignoring"] {
        git(&fixture.path(&format!("out/{repository}")), &["init", "-q"]);
    }
    // No repository, whatever its name says.
    fs::create_dir(fixture.path("out/none/.git")).unwrap();
    let expected = [
        "out/deep/inner/.dot.ts",
        "out/deep/inner/again/a.ts",
        "out/deep/inner/again/made.ts",
        "out/deep/inner/kept.ts",
        "out/none/n.ts",
        "out/plain.ts",
    ];
    assert_eq!(listed(root, "out"), expected);
    let said = "out/ignoring: no TypeScript or JavaScript files that git tracks or would track\n";
    let ignoring = tsparse(root, &["--outline", "out/ignoring"]);
    assert_eq!(message(&ignoring, 1), said);
    git(root, &["init", "-q"]);
    fs::write(root.join(".gitignore"), "out\n").unwrap();
    assert_eq!(listed(root, "out"), expected);
    // One whose git fails hides no other file, and is not walked.
    fs::remove_dir_all(root.join("out/none/.git")).unwrap();
    fs::write(root.join("out/none/.git"), "gitdir: /gone\n").unwrap();
    let (shown, said) = written(&tsparse(root, &["--outline", "out"]), 1);
    let others: Vec<_> = expected
        .into_iter()
        .filter(|file| *file != "out/none/n.ts")
        .collect();
    assert_eq!(files_of(&shown), others);
    assert!(
        said.starts_with("out/none: ") && said.contains("/gone") && said.lines().count() == 1,
        "{said}"
    );
}

/// Outside a repository, without git, or where git ignores the directory
/// itself, it is walked. Then only names decide: what begins with a dot and
/// `node_modules` are skipped.
#[test]
fn a_directory_that_git_does_not_answer_for_is_walked() {
    let files = [
        ("out/b.ts", ONE),
        ("out/a.ts", ONE),
        ("out/a/z.ts", ONE),
        ("out/a-b/z.ts", ONE),
        ("out/types.d.ts", ONE),
        ("out/.hidden.ts", ONE),
        ("out/.cache/c.ts", ONE),
        ("out/node_modules/m.ts", ONE),
        ("out/a/node_modules/m.ts", ONE),
        ("out/a/skipped.gen.ts", ONE),
        ("out/readme.md", "# no"),
    ];
    let fixture = Fixture::new(&files);
    let root = &fixture.root;
    let walked = [
        "out/a-b/z.ts",
        "out/a.ts",
        "out/a/skipped.gen.ts",
        "out/a/z.ts",
        "out/b.ts",
        "out/types.d.ts",
    ];
    assert_eq!(listed(root, "out"), walked);
    git(root, &["init", "-q"]);
    let without_git = || {
        let output = command(root)
            .args(["--outline", "out"])
            .env("PATH", "/nowhere")
            .output()
            .unwrap();
        files_of(&rows(&output))
    };
    fs::write(root.join(".gitignore"), "*.gen.ts\n").unwrap();
    assert_eq!(without_git(), walked);
    assert_eq!(listed(root, "out").len(), 5 + 4);
    // Ignored itself, or in a directory that is.
    for (ignored, directory) in [
        ("out/\n*.gen.ts\n", "out"),
        ("*\n", "out"),
        ("/out\n", "out/a"),
    ] {
        fs::write(root.join(".gitignore"), ignored).unwrap();
        let expected: Vec<&str> = walked
            .into_iter()
            .filter(|file| file.starts_with(&format!("{directory}/")))
            .collect();
        assert_eq!(listed(root, directory), expected, "{ignored}");
    }
    // Only what is in it is ignored, except one file, which git answers.
    fs::write(root.join(".gitignore"), "out/*\n!out/b.ts\n").unwrap();
    assert_eq!(listed(root, "out"), ["out/b.ts"]);
    // The directory asked for is read whatever its own name.
    assert_eq!(
        listed(&fixture.path("out"), "node_modules"),
        ["node_modules/m.ts"]
    );
}

/// A git that fails for another reason leaves the files unknown.
#[cfg(unix)]
#[test]
fn a_failure_of_git_is_no_walk() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("b.ts", ONE), ("bin/git", "")]);
    let bin = fixture.path("bin");
    let run = |script: &str, args: &[&str]| {
        fs::write(bin.join("git"), format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
        command(&fixture.root)
            .args(args)
            .env("PATH", &bin)
            .output()
            .unwrap()
    };
    let dubious = "echo \"fatal: detected dubious ownership in repository at '/r'\" >&2; exit 128";
    let said = message(&run(dubious, &["--outline", "src"]), 2);
    assert!(said.starts_with("src: "), "{said}");
    assert!(said.contains("detected dubious ownership"), "{said}");
    // It hides no other operand.
    let (shown, also) = written(&run(dubious, &["--outline", "src", "b.ts"]), 2);
    assert_eq!(shown, "b.ts:1:14 variable export const one = 1\n");
    assert_eq!(also, said);
    // A repository that is named and is not there is no directory outside one.
    let broken = "echo 'fatal: not a git repository: /gone/.git/modules/m' >&2; exit 128";
    let said = message(&run(broken, &["--outline", "src"]), 2);
    assert!(said.contains("/gone/.git/modules/m"), "{said}");
    let outside =
        "echo 'fatal: not a git repository (or any of the parent directories): .git' >&2; exit 128";
    assert_eq!(
        rows(&run(outside, &["--outline", "src"])),
        "src/a.ts:1:14 variable export const one = 1\n"
    );
    let killed = "kill -9 $$";
    assert!(message(&run(killed, &["--outline", "src"]), 2).starts_with("src: "));
}

/// A link to a file is a file. A link to a directory is not followed, unless
/// the request names it.
#[cfg(unix)]
#[test]
fn a_link_to_a_directory_is_not_followed() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("real/r.ts", ONE)]);
    let root = &fixture.root;
    symlink("../real", fixture.path("src/linked")).unwrap();
    symlink("../real", fixture.path("src/linked.ts")).unwrap();
    symlink("..", fixture.path("src/up")).unwrap();
    symlink("../real/r.ts", fixture.path("src/link.ts")).unwrap();
    symlink("gone.ts", fixture.path("src/dangling.ts")).unwrap();
    for repository in [false, true] {
        if repository {
            git(root, &["init", "-q"]);
            git(root, &["add", "."]);
        }
        assert_eq!(listed(root, "src"), ["src/a.ts", "src/link.ts"]);
        assert_eq!(listed(root, "src/linked"), ["src/linked/r.ts"]);
    }
}

/// A tracked path that leads through a link to a directory names a file
/// elsewhere, which is not the tracked one.
#[cfg(unix)]
#[test]
fn a_tracked_path_through_a_link_is_not_followed() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new(&[
        ("repo/dir/x.ts", ONE),
        ("repo/dir/deep/y.ts", ONE),
        ("repo/kept/k.ts", ONE),
        ("repo/kept/deep/er/z.ts", ONE),
        ("repo/kept/deep-/w.ts", ONE),
        ("lib/s.ts", ONE),
    ]);
    let repo = &fixture.path("repo");
    let lib = &fixture.path("lib");
    for repository in [repo, lib] {
        git(repository, &["init", "-q"]);
        git(repository, &["add", "."]);
        git(repository, &["commit", "-qm", "x"]);
    }
    let from = lib.to_str().unwrap();
    git(repo, &["submodule", "add", "-q", from, "dir/sub"]);
    let all = [
        "dir/deep/y.ts",
        "dir/sub/s.ts",
        "dir/x.ts",
        "kept/deep-/w.ts",
        "kept/deep/er/z.ts",
        "kept/k.ts",
    ];
    let every = |directory: &str| -> Vec<String> {
        let names = all.iter().filter(|name| name.starts_with(directory));
        names.map(|name| (*name).to_owned()).collect()
    };
    assert_eq!(listed(repo, "."), every(""));
    // The same files, elsewhere.
    fs::rename(repo.join("dir"), fixture.path("elsewhere")).unwrap();
    symlink("../elsewhere", repo.join("dir")).unwrap();
    assert_eq!(listed(repo, "."), every("kept/"));
    fs::rename(repo.join("kept/deep"), fixture.path("deep")).unwrap();
    symlink("../../deep", repo.join("kept/deep")).unwrap();
    assert_eq!(listed(repo, "."), ["kept/deep-/w.ts", "kept/k.ts"]);
    assert_eq!(listed(repo, "kept"), ["kept/deep-/w.ts", "kept/k.ts"]);
    // A link that the request names is followed.
    assert_eq!(listed(repo, "kept/deep"), ["kept/deep/er/z.ts"]);
}

/// A directory without such files says so, however that came about.
#[test]
fn a_directory_without_files_exits_1_and_says_so() {
    let fixture = Fixture::new(&[
        ("docs/readme.md", "# no"),
        ("made/a.gen.ts", ONE),
        ("a.ts", ONE),
        (".gitignore", "*.gen.ts\n"),
    ]);
    fs::create_dir(fixture.path("empty")).unwrap();
    let run = |args: &[&str]| tsparse(&fixture.root, args);
    for repository in [false, true] {
        if repository {
            git(&fixture.root, &["init", "-q"]);
        }
        for directory in ["empty", "docs"] {
            let said = message(&run(&["--outline", directory]), 1);
            let by_git = if repository {
                " that git tracks or would track"
            } else {
                ""
            };
            assert_eq!(
                said,
                format!("{directory}: no TypeScript or JavaScript files{by_git}\n")
            );
        }
    }
    let said = message(&run(&["--outline", "made"]), 1);
    assert_eq!(
        said,
        "made: no TypeScript or JavaScript files that git tracks or would track\n"
    );
    // It hides no other operand, and creates no file.
    let (shown, said) = written(&run(&["--outline", "empty", "a.ts"]), 1);
    assert_eq!(shown, "a.ts:1:14 variable export const one = 1\n");
    assert_eq!(
        said,
        "empty: no TypeScript or JavaScript files that git tracks or would track\n"
    );
    message(&run(&["--outline", "empty", "-o", "out.txt"]), 1);
    assert!(!fixture.path("out.txt").exists());
}

/// What does not exist may have been meant as either, so that its name has no
/// extension is not what is wrong with it.
#[test]
fn an_operand_that_does_not_exist_says_so() {
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("notes.md", "")]);
    let run = |operand: &str| message(&tsparse(&fixture.root, &["--outline", operand]), 2);
    for operand in ["scr", "src/gone", "src/gone.ts", "gone.md"] {
        assert_eq!(
            run(operand),
            format!("{operand}: No such file or directory (os error 2)\n")
        );
    }
    assert_eq!(
        run("src/a.ts/b"),
        "src/a.ts/b: Not a directory (os error 20)\n"
    );
    let said = message(&tsparse(&fixture.root, &["--outline", "notes.md"]), 1);
    assert!(
        said.starts_with("notes.md: navigation input needs a .ts, "),
        "{said}"
    );
}

/// A file or directory that fails is named with exit 1, and every other file
/// is answered.
#[cfg(unix)]
#[test]
fn a_file_that_fails_hides_no_other() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new(&[
        ("src/a.ts", ONE),
        ("src/broken.ts", "const = 1;\n"),
        ("src/locked/l.ts", ONE),
        ("src/unreadable.ts", ONE),
        ("src/z.ts", ONE),
    ]);
    let mode = |path: &str, mode: u32| {
        fs::set_permissions(fixture.path(path), fs::Permissions::from_mode(mode)).unwrap();
    };
    mode("src/unreadable.ts", 0o000);
    mode("src/locked", 0o000);
    if fs::read(fixture.path("src/unreadable.ts")).is_ok() {
        // Nothing is unreadable to this user.
        mode("src/locked", 0o755);
        return;
    }
    let expected = format!(
        "{0}:1:14 {1}\n{2}:1:14 {1}\n",
        "src/a.ts", "variable export const one = 1", "src/z.ts"
    );
    for repository in [false, true] {
        if repository {
            git(&fixture.root, &["init", "-q"]);
        }
        for limit in ["200", "all"] {
            let args = ["--outline", "src", "--limit", limit];
            let (shown, said) = written(&tsparse(&fixture.root, &args), 1);
            assert_eq!(shown, expected);
            assert_eq!(said.lines().count(), 3, "{said}");
            for named in ["src/broken.ts:1:7: ", "src/locked", "src/unreadable.ts: "] {
                assert!(said.contains(named), "{named}: {said}");
            }
            assert!(said.contains("ermission denied"), "{said}");
        }
    }
    // The directory the request names is its own failure.
    let said = message(&tsparse(&fixture.root, &["--outline", "src/locked"]), 2);
    mode("src/locked", 0o755);
    assert!(said.starts_with("src/locked: "), "{said}");
}

/// Make `path` have `mode`, and return whether that keeps this user, who may
/// be allowed everything, from reading it.
#[cfg(unix)]
fn locked(path: &Path, mode: u32) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    match path.is_dir() {
        true => fs::symlink_metadata(path.join(".")).is_err(),
        false => fs::read(path).is_err(),
    }
}

/// Whether a submodule has files is unknown where it cannot be read, which
/// is not that it has none.
#[cfg(unix)]
#[test]
fn a_submodule_that_cannot_be_read_is_named() {
    let fixture = Fixture::new(&[("lib/s.ts", ONE), ("app/a.ts", ONE)]);
    let (app, lib) = (fixture.path("app"), fixture.path("lib"));
    for repository in [&app, &lib] {
        git(repository, &["init", "-q"]);
        git(repository, &["add", "."]);
        git(repository, &["commit", "-qm", "x"]);
    }
    for path in ["gone", "mod"] {
        let from = lib.to_str().unwrap();
        git(&app, &["submodule", "add", "-q", from, path]);
    }
    fs::remove_dir_all(app.join("gone")).unwrap();
    assert_eq!(listed(&app, "."), ["a.ts", "mod/s.ts"]);
    for mode in [0o000, 0o444] {
        if locked(&app.join("mod"), mode) {
            let (shown, said) = written(&tsparse(&app, &["--outline", "."]), 1);
            assert_eq!(files_of(&shown), ["a.ts"]);
            assert_eq!(said, "mod: Permission denied (os error 13)\n");
        }
    }
    assert!(!locked(&app.join("mod"), 0o755));
    // Git says nothing of an ignored directory, and lists what it tracks there.
    let from = lib.to_str().unwrap();
    git(&app, &["submodule", "add", "-q", from, "mods/sub"]);
    fs::write(app.join("mods/notes.md"), "tracked\n").unwrap();
    git(&app, &["add", "."]);
    fs::write(app.join(".gitignore"), "mods/\n").unwrap();
    assert_eq!(listed(&app, "."), ["a.ts", "mod/s.ts", "mods/sub/s.ts"]);
    for mode in [0o000, 0o444] {
        assert!(locked(&app.join("mods"), mode));
        let (shown, said) = written(&tsparse(&app, &["--outline", "."]), 1);
        assert_eq!(files_of(&shown), ["a.ts", "mod/s.ts"]);
        assert_eq!(said, "mods: Permission denied (os error 13)\n");
    }
    // Each is named, whatever else cannot be read.
    assert!(locked(&app.join(".gitignore"), 0o000));
    let (_, said) = written(&tsparse(&app, &["--outline", "."]), 1);
    assert!(said.contains("\nmods: Permission denied"), "{said}");
    assert!(said.contains("'.gitignore': Permission denied"), "{said}");
    assert!(!locked(&app.join(".gitignore"), 0o644));
    assert!(!locked(&app.join("mods"), 0o755));
}

/// A repository that cannot be read is one still: git takes it for none, and
/// a walk or the repository around it would list what it ignores.
#[cfg(unix)]
#[test]
fn a_repository_that_cannot_be_read_is_named() {
    let fixture = Fixture::new(&[
        ("out/ok.ts", ONE),
        ("out/nest/.keep.ts", ONE),
        ("out/nest/made.ts", ONE),
        ("out/nest/src/s.ts", ONE),
        ("out/nest/.gitignore", "made.ts\n"),
    ]);
    let root = &fixture.root;
    let nest = fixture.path("out/nest");
    git(&nest, &["init", "-q"]);
    let all = ["out/nest/.keep.ts", "out/nest/src/s.ts", "out/ok.ts"];
    assert_eq!(listed(root, "out"), all);
    if !locked(&nest.join(".git"), 0o000) {
        return;
    }
    assert!(!locked(&nest.join(".git"), 0o755));
    // Outside a repository, and in one that ignores the directory.
    for around in [false, true] {
        if around {
            git(root, &["init", "-q"]);
            fs::write(root.join(".gitignore"), "out\n").unwrap();
        }
        for (part, whole) in [
            ("", 0o755),
            ("HEAD", 0o644),
            ("objects", 0o755),
            ("refs", 0o755),
        ] {
            let part = nest.join(".git").join(part);
            assert!(locked(&part, 0o000));
            let (shown, said) = written(&tsparse(root, &["--outline", "out"]), 1);
            assert_eq!(files_of(&shown), ["out/ok.ts"], "{}", part.display());
            assert!(
                said.starts_with("out/nest: git cannot list the files here: ")
                    && said.ends_with("Permission denied (os error 13)\n")
                    && said.lines().count() == 1,
                "{said}"
            );
            for directory in ["out/nest", "out/nest/src"] {
                let said = message(&tsparse(root, &["--outline", directory]), 2);
                assert!(said.contains("git cannot list the files here: "), "{said}");
            }
            assert!(!locked(&part, whole));
        }
        assert_eq!(listed(root, "out"), all);
    }
}

/// Git lists files that it should ignore where it cannot read what ignores
/// them, and only warns. In the repository that makes the answer incomplete;
/// the user's own configuration may well be out of reach, as in a sandbox.
#[cfg(unix)]
#[test]
fn what_git_cannot_read_in_a_repository_is_a_failure() {
    let fixture = Fixture::new(&[
        ("app/.gitignore", "*.log\n"),
        ("app/src/.gitignore", "made.ts\n"),
        ("app/src/a.ts", ONE),
        ("app/src/made.ts", ONE),
        ("app/shared", "nothing\n"),
        ("home/.config/git/ignore", "nothing\n"),
        ("home/mine", "nothing\n"),
    ]);
    let app = fixture.path("app");
    git(&app, &["init", "-q"]);
    git(&app, &["add", "."]);
    git(&app, &["commit", "-qm", "x"]);
    fs::create_dir(app.join("src/inner")).unwrap();
    fs::write(app.join("src/inner/i.ts"), ONE).unwrap();
    git(&app.join("src/inner"), &["init", "-q"]);
    let home = fixture.path("home");
    let run = |directory: &str| {
        command(&app)
            .args(["--outline", directory])
            .env("HOME", &home)
            .env_remove("XDG_CONFIG_HOME")
            .output()
            .unwrap()
    };
    let config = |path: &Path| {
        let written = format!("[core]\nexcludesFile = {}\n", path.display());
        fs::write(home.join(".gitconfig"), written).unwrap();
    };
    let warning = |path: &str| format!("unable to access '{path}': Permission denied");
    if !locked(&app.join("shared"), 0o000) {
        return;
    }
    // In the repository, wherever it is asked from, relative to its top.
    for (unreadable, directory, files) in [
        ("src/.gitignore", "src", 3),
        ("src/.gitignore", ".", 3),
        (".gitignore", "src", 2),
        (".git/info/exclude", "src", 2),
    ] {
        let path = app.join(unreadable);
        assert!(locked(&path, 0o000));
        let (shown, said) = written(&run(directory), 1);
        assert!(!locked(&path, 0o644));
        assert_eq!(files_of(&shown).len(), files, "{unreadable}: {shown}");
        assert!(said.contains(&warning(unreadable)), "{unreadable}: {said}");
        assert_eq!(said.lines().count(), 1, "{said}");
    }
    // What git names by its whole path is the user's own, wherever that is,
    // and named once however many repositories there are.
    for mine in [home.join("mine"), app.join("shared")] {
        config(&mine);
        assert!(locked(&mine, 0o000));
        let (shown, said) = written(&run("src"), 0);
        assert_eq!(files_of(&shown), ["src/a.ts", "src/inner/i.ts"]);
        let named = warning(mine.to_str().unwrap());
        assert_eq!(said, format!("warning: {named}\n"));
    }
    fs::remove_file(home.join(".gitconfig")).unwrap();
    assert!(locked(&home.join(".config/git"), 0o000));
    let (_, said) = written(&run("src"), 0);
    assert!(!locked(&home.join(".config/git"), 0o755));
    assert!(said.contains("/.config/git/ignore"), "{said}");
    // What decides that a directory is ignored, and so walked.
    fs::write(app.join("src/.gitignore"), "!new\n").unwrap();
    fs::write(app.join(".gitignore"), "new\n").unwrap();
    fs::create_dir(app.join("src/new")).unwrap();
    fs::write(app.join("src/new/n.ts"), ONE).unwrap();
    assert!(locked(&app.join("src/.gitignore"), 0o000));
    let (shown, said) = written(&run("src/new"), 1);
    assert_eq!(files_of(&shown), ["src/new/n.ts"]);
    assert!(said.contains(&warning("src/.gitignore")), "{said}");
}

/// A warning that is not known to be about the user's configuration may mean
/// that git lists too much or too little.
#[cfg(unix)]
#[test]
fn a_warning_of_git_that_is_not_known_is_a_failure() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("bin/git", "")]);
    let bin = fixture.path("bin");
    fs::create_dir(fixture.path("src/.git")).unwrap();
    let run = |said: &str| {
        let script = "#!/bin/sh\ncase \"$*\" in\n*--show-prefix) echo true; echo;;\n*) printf 'a.ts\\0'; printf '%s\\n' \"$SAID\" >&2;;\nesac\n";
        fs::write(bin.join("git"), script).unwrap();
        fs::set_permissions(bin.join("git"), fs::Permissions::from_mode(0o755)).unwrap();
        command(&fixture.root)
            .args(["--outline", "src"])
            .env("PATH", &bin)
            .env("SAID", said)
            .output()
            .unwrap()
    };
    let shown = "src/a.ts:1:14 variable export const one = 1\n";
    for said in [
        "warning: something new",
        "warning: ignoring excessively large pattern file: src/.gitignore",
        "warning: unable to access '/elsewhere/ignore'",
        "warning: unable to access 'ignore': Permission denied",
        "error: unable to access '/elsewhere/ignore': Permission denied",
        "warning: could not open directory 'x/': Permission denied",
    ] {
        let (rows, heard) = written(&run(said), 1);
        assert_eq!(rows, shown);
        let words = said.strip_prefix("warning: ").unwrap_or(said);
        assert_eq!(
            heard,
            format!("src: git warns about the files here: {words}\n")
        );
    }
    let said = "warning: unable to access '/elsewhere/ignore': Permission denied";
    assert_eq!(
        written(&run(said), 0),
        (shown.to_owned(), format!("{said}\n"))
    );
}

/// A name that is not Unicode names no file exactly, so it fails and hides
/// no other.
#[cfg(target_os = "linux")]
#[test]
fn a_file_whose_name_is_not_unicode_fails_alone() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = Fixture::new(&[("src/a.ts", ONE)]);
    let name = std::ffi::OsStr::from_bytes(b"src/\xff.ts");
    fs::write(fixture.root.join(name), ONE).unwrap();
    for repository in [false, true] {
        if repository {
            git(&fixture.root, &["init", "-q"]);
        }
        let (shown, said) = written(&tsparse(&fixture.root, &["--outline", "src"]), 1);
        assert_eq!(shown, "src/a.ts:1:14 variable export const one = 1\n");
        assert!(said.contains("the file name is not Unicode"), "{said}");
    }
}

/// A directory is one operand: its limit counts the rows of all its files,
/// and the notice says how many there are before any of them.
#[test]
fn a_limit_counts_the_rows_of_the_whole_directory() {
    let fixture = Fixture::new(&[
        ("src/a.ts", &functions(3)),
        ("src/b.ts", &functions(4)),
        ("src/c.ts", "function g() { function within() {} }\n"),
        ("d.ts", &functions(3)),
    ]);
    let run = |args: &[&str]| tsparse(&fixture.root, args);
    let all = rows(&run(&["--outline", "src", "--limit", "all"]));
    assert_eq!(all.lines().count(), 9);
    let kept = |count: usize| all.split_inclusive('\n').take(count).collect::<String>();
    for (limit, cut) in [("8", true), ("9", false), ("10", false), ("4", true)] {
        let output = run(&["--outline", "src", "--limit", limit]);
        let (shown, said) = written(&output, 0);
        assert_eq!(shown, kept(limit.parse().unwrap()));
        let command = "tsparse --outline src --limit all";
        let notice = format!("src: 9 rows, the first {limit} shown; see all with: {command}\n");
        assert_eq!(said, if cut { notice } else { String::new() });
    }
    // Each operand has its own, and its command.
    let (shown, said) = written(&run(&["--outline", "src", "d.ts", "--limit", "2"]), 0);
    let d = "d.ts:1:10 function function f0()\nd.ts:2:10 function function f1()\n";
    assert_eq!(shown, format!("{}{d}", kept(2)));
    assert_eq!(
        said,
        "\
src: 9 rows, the first 2 shown; see all with: tsparse --outline src --limit all
d.ts: 3 rows, the first 2 shown; see all with: tsparse --outline d.ts --limit all -H
"
    );
    // What matches is counted, of what is searched.
    let args = ["--outline", "src", "--match", "f2|within", "--limit", "2"];
    let (shown, said) = written(&run(&args), 0);
    assert_eq!(
        shown,
        "src/a.ts:3:10 function function f2()\nsrc/b.ts:3:10 function function f2()\n"
    );
    assert_eq!(
        said,
        "src: 3 rows match, the first 2 shown; see all with: tsparse --outline src --match 'f2|within' --limit all\n"
    );
    let said = message(&run(&["--outline", "src", "--match", "gone"]), 1);
    assert_eq!(said, "src: no row contains \"gone\"; 9 rows searched\n");
    let all_missed = ["--outline", "src", "--match", "gone", "--all"];
    assert_eq!(message(&run(&all_missed), 1), said);
    // The notice goes first where both go to one place.
    let both = Command::new("sh")
        .args(["-c", "\"$0\" --outline src --limit 2 2>&1"])
        .arg(env!("CARGO_BIN_EXE_tsparse"))
        .current_dir(&fixture.root)
        .output()
        .unwrap();
    assert!(rows(&both).starts_with("src: 9 rows, "), "{both:?}");
}

/// Each operand is answered as it would be alone, so a file named by a
/// directory and by itself is answered for both.
#[test]
fn a_file_named_twice_is_answered_for_each_operand() {
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("src/b.ts", ONE)]);
    let run = |args: &[&str]| rows(&tsparse(&fixture.root, args));
    let (a, b) = (
        run(&["--outline", "-H", "src/a.ts"]),
        run(&["--outline", "-H", "src/b.ts"]),
    );
    assert_eq!(run(&["--outline", "src/b.ts", "src"]), format!("{b}{a}{b}"));
    assert_eq!(
        run(&["--outline", "src", "src/a.ts", "--all"]),
        format!("{a}{b}{a}")
    );
}

/// Without a limit on the rows, those of a file are written once it is read:
/// the first come while a later file cannot be read yet.
#[cfg(unix)]
#[test]
fn rows_are_written_as_files_are_read() {
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("src/b.ts", ONE)]);
    let last = fixture.path("src/z.ts");
    assert!(
        Command::new("mkfifo")
            .arg(&last)
            .status()
            .unwrap()
            .success()
    );
    // A walk lists no pipe, and an operand names one.
    let mut child = command(&fixture.root)
        .args(["--outline", "--all", "src", "src/z.ts"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut shown = BufReader::new(child.stdout.take().unwrap());
    let (sent, received) = std::sync::mpsc::channel();
    let reading = std::thread::spawn(move || {
        let mut first = String::new();
        shown.read_line(&mut first).unwrap();
        sent.send(first).unwrap();
        shown
    });
    let first = received.recv_timeout(Duration::from_secs(60));
    if first.is_err() {
        child.kill().unwrap();
    }
    let mut shown = reading.join().unwrap();
    let first = first.expect("no row before the last file is read");
    assert_eq!(first, "src/a.ts:1:14 variable export const one = 1\n");
    fs::write(&last, "export const last = 1;\n").unwrap();
    let mut rest = String::new();
    shown.read_to_string(&mut rest).unwrap();
    assert_eq!(
        rest,
        "src/b.ts:1:14 variable export const one = 1\nsrc/z.ts:1:14 variable export const last = 1\n"
    );
    assert_eq!(ended(&mut child), Some(0));
}

/// A reader that has enough ends the command, which says nothing and reads
/// no further file. One that failed before keeps its exit code.
#[cfg(unix)]
#[test]
fn a_reader_that_leaves_ends_the_command_quietly() {
    let many = functions(20_000);
    let fixture = Fixture::new(&[
        ("src/a.ts", &many),
        ("src/b.ts", &many),
        ("broken/a.ts", "const = 1;\n"),
        ("broken/b.ts", &many),
    ]);
    let pipe = fixture.path("src/z.ts");
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .unwrap()
            .success()
    );
    for (operands, code, said) in [
        // Reading the pipe would never end.
        (&["src", "src/z.ts"][..], 0, ""),
        (&["src/a.ts"], 0, ""),
        (&["broken"], 1, "broken/a.ts:1:7: "),
    ] {
        for flags in [&["--all"][..], &["--all", "--jsonl"], &["--limit", "30000"]] {
            if flags[0] == "--limit" && operands.len() > 1 {
                continue;
            }
            let mut child = command(&fixture.root)
                .arg("--outline")
                .args(operands)
                .args(flags)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let mut first = [0; 10];
            child.stdout.take().unwrap().read_exact(&mut first).unwrap();
            let ended = ended(&mut child);
            let output = child.wait_with_output().unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert_eq!(ended, Some(code), "{operands:?} {flags:?} {stderr}");
            match said {
                "" => assert_eq!(stderr, "", "{operands:?} {flags:?}"),
                said => assert!(stderr.starts_with(said) && stderr.lines().count() == 1),
            }
        }
    }
}

/// With a project, a directory lists the files it searches there, whatever
/// git or the directory hold, and all are answered from one state.
#[test]
fn a_project_lists_its_searched_files_in_a_directory() {
    let service = Service::new(&[
        ("src/b.ts", "export const b = 1;\n"),
        ("src/a.ts", "export const a = 1;\n"),
        ("src/deep/c.ts", &functions(3)),
        ("srcs/other.ts", ONE),
        ("tests/t.ts", ONE),
    ]);
    let root = service.fixture.root.clone();
    let config: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("tsconfig.json")).unwrap()).unwrap();
    let mut config = config;
    config["exclude"] = serde_json::json!(["src/unsearched.ts", "tests"]);
    fs::write(root.join("tsconfig.json"), config.to_string()).unwrap();
    fs::write(root.join("src/unsearched.ts"), ONE).unwrap();
    let shown = rows(&service.both(&["--outline", "src"]));
    assert_eq!(
        shown,
        "\
src/a.ts:1:14 variable export const a = 1
src/b.ts:1:14 variable export const b = 1
src/deep/c.ts:1:10 function function f0()
src/deep/c.ts:2:10 function function f1()
src/deep/c.ts:3:10 function function f2()
"
    );
    for args in [&["--outline", "src", "--all"][..], &["--outline", "src/"]] {
        assert_eq!(rows(&service.both(args)), shown);
    }
    let (cut, said) = written(&service.both(&["--outline", "src", "--limit", "1"]), 0);
    assert_eq!(cut, "src/a.ts:1:14 variable export const a = 1\n");
    assert!(
        said.starts_with("src: 5 rows, the first 1 shown; see all with: "),
        "{said}"
    );
    // Files beside directories, and an operand that is not in the project.
    let output = service.both(&[
        "--outline",
        "srcs/other.ts",
        "src/deep",
        "src/unsearched.ts",
        "--limit",
        "1",
    ]);
    let (mixed, said) = written(&output, 2);
    assert_eq!(
        mixed,
        "srcs/other.ts:1:14 variable export const one = 1\nsrc/deep/c.ts:1:10 function function f0()\n"
    );
    assert_eq!(said.lines().count(), 2, "{said}");
    assert!(
        said.contains("src/unsearched.ts: not one of the project's searched files"),
        "{said}"
    );
    let said = message(&service.both(&["--outline", "tests"]), 1);
    assert_eq!(
        said,
        "tests: none of the project's searched files; the files, include, and exclude of tsconfig.json, or of a configuration it extends, decide which files are searched\n"
    );
    // The order is that of the paths, wherever the configuration is.
    fs::create_dir(root.join("m")).unwrap();
    let config = r#"{"compilerOptions": {"noLib": true}, "include": ["../src", "../srcs", "."]}"#;
    fs::write(root.join("m/tsconfig.json"), config).unwrap();
    fs::write(root.join("m/m.ts"), ONE).unwrap();
    let args = ["--outline", ".", "--project", "m/tsconfig.json", "--direct"];
    assert_eq!(
        files_of(&rows(&tsparse(&root, &args))),
        [
            "m/m.ts",
            "src/a.ts",
            "src/b.ts",
            "src/deep/c.ts",
            "src/unsearched.ts",
            "srcs/other.ts"
        ]
    );
    // A project that does not load answers no file, and says so once.
    fs::write(root.join("src/b.ts"), "const = 1;\n").unwrap();
    let said = message(&service.both(&["--outline", "src"]), 1);
    assert!(
        said.starts_with("src/b.ts:1:7: ") && said.lines().count() == 1,
        "{said}"
    );
}

/// With a project the answer is of one state: a file replaced while the rows
/// of another are written keeps the rows it had, and the next request has
/// those of the new one. Without one each file is read when its turn comes.
#[test]
fn a_project_answers_a_directory_from_one_state() {
    // More rows than a pipe holds, so that the command waits for its reader.
    let service = Service::new(&[("src/a.ts", &functions(6_000)), ("src/b.ts", ONE)]);
    let later = service.fixture.path("src/b.ts");
    let last = |rows: &str| rows.lines().last().unwrap().to_owned();
    for form in [&[][..], &["--jsonl"]] {
        for (project, state) in [
            (&["--project", "tsconfig.json"][..], "one"),
            (&["--project", "tsconfig.json", "--direct"], "one"),
            (&[], "two"),
        ] {
            fs::write(&later, ONE).unwrap();
            let args = [&["--outline", "src", "--all"], form, project].concat();
            let run = || service.command().args(&args).output().unwrap();
            assert!(last(&rows(&run())).contains("one"), "{args:?}");
            let mut child = service
                .command()
                .args(&args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let mut shown = BufReader::new(child.stdout.take().unwrap());
            let mut first = String::new();
            shown.read_line(&mut first).unwrap();
            assert!(first.contains("src/a.ts"), "{first}");
            let new = service.fixture.path("new.ts");
            fs::write(&new, "export const two = 2;\n").unwrap();
            fs::rename(&new, &later).unwrap();
            let mut others = String::new();
            shown.read_to_string(&mut others).unwrap();
            assert_eq!(ended(&mut child), Some(0), "{args:?}");
            assert_eq!(others.lines().count(), 6_000, "{args:?}");
            assert!(last(&others).contains(state), "{args:?}: {}", last(&others));
            assert!(last(&rows(&run())).contains("two"), "{args:?}");
        }
    }
}

/// A document is of one file, and names the flag that takes a directory.
#[test]
fn a_document_of_a_directory_is_refused() {
    let fixture = Fixture::new(&[("src/a.ts", ONE), ("tsconfig.json", "{}")]);
    for project in [&[][..], &["--project", "tsconfig.json", "--direct"]] {
        let args = [&["--outline", "--json", "src"], project].concat();
        let output = tsparse(&fixture.root, &args);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let document: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(document["error"]["code"], "usage.operands");
        let said = document["error"]["message"].as_str().unwrap();
        assert_eq!(
            said,
            "--outline --json takes one FILE, not a directory; --jsonl prints one row of JSON for each declaration of files and directories"
        );
        assert_eq!(output.stderr, b"");
    }
}

/// `--all` over many files holds the source and the rows of few: what it
/// keeps of the others is their paths.
#[cfg(target_os = "linux")]
#[test]
fn memory_does_not_grow_with_source_or_rows() {
    let source = functions(3_000);
    let peak = |count: usize| {
        let fixture = Fixture::new(&[]);
        fs::create_dir_all(fixture.path("src")).unwrap();
        for index in 0..count {
            fs::write(fixture.path(&format!("src/f{index}.ts")), &source).unwrap();
        }
        let mut child = command(&fixture.root)
            .args(["--outline", "--all", "src"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let status = PathBuf::from(format!("/proc/{}/status", child.id()));
        let mut shown = child.stdout.take().unwrap();
        let mut buffer = vec![0; 1 << 16];
        let (mut read, mut peak) = (0, 0);
        loop {
            let count = shown.read(&mut buffer).unwrap();
            if count == 0 {
                break;
            }
            read += buffer[..count]
                .iter()
                .filter(|&&byte| byte == b'\n')
                .count();
            if let Ok(status) = fs::read_to_string(&status) {
                let high = status.lines().find_map(|line| line.strip_prefix("VmHWM:"));
                let high = high.and_then(|line| line.split_whitespace().next());
                peak = high.map_or(peak, |kb| kb.parse::<usize>().unwrap());
            }
        }
        assert!(child.wait().unwrap().success());
        assert_eq!(read, count * 3_000);
        peak
    };
    let (few, many) = (peak(40), peak(160));
    assert!(
        many < few * 3 / 2,
        "{few} KiB for 40 files, {many} KiB for 160"
    );
}
