//! `--check --project`: whether the names in the changed files, and in the
//! files that import from them, still resolve (`docs/navigation.md`, "Checking
//! names"). Git says which files changed where the request names none; the
//! project judges them (`typescript_parser::name_check`); this file words the
//! rows and the line that counts them.

use super::Failure;
use super::delivery::{self, Delivered, Delivery, Format, Text};
use super::failure::Code;
use super::parse;
use super::paths;
use super::query;
use super::references::{count, location_text};
use super::registry::{OperationId, PROBLEMS};
use super::request::{Names, Query};
use crate::process_limits::Environment;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::{AnalysisError, InputErrorKind};
use typescript_parser::name_check::{
    CheckedNames, NAMES, NameProblem, NameProblemKind, NamesRequest,
};
use typescript_parser::navigation::{Changes, changed_files, is_input_name};
use typescript_parser::project::{ProjectRequest, ProjectResponse};
use typescript_parser::references::Location;

/// How many missing modules the last line names.
const NAMED: usize = 5;

pub(super) fn run(
    query: &Query,
    names: &Names,
    environment: &Environment,
) -> Result<(), Delivered> {
    let changes = match names.files[..] {
        [] => changed(query, &names.config)?,
        [_, ..] => given(&names.files),
    };
    let request = ProjectRequest::CheckNames(NamesRequest {
        files: changes.files.clone(),
        gone: changes.gone.clone(),
        by_place: query.format == Format::Json || query.display.layout.jsonl,
        limit: query.display.cap(&PROBLEMS).shown(usize::MAX),
    });
    let checked = match query::asked(query, &names.config, names.direct, request, environment)? {
        Ok(Ok(ProjectResponse::CheckNames(checked))) => checked,
        Ok(Ok(_)) => unreachable!("names are answered by names"),
        Ok(Err(error)) => return Err(unchecked(query, names, &changes, error)),
        Err(failure) => return Err(delivery::fail(query.route(), failure)),
    };
    let answer = Answer {
        query,
        outside: match names.files.is_empty() {
            true => Outside::Changed(checked.outside.len()),
            false => {
                let files = checked.outside.iter().map(|&index| &*names.files[index]);
                let is_gone = |file: &str| changes.gone.iter().any(|gone| gone == Path::new(file));
                Outside::Given(files.map(|file| (file, is_gone(file))).collect())
            }
        },
        checked: &checked,
    };
    delivery::deliver(query.route(), Ok(answer.delivery()))
}

/// The files that a request names. One that is not there was deleted, or the
/// project says that it has none of that name.
fn given(files: &[String]) -> Changes {
    let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    let is_gone = |file: &&PathBuf| {
        let found = file.symlink_metadata();
        found.is_err_and(|error| {
            matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
        })
    };
    Changes {
        gone: files.iter().filter(is_gone).cloned().collect(),
        files,
    }
}

/// The changed files of the repository of `config`: of all that git reports,
/// those that an import may lead to.
fn changed(query: &Query, config: &str) -> Result<Changes, Delivered> {
    let config_file = paths::project(config);
    let directory = match config_file.parent() {
        // Without a configuration there is no project, which says so itself.
        Some(directory) if config_file.exists() => directory,
        Some(_) | None => return Ok(Changes::default()),
    };
    let Changes {
        mut files,
        mut gone,
    } = match changed_files(directory) {
        Ok(Some(changes)) => changes,
        Ok(None) => {
            return Err(delivery::fail(query.route(), no_repository(query, config)));
        }
        Err(error) => return Err(query::deliver_error(query, error.into())),
    };
    let is_input = |file: &Path| {
        let name = file.file_name();
        // One that is not Unicode is in no project.
        name.is_some_and(|name| is_input_name(&name.to_string_lossy()))
    };
    files.retain(|file| is_input(file));
    gone.retain(|file| is_input(file) || file.extension().is_some_and(|json| json == "json"));
    Ok(Changes { files, gone })
}

fn no_repository(query: &Query, config: &str) -> Failure {
    let mut command = query.display.reveal(&[]);
    command.push("FILE".into());
    Failure::new(
        Code::Operands,
        format!(
            "{config}: git reports no changes here, outside a repository; name the files that changed"
        ),
    )
    .with_next(command)
}

