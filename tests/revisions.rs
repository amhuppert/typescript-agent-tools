//! `--show` and `--outline` with `--rev` (`docs/navigation.md`, "Old
//! revisions"): a file as `git show COMMIT:FILE` prints it, read as the same
//! text on disk is, under names that say the commit. What git has is taken from
//! git, and the reading from this tool's own of a file on disk with that text.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::Fixture;

const OLD: &str = "import { read, write } from \"./io\";

export const LIMIT = 10;

export function parseRow(line: string) {
  return read(line).slice(0, LIMIT);
}

export class Store {
  read(key: string) {
    return parseRow(key);
  }
  static read() {}
}
";
const NEW: &str = "export function parseRow() {}\n";

/// `git` in `directory`, with no configuration but the repository's own.
fn git(directory: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@localhost"])
        .args(args)
        .current_dir(directory)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// A repository whose first commit, `v1`, has `OLD` in `src/a.ts` and
/// `src/gone.ts`, and whose `main` and disk have `NEW` in the first and not the
/// second.
fn repository() -> Fixture {
    let fixture = Fixture::new(&[
        ("src/a.ts", OLD),
        ("src/gone.ts", "export const gone = 1;\n"),
        ("src/deep/b.ts", "export const b = 1;\n"),
    ]);
    let root = &fixture.root;
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "one"]);
    git(root, &["tag", "v1"]);
    fs::write(root.join("src/a.ts"), NEW).unwrap();
    fs::remove_file(root.join("src/gone.ts")).unwrap();
    git(root, &["commit", "-qam", "two"]);
    fixture
}

/// The abbreviated commit of `rev`.
fn short(directory: &Path, rev: &str) -> String {
    git(directory, &["rev-parse", "--short", rev])
        .trim()
        .to_owned()
}

fn command(directory: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tsparse"));
    command
        .args(args)
        .current_dir(directory)
        .stdin(Stdio::null());
    command
}

fn tsparse(directory: &Path, args: &[&str]) -> Output {
    command(directory, args).output().unwrap()
}

