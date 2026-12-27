//! Cross-file answers while an import is missing. Every CLI result is
//! compared byte for byte between a private service and a fresh direct load.
mod support;

use serde_json::{Value, json};
use support::Fixture;
use support::service::Service;

const CONFIG: &str = r#"{
    "compilerOptions": {
        "module": "esnext", "target": "es2022", "moduleResolution": "bundler",
        "types": [], "esModuleInterop": true, "strict": true, "skipLibCheck": true
    },
    "include": ["*.ts"]
}"#;
const LIB: &str = "export function stable(x: number) { return x + 1 }\n";
const MAIN: &str = "import {stable as inc} from './lib'\nexport const n = inc(2)\n";

fn example(extra: &[(&str, &str)]) -> Service {
    let mut files = vec![
        ("tsconfig.json", CONFIG),
        ("lib.ts", LIB),
        ("main.ts", MAIN),
    ];
    files.extend_from_slice(extra);
    Service::of(Fixture::new(&files))
}

fn document(service: &Service, args: &[&str], exit: i32) -> Value {
    let output = service.both(&[args, &["--json"]].concat());
    assert_eq!(output.status.code(), Some(exit), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn broken_test_does_not_block_production_navigation() {
    let service = example(&[(
        "extra.test.ts",
        "import {ok} from './draft'\nexport const extra = ok\n",
    )]);
    let definition = document(&service, &["--definition", "--at", "main.ts:1:9"], 0);
    assert_eq!(definition["outcome"], "complete");
    let decl = &definition["groups"][0]["declarations"][0];
    assert_eq!(decl["name"], "stable");
    assert_eq!(decl["location"]["file"], "lib.ts");
    let all = document(
        &service,
        &["--references", "--name", "stable", "--no-tests"],
        0,
    );
    assert_eq!(all["outcome"], "complete");
    assert_eq!(all["groups"][0]["occurrences"].as_array().unwrap().len(), 4);
    let unfiltered = document(
        &service,
        &["--references", "--name", "stable", "--limit", "1"],
        1,
    );
    assert_eq!(unfiltered["outcome"], "partial");
    assert_eq!(
        unfiltered["display"]["occurrences"],
        json!({"returned": 1, "total": 4})
    );
    assert_eq!(
        unfiltered["coverage"]["gaps"][0]["location"]["file"],
        "extra.test.ts"
    );
    let hits = document(
        &service,
        &["--references", "--name", "stable", "--calls", "--no-tests"],
        0,
    );
    assert_eq!(hits["coverage"]["status"], "complete");
    let calls = hits["groups"][0]["occurrences"].as_array().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["name"], "inc");
    assert_eq!(calls[0]["location"]["file"], "main.ts");
}

#[test]
fn unresolved_barrel_cannot_certify_zero_callers_and_recovers_on_creation() {
    let service = example(&[
        ("barrel.ts", "export * from './draft'\n"),
        ("consumer.ts", "import {run} from './barrel'\nrun(3)\n"),
    ]);
    let query = [
        "--references",
        "--name",
        "stable",
        "--calls",
        "--file",
        "consumer.ts",
    ];
    let result = document(&service, &query, 1);
    assert_eq!(result["outcome"], "partial", "{result}");
    assert_eq!(result["coverage"]["status"], "partial");
    let gap = &result["coverage"]["gaps"][0];
    assert_eq!(gap["location"]["file"], "barrel.ts");
    assert_eq!(gap["location"]["start"], json!({"line": 1, "column": 15}));
    assert!(gap["message"].as_str().unwrap().contains("./draft"));
    assert_eq!(result["groups"][0]["occurrences"], json!([]));
    let before = service.generation();
    std::fs::write(
        service.fixture.path("draft.ts"),
        "export {stable as run} from './lib'\n",
    )
    .unwrap();
    let result = document(&service, &query, 0);
    assert_eq!(result["outcome"], "complete");
    assert_eq!(result["coverage"]["gaps"], json!([]));
    assert_eq!(result["groups"][0]["occurrences"][0]["name"], "run");
    assert_eq!(service.generation(), before + 1);
}

/// Vitest's browser entry has optional peer stars. The installed Playwright
/// adapter augments it, forcing getExportsOfModuleWorker during initialization.
#[test]
fn augmenting_a_package_with_a_missing_peer_keeps_its_other_exports() {
    for star in ["export *", "export type *"] {
        let provider = format!(
            "// @ts-ignore -- optional provider\n{star} from 'absent-peer/context'\nexport * from './present'\n"
        );
        let service = example(&[
            ("node_modules/provider/index.d.ts", &provider),
            (
                "node_modules/provider/present.d.ts",
                "export interface Settings { label: string }\n",
            ),
            (
                "node_modules/extension/index.d.ts",
                "import 'provider'\ndeclare module 'provider' { interface Settings { enabled: boolean } }\n",
            ),
            (
                "extension.ts",
                "import 'extension'\nimport type {Settings} from 'provider'\nexport let browser: Settings\n",
            ),
        ]);
        let definition = document(&service, &["--definition", "--at", "main.ts:1:9"], 0);
        assert_eq!(definition["groups"][0]["declarations"][0]["name"], "stable");
        let result = document(
            &service,
            &["--references", "--name", "stable", "--calls"],
            0,
        );
        assert_eq!(result["groups"][0]["occurrences"][0]["name"], "inc");
        let result = document(&service, &["--definition", "--at", "extension.ts:3:21"], 0);
        let declarations = result["groups"][0]["declarations"].as_array().unwrap();
        assert!(
            declarations.iter().any(|declaration| {
                declaration["location"]["file"] == "node_modules/provider/present.d.ts"
            }),
            "{result}"
        );
    }
}

#[test]
fn a_selected_broken_alias_reports_its_own_path_even_with_another_missing_file() {
    for export in ["export {stable} from './draft'", "export * from './draft'"] {
        let service = example(&[
            ("a.ts", "import {other} from './other'\n"),
            ("bridge.ts", "export {stable as run} from './barrel'\n"),
            ("barrel.ts", export),
            ("consumer.ts", "import {run as go} from './bridge'\ngo(1)\n"),
        ]);
        for args in [
            &["--definition", "--at", "consumer.ts:1:9"][..],
            &["--definition", "--at", "consumer.ts:2:1"],
            &["--definition", "--name", "go", "consumer.ts"],
            &["--references", "--at", "consumer.ts:2:1"],
        ] {
            let error = document(&service, args, 1)["error"].clone();
            assert_eq!(error["kind"], "UnresolvedImport", "{args:?} {error}");
            assert_eq!(error["path"], json!(service.fixture.path("barrel.ts")));
            let message = error["message"].as_str().unwrap();
            assert!(
                message.contains("consumer.ts -> bridge.ts -> barrel.ts -> \"./draft\""),
                "{message}"
            );
            assert!(!message.contains("./other"), "{message}");
        }
        let output = service.both(&["--definition", "--at", "consumer.ts:2:1"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("barrel.ts:1:") && error.contains("./draft"),
            "{error}"
        );
    }
}

#[test]
fn name_search_preserves_proven_groups_beside_unresolved_candidates() {
    for export in ["export {stable} from './draft'", "export * from './draft'"] {
        let service = example(&[
            ("barrel.ts", export),
            (
                "consumer.ts",
                "import {stable} from './barrel'\nstable(1)\n",
            ),
        ]);
        let query = ["--references", "--name", "stable", "--calls"];
        let result = document(&service, &query, 1);
        assert_eq!(result["outcome"], "partial", "{result}");
        assert_eq!(result["coverage"]["gaps"].as_array().unwrap().len(), 1);
        assert_eq!(result["groups"].as_array().unwrap().len(), 1);
        let calls = result["groups"][0]["occurrences"].as_array().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0]["name"], "inc");
        let output = service.both(&query);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stderr.is_empty());
        let text = String::from_utf8(output.stdout).unwrap();
        for expected in [
            "coverage lexical, partial",
            "main.ts:2:18",
            "barrel.ts:1:",
            "./draft",
        ] {
            assert!(text.contains(expected), "{text}");
        }
    }
}

