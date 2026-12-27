//! The gaps of an answer in text (`docs/agent-reading-design.md`, "Misses and
//! gaps"): one line for each cause, in every operation that prints gaps. Every
//! answer is asked through the project's service and loaded directly, which
//! must agree byte for byte.
//!
//! What a missing module's importers share is the file or package that
//! TypeScript looks for, as `tsc --traceResolution` lists it.
#![cfg(unix)]
mod support;

use serde_json::{Value, json};
use std::process::Output;
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{
  "compilerOptions": {
    "strict": true, "noLib": true, "types": [], "module": "esnext",
    "moduleResolution": "bundler", "skipLibCheck": true,
    "paths": { "@/*": ["./src/*"], "exact": ["./src/lib/draft.ts"] }
  },
  "include": ["src", "scripts"]
}"#;

const TARGET: &str = "export function target() {}\n";

/// A project that declares `target` and has `files` beside it.
fn project(files: &[(&str, &str)]) -> Service {
    let mut all = vec![("tsconfig.json", CONFIG), ("src/target.ts", TARGET)];
    all.extend_from_slice(files);
    Service::of(Fixture::new(&all))
}

fn text(output: &Output) -> (String, String) {
    (
        String::from_utf8(output.stdout.clone()).unwrap(),
        String::from_utf8(output.stderr.clone()).unwrap(),
    )
}

/// The gap lines of `args`, whose answer is partial, and its notices.
fn gaps(service: &Service, args: &[&str]) -> (Vec<String>, String) {
    let output = service.both(args);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let (stdout, stderr) = text(&output);
    let lines = stdout.lines().filter(|line| line.starts_with("gap: "));
    (lines.map(str::to_owned).collect(), stderr)
}

/// Those of a search for `target`. What a line leaves out is a notice, which
/// has the command that shows it.
fn target_gaps(service: &Service) -> Vec<String> {
    let (lines, notice) = gaps(service, &["--references", "target"]);
    let cut = lines.iter().any(|line| line.ends_with(", …)"));
    let shown = match (cut, &lines[..]) {
        (false, _) => "",
        (true, [_]) => {
            "tsconfig.json: 1 gap line, the first 3 places shown; see all with: tsparse --references target --project tsconfig.json --limit all\n"
        }
        (true, _) => panic!("one line is cut: {lines:?}"),
    };
    assert_eq!(notice, shown);
    lines
}

/// The document of the same answer, whose gaps are all there.
fn document(service: &Service, args: &[&str]) -> Value {
    let output = service.both(&[args, &["--json"]].concat());
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(text(&output).1, "");
    serde_json::from_slice(&output.stdout).unwrap()
}

/// One file that is missing, whatever its importers call it: relative from
/// two directories, with the extension of its output or its source, by an
/// alias with a pattern and without, and by a package's own `imports`.
#[test]
fn a_missing_module_is_one_gap_however_it_is_named() {
    let service = project(&[
        (
            "package.json",
            r##"{"name":"own","imports":{"#lib/*":"./src/lib/*.ts"}}"##,
        ),
        ("scripts/a.ts", "import { x } from \"../src/lib/draft\";\n"),
        ("src/a.ts", "import { x } from \"./lib/draft.js\";\n"),
        ("src/b.ts", "import { x } from \"@/lib/draft\";\n"),
        ("src/c.ts", "import { x } from \"exact\";\n"),
        ("src/d.ts", "import { x } from \"#lib/draft\";\n"),
        ("src/lib/e.ts", "import { x } from \"./draft\";\n"),
    ]);
    assert_eq!(
        target_gaps(&service),
        [
            "gap: cannot resolve \"src/lib/draft\" (6 imports: scripts/a.ts:1:19, src/a.ts:1:19, src/b.ts:1:19, …)"
        ]
    );
    let document = document(&service, &["--references", "target"]);
    let gaps = document["coverage"]["gaps"].as_array().unwrap();
    assert_eq!(gaps.len(), 6);
    for gap in gaps {
        assert_eq!(gap["reason"], "unresolved_symbol");
        assert_eq!(gap["module"], json!({"path": "src/lib/draft"}));
        assert!(
            gap["message"]
                .as_str()
                .unwrap()
                .starts_with("cannot resolve module on path "),
            "{gap}"
        );
    }
    let (all, notice) = self::gaps(&service, &["--references", "target", "--limit", "all"]);
    assert_eq!(notice, "");
    assert_eq!(
        all,
        [
            "gap: cannot resolve \"src/lib/draft\" (6 imports: scripts/a.ts:1:19, src/a.ts:1:19, src/b.ts:1:19, src/c.ts:1:19, src/d.ts:1:19, src/lib/e.ts:1:19)"
        ]
    );
}