fn piped(directory: &Path, args: &[&str], input: &str) -> Output {
    let mut child = command(directory, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

/// What a command that exits with `code` writes: stdout and stderr.
fn written(output: &Output, code: i32) -> (String, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).unwrap();
    (text(&output.stdout), text(&output.stderr))
}

/// The stderr of a command that exits with `code` and prints no result.
fn message(output: &Output, code: i32) -> String {
    let (rows, said) = written(output, code);
    assert_eq!(rows, "", "{output:?}");
    said
}

fn document(output: &Output, code: i32) -> Value {
    let (text, said) = written(output, code);
    assert_eq!(said, "");
    serde_json::from_str(&text).unwrap()
}

/// The arguments of the last command in `text`, after `tsparse`.
fn printed_command(text: &str) -> Vec<String> {
    let (_, command) = text.trim_end().rsplit_once("tsparse ").expect(text);
    let command = command.lines().next().unwrap();
    let command = command.split(", or ").next().unwrap();
    command
        .split(' ')
        .map(|word| word.trim_matches('\'').to_owned())
        .collect()
}

fn run(directory: &Path, args: &[String]) -> Output {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    tsparse(directory, &args)
}

/// Every selection and filter reads the file of the commit as it reads that text
/// on disk: the same answer but for the names, which say the commit. The file on
/// disk is another, or gone.
#[test]
fn a_file_is_read_as_the_commit_has_it() {
    let fixture = repository();
    let at = short(&fixture.root, "v1");
    let copy = Fixture::new(&[]);
    for file in ["src/a.ts", "src/gone.ts", "src/deep/b.ts"] {
        let text = git(&fixture.root, &["show", &format!("v1:{file}")]);
        fs::create_dir_all(copy.path("src/deep")).unwrap();
        fs::write(copy.path(file), text).unwrap();
    }
    for (args, code) in [
        (&["--outline", "-H", "src/a.ts"][..], 0),
        (&["--outline", "-H", "src/gone.ts", "src/a.ts"], 0),
        (&["--outline", "-H", "src/a.ts", "--match", "limit|read"], 0),
        (&["--outline", "-H", "src/a.ts", "--match", "nowhere"], 1),
        (&["--outline", "-H", "src/a.ts", "--limit", "1"], 0),
        (&["--outline", "-H", "src/a.ts", "--depth", "1"], 0),
        (&["--show", "src/a.ts:parseRow"], 0),
        (&["--show", "src/a.ts:parseRow", "src/gone.ts:gone,none"], 1),
        (&["--show", "src/a.ts:6", "src/a.ts:9:14"], 0),
        (&["--show", "src/a.ts:Store.read"], 1),
        (&["--show", "src/a.ts:parseRwo"], 1),
        (&["--show", "src/a.ts:parseRow", "--uses"], 0),
        (&["--show", "src/a.ts:Store", "--limit", "2"], 0),
        (&["--show", "src/a.ts:Store", "--match", "key"], 0),
        (
            &["--show", "src/a.ts:Store", "--lines", "10", "--compact"],
            0,
        ),
        (&["--show", "--at", "src/a.ts:3:14"], 0),
        (&["--show", "--name", "LIMIT", "src/a.ts"], 0),
        (&["--show", "src/gone.ts", "src/a.ts:LIMIT"], 0),
    ] {
        let mut with = args.to_vec();
        with.splice(1..1, ["--rev", "v1"]);
        let (rows, said) = written(&tsparse(&fixture.root, &with), code);
        let plain = |text: &str| {
            text.replace(&format!(" --rev {at}"), "")
                .replace(&format!("{at}:src/"), "src/")
        };
        let (mut expected, mut reason) = written(&tsparse(&copy.root, args), code);
        // No project is searched for a name that a commit lacks.
        let of_projects = |text: &str| {
            let lines = text.split_inclusive('\n');
            lines
                .filter(|line| !line.contains("--project"))
                .collect::<String>()
        };
        expected = of_projects(&expected);
        reason = of_projects(&reason);
        assert_eq!(plain(&rows).trim_end(), expected.trim_end(), "{args:?}");
        assert_eq!(plain(&said).trim_end(), reason.trim_end(), "{args:?}");
        for line in rows.lines().chain(said.lines()) {
            let line = line.trim_start_matches('[');
            let place = line.find("src/").filter(|_| line.starts_with(&at));
            assert!(
                place.is_some() || !line.starts_with("src/"),
                "a name without the commit: {line}"
            );
        }
    }
    let root = &fixture.root;
    let outline = tsparse(root, &["--outline", "--rev", "main~1", "src/a.ts"]);
    let (rows, _) = written(&outline, 0);
    assert!(
        rows.starts_with(&format!(
            "{at}:src/a.ts:1:10 import read, write from \"./io\"\n"
        )),
        "each row names its commit without -H: {rows}"
    );
    // What finds the declaration of an import on disk reads a project.
    let imported = tsparse(root, &["--show", "--rev", "v1", "src/a.ts:write"]);
    assert_eq!(
        message(&imported, 1),
        format!(
            "{at}:src/a.ts: no declaration matches `write`\n`write` is imported from \"./io\" at {at}:src/a.ts:1:16; no project is read at a commit to find its declaration\n"
        )
    );
}

/// Below the top, in a worktree, whose `.git` is a file, and by an absolute name
/// from outside the repository.
#[test]
fn a_file_is_named_from_the_working_directory() {
    let fixture = repository();
    let at = short(&fixture.root, "v1");
    let elsewhere = Fixture::new(&[]);
    let tree = elsewhere.path("tree");
    git(
        &fixture.root,
        &["worktree", "add", "-q", "--detach", tree.to_str().unwrap()],
    );
    for (directory, file, named) in [
        (fixture.path("src"), "gone.ts", "gone.ts".to_owned()),
        (
            fixture.path("src"),
            "./deep/../gone.ts",
            "deep/../gone.ts".into(),
        ),
        (
            fixture.path("src/deep"),
            "../gone.ts",
            fixture.path("src/deep/../gone.ts").display().to_string(),
        ),
        (tree.clone(), "src/gone.ts", "src/gone.ts".into()),
        (
            elsewhere.root.clone(),
            "tree/src/gone.ts",
            "tree/src/gone.ts".into(),
        ),
    ] {
        let output = tsparse(&directory, &["--outline", "--rev", "v1", file]);
        let (rows, _) = written(&output, 0);
        assert_eq!(
            rows,
            format!("{at}:{named}:1:14 variable export const gone = 1\n")
        );
    }
}

/// What a checkout would convert stays as the commit has it, and a link is
/// followed as one on disk is.
#[test]
fn the_text_is_that_of_the_commit() {
    let fixture = Fixture::new(&[
        (".gitattributes", "*.ts text eol=crlf\n"),
        ("a.ts", "export function f() {\n  return 1;\n}\n"),
    ]);
    let root = &fixture.root;
    git(root, &["init", "-q"]);
    std::os::unix::fs::symlink("a.ts", root.join("link.ts")).unwrap();
    std::os::unix::fs::symlink("none.ts", root.join("dangling.ts")).unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "one"]);
    let show = |file: &str| tsparse(root, &["--show", "--json", "--rev", "HEAD", file]);
    let shown = document(&show("a.ts:f"), 0);
    assert_eq!(shown["source"], "export function f() {\n  return 1;\n}");
    assert_eq!(document(&show("link.ts:f"), 0)["source"], shown["source"]);
    let at = short(root, "HEAD");
    assert_eq!(
        message(
            &tsparse(root, &["--show", "--rev", "HEAD", "dangling.ts:f"]),
            2
        ),
        format!("{at}:dangling.ts: it is a symbolic link that leads to no file of this commit\n")
    );
}