#[test]
fn occurrence_filters_cannot_hide_transitive_blockers() {
    let service = example(&[
        ("bridge.test.ts", "export * from './draft'\n"),
        ("api.ts", "export * from './bridge.test'\n"),
        ("consumer.ts", "import {run} from './api'\nrun(3)\n"),
    ]);
    let query = ["--references", "--name", "stable", "--calls", "--no-tests"];
    let result = document(&service, &query, 1);
    assert_eq!(result["outcome"], "partial");
    assert_eq!(result["groups"][0]["occurrences"][0]["name"], "inc");
    let result = document(
        &service,
        &[&query[..], &["--file", "consumer.ts"]].concat(),
        1,
    );
    let gap = &result["coverage"]["gaps"][0];
    assert_eq!(gap["location"]["file"], "bridge.test.ts");
    assert!(
        gap["message"]
            .as_str()
            .unwrap()
            .contains("consumer.ts -> api.ts -> bridge.test.ts -> \"./draft\""),
        "{gap}"
    );
    assert_eq!(result["groups"][0]["occurrences"], json!([]));
}

#[test]
fn member_search_preserves_confirmed_calls_and_marks_the_same_missing_edge() {
    let service = example(&[
        ("api.ts", "export class Worker { execute() {} }\n"),
        (
            "consumer.ts",
            "import {Worker} from './api'\nnew Worker().execute()\n",
        ),
        ("barrel.ts", "export * from './draft'\n"),
    ]);
    let query = ["--references", "--name", "Worker.execute", "--calls"];
    let result = document(&service, &query, 1);
    assert_eq!(result["outcome"], "partial", "{result}");
    assert_eq!(result["coverage"]["baseline"], "member");
    assert_eq!(
        result["coverage"]["gaps"][0]["location"]["file"],
        "barrel.ts"
    );
    assert_eq!(
        result["groups"][0]["occurrences"][0]["location"]["file"],
        "consumer.ts"
    );
}

