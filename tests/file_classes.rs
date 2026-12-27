//! `--outline --no-tests` (`docs/agent-reading-design.md`, "4. Who uses
//! these"): which files of a directory or of a search are left out, how many
//! stderr says they are, and that a file which is named itself is an answer.
//! `src/file_class.rs` owns the classes, and `tests/reference_filters.rs`
//! what they do in `--references`.
mod support;

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use support::Fixture;

const ONE: &str = "export const one = 1;\n";
const FILES: &[(&str, &str)] = &[
    ("tsconfig.json", r#"{"compilerOptions":{"noLib":true}}"#),
    ("src/a.ts", ONE),
    ("src/a.test.ts", ONE),
    ("src/Button.stories.tsx", ONE),
    ("src/stories/x.ts", ONE),
    ("src/scripts/build.ts", ONE),
    ("tests/b.ts", ONE),
    (".storybook/main.ts", ONE),
];

fn run(directory: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(args)
        .current_dir(directory)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that refuses its input may leave it unread.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

/// The files whose rows a command prints that exits with `code`, and what it
/// says on stderr.
fn files(output: &Output, code: i32) -> (Vec<String>, String) {
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    let rows = String::from_utf8(output.stdout.clone()).unwrap();
    let mut files: Vec<String> = rows
        .lines()
        .map(|row| row.split(':').next().unwrap().to_owned())
        .collect();
    files.dedup();
    (files, String::from_utf8(output.stderr.clone()).unwrap())
}

/// The modes that read a file: by itself, and as the project captured it.
const MODES: &[&[&str]] = &[&[], &["--project", "tsconfig.json", "--direct"]];

const KEPT: [&str; 3] = ["src/a.ts", "src/scripts/build.ts", "src/stories/x.ts"];

#[test]
fn an_outline_of_a_directory_leaves_out_tests_and_stories() {
    let fixture = Fixture::new(FILES);
    for mode in MODES {
        let outline = |args: &[&str]| {
            let args = [&["--outline", "--no-tests"], *mode, args].concat();
            run(&fixture.root, &args, "")
        };
        for args in [&["src"][..], &["src", "--all"], &["src", "--jsonl"]] {
            let output = outline(args);
            assert_eq!(output.status.code(), Some(0), "{output:?}");
            let rows = String::from_utf8(output.stdout).unwrap();
            assert_eq!(rows.lines().count(), 3, "{rows}");
            for (row, file) in rows.lines().zip(KEPT) {
                assert!(row.contains(file), "{row}");
            }
            assert_eq!(
                String::from_utf8(output.stderr).unwrap(),
                "src: --no-tests left out 2 of 5 files (tests and stories)\n"
            );
        }
        // A file that is named itself is an answer, also beside a directory.
        assert_eq!(
            files(&outline(&["src/a.test.ts", "src"]), 0),
            (
                [&["src/a.test.ts"], &KEPT[..]]
                    .concat()
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
                "src: --no-tests left out 2 of 5 files (tests and stories)\n".into()
            )
        );
        let named = outline(&["src/a.test.ts"]);
        assert_eq!(
            named.stdout, b"1:14 variable export const one = 1\n",
            "{named:?}"
        );
        assert!(named.stderr.is_empty(), "{named:?}");
        // Of a directory without another file nothing is left, and one
        // without such a file says nothing.
        assert_eq!(
            files(&outline(&["tests"]), 1),
            (
                Vec::new(),
                "tests: --no-tests left out its one file (tests and stories)\n".into()
            )
        );
        assert_eq!(
            files(&outline(&["src/scripts"]), 0),
            (vec!["src/scripts/build.ts".into()], String::new())
        );
    }
    // The flag alone asks for it.
    let (all, said) = files(&run(&fixture.root, &["--outline", "src"], ""), 0);
    assert_eq!((all.len(), said), (5, String::new()));
}

#[test]
fn an_outline_of_a_search_leaves_them_out_too() {
    let fixture = Fixture::new(FILES);
    let found = "src/a.ts\nsrc/a.test.ts\ntests/b.ts:1:export const one = 1;\nsrc/a.ts:1:one\n.storybook/main.ts\nREADME.md\n";
    for mode in MODES {
        let outline = |input: &str| {
            let args = [&["--outline", "--no-tests", "-"], *mode].concat();
            run(&fixture.root, &args, input)
        };
        let (rows, said) = files(&outline(found), 0);
        assert_eq!(rows, ["src/a.ts"]);
        assert_eq!(
            said,
            "-: 1 of 6 lines names nothing in a TypeScript or JavaScript file and was skipped\n\
             -: --no-tests left out 3 of 4 files (tests and stories)\n"
        );
        assert_eq!(
            files(&outline("tests/b.ts\nsrc/a.test.ts\n"), 1),
            (
                Vec::new(),
                "-: --no-tests left out all 2 files (tests and stories)\n".into()
            )
        );
    }
}

/// Without a project a path counts from the working directory, whatever
/// directory that is in, and a path outside it from where the two part. In a
/// project it counts from the configuration.
#[test]
fn a_path_counts_from_the_project_or_the_working_directory() {
    let fixture = Fixture::new(&[
        ("tests/app/src/a.ts", ONE),
        ("tests/app/src/a.test.ts", ONE),
        (
            "tests/app/tsconfig.json",
            r#"{"compilerOptions":{"noLib":true}}"#,
        ),
        ("tests/lib/b.ts", ONE),
        ("lib/tests/c.ts", ONE),
        ("lib/d.ts", ONE),
    ]);
    let outline = |from: &str, args: &[&str]| {
        let args = [&["--outline", "--no-tests"], args].concat();
        let (mut rows, said) = files(&run(&fixture.path(from), &args, ""), 0);
        let root = format!("{}/", fixture.root.display());
        for row in &mut rows {
            *row = row.replace(&root, "");
        }
        (rows, said)
    };
    let one = "src: --no-tests left out 1 of 2 files (tests and stories)\n";
    assert_eq!(
        outline("tests/app", &["src"]),
        (vec!["src/a.ts".into()], one.into())
    );
    assert_eq!(
        outline(
            "lib",
            &[
                "../tests/app/src",
                "--project",
                "../tests/app/tsconfig.json",
                "--direct"
            ]
        ),
        (
            vec!["tests/app/src/a.ts".into()],
            format!("../tests/app/{one}")
        )
    );
    assert_eq!(
        outline("tests/app", &["../lib"]),
        (vec!["tests/app/../lib/b.ts".into()], String::new())
    );
    assert_eq!(
        outline("tests/app", &["../../lib"]),
        (
            vec!["tests/app/../../lib/d.ts".into()],
            "../../lib: --no-tests left out 1 of 2 files (tests and stories)\n".into()
        )
    );
}