/// The commands that an answer prints read the same commit after the branch
/// has moved.
#[test]
fn a_printed_command_keeps_the_commit() {
    let fixture = repository();
    let root = &fixture.root;
    git(root, &["branch", "moving", "v1"]);
    let at = short(root, "v1");
    let rev = ["--rev", "moving"];
    let run_with = |args: &[&str]| tsparse(root, &[&args[..1], &rev, &args[1..]].concat());
    let cut = written(&run_with(&["--outline", "src/a.ts", "--limit", "1"]), 0).1;
    let whole = written(&run_with(&["--show", "src/a.ts"]), 0).1;
    let lines = written(&run_with(&["--show", "src/a.ts:Store", "--limit", "1"]), 0).0;
    let missed = message(&run_with(&["--show", "src/a.ts:parseRwo"]), 1);
    let hits = "src/a.ts:6\nsrc/a.ts:9:14\n";
    let listed = ["--show", "--rev", "moving", "--limit", "1", "-"];
    let (listed, _) = written(&piped(root, &listed, hits), 0);
    let failed = document(&run_with(&["--show", "--json", "src/a.ts:parseRwo"]), 1);
    git(root, &["branch", "-f", "moving", "main"]);
    for text in [&cut, &whole, &lines, &missed] {
        let command = printed_command(text);
        assert!(
            command.windows(2).any(|words| words == ["--rev", &at]),
            "{text}"
        );
        let (rows, _) = written(&run(root, &command), 0);
        assert!(rows.starts_with(&format!("{at}:src/a.ts:")), "{rows}");
    }
    assert!(listed.contains(&format!("--rev {at} ")), "{listed}");
    let next = &failed["suggestions"][0]["next"]["argv"];
    let words: Vec<String> = serde_json::from_value(next.clone()).unwrap();
    assert_eq!(&words[1..4], ["--show", "--rev", &at]);
    let (shown, _) = written(&run(root, &words[1..]), 0);
    assert!(shown.starts_with(&format!("{at}:src/a.ts:5:17 function parseRow")));
}