/// Member search follows a default export through the native ImportTracker.
/// An unrelated unresolved import must not discard the entire direct map.
/// TypeScript 7.0.2's `getDirectImportsMap` skips an import whose module
/// `resolveExternalModuleName` leaves nil: an absent module, a script, or
/// untyped JavaScript.
#[test]
fn exported_member_keeps_aliased_callers() {
    const SCRIPT: (&str, &str) = ("global.ts", "const g = 1\n");
    const PLAIN: (&str, &str) = ("plain.js", "export const unrelated = 1\n");
    for (options, other, extra, partial) in [
        ("", "import {unrelated} from './draft'", &[][..], true),
        (
            r#","noUncheckedSideEffectImports":true"#,
            "import './draft'",
            &[],
            true,
        ),
        (
            r#","noUncheckedSideEffectImports":false"#,
            "import './draft'",
            &[],
            false,
        ),
        // No helper or JSX tag needs either implicit module.
        (r#","importHelpers":true"#, "export {}", &[], false),
        (r#","jsx":"react-jsx""#, "export {}", &[], false),
        (
            "",
            "// @ts-ignore\nimport {unrelated} from './global'",
            &[SCRIPT],
            false,
        ),
        (
            "",
            "// @ts-ignore\nimport {unrelated} from './plain.js'",
            &[PLAIN],
            false,
        ),
        (
            r#","noImplicitAny":false"#,
            "import {unrelated} from './plain.js'",
            &[PLAIN],
            false,
        ),
    ] {
        let config = format!(
            r#"{{"compilerOptions":{{{}{options}}}}}"#,
            support::BASE_OPTIONS
        );
        let mut files = vec![
            ("tsconfig.json", config.as_str()),
            (
                "api.ts",
                "class API { static run() {} }\nexport default API.run;\n",
            ),
            ("user.ts", "import invoke from './api'\ninvoke()\n"),
            ("other.ts", other),
        ];
        files.extend_from_slice(extra);
        let service = Service::of(Fixture::new(&files));
        let result = document(
            &service,
            &["--references", "--at", "api.ts:1:20", "--calls"],
            i32::from(partial),
        );
        let gaps = result["coverage"]["gaps"].as_array().unwrap();
        if partial {
            assert_eq!(result["outcome"], "partial", "{result}");
            assert_eq!(gaps[0]["location"]["file"], "other.ts");
        } else {
            assert_eq!(result["outcome"], "complete", "{other}: {result}");
            assert!(gaps.is_empty(), "{options}: {gaps:?}");
        }
        assert!(
            result["groups"].as_array().unwrap().iter().any(|group| {
                group["occurrences"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|call| call["location"]["file"] == "user.ts" && call["name"] == "invoke")
            }),
            "{options}: {result}"
        );
    }
}

/// TypeScript 7.0.2 also skips an import that found only a file the program
/// declines: JavaScript behind an unchecked side-effect import, or an
/// arbitrary-extension declaration without `allowArbitraryExtensions`. This
/// tool does not establish what such a file would supply, so the member
/// search stays partial at the request instead of certifying no callers.
#[test]
fn an_import_of_a_declined_file_leaves_the_member_search_partial() {
    for (options, other, extra, start) in [
        (
            r#","noUncheckedSideEffectImports":false"#,
            "import './plain.js'\n",
            ("plain.js", "export const unrelated = 1\n"),
            json!({"line": 1, "column": 8}),
        ),
        (
            "",
            "// @ts-ignore\nimport {data} from './color.css'\n",
            ("color.d.css.ts", "export declare const data: number\n"),
            json!({"line": 2, "column": 20}),
        ),
    ] {
        let config = format!(
            r#"{{"compilerOptions":{{{}{options}}}}}"#,
            support::BASE_OPTIONS
        );
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", &config),
            (
                "api.ts",
                "class API { static run() {} }\nexport default API.run;\n",
            ),
            ("user.ts", "import invoke from './api'\ninvoke()\n"),
            ("other.ts", other),
            extra,
        ]));
        let result = document(
            &service,
            &["--references", "--at", "api.ts:1:20", "--calls"],
            1,
        );
        assert_eq!(result["outcome"], "partial", "{other}: {result}");
        let gaps = result["coverage"]["gaps"].as_array().unwrap();
        assert_eq!(gaps.len(), 1, "{other}: {result}");
        let cause = &gaps[0]["causes"][0];
        assert_eq!(cause["location"]["file"], "other.ts", "{result}");
        assert_eq!(cause["location"]["start"], start, "{result}");
        assert_eq!(cause["reason"], "unresolved_symbol", "{result}");
    }
}