/// The failure of a project that did not load. Where a checked file does not
/// parse, that is said as the check of its syntax says it.
fn unchecked(query: &Query, names: &Names, changes: &Changes, error: AnalysisError) -> Delivered {
    let is_syntax =
        matches!(&error, AnalysisError::Input(error) if error.kind == InputErrorKind::Syntax);
    if !is_syntax || query.format == Format::Json {
        return query::deliver_error(query, error);
    }
    let mut problems = Vec::new();
    for (index, file) in changes.files.iter().enumerate() {
        if changes.gone.contains(file) {
            continue;
        }
        let name = names.files.get(index).cloned();
        match parse::problem(&name.unwrap_or_else(|| paths::shown(file))) {
            Ok(problem) => problems.extend(problem),
            Err(failure) => return delivery::fail(query.route(), failure),
        }
    }
    let unparsed = match problems.len() {
        0 => return query::deliver_error(query, error),
        1 => "1 file does not parse".to_owned(),
        several => format!("{several} files do not parse"),
    };
    problems.push(format!("names were not checked: {unparsed}"));
    delivery::diagnostic(delivery::SYNTAX_ERROR, &problems.join("\n"))
}

/// The files of the request that are not in the project.
enum Outside<'a> {
    /// How many of those that git reports.
    Changed(usize),
    /// As the request names them, and whether there is no such file.
    Given(Vec<(&'a str, bool)>),
}

struct Answer<'a> {
    query: &'a Query,
    outside: Outside<'a>,
    checked: &'a CheckedNames,
}

/// The document of `--json`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Document<'a> {
    operation: &'static str,
    outcome: &'static str,
    project: &'a Path,
    checked_files: usize,
    importers: usize,
    problems: usize,
    unused_imports: usize,
    not_judged: NotJudged<'a>,
    problems_elsewhere: usize,
    files_outside: usize,
    rows: Vec<Row<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    display: Option<Value>,
}

#[derive(Serialize)]
pub(super) struct NotJudged<'a> {
    pub(super) names: usize,
    pub(super) modules: &'a [String],
}

/// One place of a problem as JSON. A document names files from the directory of
/// the project, and a line of `--jsonl` as text does.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Row<'a> {
    file: String,
    line: usize,
    column: usize,
    kind: NameProblemKind,
    name: Option<&'a str>,
    module: Option<&'a str>,
    code: u32,
    exported_by: Vec<Place>,
    suggestion: Option<&'a str>,
}

#[derive(Serialize)]
struct Place {
    file: String,
    line: usize,
    column: usize,
}

impl<'a> Row<'a> {
    pub(super) fn new(problem: &'a NameProblem, named: impl Fn(&str) -> String) -> Self {
        let place = |location: &Location| Place {
            file: named(&location.file),
            line: location.start.line,
            column: location.start.column,
        };
        Self {
            file: named(&problem.file),
            line: problem.start.line,
            column: problem.start.column,
            kind: problem.kind,
            name: problem.name.as_deref(),
            module: problem.module.as_deref(),
            code: problem.code,
            exported_by: problem.exported_by.iter().map(place).collect(),
            suggestion: problem.suggestion.as_deref(),
        }
    }
}

impl<'a> Answer<'a> {
    fn delivery(self) -> Delivery<'a> {
        let CheckedNames {
            problems,
            unused,
            unjudged,
            ..
        } = *self.checked;
        let is_outside = matches!(&self.outside, Outside::Given(files) if !files.is_empty());
        let outcome = match (problems, unjudged) {
            (1.., _) => "problems",
            (0, 1..) => "partial",
            (0, 0) if is_outside => "partial",
            (0, 0) => "ok",
        };
        let total = problems + unused;
        let cap = self.query.display.cap(&PROBLEMS);
        let display = cap.display(total, self.checked.rows.len());
        let document = Document {
            operation: OperationId::Check.operation().name,
            outcome,
            project: &self.checked.project,
            checked_files: self.checked.checked,
            importers: self.checked.importers,
            problems,
            unused_imports: unused,
            not_judged: NotJudged {
                names: unjudged,
                modules: &self.checked.missing,
            },
            problems_elsewhere: self.checked.elsewhere,
            files_outside: self.checked.outside.len(),
            rows: Vec::new(),
            display,
        };
        let checked = self.checked;
        Delivery {
            code: match outcome {
                "ok" => 0,
                _ => delivery::FINDINGS,
            },
            document: Box::new(move |writer, pretty| {
                let rows = checked.rows.iter();
                let document = Document {
                    rows: rows.map(|row| Row::new(row, str::to_owned)).collect(),
                    ..document
                };
                delivery::write_document(writer, &document, pretty)
            }),
            text: Some(Box::new(move || self.text(total))),
            text_is_result: true,
        }
    }

    fn text(&self, total: usize) -> Text {
        let CheckedNames { project, rows, .. } = self.checked;
        let named = |file: &str| paths::place(Some(project), file);
        let cap = self.query.display.cap(&PROBLEMS);
        let config = paths::shown(project);
        let mut notices = vec![cap.notice(&config, total, rows.len())];
        if let Outside::Given(files) = &self.outside {
            notices.extend(files.iter().map(|(file, is_gone)| {
                let why = match is_gone {
                    true => "there is no such file",
                    false => "not checked, for it is not in the project",
                };
                format!("{file}: {why}")
            }));
        }
        let last = self.last_line();
        let is_json = self.query.display.layout.jsonl;
        let mut lines: Vec<String> = rows
            .iter()
            .map(|row| match is_json {
                true => serde_json::to_string(&Row::new(row, named)).expect("a row is JSON"),
                false => text(project, row),
            })
            .collect();
        match is_json {
            true => notices.push(last),
            false => lines.push(last),
        }
        Text {
            notice: delivery::lines(notices),
            body: lines.join("\n"),
        }
    }

    /// `checked 3 changed files and 12 importers: 2 problems, …`
    fn last_line(&self) -> String {
        let CheckedNames {
            problems,
            unused,
            checked,
            importers,
            unjudged,
            ref missing,
            elsewhere,
            ..
        } = *self.checked;
        let files = match self.outside {
            Outside::Changed(_) => count(checked, "changed file", "changed files"),
            Outside::Given(_) => count(checked, "file", "files"),
        };
        let mut line = format!(
            "checked {files} and {}: ",
            count(importers, "importer", "importers")
        );
        line.push_str(&match problems {
            0 => "no problems".to_owned(),
            some => count(some, "problem", "problems"),
        });
        let mut also = |number: usize, one: &str, many: &str| {
            if number > 0 {
                let _ = write!(line, ", {}", count(number, one, many));
            }
        };
        also(unused, "unused import", "unused imports");
        if unjudged > 0 {
            let modules = behind(missing);
            also(
                unjudged,
                &format!("name not judged {modules}"),
                &format!("names not judged {modules}"),
            );
        }
        also(elsewhere, "problem elsewhere", "problems elsewhere");
        if let Outside::Changed(outside) = self.outside
            && outside > 0
        {
            let _ = write!(line, ", {}", files_outside(outside));
        }
        line
    }
}