/// A document has the commit whole, and its files without it. A row of JSON has
/// every field, and so `rev` without the flag too.
#[test]
fn json_has_the_commit() {
    let fixture = repository();
    let root = &fixture.root;
    let commit = git(root, &["rev-parse", "v1"]).trim().to_owned();
    let file = fixture.path("src/a.ts").display().to_string();
    let json = |args: &[&str], code| document(&tsparse(root, args), code);
    for (args, code) in [
        (&["--outline", "--json", "--rev", "v1", "src/a.ts"][..], 0),
        (&["--show", "--json", "--rev", "v1", "src/a.ts:LIMIT"], 0),
        (&["--show", "--json", "--rev", "v1", "src/a.ts:none"], 1),
    ] {
        let document = json(args, code);
        assert_eq!(document["rev"], json!(commit), "{document}");
        assert_eq!(document["file"], json!(file), "{document}");
    }
    let absent = json(&["--show", "--json", "--rev", "v1", "src/new.ts:x"], 2);
    assert_eq!(absent["rev"], json!(commit));
    assert_eq!(absent["error"]["path"], json!(fixture.path("src/new.ts")));
    let several = json(
        &[
            "--show",
            "--json",
            "--uses",
            "--rev",
            "v1",
            "src/a.ts:LIMIT,parseRow",
        ],
        0,
    );
    for result in several["results"].as_array().unwrap() {
        assert_eq!(result["rev"], json!(commit));
    }
    assert_eq!(several["results"][1]["uses"][0]["rev"], json!(commit));
    assert_eq!(several["results"][1]["uses"][0]["file"], "src/a.ts");
    let row = |args: &[&str]| -> Value {
        let (rows, _) = written(&tsparse(root, args), 0);
        let row = rows.lines().find(|row| row.contains("\"variable\""));
        serde_json::from_str(row.unwrap()).unwrap()
    };
    let row_at = row(&["--outline", "--jsonl", "--rev", "v1", "src/a.ts"]);
    assert_eq!(row_at["rev"], json!(commit));
    assert_eq!(row_at["file"], "src/a.ts");
    assert_eq!(row_at["selector"], "src/a.ts:LIMIT");
    let on_disk = row(&["--outline", "--jsonl", "."]);
    assert_eq!(on_disk.get("rev"), Some(&Value::Null), "{on_disk}");
    let on_disk = json(&["--outline", "--json", "src/a.ts"], 0);
    assert!(on_disk.get("rev").is_none(), "{on_disk}");
}

/// The rows of this tool and of `git grep` say their commit, which has to be
/// that of `--rev`.
#[test]
fn rows_are_read_back_at_their_commit() {
    let fixture = repository();
    let root = &fixture.root;
    let at = short(root, "v1");
    let other = short(root, "main");
    let outline = &["--outline", "--rev", "v1", "src/a.ts", "src/gone.ts"];
    let (rows, _) = written(&tsparse(root, outline), 0);
    let read = |rev: &str, input: &str| piped(root, &["--show", "--rev", rev, "-"], input);
    let (all, said) = written(&read("v1", &rows), 0);
    assert_eq!(said, "");
    for name in ["LIMIT", "parseRow", "class Store", "gone"] {
        assert!(all.contains(name), "{all}");
    }
    // By another name of the commit, as git grep prints the one it was given,
    // and without one.
    let grep = git(root, &["grep", "-n", "slice", "v1"]);
    assert_eq!(grep, "v1:src/a.ts:6:  return read(line).slice(0, LIMIT);\n");
    let (shown, _) = written(&tsparse(root, &["--show", "--rev", &at, "src/a.ts:6"]), 0);
    let shown = shown.split_once('\n').unwrap().1;
    for input in [
        &grep,
        &grep.replace("v1:", ""),
        &grep.replace("v1", "main~1"),
    ] {
        let (one, _) = written(&read("v1", input), 0);
        assert!(one.contains(shown), "{input}: {one}");
    }
    let files = git(root, &["grep", "-l", "LIMIT", "v1"]);
    let outlined = piped(root, &["--outline", "--rev", "v1", "-"], &files);
    let (outlined, _) = written(&outlined, 0);
    assert!(rows.starts_with(&outlined), "{outlined}");
    assert_eq!(outlined.lines().count(), 6, "{outlined}");

    // Around the rows, what an answer says is about no row.
    let mut whole = String::new();
    for args in [
        &["--outline", "src/a.ts", "src/none.ts", "--limit", "2"][..],
        &["--show", "src/a.ts:write"],
    ] {
        let output = tsparse(root, &[&args[..1], &["--rev", "v1"], &args[1..]].concat());
        for part in [output.stderr, output.stdout] {
            whole.push_str(&String::from_utf8(part).unwrap());
        }
    }
    let (two, said) = written(&read("v1", &whole), 0);
    assert!(two.starts_with("2 of 2 selections found\n"), "{two}");
    assert_eq!(
        said,
        "-: 4 of 6 lines name nothing in a TypeScript or JavaScript file and were skipped\n"
    );

    let refused = |rev: &str| message(&read(rev, &rows), 2);
    assert_eq!(
        refused("main"),
        format!(
            "usage.operands: {at}:src/a.ts is not at the commit of --rev main, {other}: one call reads one commit\n"
        )
    );
    assert_eq!(
        message(&piped(root, &["--show", "--match", "a|b", "-"], &rows), 2),
        format!(
            "usage.operands: {at}:src/a.ts is a file at a commit, which --rev reads\n  next: tsparse --show --rev {at} --match 'a|b' -\n"
        )
    );
}