#[test]
fn a_missing_reexport_used_through_a_declaration_dependency_is_visible() {
    for barrel in ["export * from './draft'", "export {run} from './draft'"] {
        let service = example(&[
            ("node_modules/bridge/index.d.ts", barrel),
            ("consumer.ts", "import {run} from 'bridge'\nrun(1)\n"),
        ]);
        let query = [
            "--references",
            "--name",
            "stable",
            "--file",
            "consumer.ts",
            "--calls",
        ];
        let result = document(&service, &query, 1);
        assert_eq!(result["outcome"], "partial", "{result}");
        assert_eq!(result["groups"][0]["occurrences"], json!([]));
        let gap = &result["coverage"]["gaps"][0];
        assert_eq!(gap["location"]["file"], "node_modules/bridge/index.d.ts");
        assert!(
            gap["message"]
                .as_str()
                .unwrap()
                .contains("consumer.ts -> node_modules/bridge/index.d.ts -> \"./draft\""),
            "{gap}"
        );
        let definition = document(&service, &["--definition", "--at", "consumer.ts:2:1"], 1);
        assert_eq!(definition["error"]["kind"], "UnresolvedTarget");
        assert!(
            definition["error"]["message"]
                .as_str()
                .unwrap()
                .contains("./draft")
        );
        // A package file outside include appears. The service has to see
        // the failed probe change, even with the same explicit source files.
        std::fs::write(
            service.fixture.path("node_modules/bridge/draft.d.ts"),
            "export {stable as run} from '../../lib'\n",
        )
        .unwrap();
        let result = document(&service, &query, 0);
        assert_eq!(result["outcome"], "complete");
        assert_eq!(result["groups"][0]["occurrences"][0]["name"], "run");
    }
}

#[test]
fn a_qualified_name_keeps_its_blocking_module() {
    for specifier in ["./barrel", "./draft"] {
        let consumer = format!("import * as api from '{specifier}'\napi.run(1)\n");
        let service = example(&[
            ("barrel.ts", "export * from './draft'\n"),
            ("consumer.ts", &consumer),
        ]);
        for operation in ["--definition", "--references"] {
            let result = document(&service, &[operation, "--at", "consumer.ts:2:5"], 1);
            let error = &result["error"];
            assert_eq!(error["kind"], "UnresolvedImport", "{specifier} {result}");
            let message = error["message"].as_str().unwrap();
            assert!(
                message.contains("consumer.ts -> ") && message.contains("./draft"),
                "{message}"
            );
        }
        std::fs::write(
            service.fixture.path("draft.ts"),
            "export {stable as run} from './lib'\n",
        )
        .unwrap();
        let result = document(&service, &["--definition", "--at", "consumer.ts:2:5"], 0);
        assert_eq!(result["groups"][0]["declarations"][0]["name"], "stable");
    }
}

