//! `import(…)` and `import.defer(…)` are one kind of call (`IsImportCall`):
//! the loader follows both (`ForEachDynamicImportOrRequireCall`), the import
//! tracker searches through both, and both are the promise of what
//! `checkImportCallExpression` reads from their specifier. Expected types and
//! references are the pinned 7.0.2 language server's hovers and
//! `textDocument/references` at the same places.
mod support;
use support::Fixture;
use typescript_parser::analysis::{AnalysisError, SemanticFailureReason};
use typescript_parser::project::{ProjectRequest, ProjectResponse, ProjectSession};
use typescript_parser::references::{
    Location, ReferenceAnswer, ReferenceFilters, ReferenceOutcome, ReferenceQuery,
    ReferenceRequest, ReferenceResult,
};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

fn position(at: &str) -> (&str, SourcePosition) {
    let mut parts = at.rsplitn(3, ':');
    let mut number = || parts.next().unwrap().parse().unwrap();
    let (column, line) = (number(), number());
    (parts.next().unwrap(), SourcePosition { line, column })
}

/// The session that `--direct` opens for its one request.
fn open(fixture: &Fixture) -> ProjectSession {
    ProjectSession::new(&fixture.path("tsconfig.json")).unwrap()
}

fn type_of(
    fixture: &Fixture,
    session: &mut ProjectSession,
    at: &str,
) -> Result<TypeAnswer, AnalysisError> {
    let (file, position) = position(at);
    let query = TypeQuery::At {
        file: fixture.path(file),
        position,
    };
    let response = session.execute(ProjectRequest::Type(TypeRequest::new(query)))?;
    let ProjectResponse::Type(answer) = response else {
        panic!("{at}: {response:?}");
    };
    Ok(*answer)
}

fn assert_types(fixture: &Fixture, session: &mut ProjectSession, expected: &[(&str, &str)]) {
    for &(at, ty) in expected {
        let answer = type_of(fixture, session, at);
        let Ok(TypeAnswer::Selected(answer)) = answer else {
            panic!("{at}: {answer:?}");
        };
        assert_eq!(answer.outcome, TypeOutcome::Found, "{at}: {answer:?}");
        assert_eq!(answer.description.summary, ty, "{at}");
    }
}

/// The result of the search at `at`, with its occurrences' `FILE:LINE:COLUMN`
/// in file and source order.
fn search(
    fixture: &Fixture,
    session: &mut ProjectSession,
    at: &str,
    calls: bool,
) -> (ReferenceResult, Vec<String>) {
    let (file, position) = position(at);
    let response = session.execute(ProjectRequest::ReferenceSearch(ReferenceRequest {
        query: ReferenceQuery::At {
            file: fixture.path(file),
            position,
        },
        filters: ReferenceFilters {
            calls,
            ..ReferenceFilters::default()
        },
    }));
    let Ok(ProjectResponse::ReferenceSearch(answer)) = response else {
        panic!("{at}: {response:?}");
    };
    let ReferenceAnswer::Selected(result) = *answer else {
        panic!("{at}: {answer:?}");
    };
    let mut occurrences: Vec<_> = result
        .groups
        .iter()
        .flat_map(|group| &group.occurrences)
        .map(|occurrence| &occurrence.location)
        .map(|at| (at.file.clone(), at.start.line, at.start.column))
        .collect();
    occurrences.sort_unstable();
    let occurrences = occurrences
        .iter()
        .map(|(file, line, column)| format!("{file}:{line}:{column}"))
        .collect();
    (result, occurrences)
}

/// Every search from one of `expected` is complete and lists all of them, and
/// with `--calls` only `calls`.
fn assert_references(
    fixture: &Fixture,
    session: &mut ProjectSession,
    expected: &[&str],
    calls: &[&str],
) {
    for at in expected {
        for (filter, expected) in [(false, expected), (true, calls)] {
            let (result, occurrences) = search(fixture, session, at, filter);
            assert_eq!(occurrences, expected, "{at}, calls {filter}: {result:?}");
            assert_eq!(
                result.outcome,
                ReferenceOutcome::Complete,
                "{at}: {result:?}"
            );
        }
    }
}

fn config(options: &str, files: &str) -> String {
    format!(
        r#"{{"compilerOptions":{{"strict":true,"target":"esnext","types":[],{options}}},{files}}}"#
    )
}

const BUNDLER: &str = r#""module":"esnext","moduleResolution":"bundler""#;