/// One abbreviated commit in 27 has only digits. A row of it is no `LINE:TEXT`,
/// which `rg -n` prints of one file.
#[test]
fn a_row_of_a_commit_with_only_digits_is_read_back() {
    let fixture = repository();
    let root = &fixture.root;
    git(root, &["reset", "-q", "--hard", "v1"]);
    let at = (0..2_000)
        .map(|count| {
            git(
                root,
                &["commit", "-q", "--allow-empty", "-m", &count.to_string()],
            );
            short(root, "HEAD")
        })
        .find(|at| at.bytes().all(|byte| byte.is_ascii_digit()))
        .unwrap();
    let rev = &["--rev", &at][..];
    let (rows, _) = written(
        &tsparse(root, &[&["--outline"], rev, &["src/a.ts"]].concat()),
        0,
    );
    let (_, said) = written(&piped(root, &[&["--show"], rev, &["-"]].concat(), &rows), 0);
    assert_eq!(said, "");
    let row = format!("{at}:src/a.ts:3:14");
    let (one, _) = written(&tsparse(root, &[&["--show"], rev, &[&row]].concat()), 0);
    assert!(one.starts_with(&format!("{row} variable LIMIT\n")), "{one}");
}

/// `REV:FILE`, the operand of `git show`, is refused with the command that reads
/// it, unless a file has that name.
#[test]
fn the_operand_of_git_show_names_the_flag() {
    let fixture = repository();
    let root = &fixture.root;
    for (args, next) in [
        (
            &["--show", "v1:src/a.ts"][..],
            "tsparse --show --rev v1 src/a.ts",
        ),
        (
            &["--show", "v1:src/a.ts:parseRow", "--limit", "9"],
            "tsparse --show --rev v1 src/a.ts:parseRow --limit 9",
        ),
        (
            &["--show", "--at", "main~1:src/a.ts:3:14"],
            "tsparse --show --rev 'main~1' --at src/a.ts:3:14",
        ),
        (
            &["--outline", "v1:src/a.ts", "v1:src/gone.ts"],
            "tsparse --outline --rev v1 src/a.ts src/gone.ts",
        ),
    ] {
        let said = message(&tsparse(root, args), 2);
        assert!(said.starts_with("usage.operands: "), "{said}");
        assert!(said.ends_with(&format!("  next: {next}\n")), "{said}");
        written(&run(root, &printed_command(&said)), 0);
    }
    // No command reads two commits, or a commit and the disk.
    for other in ["main:src/a.ts", "src/a.ts"] {
        assert_eq!(
            message(&tsparse(root, &["--show", "v1:src/gone.ts", other]), 2),
            "usage.operands: v1:src/gone.ts is a file at a commit, which --rev reads; one call reads all its files at one commit or on disk, so ask for the others apart\n"
        );
    }
    // With the flag it is what git show reads.
    let (rows, _) = written(
        &tsparse(root, &["--show", "--rev", "v1", "v1:src/a.ts:LIMIT"]),
        0,
    );
    assert!(rows.ends_with("export const LIMIT = 10;\n"), "{rows}");
    let project = tsparse(
        root,
        &[
            "--references",
            "--project",
            "tsconfig.json",
            "v1:src/a.ts:LIMIT",
        ],
    );
    assert_eq!(
        message(&project, 2),
        "usage.operands: v1:src/a.ts is a file at a commit, and a project is read from disk: name src/a.ts for the file that is there\n"
    );
    fs::create_dir(root.join("v1:src")).unwrap();
    fs::write(root.join("v1:src/a.ts"), "export const own = 1;\n").unwrap();
    let (rows, _) = written(&tsparse(root, &["--show", "v1:src/a.ts:own"]), 0);
    assert!(rows.contains("own = 1"), "{rows}");
    // Nor is what is no commit taken for one.
    let said = message(&tsparse(root, &["--show", "none:src/a.ts:own"]), 2);
    assert!(said.contains("No such file"), "{said}");
}