/// With skipLibCheck, TypeScript 7.0.2 reports no diagnostic here. Its
/// reference group for stable gains both run tokens once draft.d.ts exists.
#[test]
fn a_skipped_import_forwarded_as_a_local_export_can_hide_a_caller() {
    for dialect in support::DIALECTS {
        let config = format!(
            r#"{{"compilerOptions":{{{},"skipLibCheck":true}},"include":["*.ts"]}}"#,
            support::BASE_OPTIONS
        );
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", &config),
            (support::MANIFEST, &dialect.manifest()),
            ("lib.ts", LIB),
            (
                "bridge.d.ts",
                "import {stable} from './draft'\nexport {stable as run}\n",
            ),
            ("consumer.ts", "import {run} from './bridge'\nrun(1)\n"),
        ]));
        let query = [
            "--references",
            "--at",
            "lib.ts:1:17",
            "--calls",
            "--file",
            "consumer.ts",
        ];
        let result = document(&service, &query, 1);
        assert_eq!(result["outcome"], "partial");
        assert_eq!(result["groups"][0]["occurrences"], json!([]));
        let gap = &result["coverage"]["gaps"][0];
        assert_eq!(gap["location"]["file"], "bridge.d.ts");
        assert!(gap["message"].as_str().unwrap().contains("./draft"));
        std::fs::write(
            service.fixture.path("draft.d.ts"),
            "export {stable} from './lib'\n",
        )
        .unwrap();
        let result = document(&service, &query, 0);
        assert_eq!(result["outcome"], "complete");
        assert_eq!(result["groups"][0]["occurrences"][0]["name"], "run");
    }
}

#[test]
fn missing_module_paths_end_at_the_import_even_inside_a_cycle() {
    let service = example(&[
        ("cycle.ts", "export * from './barrel'\n"),
        (
            "barrel.ts",
            "export * from './cycle'\nexport * from './draft'\n",
        ),
        ("consumer.ts", "import {run} from './cycle'\nrun(3)\n"),
        ("other.ts", "import {x} from './missing'\n"),
    ]);
    let result = document(
        &service,
        &["--references", "--name", "stable", "--calls"],
        1,
    );
    let gaps = result["coverage"]["gaps"].as_array().unwrap();
    assert_eq!(gaps.len(), 2);
    assert_eq!(gaps[0]["location"]["file"], "barrel.ts");
    assert_eq!(gaps[1]["location"]["file"], "other.ts");
    assert!(
        gaps[0]["message"]
            .as_str()
            .unwrap()
            .contains("cycle.ts -> barrel.ts -> \"./draft\""),
        "{gaps:?}"
    );
    let clean = document(
        &service,
        &[
            "--references",
            "--name",
            "stable",
            "--calls",
            "--file",
            "main.ts",
        ],
        0,
    );
    assert_eq!(clean["coverage"]["gaps"], json!([]));
    assert_eq!(clean["groups"][0]["occurrences"][0]["name"], "inc");
}

/// File probe misses are ordinary when an exact or pattern ambient module
/// supplies the name. Side-effect imports use the project's check policy.
#[test]
fn ambient_modules_and_unchecked_imports_do_not_leave_false_gaps() {
    for check in [true, false] {
        let config = format!(
            r#"{{"compilerOptions":{{{},"noUncheckedSideEffectImports":{check}}}}}"#,
            support::BASE_OPTIONS
        );
        let service = Service::of(Fixture::new(&[
            ("tsconfig.json", &config),
            (
                "api.d.ts",
                "declare module 'api' { export function work(): void }\ndeclare module '*.asset' { export const url: string }\n",
            ),
            (
                "main.ts",
                "import {work} from 'api'\nimport {url} from './a.asset'\nimport './side'\nwork()\n",
            ),
        ]));
        for pos in ["main.ts:1:9", "main.ts:2:9"] {
            let result = document(&service, &["--definition", "--at", pos], 0);
            assert_eq!(
                result["groups"][0]["declarations"][0]["location"]["file"],
                "api.d.ts"
            );
        }
        let result = document(
            &service,
            &["--references", "--name", "work", "--calls"],
            i32::from(check),
        );
        assert_eq!(result["groups"][0]["occurrences"][0]["name"], "work");
        let gaps = result["coverage"]["gaps"].as_array().unwrap();
        assert_eq!(gaps.len(), usize::from(check));
        if check {
            assert_eq!(gaps[0]["location"]["start"], json!({"line":3,"column":8}));
            assert!(gaps[0]["message"].as_str().unwrap().contains("./side"));
        }
    }
}