/// The search for `run` in `other.ts` has nothing to do with the import, but
/// has to read the receiver of every `run`, so also the deferred import's.
#[test]
fn a_deferred_import_has_its_module_s_type_and_members() {
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(BUNDLER, r#""include":["*.ts"]"#)),
        ("a.ts", "export const api = { run() { return 1 } };\n"),
        (
            "u.ts",
            "export {};\nconst got = (await import.defer(\"./a\")).api.run();\n",
        ),
        (
            "other.ts",
            "const unrelated = { run() {} };\nunrelated.run();\n",
        ),
    ]);
    let mut session = open(&fixture);
    assert_types(&fixture, &mut session, &[("u.ts:2:7", "number")]);
    assert_references(
        &fixture,
        &mut session,
        &["a.ts:1:22", "u.ts:2:45"],
        &["u.ts:2:45"],
    );
    assert_references(
        &fixture,
        &mut session,
        &["other.ts:1:21", "other.ts:2:11"],
        &["other.ts:2:11"],
    );
    // The exported variable itself, which only an importer of its module can
    // use: the import tracker's question (`handleImportCall`).
    let (result, occurrences) = search(&fixture, &mut session, "u.ts:2:41", false);
    assert_eq!(occurrences, ["a.ts:1:14", "u.ts:2:41"], "{result:?}");
    assert_eq!(result.outcome, ReferenceOutcome::Complete, "{result:?}");
}

/// `tsc --listFilesOnly` lists `quoted.ts` and `template.ts` with `main.ts`,
/// the only root: `import.defer` alone brings them into the program.
#[test]
fn a_module_that_only_a_deferred_import_names_is_loaded() {
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(BUNDLER, r#""files":["main.ts"]"#)),
        (
            "main.ts",
            "\
declare const name: string;
const quoted = await import.defer(\"./quoted\");
const template = await import.defer(`./template`);
const unnamed = import.defer(name);
const near = quoted.near.run();
const far = template.far.run();
export {};
",
        ),
        (
            "quoted.ts",
            "export const near = { run() { return 1; } };\n",
        ),
        ("template.ts", "export const far = { run: () => \"\" };\n"),
    ]);
    let mut session = open(&fixture);
    assert_types(
        &fixture,
        &mut session,
        &[
            ("main.ts:4:7", "Promise<any>"),
            ("main.ts:5:7", "number"),
            ("main.ts:6:7", "string"),
        ],
    );
    for (at, expected) in [
        ("main.ts:5:26", ["main.ts:5:26", "quoted.ts:1:23"]),
        ("main.ts:6:26", ["main.ts:6:26", "template.ts:1:22"]),
    ] {
        let (result, occurrences) = search(&fixture, &mut session, at, false);
        assert_eq!(occurrences, expected, "{at}: {result:?}");
        assert_eq!(
            result.outcome,
            ReferenceOutcome::Complete,
            "{at}: {result:?}"
        );
    }
}