/// What `--rev` does not read is refused with what does.
#[test]
fn a_project_and_a_directory_are_usage_errors() {
    let fixture = repository();
    let root = &fixture.root;
    let at = short(root, "v1");
    let project = ["--project", "tsconfig.json"];
    for operation in ["--show", "--outline"] {
        let args = [&[operation, "--rev", "v1"], &project[..], &["src/a.ts"]].concat();
        assert_eq!(
            message(&tsparse(root, &args), 2),
            "usage.flag_scope: --rev reads files at a commit, and a project is read from disk: leave out --project, or check the commit out with git worktree add DIR REV and ask there\n"
        );
    }
    // It is one at the commit, whatever is on disk.
    fs::remove_dir_all(root.join("src/deep")).unwrap();
    for args in [
        &["--outline", "--rev", "v1", "src/deep"][..],
        &["--outline", "--rev", "v1", "--json", "src/deep"],
    ] {
        let output = tsparse(root, args);
        let said = match args.contains(&"--json") {
            true => document(&output, 2)["error"]["message"]
                .as_str()
                .unwrap()
                .to_owned(),
            false => message(&output, 2),
        };
        assert!(
            said.contains(&format!(
                "src/deep is a directory at {at}, and --rev reads files: git ls-tree -r --name-only {at} src/deep lists those in it, for tsparse --outline --rev {at} -"
            )),
            "{said}"
        );
    }
    let list = git(root, &["ls-tree", "-r", "--name-only", &at, "src/deep"]);
    let (rows, _) = written(&piped(root, &["--outline", "--rev", &at, "-"], &list), 0);
    assert_eq!(
        rows,
        format!("{at}:src/deep/b.ts:1:14 variable export const b = 1\n")
    );
    // A source on stdin is no list of files.
    let source = git(root, &["show", "v1:src/a.ts"]);
    for args in [&["--outline", "-"][..], &["--outline", "--rev", "v1", "-"]] {
        let said = message(&piped(root, args, &source), 1);
        assert!(
            said.contains("; to read a file of a commit, tsparse --outline --rev REV FILE"),
            "{said}"
        );
    }
}

/// Each way that a file of a commit cannot be had is told from the others, and
/// one file that fails hides no other.
#[test]
fn a_failure_says_what_is_missing() {
    let fixture = repository();
    let root = &fixture.root;
    let at = short(root, "v1");
    let top = root.display();
    let outline = |directory: &Path, rev: &str, file: &str| {
        message(&tsparse(directory, &["--outline", "--rev", rev, file]), 2)
    };
    assert_eq!(
        outline(root, "nosuch", "src/a.ts"),
        format!("input.revision: --rev nosuch names no commit of the repository {top}\n")
    );
    // An option of git is a name like any other.
    assert_eq!(
        outline(root, "--all", "src/a.ts"),
        format!("input.revision: --rev --all names no commit of the repository {top}\n")
    );
    let tree = outline(root, "v1^{tree}", "src/a.ts");
    assert!(
        tree.starts_with("input.revision: --rev v1^{tree} names no commit of the repository")
            && tree.contains("expected commit type"),
        "{tree}"
    );

    let outside = Fixture::new(&[("x.ts", NEW)]);
    assert_eq!(
        outline(&outside.root, "v1", "x.ts"),
        format!(
            "input.revision: --rev needs a git repository, and {} is in none\n",
            outside.root.display()
        )
    );
    let foreign = outside.path("x.ts").display().to_string();
    assert_eq!(
        outline(root, "v1", &foreign),
        format!("{at}:{foreign}: it is outside the repository {top}, whose files --rev reads\n")
    );
    let without_git = command(root, &["--outline", "--rev", "v1", "src/a.ts"])
        .env("PATH", &outside.root)
        .output()
        .unwrap();
    assert_eq!(
        message(&without_git, 2),
        "input.revision: --rev needs git, and none was found to run\n"
    );
    fs::write(outside.path(".git"), "gitdir: /gone\n").unwrap();
    assert_eq!(
        outline(&outside.root, "v1", "x.ts"),
        format!(
            "input.revision: git cannot say which commit --rev v1 is in {}: fatal: not a git repository: /gone\n",
            outside.root.display()
        )
    );

    let some = tsparse(
        root,
        &["--outline", "--rev", "v1", "src/none.ts", "src/gone.ts"],
    );
    let (rows, said) = written(&some, 2);
    assert_eq!(
        rows,
        format!("{at}:src/gone.ts:1:14 variable export const gone = 1\n")
    );
    assert!(said.starts_with(&format!("{at}:src/none.ts: no such file at this commit")));
    let label = tsparse(root, &["--outline", "--rev", "v1", "README.md"]);
    assert!(message(&label, 1).contains("navigation input needs"));

    // Nothing is read from the disk in place of a commit that is unknown, though
    // the line may be one of an answer, which refuses nothing itself.
    let line = "src/a.ts:1:1: no declaration is named or anchored at this position\n";
    let said = piped(root, &["--show", "--rev", "nosuch", "-"], line);
    assert!(message(&said, 2).starts_with("input.revision: --rev nosuch names no commit"));

    // An object that git cannot read is not absent.
    let object = git(root, &["rev-parse", "v1:src/gone.ts"]);
    let object = root.join(format!(
        ".git/objects/{}/{}",
        &object[..2],
        object[2..].trim()
    ));
    fs::remove_file(&object).unwrap();
    fs::write(&object, "no object").unwrap();
    let damaged = outline(root, "v1", "src/gone.ts");
    let expected =
        format!("{at}:src/gone.ts: git lists it at this commit, but cannot read it: error: ");
    assert!(damaged.starts_with(&expected), "{damaged}");
}