/// One spelling that names two files is two gaps, and a file at the root is
/// not a package of its name.
#[test]
fn one_specifier_can_name_two_modules() {
    let service = project(&[
        ("src/one/a.ts", "import { x } from \"./x\";\n"),
        ("src/two/a.ts", "import { x } from \"./x\";\n"),
        ("src/a.ts", "import { x } from \"../root\";\n"),
        ("src/b.ts", "import { x } from \"root\";\n"),
    ]);
    assert_eq!(
        target_gaps(&service),
        [
            "gap: cannot resolve \"./root\" (src/a.ts:1:19)",
            "gap: cannot resolve \"src/one/x\" (src/one/a.ts:1:19)",
            "gap: cannot resolve \"src/two/x\" (src/two/a.ts:1:19)",
            "gap: cannot resolve package \"root\" (src/b.ts:1:19)",
        ]
    );
}

/// A package and a file may have one name, and are two causes all the same,
/// from wherever the search is asked.
#[test]
fn a_package_and_a_file_of_one_name_are_two_gaps() {
    let config = CONFIG.replace(r#""include": ["src", "scripts"]"#, r#""include": ["*.ts"]"#);
    let service = Service::of(Fixture::new(&[
        ("tsconfig.json", &config),
        ("target.ts", TARGET),
        ("node_modules/pkg/index.d.ts", "export const here: 1;\n"),
        (
            "a.ts",
            "import { x } from \"pkg/sub\";\nimport { y } from \"./pkg/sub\";\n",
        ),
        (
            "b.ts",
            "import { x } from \"./node_fs\";\nimport { y } from \"node_fs\";\n",
        ),
    ]));
    assert_eq!(
        target_gaps(&service),
        [
            "gap: cannot resolve \"./node_fs\" (b.ts:1:19)",
            "gap: cannot resolve \"pkg/sub\" (a.ts:2:19)",
            "gap: cannot resolve package \"node_fs\" (b.ts:2:19)",
            "gap: cannot resolve package \"pkg/sub\" (a.ts:1:19)",
        ]
    );
    let document = document(&service, &["--references", "target"]);
    let modules: Vec<&Value> = document["coverage"]["gaps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|gap| &gap["module"])
        .collect();
    assert_eq!(
        modules,
        [
            &json!({"package": "pkg/sub"}),
            &json!({"path": "pkg/sub"}),
            &json!({"path": "node_fs"}),
            &json!({"package": "node_fs"}),
        ]
    );
}

/// A package that is not installed is missing for every import of it, and one
/// that is lacks only what an import asks it for.
#[test]
fn a_missing_package_is_one_gap() {
    let service = project(&[
        (
            "src/a.ts",
            "import { x } from \"absent\";\nimport { y } from \"absent/sub\";\n",
        ),
        (
            "src/b.ts",
            "import { x } from \"@scope/absent/a/b\";\nimport { y } from \"@scope/absent\";\n",
        ),
        ("node_modules/present/index.d.ts", "export const here: 1;\n"),
        (
            "src/c.ts",
            "import { x } from \"present/one\";\nimport { y } from \"present/two\";\nimport { here } from \"present\";\n",
        ),
        ("src/d.ts", "import { x } from \"node:fs\";\n"),
    ]);
    assert_eq!(
        target_gaps(&service),
        [
            "gap: cannot resolve package \"@scope/absent\" (2 imports: src/b.ts:1:19, src/b.ts:2:19)",
            "gap: cannot resolve package \"absent\" (2 imports: src/a.ts:1:19, src/a.ts:2:19)",
            "gap: cannot resolve package \"node:fs\" (src/d.ts:1:19)",
            "gap: cannot resolve package \"present/one\" (src/c.ts:1:19)",
            "gap: cannot resolve package \"present/two\" (src/c.ts:2:19)",
        ]
    );
    let document = document(&service, &["--references", "target"]);
    let gaps = document["coverage"]["gaps"].as_array().unwrap();
    assert_eq!(gaps.len(), 7);
    assert_eq!(gaps[0]["module"], json!({"package": "absent"}));
}

/// Under `baseUrl`, a name whose first directory is there is a file's, as
/// TypeScript looks for it there first, and another is a package's.
#[test]
fn a_name_under_the_base_url_is_a_path() {
    let config = |options: &str| {
        format!(
            r#"{{"compilerOptions":{{"strict":true,"noLib":true,"types":[],"module":"esnext","moduleResolution":"bundler","target":"es2022","esModuleInterop":true,{options}}},"include":["src"]}}"#
        )
    };
    for options in [r#""baseUrl":".""#, r#""paths":{"*":["./*"]}"#] {
        let files = [
            ("tsconfig.json", &*config(options)),
            ("src/target.ts", TARGET),
            ("src/a.ts", "import { x } from \"src/lib/draft\";\n"),
            (
                "src/b.ts",
                "import { x } from \"./lib/draft\";\nimport { y } from \"absent/sub\";\n",
            ),
        ];
        // The compiler that has `baseUrl`.
        let service = Service::of(Fixture::with_dialect(
            support::Dialect::TypeScript56,
            &files,
        ));
        assert_eq!(
            target_gaps(&service),
            [
                "gap: cannot resolve \"src/lib/draft\" (2 imports: src/a.ts:1:19, src/b.ts:1:19)",
                "gap: cannot resolve package \"absent\" (src/b.ts:2:19)",
            ],
            "{options}"
        );
    }
}

/// A name with spaces, quotes or a parenthesis is quoted as JSON quotes it.
#[test]
fn a_missing_module_may_have_any_name() {
    let service = project(&[(
        "src/a.ts",
        "import { x } from \"./my file\";\nimport { y } from './say \"hi\" (3)';\nimport { z } from \"./a\\nb\";\n",
    )]);
    assert_eq!(
        target_gaps(&service),
        [
            r#"gap: cannot resolve "src/a\nb" (src/a.ts:3:19)"#,
            r#"gap: cannot resolve "src/my file" (src/a.ts:1:19)"#,
            r#"gap: cannot resolve "src/say \"hi\" (3)" (src/a.ts:2:19)"#,
        ]
    );
}

/// `count` files that import a missing module each, the first `twice` of
/// which a second file imports too.
fn missing(count: usize, twice: usize) -> Service {
    let importer = |from: usize, to: usize| -> String {
        (from..to)
            .map(|index| format!("import {{ x as x{index} }} from \"./m{index:02}\";\n"))
            .collect()
    };
    project(&[
        ("src/a.ts", &importer(0, count)),
        ("src/b.ts", &importer(0, twice)),
    ])
}

/// At most ten lines, those of most places first, unless `--limit` says
/// otherwise; the notice of a cut has the command that shows every one.
#[test]
fn ten_lines_are_shown_and_a_cut_is_a_notice() {
    let ten = target_gaps(&missing(10, 1));
    assert_eq!(ten.len(), 10);

    let service = missing(11, 0);
    let (lines, notice) = gaps(&service, &["--references", "target"]);
    assert_eq!(lines.len(), 10);
    assert_eq!(
        notice,
        "tsconfig.json: 11 gap lines, the first 10 shown; see all with: tsparse --references target --project tsconfig.json --limit all\n"
    );
    let (all, notice) = gaps(&service, &["--references", "target", "--limit", "all"]);
    assert_eq!((all.len(), notice.as_str()), (11, ""));
    assert_eq!(all[..10], lines);

    // The limit is that of the places of a line too.
    let service = missing(4, 1);
    let (lines, notice) = gaps(&service, &["--references", "target", "--limit", "1"]);
    assert_eq!(
        lines,
        ["gap: cannot resolve \"src/m00\" (2 imports: src/a.ts:1:25, …)"]
    );
    assert_eq!(
        notice,
        "tsconfig.json: 4 gap lines, the first 1 and 1 place of each shown; see all with: tsparse --references target --limit all --project tsconfig.json\n"
    );
    let document = document(&service, &["--references", "target", "--limit", "1"]);
    assert_eq!(document["coverage"]["gaps"].as_array().unwrap().len(), 5);
}

/// A cut of lines and one of places are one notice, whichever there are, and
/// its command shows every line and every place.
#[test]
fn one_notice_has_the_command_that_shows_what_was_cut() {
    let shows = |service: &Service, wanted: &str, lines: usize| {
        let (cut, notice) = gaps(service, &["--references", "target"]);
        let command = "tsparse --references target --project tsconfig.json --limit all";
        assert_eq!(
            notice,
            format!("tsconfig.json: {wanted} shown; see all with: {command}\n")
        );
        let args: Vec<&str> = command.split(' ').skip(1).collect();
        let (all, notice) = gaps(service, &args);
        assert_eq!((all.len(), notice.as_str()), (lines, ""));
        assert!(!all.iter().any(|line| line.contains('…')), "{all:?}");
        cut
    };
    let importers = |files: usize, modules: usize| {
        let names: Vec<String> = (0..files).map(|file| format!("src/i{file}.ts")).collect();
        let source: String = (0..modules)
            .map(|module| format!("import {{ x as x{module} }} from \"./m{module:02}\";\n"))
            .collect();
        let files: Vec<(&str, &str)> = names.iter().map(|name| (&**name, &*source)).collect();
        project(&files)
    };
    assert_eq!(
        shows(&importers(4, 1), "1 gap line, the first 3 places", 1),
        [
            "gap: cannot resolve \"src/m00\" (4 imports: src/i0.ts:1:25, src/i1.ts:1:25, src/i2.ts:1:25, …)"
        ]
    );
    let two = shows(
        &importers(4, 2),
        "2 gap lines, the first 3 places of each",
        2,
    );
    assert_eq!(two.len(), 2);
    let both = shows(
        &importers(4, 11),
        "11 gap lines, the first 10 and 3 places of each",
        11,
    );
    assert_eq!(both.len(), 10);
    // The places of a line that is cut are part of that cut.
    let lines = shows(&missing(11, 0), "11 gap lines, the first 10", 11);
    assert_eq!(lines.len(), 10);
    let (_, notice) = gaps(&importers(3, 1), &["--references", "target"]);
    assert_eq!(notice, "");
    // Several selections say it each, and a file keeps every line.
    let service = importers(4, 1);
    let (_, notice) = gaps(&service, &["--references", "target", "src/target.ts:1"]);
    assert_eq!(
        notice,
        "\
target: 1 gap line, the first 3 places shown; see all with: tsparse --references target --project tsconfig.json --limit all
src/target.ts:1: 1 gap line, the first 3 places shown; see all with: tsparse --references src/target.ts:1 --project tsconfig.json --limit all
"
    );
}

/// Three places are named, and a fourth is counted.
#[test]
fn a_line_names_three_places() {
    for (importers, places) in [
        (1, "(src/i0.ts:1:19)"),
        (2, "(2 imports: src/i0.ts:1:19, src/i1.ts:1:19)"),
        (
            3,
            "(3 imports: src/i0.ts:1:19, src/i1.ts:1:19, src/i2.ts:1:19)",
        ),
        (
            4,
            "(4 imports: src/i0.ts:1:19, src/i1.ts:1:19, src/i2.ts:1:19, …)",
        ),
    ] {
        let names: Vec<String> = (0..importers)
            .map(|index| format!("src/i{index}.ts"))
            .collect();
        let files: Vec<(&str, &str)> = names
            .iter()
            .map(|name| (name.as_str(), "import { x } from \"absent\";\n"))
            .collect();
        assert_eq!(
            target_gaps(&project(&files)),
            [format!("gap: cannot resolve package \"absent\" {places}")]
        );
    }
}

/// No gap, no line: a search that reaches no missing module is complete.
#[test]
fn a_complete_answer_has_no_gap_line() {
    let service = project(&[(
        "src/a.ts",
        "import { target } from \"./target\";\ntarget();\n",
    )]);
    let output = service.both(&["--references", "target"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(!text(&output).0.contains("gap"), "{output:?}");
}

/// A module gives a property of its `export =` a name by an import or an export,
/// and nothing follows that name. So each is a gap of the property, and those of
/// another property or of another module are none.
#[test]
fn a_name_for_a_property_of_a_module_is_a_gap_of_the_property() {
    let service = project(&[
        (
            "src/a.ts",
            "const api = { live() {}, rest: 1 };\nexport = api;\n",
        ),
        ("src/z.ts", "const other = { live: 2 };\nexport = other;\n"),
        (
            "src/b.ts",
            "import { live, rest } from \"./a\";\nlive();\nrest;\n",
        ),
        ("src/c.ts", "export { live as other } from \"./a\";\n"),
        ("src/d.ts", "import { live } from \"./z\";\nlive;\n"),
    ]);
    let line = |places: &str| {
        format!(
            "gap: unsupported_semantic_form: a module exports this property by `export =`, and the name it gives here is not followed {places}"
        )
    };
    for (selector, places) in [
        (
            "src/a.ts:api.live",
            "(2 places: src/b.ts:1:10, src/c.ts:1:10)",
        ),
        ("src/a.ts:api.rest", "(src/b.ts:1:16)"),
        ("src/z.ts:other.live", "(src/d.ts:1:10)"),
    ] {
        assert_eq!(
            gaps(&service, &["--references", selector]).0,
            [line(places)],
            "{selector}"
        );
    }
}

const VALUE: &str = "\
export interface Box { value: string }
declare const box: Box;
box.value;
declare const some: unknown;
some.value;
some.value;
";

/// Places that a member search could not judge are one line where they have
/// one reason and message, below the missing modules, and a cause that says
/// the same as its gap is not said again.
#[test]
fn unjudged_places_of_one_cause_are_one_gap() {
    let service = project(&[
        ("src/value.ts", VALUE),
        ("src/a.ts", "import { x } from \"absent\";\n"),
    ]);
    let args = ["--references", "Box.value"];
    let output = service.both(&args);
    assert_eq!(output.status.code(), Some(1));
    let message = "error_type: native non-null checking consumes unknown-type error recovery";
    assert_eq!(
        text(&output),
        (
            format!(
                "\
tsconfig.json: `Box.value` 1 group, 2 occurrences in 1 file; coverage member, partial
gap: cannot resolve package \"absent\" (src/a.ts:1:19)
gap: {message} (2 places: src/value.ts:5:6, src/value.ts:6:6)
group 1: value, declared at src/value.ts:1:24
src/value.ts:1:24 declaration value
src/value.ts:3:5 use value
"
            ),
            String::new()
        )
    );
    // Its document keeps each, with its cause.
    let document = document(&service, &args);
    let gaps = document["coverage"]["gaps"].as_array().unwrap();
    assert_eq!(gaps.len(), 3);
    assert_eq!(gaps[1]["causes"][0]["message"], gaps[1]["message"]);
    assert_eq!(gaps[1].get("module"), None);
}

/// Every operation that prints gaps prints the same lines, and its document
/// keeps every gap.
#[test]
fn every_operation_prints_the_same_gap_lines() {
    let service = project(&[
        (
            "src/a.ts",
            "import { x } from \"./draft\";\nimport { target } from \"./target\";\nexport function entry() { target(); }\n",
        ),
        ("scripts/a.ts", "import { x } from \"@/draft\";\n"),
    ]);
    let line = "gap: cannot resolve \"src/draft\" (2 imports: scripts/a.ts:1:19, src/a.ts:1:19)";
    let paths = ["--call-paths", "entry", "--to", "target"];
    for args in [&["--references", "target"][..], &paths] {
        let (lines, notice) = gaps(&service, args);
        assert_eq!(
            (&lines[..], notice.as_str()),
            (&[line.to_owned()][..], ""),
            "{args:?}"
        );
        let gaps = document(&service, args)["coverage"]["gaps"].clone();
        assert_eq!(gaps.as_array().unwrap().len(), 2, "{args:?}");
        assert_eq!(gaps[0]["module"], json!({"path": "src/draft"}), "{args:?}");
    }

    let service = Service::of(Fixture::copy_from_repository(
        "fixtures/types/constructs-gaps",
    ));
    let args = ["--constructs", "--name", "View"];
    let (lines, notice) = gaps(&service, &args);
    assert_eq!((lines.len(), notice.as_str()), (3, ""));
    let (lines, notice) = gaps(&service, &[&args[..], &["--limit", "2"]].concat());
    assert_eq!(lines.len(), 2);
    assert_eq!(
        notice,
        "tsconfig.json: 3 gap lines, the first 2 shown; see all with: tsparse --constructs --name View --limit all --project tsconfig.json\n"
    );
    let document = document(&service, &[&args[..], &["--limit", "2"]].concat());
    assert_eq!(document["coverage"]["gaps"].as_array().unwrap().len(), 3);
    assert_eq!(document["display"].get("gaps"), None);
}

/// The service keeps resolutions between changes: a module stays one gap when
/// another importer appears, and is none once its file is there.
#[test]
fn a_changed_project_names_the_module_as_a_new_load_does() {
    let service = project(&[("src/a.ts", "import { x } from \"./draft\";\n")]);
    assert_eq!(
        target_gaps(&service),
        ["gap: cannot resolve \"src/draft\" (src/a.ts:1:19)"]
    );
    std::fs::write(
        service.fixture.path("src/b.ts"),
        "import { x } from \"@/draft\";\n",
    )
    .unwrap();
    assert_eq!(
        target_gaps(&service),
        ["gap: cannot resolve \"src/draft\" (2 imports: src/a.ts:1:19, src/b.ts:1:19)"]
    );
    std::fs::write(
        service.fixture.path("src/draft.ts"),
        "export const x = 1;\n",
    )
    .unwrap();
    let output = service.both(&["--references", "target"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}