/// Only a string literal as it stands names a module
/// (`IsStringLiteralLike`); a parenthesized one is another expression.
#[test]
fn an_import_call_whose_specifier_is_no_literal_is_a_promise_of_any() {
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(BUNDLER, r#""include":["*.ts"]"#)),
        ("a.ts", "export const field = 1;\n"),
        (
            "u.ts",
            "\
declare const name: string;
const variable = import(name);
const joined = import(\"./a\" + \"\");
const substituted = import(`./${name}`);
const parenthesized = import((\"./a\"));
const literal = import(\"./a\").then(({ field }) => field);
export {};
",
        ),
    ]);
    let mut session = open(&fixture);
    assert_types(
        &fixture,
        &mut session,
        &[
            ("u.ts:2:7", "Promise<any>"),
            ("u.ts:3:7", "Promise<any>"),
            ("u.ts:4:7", "Promise<any>"),
            ("u.ts:5:7", "Promise<any>"),
            ("u.ts:6:7", "Promise<number>"),
        ],
    );
}

/// `getTypeWithSyntheticDefaultImportType`: the exported value's members are
/// the module's, and `default` is the value itself.
#[test]
fn an_imported_commonjs_module_has_its_members_and_a_default() {
    let fixture = Fixture::new(&[
        ("tsconfig.json", &config(BUNDLER, r#""include":["*.ts"]"#)),
        (
            "c.d.ts",
            "declare const api: { field: string };\nexport = api;\n",
        ),
        (
            "u.ts",
            "\
const m = await import(\"./c\");
const direct = m.field;
const wrapped = m.default.field;
export {};
",
        ),
    ]);
    let mut session = open(&fixture);
    assert_types(
        &fixture,
        &mut session,
        &[
            (
                "u.ts:1:7",
                "{ field: string; default: { field: string; }; }",
            ),
            ("u.ts:2:7", "string"),
            ("u.ts:3:7", "string"),
        ],
    );
    assert_references(
        &fixture,
        &mut session,
        &["c.d.ts:1:22", "u.ts:2:18", "u.ts:3:27"],
        &[],
    );
}

/// `getTypeWithSyntheticDefaultOnly`: an ES module of Node has nothing of a
/// JSON module but its `default`.
#[test]
fn a_json_module_imported_under_nodenext_has_only_a_default() {
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            &config(
                r#""module":"nodenext","resolveJsonModule":true"#,
                r#""files":["u.mts"]"#,
            ),
        ),
        ("data.json", "{ \"field\": 55 }\n"),
        (
            "u.mts",
            "\
const promised = import(\"./data.json\", { with: { type: \"json\" } });
const data = await promised;
const read = data.default.field;
export {};
",
        ),
    ]);
    let mut session = open(&fixture);
    assert_types(
        &fixture,
        &mut session,
        &[
            ("u.mts:1:7", "Promise<{ default: { field: number; }; }>"),
            ("u.mts:3:7", "number"),
        ],
    );
    let (result, occurrences) = search(&fixture, &mut session, "u.mts:3:27", false);
    assert_eq!(occurrences, ["data.json:1:4", "u.mts:3:27"], "{result:?}");
    assert_eq!(result.outcome, ReferenceOutcome::Complete, "{result:?}");
}

/// TypeScript reports TS2307 at the specifier and goes on with `any`. This
/// tool refuses the type there, whether the file is checked or not. A member
/// search answers with the candidate that the import hides as a gap.
#[test]
fn an_import_call_of_a_missing_module_is_a_located_failure() {
    for (callee, checked) in [
        ("import", true),
        ("import", false),
        ("import.defer", true),
        ("import.defer", false),
    ] {
        let case = format!("{callee}, checked {checked}");
        let directive = if checked { "" } else { "// @ts-nocheck\n" };
        let fixture = Fixture::new(&[
            ("tsconfig.json", &config(BUNDLER, r#""include":["*.ts"]"#)),
            (
                "a.ts",
                "export const api = { run() { return 1; } };\napi.run();\n",
            ),
            (
                "u.ts",
                &format!(
                    "{directive}const loaded = await {callee}(\"./missing\");\nloaded.api.run();\nexport {{}};\n"
                ),
            ),
        ]);
        let mut session = open(&fixture);
        let line = if checked { 1 } else { 2 };
        let specifier = SourcePosition {
            line,
            column: "const loaded = await (".len() + callee.len() + 1,
        };
        let failure = type_of(&fixture, &mut session, &format!("u.ts:{line}:7")).unwrap_err();
        let AnalysisError::Semantic(error) = &failure else {
            panic!("{case}: {failure:?}");
        };
        let (message, path, at) = (&error.message, &error.path, error.position);
        assert_eq!(
            error.reason,
            SemanticFailureReason::UnresolvedSymbol.into(),
            "{case}"
        );
        assert_eq!(message, "cannot resolve \"./missing\"", "{case}");
        assert_eq!(path.as_ref(), Some(&fixture.path("u.ts")), "{case}");
        assert_eq!(at, Some(specifier), "{case}");

        let (result, occurrences) = search(&fixture, &mut session, "a.ts:1:22", false);
        assert_eq!(occurrences, ["a.ts:1:22", "a.ts:2:5"], "{case}: {result:?}");
        assert_eq!(result.outcome, ReferenceOutcome::Partial, "{case}");
        // The missing import, where the file is checked, and the `run` of its
        // module, because of that import.
        let at = |location: &Location| {
            assert_eq!(location.file, "u.ts", "{case}: {result:?}");
            location.start
        };
        let mut gaps = result.coverage.gaps.iter();
        if checked {
            let import = gaps.next().expect("the missing import");
            assert_eq!(at(&import.location), specifier, "{case}");
        }
        let hidden = gaps.next().expect("the hidden candidate");
        assert_eq!(
            at(&hidden.location),
            SourcePosition {
                line: line + 1,
                column: 12
            },
            "{case}"
        );
        let causes: Vec<_> = hidden
            .causes
            .iter()
            .map(|cause| cause.location.as_ref().map(at))
            .collect();
        assert_eq!(causes, [Some(specifier)], "{case}: {result:?}");
        assert_eq!(gaps.next(), None, "{case}: {result:?}");
    }
}