/// A path that the commit lacks says which file it may be: one with a name like
/// it, one that has moved, or how to ask git for its old name.
#[test]
fn an_absent_path_leads_to_the_file() {
    let fixture = repository();
    let root = &fixture.root;
    fs::create_dir_all(root.join("lib")).unwrap();
    git(root, &["mv", "src/deep/b.ts", "lib/b.ts"]);
    git(root, &["mv", "src/a.ts", "src/other.ts"]);
    git(root, &["commit", "-qm", "three"]);
    let at = short(root, "v1");
    let absent = |file: &str| message(&tsparse(root, &["--outline", "--rev", "v1", file]), 2);
    assert_eq!(
        absent("src/gnoe.ts"),
        format!("{at}:src/gnoe.ts: no such file at this commit; near it is src/gone.ts\n")
    );
    assert_eq!(
        absent("lib/b.ts"),
        format!("{at}:lib/b.ts: no such file at this commit; near it is src/deep/b.ts\n")
    );
    let renamed = absent("src/other.ts");
    let ask = format!("git log --follow --name-status --format=%h {at}.. -- src/other.ts");
    assert_eq!(
        renamed,
        format!(
            "{at}:src/other.ts: no such file at this commit; if it was renamed since, its old name is in {ask}\n"
        )
    );
    let ask: Vec<&str> = ask.split(' ').skip(1).collect();
    let log = git(root, &ask);
    assert!(log.contains("src/a.ts\tsrc/other.ts"), "{log}");
}

/// One process of git reads every file of a call.
#[test]
fn one_git_reads_all_files() {
    let fixture = repository();
    let tools = Fixture::new(&[]);
    let log = tools.path("log");
    let script = tools.path("git");
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|directory| directory.join("git"))
        .find(|path| path.is_file())
        .unwrap();
    fs::write(
        &script,
        format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            real.display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let files = ["src/a.ts", "src/gone.ts", "src/deep/b.ts", "src/a.ts:LIMIT"];
    for (operation, files) in [("--outline", &files[..3]), ("--show", &files[..])] {
        fs::write(&log, "").unwrap();
        let output = command(
            &fixture.root,
            &[&[operation, "--rev", "v1"], files].concat(),
        )
        .env("PATH", &tools.root)
        .output()
        .unwrap();
        written(&output, 0);
        let calls = fs::read_to_string(&log).unwrap();
        let reads = calls.lines().filter(|call| call.contains("cat-file"));
        assert_eq!(reads.count(), 1, "{calls}");
        assert!(calls.lines().count() <= 3, "{calls}");
    }
}