pub(super) fn files_outside(number: usize) -> String {
    count(
        number,
        "changed file not in the project",
        "changed files not in the project",
    )
}

/// `(missing modules "./a", "./b")`
pub(super) fn behind(missing: &[String]) -> String {
    let named: Vec<String> = missing
        .iter()
        .take(NAMED)
        .map(|name| quoted(name))
        .collect();
    let more = match missing.len() - named.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let modules = if missing.len() == 1 {
        "module"
    } else {
        "modules"
    };
    format!("(missing {modules} {}{more})", named.join(", "))
}

/// A specifier as JSON spells it, on one line whatever it holds.
fn quoted(specifier: &str) -> String {
    Value::from(specifier).to_string()
}

/// `FILE:LINE:COLUMN KIND NAME from "MODULE"; WHY; did you mean NAME; exported
/// by PLACE, …; N places`
pub(super) fn text(project: &Path, problem: &NameProblem) -> String {
    let mut row = format!(
        "{}:{}:{} {}",
        paths::place(Some(project), &problem.file),
        problem.start.line,
        problem.start.column,
        problem.kind.word()
    );
    let module = problem.module.as_deref().map(quoted);
    let named = match (&problem.name, module) {
        (Some(name), Some(module)) => format!("{name} from {module}"),
        (Some(name), None) => name.clone(),
        (None, Some(module)) => module,
        (None, None) => unreachable!("a problem is of a name or of a module"),
    };
    let _ = write!(row, " {named}");
    if let Some(why) = problem.why() {
        let _ = write!(row, "; {why}");
    }
    if let Some(suggestion) = &problem.suggestion {
        let _ = write!(row, "; did you mean {suggestion}");
    }
    if let Some((first, others)) = problem.exported_by.split_first() {
        let _ = write!(row, "; exported by {}", location_text(project, first));
        for other in others {
            let _ = write!(row, ", {}", location_text(project, other));
        }
    }
    if problem.places > 1 {
        let _ = write!(row, "; {} places", problem.places);
    }
    row
}

/// What the row of a problem says is at its position.
pub(super) enum There {
    /// This token.
    Token(String),
    /// A default import or export, whose own name the row does not have.
    Statement,
}

/// What stands at the position of a row that goes on with `words` after it, if
/// `text` wrote them.
pub(super) fn there(words: &str) -> Option<There> {
    let (kind, rest) = words.split_once(' ')?;
    let kind = NameProblemKind::deserialize(&Value::from(kind)).ok()?;
    let named = rest.split_once("; ").map_or(rest, |(named, _)| named);
    let name = named.split_once(" from \"").map_or(named, |(name, _)| name);
    Some(match (kind, name) {
        (NameProblemKind::NotExported, "default") => There::Statement,
        // The row of a statement.
        (NameProblemKind::UnusedImport, names) if names.contains(NAMES) => {
            There::Token("import".to_owned())
        }
        (_, name) => There::Token(name.to_owned()),
    })
}
