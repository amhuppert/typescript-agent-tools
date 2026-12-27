//! `export default EXPRESSION` declares a property whose type is its
//! expression's (`getTypeOfVariableOrParameterOrPropertyWorker`,
//! `KindExportAssignment`). Expected types and references are the pinned 7.0.2
//! language server's hovers and `textDocument/references` at the same places.
mod support;
use support::Fixture;
use typescript_parser::project::Project;
use typescript_parser::references::{
    ReferenceAnswer, ReferenceFilters, ReferenceOutcome, ReferenceQuery, ReferenceRequest,
};
use typescript_parser::source::SourcePosition;
use typescript_parser::types::{TypeAnswer, TypeOutcome, TypeQuery, TypeRequest};

/// Every way of importing the default export of `a.ts`: the import, the name
/// it binds, and what the use reads from that name.
const WAYS: [(&str, &str, &str); 10] = [
    (r#"import one from "./a";"#, "one", ""),
    (r#"import { default as two } from "./a";"#, "two", ""),
    (r#"import * as three from "./a";"#, "three", ".default"),
    (r#"import four from "./r";"#, "four", ""),
    (r#"import { named as five } from "./r";"#, "five", ""),
    (r#"const six = await import("./a");"#, "six", ".default"),
    (
        r#"declare const seven: typeof import("./a");"#,
        "seven",
        ".default",
    ),
    (r#"import { default as eight } from "./r";"#, "eight", ""),
    (r#"import { again as nine } from "./s";"#, "nine", ""),
    (r#"import * as ten from "./s";"#, "ten", ".inner.default"),
];

fn position(at: &str) -> (&str, SourcePosition) {
    let mut parts = at.rsplitn(3, ':');
    let mut number = || parts.next().unwrap().parse().unwrap();
    let (column, line) = (number(), number());
    (parts.next().unwrap(), SourcePosition { line, column })
}

fn type_at(fixture: &Fixture, project: &Project, at: &str) -> String {
    let (file, position) = position(at);
    let answer = project.type_of(TypeRequest {
        query: TypeQuery::At {
            file: fixture.path(file),
            position,
        },
        expand: false,
        depth: 1,
    });
    let Ok(TypeAnswer::Selected(answer)) = answer else {
        panic!("{at}: {answer:?}");
    };
    assert_eq!(answer.outcome, TypeOutcome::Found, "{at}: {answer:?}");
    answer.description.summary
}

fn occurrences(fixture: &Fixture, project: &Project, at: &str, calls: bool) -> Vec<String> {
    let (file, position) = position(at);
    let answer = project.references(ReferenceRequest {
        query: ReferenceQuery::At {
            file: fixture.path(file),
            position,
        },
        filters: ReferenceFilters {
            calls,
            ..ReferenceFilters::default()
        },
    });
    let Ok(ReferenceAnswer::Selected(result)) = answer else {
        panic!("{at}: {answer:?}");
    };
    assert_eq!(
        result.outcome,
        ReferenceOutcome::Complete,
        "{at}: {result:?}"
    );
    let mut occurrences: Vec<_> = result
        .groups
        .iter()
        .flat_map(|group| &group.occurrences)
        .map(|occurrence| &occurrence.location)
        .map(|at| (at.file.clone(), at.start.line, at.start.column))
        .collect();
    occurrences.sort_unstable();
    occurrences
        .iter()
        .map(|(file, line, column)| format!("{file}:{line}:{column}"))
        .collect()
}

struct Case {
    before: &'static str,
    expression: &'static str,
    /// How a use reaches the member `run` from the default export.
    reach: fn(&str) -> String,
    ty: &'static str,
    /// The declarations TypeScript lists with the uses, each one a place the
    /// search may start from.
    declarations: &'static [&'static str],
}

fn itself(value: &str) -> String {
    format!("{value}.run")
}

fn check(case: &Case) {
    let mut uses: String = WAYS
        .iter()
        .map(|(import, ..)| format!("{import}\n"))
        .collect();
    let (mut receivers, mut members, mut calls) = (Vec::new(), Vec::new(), Vec::new());
    for (index, (_, name, path)) in WAYS.iter().enumerate() {
        let line = WAYS.len() + index + 1;
        let use_ = (case.reach)(&format!("{name}{path}"));
        let start = "export const v = ".len() - 1;
        let receiver = use_.find(name).unwrap() + format!("{name}{path}").len();
        let last = path.rsplit('.').next().unwrap();
        let last = if last.is_empty() {
            name.len()
        } else {
            last.len()
        };
        receivers.push(format!("u.ts:{line}:{}", start + receiver - last + 3));
        let member = use_.find("run").unwrap();
        members.push(format!("u.ts:{line}:{}", start + member + 3));
        if use_[member..].starts_with("run(") {
            calls.push(members[index].clone());
        }
        uses += &format!("export const v{index} = {use_};\n");
    }
    let fixture = Fixture::new(&[
        (
            "tsconfig.json",
            r#"{"compilerOptions":{"strict":true,"target":"esnext","module":"esnext","moduleResolution":"bundler","types":[]},"include":["*.ts"]}"#,
        ),
        (
            "a.ts",
            &format!("{}export default {};\n", case.before, case.expression),
        ),
        (
            "r.ts",
            "export { default } from \"./a\";\nexport { default as named } from \"./a\";\n",
        ),
        (
            "s.ts",
            "export { named as again } from \"./r\";\nexport * as inner from \"./r\";\n",
        ),
        ("u.ts", &uses),
    ]);
    let project = fixture.load();
    for receiver in &receivers {
        assert_eq!(
            type_at(&fixture, &project, receiver),
            case.ty,
            "{}: {receiver}",
            case.expression
        );
    }
    let mut expected: Vec<String> = case.declarations.iter().map(|at| (*at).into()).collect();
    expected.extend(members.iter().cloned());
    for at in &expected {
        assert_eq!(
            occurrences(&fixture, &project, at, false),
            expected,
            "{}: {at}",
            case.expression
        );
        assert_eq!(
            occurrences(&fixture, &project, at, true),
            calls,
            "{}: --calls {at}",
            case.expression
        );
    }
}

#[test]
fn a_literal_default_export_has_its_expression_s_type_and_members() {
    for case in [
        Case {
            before: "",
            expression: "{ run() { return 1; } }",
            reach: |value| format!("{value}.run()"),
            ty: "{ run(): number; }",
            declarations: &["a.ts:1:18"],
        },
        Case {
            before: "",
            expression: "({ run: () => 1 })",
            reach: |value| format!("{value}.run()"),
            ty: "{ run: () => number; }",
            declarations: &["a.ts:1:19"],
        },
        Case {
            before: "",
            expression: "{ run: 1 } as const",
            reach: itself,
            ty: "{ readonly run: 1; }",
            declarations: &["a.ts:1:18"],
        },
        Case {
            before: "",
            expression: "{ run: 1 } satisfies Record<string, number>",
            reach: itself,
            ty: "{ run: number; }",
            declarations: &["a.ts:1:18"],
        },
        Case {
            before: "interface Shape { run: number }\n",
            expression: "{ run: 1 } as Shape",
            reach: itself,
            ty: "Shape",
            declarations: &["a.ts:1:19", "a.ts:2:18"],
        },
    ] {
        check(&case);
    }
}

#[test]
fn a_computed_default_export_has_its_expression_s_type_and_members() {
    for case in [
        Case {
            before: "",
            expression: "(n: number) => ({ run: n })",
            reach: |value| format!("{value}(1).run"),
            ty: "(n: number) => { run: number; }",
            declarations: &["a.ts:1:34"],
        },
        Case {
            before: "",
            expression: "(class { run() {} })",
            reach: |value| format!("new {value}().run()"),
            ty: "typeof (Anonymous class)",
            declarations: &["a.ts:1:25"],
        },
        Case {
            before: "declare function memo<T>(make: () => T): T;\n",
            expression: "memo(() => ({ run: 1 }))",
            reach: itself,
            ty: "{ run: number; }",
            declarations: &["a.ts:2:30"],
        },
        Case {
            before: "interface Shape { run: number }\ndeclare function defineConfig(value: Shape): Shape;\n",
            expression: "defineConfig({ run: 1 })",
            reach: itself,
            ty: "Shape",
            declarations: &["a.ts:1:19", "a.ts:3:31"],
        },
        Case {
            before: "declare const flag: boolean;\n",
            expression: "flag ? { run: 1 } : null!",
            reach: itself,
            ty: "{ run: number; }",
            declarations: &["a.ts:2:25"],
        },
        Case {
            before: "class Model { run() {} }\n",
            expression: "new Model()",
            reach: |value| format!("{value}.run()"),
            ty: "Model",
            declarations: &["a.ts:1:15"],
        },
        Case {
            before: "declare const later: Promise<{ run: number }>;\n",
            expression: "await later",
            reach: itself,
            ty: "{ run: number; }",
            declarations: &["a.ts:1:32"],
        },
    ] {
        check(&case);
    }
}

/// `widenTypeForVariableLikeDeclaration` widens a literal's object, not a
/// literal, and leaves `null` to `strictNullChecks`.
#[test]
fn a_primitive_default_export_keeps_its_literal_type() {
    for (strict, expression, ty) in [
        (true, "42", "42"),
        (true, "\"text\"", "\"text\""),
        (true, "true", "true"),
        (true, "null", "null"),
        (false, "null", "any"),
        (true, "Symbol()", "symbol"),
    ] {
        let fixture = Fixture::new(&[
            (
                "tsconfig.json",
                &format!(
                    r#"{{"compilerOptions":{{"strict":{strict},"target":"esnext","module":"esnext","moduleResolution":"bundler","types":[]}},"include":["*.ts"]}}"#
                ),
            ),
            ("a.ts", &format!("export default {expression};\n")),
            ("u.ts", "import * as ns from \"./a\";\nns.default;\n"),
        ]);
        let project = fixture.load();
        assert_eq!(type_at(&fixture, &project, "u.ts:2:4"), ty, "{expression}");
    }
}