#[test]
fn suppression_keeps_the_error_at_the_selected_name_and_explains_the_dependency() {
    let service = example(&[(
        "consumer.ts",
        "// @ts-ignore\nimport {run} from './draft'\nrun(1)\n",
    )]);
    for operation in ["--definition", "--references"] {
        for column in [1, 2] {
            let at = format!("consumer.ts:3:{column}");
            let result = document(&service, &[operation, "--at", &at], 1);
            assert_eq!(result["error"]["kind"], "UnresolvedTarget");
            assert_eq!(
                result["error"]["position"],
                json!({"line": 3, "column": column}),
                "{operation} --at {at}"
            );
            assert!(
                result["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("./draft"),
                "{result}"
            );
        }
    }
    let calls = document(
        &service,
        &["--references", "--name", "stable", "--calls"],
        1,
    );
    assert_eq!(calls["outcome"], "partial");
    assert_eq!(calls["groups"][0]["occurrences"][0]["name"], "inc");
    assert_eq!(
        calls["coverage"]["gaps"][0]["location"]["file"],
        "consumer.ts"
    );
}

/// These failures share UnresolvedImport with an absent module, but none
/// is an explicit import of a missing file. Filtering out the test cannot
/// make the program admissible.
#[test]
fn other_unresolved_inputs_still_fail_the_generation() {
    for extra in [
        vec![("extra.test.ts", "/// <reference path='./absent.d.ts' />\n")],
        vec![(
            "extra.test.ts",
            "declare module './absent' { interface Settings {} }\nexport {}\n",
        )],
        vec![
            ("extra.test.ts", "import {data} from './color.css'\n"),
            ("color.d.css.ts", "export declare const data: number\n"),
        ],
    ] {
        let service = example(&extra);
        for query in [
            &["--references", "--name", "stable", "--no-tests"][..],
            &["--definition", "--at", "main.ts:1:9"],
        ] {
            let result = document(&service, query, 1);
            assert_eq!(result["error"]["kind"], "UnresolvedImport", "{result}");
            assert_eq!(
                result["error"]["path"],
                json!(service.fixture.path("extra.test.ts"))
            );
            assert_eq!(service.generation(), 0);
        }
    }
}

/// `--show` and `--outline` read the syntax of a project's files, so an
/// import that leads nowhere changes nothing that they say: they answer as
/// they do once its file is there, with no note, in text and as a document.
#[test]
fn reading_source_needs_no_import_to_resolve() {
    let service = example(&[
        (
            "extra.ts",
            "import {ok} from './draft'\nexport const extra = ok\nexport function own() {\n  return extra\n}\n",
        ),
        ("again.ts", "import {ok} from './draft'\nexport {ok}\n"),
        ("sub/part.ts", "export const part = 1\n"),
    ]);
    let reads: &[&[&str]] = &[
        &["--show", "own"],
        &["--show", "extra.ts:own"],
        &["--show", "extra.ts:4"],
        &["--show", "extra.ts:3:17"],
        &["--show", "--name", "stable"],
        &["--show", "stable", "extra.ts:2", "own"],
        &["--show", "extra.ts"],
        &["--outline", "extra.ts"],
        &["--outline", "extra.ts", "lib.ts"],
        &["--outline", "."],
        &["--outline", ".", "--match", "own"],
    ];
    let answers = || -> Vec<_> {
        let document = |read: &[&str]| match read {
            ["--outline", ..] => "--jsonl",
            _ => "--json",
        };
        reads
            .iter()
            .flat_map(|read| [read.to_vec(), [read, &[document(read)][..]].concat()])
            .map(|args| {
                let output = service.both(&args);
                assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
                let streams = [output.stdout, output.stderr];
                (args, streams.map(|bytes| String::from_utf8(bytes).unwrap()))
            })
            .collect()
    };
    let broken = answers();
    // The questions that need every import refuse the project as before,
    // whatever the service answered from it.
    std::fs::write(service.fixture.path("body.txt"), "{ return x }").unwrap();
    for args in [
        &["--value-flow", "--name", "stable", "--sinks"][..],
        &["--replace-body", "--name", "stable", "--from", "body.txt"],
    ] {
        let result = document(&service, args, 1);
        assert_eq!(
            result["error"]["kind"], "UnresolvedImport",
            "{args:?}: {result}"
        );
    }

    std::fs::write(service.fixture.path("draft.ts"), "export const ok = 1\n").unwrap();
    for ((args, broken), (_, whole)) in broken.iter().zip(answers()) {
        // The directory has one more file now.
        if !args.contains(&".") {
            assert_eq!(*broken, whole, "{args:?}");
        }
    }
}
