//! Editing commands: prepare a batch from one edit or a batch file, in
//! named files or a project, preview it, and save it as a plan; or apply a
//! saved plan. Preparation and application are the library's; this module
//! reads the request's inputs, checks that outputs alias no input or
//! target, and lays out each outcome, which `super::delivery` delivers.
//!
//! A preview lists the selected sites of ordinary edits or the number of
//! places in each changed file of a project refactoring. Text and JSON
//! share the diff order and limits. Project refactorings share one budget
//! across files. Ordinary edits have a separate budget for each file.
//! Display limits affect neither the saved plan nor the reported effect.

mod patch;
pub(super) use patch::changed_row;

use super::Failure;
use super::batch::{self, Fragment, Pending};
use super::check::{self, NotJudged, Row};
use super::command_line;
use super::delivery::{
    self, Base, Delivered, Delivery, Display, Route, Text, Undelivered, write_document,
};
use super::failure::Code;
use super::help;
use super::navigation;
use super::paths;
use super::query;
use super::registry::{DIFF_LINES, EDIT_FILES, EDIT_USERS, FlagId, NEW_PROBLEMS, OperationId};
use super::request::{EditAction, EditCommand, EditSource};
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};
use typescript_parser::analysis::AnalysisError;
use typescript_parser::editing::{
    self, Applied, Edit, EditRequest, Effect, FileState, LoadError, LoadErrorKind, Operation,
    Outcome, PreparedBatch, PreparedFile, Rejection, RejectionKind, Unselected,
};
use typescript_parser::name_check::NewNames;
use typescript_parser::navigation::{Show, ShowQuery};
use typescript_parser::project::{ProjectRequest, ProjectResponse};

/// How an editing command's documents name it, and the fields each
/// carries, before any file is written.
#[derive(Clone, Copy)]
pub(crate) struct Documents {
    pub(crate) operation: &'static str,
    pub(crate) fields: &'static [(&'static str, &'static str)],
}

/// A command that prepares edits: a preview, which writes no file.
const PREPARED: Documents = Documents {
    operation: "edit",
    fields: &[("effect", "none")],
};

/// Applying a plan, before it changes any file.
const UNAPPLIED: Documents = Documents {
    operation: "apply",
    fields: &[("effect", "unchanged")],
};

/// How the documents of `operation` name it before any file is written,
/// when it edits: so a usage failure's document carries the `effect` its
/// other documents do.
pub(crate) fn documents(operation: OperationId) -> Option<Documents> {
    match operation {
        OperationId::ReplaceBody | OperationId::InsertAfter | OperationId::EditBatch => {
            Some(PREPARED)
        }
        OperationId::Apply => Some(UNAPPLIED),
        OperationId::ApplyPatch => Some(patch::DOCUMENTS),
        OperationId::Parse
        | OperationId::Outline
        | OperationId::TestOutline
        | OperationId::Show
        | OperationId::ShowBatch
        | OperationId::Type
        | OperationId::References
        | OperationId::CallPaths
        | OperationId::ValueFlow
        | OperationId::Definition
        | OperationId::Constructs
        | OperationId::Check
        | OperationId::ReferencesStatus
        | OperationId::ReferencesStop
        | OperationId::ReferencesServe
        | OperationId::Doctor => None,
    }
}

impl EditCommand {
    /// Where this command's outcomes go: `-o` only as a new file, and
    /// documents named as `documents` says.
    fn route(&self, documents: Documents) -> Route<'_> {
        Route {
            format: self.format,
            pretty: self.pretty,
            output: self.output.as_deref(),
            new_file: true,
            operation: Some(documents.operation),
            fields: documents.fields,
        }
    }
}

pub(crate) fn run(command: EditCommand) -> Result<(), Delivered> {
    match &command.action {
        EditAction::Prepare {
            source,
            project,
            plan,
        } => prepare(&command, source, project.as_ref(), plan.as_deref()),
        EditAction::Apply { plan } => apply(&command, plan),
        EditAction::Patch {
            input,
            plan,
            project,
        } => patch::run(&command, input, plan.as_deref(), project.as_deref()),
    }
}

/// The edits a command's source names, each with its target, before any
/// fragment is read: a batch file's are read and validated by `batch`.
fn pending(source: &EditSource) -> Result<Vec<Pending>, Failure> {
    match source {
        EditSource::One {
            operation,
            target,
            from,
        } => Ok(vec![Pending {
            operation: *operation,
            target: target.clone(),
            fragment: Fragment::From(from.clone()),
        }]),
        EditSource::Batch(path) => batch::edits(path),
    }
}

/// The request `pending` describes, once every fragment is read.
fn request(pending: Vec<Pending>) -> Result<EditRequest, Failure> {
    let mut edits = Vec::with_capacity(pending.len());
    for edit in pending {
        edits.push(Edit {
            operation: edit.operation,
            target: edit.target,
            fragment: match edit.fragment {
                Fragment::Inline(fragment) => fragment,
                Fragment::From(from) => batch::read_input(&from)?,
            },
        });
    }
    Ok(EditRequest { edits })
}

fn prepare(
    command: &EditCommand,
    source: &EditSource,
    project: Option<&(String, bool)>,
    plan: Option<&Path>,
) -> Result<(), Delivered> {
    let route = command.route(PREPARED);
    // Every outcome, failures included, reaches -o only once the outputs
    // are checked against the files the edits name, which a batch names in
    // its file. A batch that cannot be read or decoded leaves them unknown,
    // so, as for a plan that cannot be read, its failure is not written to
    // -o (decisions.md, step 3).
    let pending = match pending(source) {
        Ok(pending) => pending,
        Err(failure) => {
            return Err(match command.output.as_deref() {
                Some(output) => delivery::fail(
                    Route::TEXT,
                    failure
                        .reworded(|message| {
                            format!("{message}; the result is not written to {output}")
                        })
                        .with_why(
                            "the batch's file names cannot be established, so the result's path could be one of them",
                        ),
                ),
                None => delivery::fail(route, failure),
            });
        }
    };
    // A project refactoring can affect many files even for a one-line
    // batch. Its expansion asks for that same input on stdin again.
    let batch_stdin = matches!(source, EditSource::Batch(path) if path == Path::new("-"));
    let stdin = batch_stdin
        || pending.iter().any(|edit| match &edit.fragment {
            Fragment::From(from) => from == Path::new("-"),
            Fragment::Inline(_) => false,
        });
    let once;
    let display = if stdin && !pending.iter().any(|edit| edit.operation.project_only()) {
        once = command
            .display
            .reading_stdin(batch_stdin)
            .map_err(|failure| delivery::fail(route, failure))?;
        &once
    } else {
        &command.display
    };
    let mut named: Vec<PathBuf> = pending
        .iter()
        .filter_map(|edit| match &edit.target {
            ShowQuery::Name { file, .. } => file.clone(),
            ShowQuery::At { file, .. } => Some(file.clone()),
        })
        .collect();
    let base_file = named.first().cloned();
    for edit in &pending {
        if edit.operation.moves()
            && let Fragment::Inline(to) = &edit.fragment
        {
            named.push(to.into());
        }
    }
    // Every file the command reads or edits: each target, the project's
    // configuration, each fragment file, and the batch file, so that no
    // outcome, a failure to read one included, creates one of them.
    let batch = match source {
        EditSource::One { .. } => None,
        EditSource::Batch(path) => (!batch_stdin).then_some(path.as_path()),
    };
    let fragments = pending.iter().filter_map(|edit| match &edit.fragment {
        Fragment::From(from) if from != Path::new("-") => Some(from.as_path()),
        Fragment::From(_) | Fragment::Inline(_) => None,
    });
    let reserved: Vec<&Path> = named
        .iter()
        .map(PathBuf::as_path)
        .chain(project.map(|(config, _)| Path::new(config)))
        .chain(fragments)
        .chain(batch)
        .collect();
    new_outputs(command.output.as_deref(), plan)
        .and_then(|()| unreserved(command.output.as_deref(), plan, &reserved))
        .map_err(|failure| delivery::fail(route, failure))?;
    let request = request(pending).map_err(|failure| delivery::fail(route, failure))?;
    let mut names = None;
    let prepared = match project {
        None => editing::prepare(&request),
        Some((config, direct)) => {
            match query::project(config, ProjectRequest::Edit(request), *direct) {
                Err(failure) => return Err(delivery::fail(route, failure)),
                Ok(Err(error)) => Err(error),
                Ok(Ok(ProjectResponse::Edit(selected))) => match *selected {
                    Outcome::Ready(selection) => editing::bind(&selection).map(|bound| {
                        bound.map(|bound| {
                            names = Some(bound.names.map_err(NamesError::Analysis));
                            bound.batch
                        })
                    }),
                    Outcome::Unselected(unselected) => Ok(Outcome::Unselected(unselected)),
                    Outcome::Rejected(rejection) => Ok(Outcome::Rejected(rejection)),
                },
                Ok(Ok(other)) => unreachable!("an edit request answered {other:?}"),
            }
        }
    };
    let project_path = project.map(|(config, _)| config.as_str());
    let base = match (project_path, &base_file) {
        (Some(config), _) => Base::Project(config),
        (None, Some(file)) => Base::File(file),
        (None, None) => Base::Project(""),
    };
    let outcome = match &prepared {
        Err(error) => delivery::failure_with(PREPARED.operation, base, error, PREPARED.fields),
        Ok(Outcome::Unselected(unselected)) => {
            unselected_delivery(unselected, project_path, display)
        }
        Ok(Outcome::Rejected(rejection)) => rejected(rejection, project_path, display),
        Ok(Outcome::Ready(batch)) => {
            if let Some(plan) = plan
                && let Err(error) = batch.save(plan)
            {
                return Err(delivery::fail(
                    route,
                    Failure::new(
                        Code::WritePlan,
                        format!("{}: cannot save the plan: {error}", plan.display()),
                    ),
                ));
            }
            let names = names.as_ref().map(|names| Names { names, base });
            let preview = preview(batch, plan, names, display);
            return match (delivery::try_deliver(route, Ok(preview)), plan) {
                (Ok(()), _) => Ok(()),
                (Err(Undelivered::Outcome(delivered)), _) => Err(delivered),
                (Err(Undelivered::Write(failure)), Some(plan)) => {
                    Err(delivery::fail(route, plan_saved(failure, plan)))
                }
                (Err(Undelivered::Write(failure)), None) => Err(delivery::fail(route, failure)),
            };
        }
    };
    delivery::deliver(route, Ok(outcome))
}

/// A preview that could not be written after its plan was saved: the
/// failure names the plan and, where its path can be named exactly, the
/// command that applies it as `next`.
fn plan_saved(failure: Failure, plan: &Path) -> Failure {
    let failure =
        failure.reworded(|message| format!("{message}; the plan was saved to {}", plan.display()));
    match apply_command(plan) {
        Some(argv) => failure.with_next(argv),
        None => failure,
    }
}

/// The result (`--output`) and plan paths a command writes, each by the
/// flag that names it, which messages name as the registry spells it,
/// whichever alias was given.
fn outputs<'a>(output: Option<&'a str>, plan: Option<&'a Path>) -> Vec<(FlagId, &'a Path)> {
    output
        .map(|output| (FlagId::Output, Path::new(output)))
        .into_iter()
        .chain(plan.map(|plan| (FlagId::Plan, plan)))
        .collect()
}

/// Why an editing command refuses an output that exists or names a file it
/// reads or edits.
const NEW_FILES: &str = "no outcome may replace a file the command read or edits";

fn output_exists(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Refuse a result (`--output`) or plan path that exists, even as a
/// symbolic link to nothing: an editing command writes both only as new
/// files, so no outcome replaces a file it read, selected, or edits. The
/// refusal names the remedy, another path, and why (design, step 5,
/// "Refusal wording").
fn new_outputs(output: Option<&str>, plan: Option<&Path>) -> Result<(), Failure> {
    for (flag, path) in outputs(output, plan) {
        match output_exists(path) {
            Ok(true) => {
                return Err(Failure::new(
                    Code::Output,
                    format!(
                        "{flag} {} already exists; an edit command writes its result and plan only as new files; choose another path",
                        path.display()
                    ),
                )
                .with_why(NEW_FILES));
            }
            Ok(false) => {}
            Err(error) => {
                return Err(Failure::new(
                    Code::Output,
                    format!("{flag} {}: cannot be inspected: {error}", path.display()),
                ));
            }
        }
    }
    Ok(())
}

/// Refuse new result and plan paths that name one new file, or that would
/// create a file the command names, `reserved`, which may have been
/// removed since: so no outcome recreates a file it read or edits. Each
/// refusal names the remedy, another path, and why, as `new_outputs` does.
fn unreserved<'a>(
    output: Option<&'a str>,
    plan: Option<&'a Path>,
    reserved: &[&'a Path],
) -> Result<(), Failure> {
    let created = |flag: FlagId, path: &Path, names: &[&'a Path]| {
        editing::would_create(path, names).map_err(|error| {
            Failure::new(Code::Output, format!("{flag} {}: {error}", path.display()))
        })
    };
    let outputs = outputs(output, plan);
    if let [(flag, output), (_, plan)] = outputs[..]
        && created(flag, output, &[plan])?.is_some()
    {
        return Err(Failure::new(
            Code::Output,
            format!(
                "{} and {} name one file; choose another path",
                FlagId::Output,
                FlagId::Plan
            ),
        )
        .with_why("one file cannot hold both the result and the plan"));
    }
    for (flag, path) in outputs {
        if let Some(name) = created(flag, path, reserved)? {
            return Err(Failure::new(
                Code::Output,
                format!(
                    "{flag} {} names a file the command reads or edits, {}; choose another path",
                    path.display(),
                    name.display()
                ),
            )
            .with_why(NEW_FILES));
        }
    }
    Ok(())
}

/// The command that applies the plan saved at `plan`, or `None` when its
/// path is not Unicode and so cannot be named exactly.
fn apply_command(plan: &Path) -> Option<Vec<String>> {
    let plan = plan.to_str()?;
    let operand = if super::registry::is_help(plan) {
        format!("./{plan}")
    } else {
        plan.to_owned()
    };
    Some(vec!["tsparse".into(), FlagId::Apply.to_string(), operand])
}

/// A saved plan's path and, where it can be named exactly, the command
/// that applies it: `PLAN; apply it with: tsparse --apply PLAN`.
fn saved_plan(plan: &Path) -> String {
    match apply_command(plan) {
        Some(argv) => format!(
            "{}; apply it with: {}",
            paths::shown(plan),
            command_line::render(&argv)
        ),
        None => paths::shown(plan),
    }
}

/// Text and JSON share one order and budget. Ordinary edits still get
/// their own budget per file, even when prepared with --project.
struct Diffs<'a> {
    shown: Vec<(&'a PreparedFile, String)>,
    total: usize,
    returned: usize,
    files: usize,
    places: usize,
    cut: Vec<String>,
}

impl<'a> Diffs<'a> {
    fn new(batch: &'a PreparedBatch, display: &Display, name: impl Fn(&str) -> String) -> Self {
        let project = batch.project_request().is_some();
        let mut files: Vec<_> = batch
            .files()
            .iter()
            .filter(|f| !project || f.changes())
            .collect();
        if project {
            files.sort_by_key(|file| {
                if file.edits().iter().any(|e| e.operation.moves()) {
                    0
                } else if file
                    .edits()
                    .iter()
                    .any(|e| e.operation == Operation::ReceiveDeclaration)
                {
                    1
                } else {
                    2
                }
            });
        }
        let cap = display.cap(&DIFF_LINES);
        let limit = if project {
            display.cap(&EDIT_FILES).shown(files.len())
        } else {
            files.len()
        };
        let mut out = Self {
            shown: Vec::new(),
            total: 0,
            returned: 0,
            files: files.len(),
            places: 0,
            cut: Vec::new(),
        };
        for file in files {
            out.places += file.edits().len();
            let path = name(file.display());
            let mut diff = file.diff_of(&path);
            let lines = diff.split_inclusive('\n').count();
            out.total += lines;
            if out.shown.len() >= limit {
                continue;
            }
            let shown = if project {
                cap.shown(out.total) - out.returned
            } else {
                cap.shown(lines)
            };
            if shown < lines {
                diff.truncate(diff.split_inclusive('\n').take(shown).map(str::len).sum());
                if !project {
                    out.cut.push(path);
                }
            }
            out.returned += shown;
            out.shown.push((file, diff));
        }
        out
    }
}

fn record_cut(document: &mut Value, cap: delivery::Cap, total: usize, returned: usize) {
    if let Some(mut display) = cap.display(total, returned) {
        if let Some(Value::Object(others)) = document.get_mut("display").map(Value::take) {
            display.as_object_mut().expect("a display").extend(others);
        }
        document["display"] = display;
    }
}

enum NamesError {
    Analysis(AnalysisError),
    Service(Failure),
}

/// What a batch does to the names of its project.
#[derive(Clone, Copy)]
struct Names<'a> {
    /// Or why they could not be checked.
    names: &'a Result<NewNames, NamesError>,
    base: Base<'a>,
}

impl<'a> Names<'a> {
    /// Add to the document of a preview what `--check --project` has in its
    /// own, and the cut of its rows to `display`.
    fn name_in(self, document: &mut Value, cap: delivery::Cap) {
        let names = match self.names {
            Ok(names) => names,
            Err(error) => {
                document["nameProblems"] = Value::Null;
                document["notJudged"] = Value::Null;
                document["namesError"] = match error {
                    NamesError::Analysis(error) => {
                        delivery::failure_json(PREPARED.operation, self.base, error, &[])["error"]
                            .clone()
                    }
                    NamesError::Service(failure) => failure.error(),
                };
                return;
            }
        };
        let total = names.problems.len();
        let shown = cap.shown(total);
        let rows = names.problems[..shown].iter();
        let rows: Vec<Row> = rows.map(|row| Row::new(row, str::to_owned)).collect();
        document["nameProblems"] = json!(rows);
        document["notJudged"] = json!(NotJudged {
            names: names.unjudged,
            modules: &names.missing,
        });
        record_cut(document, cap, total, shown);
    }

    /// The rows, the notice on stderr and the count before any cut.
    /// A preview puts the count above the rows, a patch in its verdict.
    fn text(
        self,
        project: &Path,
        cap: delivery::Cap,
    ) -> Result<(&'a NewNames, usize, Text), String> {
        let names = self.names.as_ref().map_err(|error| {
            let why = match error {
                NamesError::Analysis(error) => delivery::failure_text(self.base, error),
                NamesError::Service(failure) => failure.text(),
            };
            format!("names were not checked: {why}")
        })?;
        let mut text = String::new();
        let rows = names.rows();
        let shown = cap.shown(rows.len());
        for row in &rows[..shown] {
            text.push_str(&check::text(project, row));
            text.push('\n');
        }
        if names.unjudged > 0 {
            text.push_str(&format!(
                "new names not judged: {} {}\n",
                names.unjudged,
                check::behind(&names.missing)
            ));
        }
        Ok((
            names,
            rows.len(),
            Text {
                body: text,
                notice: cap.notice(NEW_NAMES, rows.len(), shown),
            },
        ))
    }
}

/// The line over the rows of the names that an edit leaves unresolved.
const NEW_NAMES: &str = "new name problems";

fn notices(batch: &PreparedBatch) -> String {
    let mut rows = String::new();
    for notice in batch.notices() {
        rows.push_str(&paths::place(batch.project(), &notice.file));
        if let Some(at) = notice.position {
            rows.push_str(&format!(":{}:{}", at.line, at.column));
        }
        rows.push_str(&format!(" {}\n", paths::message(&notice.message)));
    }
    rows
}

/// The forms of a prepared batch: its edits, in a project what they do to its
/// names, and the diffs its cap shows.
fn preview<'a>(
    batch: &'a PreparedBatch,
    plan: Option<&'a Path>,
    names: Option<Names<'a>>,
    display: &'a Display,
) -> Delivery<'a> {
    let cap = display.cap(&DIFF_LINES);
    let files_cap = display.cap(&EDIT_FILES);
    let project_edit = batch.project_request().is_some();
    let names_cap = display.cap(&NEW_PROBLEMS);
    let renamed = batch
        .files()
        .iter()
        .flat_map(|f| f.edits())
        .filter(|e| {
            matches!(
                e.operation,
                Operation::RenameSymbol | Operation::RenameBinding
            )
        })
        .count();
    Delivery {
        code: 0,
        text_is_result: true,
        document: Box::new(move |writer, pretty| {
            let diffs = Diffs::new(batch, display, str::to_owned);
            let files: Vec<Value> = diffs
                .shown
                .iter()
                .map(|(file, diff)| {
                    json!({
                        "file": file.display(),
                        "path": file.path().to_str(),
                        "changed": file.changes(),
                        "edits": file.edits(),
                        "diff": diff,
                    })
                })
                .collect();
            let mut document = json!({
                "operation": "edit",
                "outcome": if batch.is_empty() { "no_change" } else { "preview" },
                "effect": "none",
                "validation": "syntax_and_edit_boundaries",
                "files": files,
                "plan": plan.and_then(Path::to_str),
            });
            if !batch.notices().is_empty() {
                document["notices"] = json!(batch.notices());
            }
            if renamed > 0 {
                document["verification"] =
                    json!({"renamed":renamed,"remaining":0,"scope":"references"});
            }
            if let Some(project) = batch.project() {
                document["project"] = json!(project.to_str());
            }
            if let Some(argv) = plan.and_then(apply_command) {
                document["next"] = json!({ "argv": argv });
            }
            record_cut(&mut document, cap, diffs.total, diffs.returned);
            if project_edit {
                document["counts"] = json!({"files":diffs.files,"places":diffs.places});
                record_cut(&mut document, files_cap, diffs.files, diffs.shown.len());
            }
            if let Some(names) = names {
                names.name_in(&mut document, names_cap);
            }
            write_document(writer, &document, pretty)
        }),
        text: Some(Box::new(move || {
            let mut notice = String::new();
            let diffs = Diffs::new(batch, display, |file| paths::place(batch.project(), file));
            let mut text = String::new();
            if renamed > 0 {
                text.push_str(&format!(
                    "Verified {renamed} renamed references, 0 remaining in the selected group\n"
                ));
            }
            if project_edit {
                text.push_str(&format!(
                    "{} {} in {} {}\n",
                    diffs.places,
                    if diffs.places == 1 { "place" } else { "places" },
                    diffs.files,
                    if diffs.files == 1 { "file" } else { "files" }
                ));
            }
            for (file, _) in &diffs.shown {
                let place = paths::place(batch.project(), file.display());
                if project_edit {
                    let count = file.edits().len();
                    text.push_str(&format!(
                        "{place}  {count} place{}\n",
                        if count == 1 { "" } else { "s" }
                    ));
                    continue;
                }
                for edit in file.edits() {
                    let anchor = edit.site.anchor;
                    text.push_str(&format!(
                        "{place}:{}:{}: {} {} {}",
                        anchor.line,
                        anchor.column,
                        edit.operation.as_str(),
                        edit.site.kind,
                        edit.site.label
                    ));
                    if let Some(selector) = &edit.site.selector {
                        text.push_str(&format!(" ({selector})"));
                    }
                    let range = edit.site.range;
                    match edit.operation {
                        Operation::ReplaceBody => {
                            if let Some(change) = edit.changes.first() {
                                text.push_str(&format!(
                                    ": body {}:{}-{}:{}",
                                    change.start.line,
                                    change.start.column,
                                    change.end.line,
                                    change.end.column
                                ));
                            }
                        }
                        Operation::InsertMember
                        | Operation::ReplaceMember
                        | Operation::DeleteMember => {}
                        Operation::ReplaceDeclaration
                        | Operation::ReplaceText
                        | Operation::DeleteDeclaration => {}
                        Operation::MoveDeclaration
                        | Operation::MoveForward
                        | Operation::InsertImports
                        | Operation::ReceiveDeclaration
                        | Operation::RemoveReexport
                        | Operation::Repoint => {}
                        Operation::RenameSymbol | Operation::RenameBinding => {}
                        Operation::AddImport | Operation::RemoveImport => {}
                        Operation::InsertAfter => {
                            text.push_str(&format!(
                                ": after the statement at {}:{}-{}:{}",
                                range.start.line,
                                range.start.column,
                                range.end.line,
                                range.end.column
                            ));
                        }
                    }
                    text.push('\n');
                }
            }
            text.push_str(&notices(batch));
            if batch.is_empty() {
                text.push_str("no change: the edits leave every file as it is\n");
            } else {
                if let (Some(names), Some(project)) = (names, batch.project()) {
                    match names.text(project, names_cap) {
                        Ok((_, total, rows)) => {
                            if total > 0 {
                                text.push_str(&format!("{NEW_NAMES}: {total}\n"));
                            }
                            text.push_str(&rows.body);
                            notice = rows.notice;
                        }
                        Err(reason) => text.push_str(&format!("{reason}\n")),
                    }
                }
                text.push_str(match names.is_some_and(|names| names.names.is_ok()) {
                    true => "validated: syntax, edit boundaries and names; not type-checked\n",
                    false => "validated: syntax and edit boundaries; not type-checked\n",
                });
                for (_, diff) in &diffs.shown {
                    text.push_str(diff);
                }
            }
            match plan {
                Some(plan) => text.push_str(&format!("plan: {}", saved_plan(plan))),
                None => text.push_str(&format!(
                    "preview only: save a plan with {} PLAN to apply it",
                    FlagId::Plan
                )),
            }
            if project_edit {
                files_cap.end(&mut text, diffs.files, diffs.shown.len(), None, None);
                cap.end(
                    &mut text,
                    diffs.total,
                    diffs.returned,
                    None,
                    Some("git diff shows tracked changes after --apply"),
                );
            } else {
                let scope = format!("in {}", diffs.cut.join(", "));
                let note = plan.map(|plan| {
                    format!(
                        "the plan {} holds the complete proposed text",
                        paths::shown(plan)
                    )
                });
                cap.end(
                    &mut text,
                    diffs.total,
                    diffs.returned,
                    Some(&scope),
                    note.as_deref(),
                );
            }
            Text { notice, body: text }
        })),
    }
}

/// An edit's selection that matched no site or several, as `show` gives
/// it.
fn unselected_delivery<'a>(
    unselected: &'a Unselected,
    project: Option<&'a str>,
    display: &Display,
) -> Delivery<'a> {
    let show = Show {
        project: project.map(PathBuf::from),
        file: unselected.file.clone(),
        query: unselected.query.clone(),
        outcome: unselected.outcome.clone(),
        suggestions: Vec::new(),
        close: Vec::new(),
        head: None,
        sources: Vec::new(),
    };
    let edit = unselected.edit;
    let document = {
        let mut document = navigation::show_json(&show, display, project);
        document["operation"] = json!("edit");
        document["effect"] = json!("none");
        document["edit"] = json!(edit);
        document
    };
    let show = Show {
        project: project.map(paths::project),
        ..show
    };
    let text = format!(
        "edit {}: {}",
        edit + 1,
        navigation::show_text(&show, display, project)
    );
    Delivery {
        code: delivery::UNSELECTED,
        text_is_result: false,
        document: Box::new(move |writer, pretty| write_document(writer, &document, pretty)),
        text: delivery::text(move || text),
    }
}

/// A rejected batch of edits in files, or in the project `config` names.
fn rejected<'a>(
    rejection: &'a Rejection,
    config: Option<&'a str>,
    display: &'a Display,
) -> Delivery<'a> {
    let users = display.cap(&EDIT_USERS);
    let count = if rejection.kind == RejectionKind::RemainingUses {
        rejection.message.lines().skip(1).count()
    } else {
        0
    };
    let shown = users.shown(count);
    let message = move || {
        if shown < count {
            rejection
                .message
                .lines()
                .take(shown + 1)
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            rejection.message.clone()
        }
    };
    Delivery {
        text_is_result: false,
        code: delivery::REJECTED,
        document: Box::new(move |writer, pretty| {
            let mut document = json!({
                "operation": "edit",
                "outcome": "rejected",
                "effect": "none",
                "error": rejection,
            });
            document["error"]["message"] = json!(message());
            record_cut(&mut document, users, count, shown);
            write_document(writer, &document, pretty)
        }),
        text: delivery::text(move || {
            let mut text = String::new();
            if let Some(file) = &rejection.file {
                text.push_str(&paths::place(config.map(paths::project).as_deref(), file));
                if let Some(position) = rejection.position {
                    text.push_str(&format!(":{}:{}", position.line, position.column));
                }
                text.push_str(": ");
            }
            if let Some(edit) = rejection.edit {
                text.push_str(&format!("edit {}: ", edit + 1));
            }
            text.push_str(&paths::message(&message()));
            users.end(&mut text, count, shown, None, None);
            if let Some(config) = config
                && !rejection.gaps.is_empty()
            {
                let (lines, notice) =
                    super::gaps::text(&paths::project(config), &rejection.gaps, display);
                text.push_str(&lines);
                text.push_str(&notice);
            }
            if let Some((position, line)) = &rejection.proposed {
                text.push_str(&format!(
                    "\n  proposed line {}, column {}: {line}",
                    position.line, position.column
                ));
            }
            text
        }),
    }
}

fn apply(command: &EditCommand, plan: &Path) -> Result<(), Delivered> {
    let route = command.route(UNAPPLIED);
    let output = command.output.as_deref();
    let loaded = PreparedBatch::load(plan);
    let recorded: Option<Vec<&Path>> = match &loaded {
        Ok(batch) => Some(batch.names()),
        Err(error) => {
            (error.names.as_ref()).map(|names| names.iter().map(PathBuf::as_path).collect())
        }
    };
    new_outputs(output, None).map_err(|failure| delivery::fail(route, failure))?;
    let Some(recorded) = recorded else {
        // Which files a plan that cannot be read or decoded names is
        // unknown, so no output may be created for it.
        let error = loaded.expect_err("only a plan that failed to load has unknown names");
        return match output {
            Some(output) => Err(delivery::diagnostic(
                delivery::load_failure_code(error.kind),
                &format!(
                    "{}\nthe result is not written to {output}: the plan's file names cannot be read, so it could be one of them{}",
                    load_text(&error),
                    plan_help_line(&error)
                ),
            )),
            None => delivery::deliver(route, Ok(load_failure(&error))),
        };
    };
    unreserved(output, None, &[&[plan][..], &recorded].concat())
        .map_err(|failure| delivery::fail(route, failure))?;
    let batch = match loaded {
        Ok(batch) => batch,
        Err(error) => {
            return match delivery::try_deliver(route, Ok(load_failure(&error))) {
                Ok(()) => Ok(()),
                Err(Undelivered::Outcome(delivered)) => Err(delivered),
                Err(Undelivered::Write(failure)) => Err(delivery::fail(
                    route,
                    unwritten(failure).with_undelivered(load_text(&error)),
                )),
            };
        }
    };
    if batch.patch().is_some() {
        return patch::present(route, &batch, None, Some(&batch.apply()), None);
    }
    let applied = batch.apply();
    match delivery::try_deliver(route, Ok(applied_delivery(&applied, &batch, plan))) {
        Ok(()) => Ok(()),
        Err(Undelivered::Outcome(delivered)) => Err(delivered),
        Err(Undelivered::Write(failure)) => {
            Err(delivery::fail(route, undelivered(&applied, failure)))
        }
    }
}

/// A write failure beside an outcome it must not hide.
fn unwritten(failure: Failure) -> Failure {
    failure.reworded(|message| format!("the result could not be written: {message}"))
}

/// The failure of an apply whose result could not be written: the write
/// failure, then the outcome as the text result gives it (its failure,
/// files, retained originals, and leftovers), so none is lost.
fn undelivered(applied: &Applied, failure: Failure) -> Failure {
    match applied.effect {
        Effect::NoChange => failure,
        _ => unwritten(failure).with_undelivered(applied_text(applied)),
    }
}

/// The command that prints `--apply`'s help, which says a plan is what
/// `--plan` saved, for a plan whose text does not decode as one; `None` for
/// any other load failure, which that help could not fix.
fn plan_help(error: &LoadError) -> Option<Vec<String>> {
    (error.kind == LoadErrorKind::Malformed && error.names.is_none())
        .then(|| help::help_argv(OperationId::Apply.operation()))
}

/// `plan_help` as the text's last line, or nothing.
fn plan_help_line(error: &LoadError) -> String {
    match plan_help(error) {
        Some(argv) => format!("\n  next: {}", command_line::render(&argv)),
        None => String::new(),
    }
}

/// A plan's load failure as text.
fn load_text(error: &LoadError) -> String {
    format!(
        "{}: {}",
        paths::shown(&error.path),
        paths::message(&error.message)
    )
}

fn load_failure(error: &LoadError) -> Delivery<'_> {
    Delivery {
        text_is_result: false,
        code: delivery::load_failure_code(error.kind),
        document: Box::new(move |writer, pretty| {
            let mut document = json!({
                "operation": "apply",
                "outcome": "error",
                "effect": "unchanged",
                "error": error,
            });
            if let Some(argv) = plan_help(error) {
                document["error"]["next"] = json!({ "argv": argv });
            }
            write_document(writer, &document, pretty)
        }),
        text: delivery::text(move || format!("{}{}", load_text(error), plan_help_line(error))),
    }
}

fn retry(batch: &PreparedBatch, plan: &Path) -> io::Result<Option<String>> {
    let (Some(request), Some(config), Some(plan)) = (
        batch.project_request().and_then(batch::recorded),
        batch.project().and_then(Path::to_str),
        plan.to_str(),
    ) else {
        return Ok(None);
    };
    let input = command_line::render(&["printf", r"%s\n", &request]);
    let mut next = format!(
        "{}{}.new",
        if plan.starts_with('-') { "./" } else { "" },
        plan
    );
    while output_exists(Path::new(&next))? {
        next.push_str(".new");
    }
    let command = command_line::render(&[
        "tsparse",
        "--edit-batch",
        "-",
        "--project",
        config,
        "--plan",
        &next,
    ]);
    Ok(Some(format!("{input} | {command}")))
}

fn applied_delivery<'a>(
    applied: &'a Applied,
    batch: &'a PreparedBatch,
    plan: &'a Path,
) -> Delivery<'a> {
    let next = || {
        if applied.effect == Effect::Unchanged {
            retry(batch, plan)
        } else {
            Ok(None)
        }
    };

    let report = applied.effect == Effect::Applied && !batch.notices().is_empty();
    Delivery {
        code: delivery::applied_code(applied),
        text_is_result: delivery::applied_code(applied) == 0,
        document: Box::new(move |writer, pretty| {
            let outcome = match applied.effect {
                Effect::Applied => "applied",
                Effect::NoChange => "no_change",
                _ => "error",
            };
            let mut document = json!({
                "operation": "apply",
                "outcome": outcome,
                "effect": applied.effect,
                "files": applied.files,
                "leftovers": applied.leftovers,
            });
            if report {
                document["notices"] = json!(batch.notices());
            }
            if let Some(failure) = &applied.failure {
                document["error"] = json!(failure);
                match next() {
                    Ok(Some(command)) => document["next"] = json!({"command":command}),
                    Ok(None) => {}
                    Err(e) => document["nextError"] = json!(e.to_string()),
                }
            }
            write_document(writer, &document, pretty)
        }),
        text: delivery::text(move || {
            let mut text = if report {
                notices(batch)
            } else {
                String::new()
            };
            text.push_str(&applied_text(applied));
            match next() {
                Ok(Some(command)) => {
                    text.push_str(&format!("\nprepare a new plan with\n{command}"))
                }
                Ok(None) => {}
                Err(e) => text.push_str(&format!("\ncannot choose a new plan path: {e}")),
            }
            text
        }),
    }
}

/// An apply's outcome as text: what happened to each file, the failure,
/// retained originals, and leftovers.
fn applied_text(applied: &Applied) -> String {
    let mut lines: Vec<String> = Vec::new();
    let path = |path: &Path| paths::shown(path);
    match applied.effect {
        Effect::NoChange => lines.push("no change: the plan leaves every file as it is".into()),
        Effect::Applied => {
            let changed: Vec<String> = applied
                .files
                .iter()
                .filter(|file| matches!(file.state, FileState::Replaced | FileState::Created))
                .map(|file| path(&file.path))
                .collect();
            let shown = changed.len().min(EDIT_FILES.default);
            lines.push(format!("applied: {} changed", changed[..shown].join(", ")));
            if shown < changed.len() {
                lines.push(format!(
                    "… {} more files. See git diff for tracked changes.",
                    changed.len() - shown
                ));
            }
        }
        Effect::Unchanged | Effect::RolledBack | Effect::RecoveryRequired => {
            if let Some(failure) = &applied.failure {
                lines.push(format!(
                    "{}: {}",
                    path(&failure.path),
                    paths::message(&failure.message)
                ));
            }
            lines.push(match applied.effect {
                Effect::Unchanged => "no file was changed".into(),
                Effect::RolledBack => "every changed file was restored".into(),
                _ => "recovery required: some files could not be restored".into(),
            });
            for file in &applied.files {
                if let FileState::RemovalRequired { observed } = &file.state {
                    lines.push(format!(
                        "{} holds {observed}; no file existed before",
                        path(&file.path)
                    ));
                }
                if let FileState::RecoveryRequired { observed, original } = &file.state {
                    lines.push(format!(
                        "{} holds {observed}; its original is kept at {}",
                        path(&file.path),
                        path(original)
                    ));
                }
            }
        }
    }
    leftover_warnings(applied, &mut lines);
    lines.join("\n")
}

fn leftover_warnings(applied: &Applied, lines: &mut Vec<String>) {
    for leftover in &applied.leftovers {
        lines.push(format!(
            "warning: could not remove {}: {}",
            paths::shown(&leftover.path),
            paths::message(&leftover.message)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use typescript_parser::editing::{ApplyFailure, ApplyFailureKind, FileOutcome, Leftover};

    fn outcome(effect: Effect, states: [FileState; 2], leftovers: Vec<Leftover>) -> Applied {
        let [a, b] = states;
        Applied {
            effect,
            failure: (effect != Effect::Applied).then(|| ApplyFailure {
                kind: ApplyFailureKind::Io,
                message: "injected rename failure".into(),
                path: "/p/b.ts".into(),
            }),
            files: vec![
                FileOutcome {
                    path: "/p/a.ts".into(),
                    display: "a.ts".into(),
                    state: a,
                },
                FileOutcome {
                    path: "/p/b.ts".into(),
                    display: "b.ts".into(),
                    state: b,
                },
            ],
            leftovers,
        }
    }

    #[test]
    fn every_effect_is_reported_as_itself_even_when_the_result_cannot_be_written() {
        let recovery = outcome(
            Effect::RecoveryRequired,
            [
                FileState::RecoveryRequired {
                    observed: "the edited file".into(),
                    original: "/p/.a.ts.tsparse-1-1.orig".into(),
                },
                FileState::Unchanged,
            ],
            vec![],
        );
        let rolled_back = outcome(
            Effect::RolledBack,
            [FileState::Restored, FileState::Unchanged],
            vec![],
        );
        let applied = outcome(
            Effect::Applied,
            [FileState::Replaced, FileState::Replaced],
            vec![Leftover {
                path: "/p/.a.ts.tsparse-1-2.orig".into(),
                message: "busy".into(),
            }],
        );
        let unchanged = outcome(
            Effect::Unchanged,
            [FileState::Unchanged, FileState::Unchanged],
            vec![Leftover {
                path: "/p/.b.ts.tsparse-1-3.new".into(),
                message: "busy".into(),
            }],
        );
        for (applied, code, says, never) in [
            (
                &recovery,
                2,
                "recovery required: some files could not be restored\n/p/a.ts holds the edited file; its original is kept at /p/.a.ts.tsparse-1-1.orig",
                "applied:",
            ),
            (
                &rolled_back,
                2,
                "/p/b.ts: injected rename failure\nevery changed file was restored",
                "applied:",
            ),
            (
                &applied,
                0,
                "applied: /p/a.ts, /p/b.ts changed\nwarning: could not remove /p/.a.ts.tsparse-1-2.orig: busy",
                "restored",
            ),
            (
                &unchanged,
                2,
                "no file was changed\nwarning: could not remove /p/.b.ts.tsparse-1-3.new: busy",
                "applied:",
            ),
        ] {
            let text = applied_text(applied);
            assert!(text.contains(says) && !text.contains(never), "{text}");
            assert_eq!(delivery::applied_code(applied), code, "{text}");
            let failure = undelivered(
                applied,
                Failure::new(Code::WriteOutput, "out: Is a directory"),
            );
            assert_eq!(delivery::category_code(failure.category()), 2);
            assert_eq!(
                failure.text(),
                format!(
                    "write.output: the result could not be written: out: Is a directory\n{text}"
                )
            );
        }
    }

    /// A directory holding a file whose `start` body an edit replaces, and
    /// the new body as `body.ts`.
    #[cfg(unix)]
    fn edited_file(name: &str) -> (PathBuf, PathBuf) {
        let directory = std::env::temp_dir().join(format!(
            "tsparse-plan-command-{name}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("host.ts");
        std::fs::write(&file, "function start() {\n  return 1;\n}\n").unwrap();
        std::fs::write(directory.join("body.ts"), "{ return 2; }").unwrap();
        (directory, file)
    }

    /// A plan path that is not Unicode cannot be named exactly: the preview
    /// shows it lossily, holds `null` where it would name it, and prints no
    /// command for it.
    #[cfg(unix)]
    #[test]
    fn a_plan_path_that_is_not_unicode_is_never_rendered_into_a_command() {
        use std::os::unix::ffi::OsStrExt;
        let (directory, file) = edited_file("preview");
        let prepared = editing::prepare(&EditRequest {
            edits: vec![Edit {
                operation: Operation::ReplaceBody,
                target: ShowQuery::Name {
                    name: "start".into(),
                    file: Some(file),
                },
                fragment: "{ return 2; }".into(),
            }],
        });
        std::fs::remove_dir_all(&directory).unwrap();
        let Ok(Outcome::Ready(batch)) = prepared else {
            panic!("the edit does not prepare");
        };
        let plan = Path::new(std::ffi::OsStr::from_bytes(b"plan-\xff.json"));
        let display = Display::new(
            OperationId::ReplaceBody.operation(),
            delivery::Limit::Default,
            false,
            vec!["tsparse".into()],
        );
        let text = (preview(&batch, Some(plan), None, &display).text.unwrap())().body;
        assert!(text.ends_with("\nplan: plan-\u{FFFD}.json"), "{text}");
        let mut document = Vec::new();
        (preview(&batch, Some(plan), None, &display).document)(&mut document, false).unwrap();
        let document: Value = serde_json::from_slice(&document).unwrap();
        assert_eq!(document["plan"], Value::Null);
        assert_eq!(document.get("next"), None, "{document}");
    }

    /// The same holds for the failure of a preview that cannot be written
    /// after its plan was saved: it names the plan lossily, with no `next`,
    /// and the command saves such a plan where the file system can.
    #[cfg(unix)]
    #[test]
    fn a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command() {
        use std::os::unix::ffi::OsStrExt;
        let unwritten = Failure::new(Code::WriteOutput, "out.json: Is a directory");
        let failure = plan_saved(
            unwritten,
            Path::new(std::ffi::OsStr::from_bytes(b"plan-\xff.json")),
        );
        assert_eq!(
            failure.text(),
            "write.output: out.json: Is a directory; the plan was saved to plan-\u{FFFD}.json"
        );
        assert_eq!(failure.error().get("next"), None);
        let named = plan_saved(
            Failure::new(Code::WriteOutput, "out.json: Is a directory"),
            Path::new("my plan.json"),
        );
        assert_eq!(
            named.text(),
            "write.output: out.json: Is a directory; the plan was saved to my plan.json\n  next: tsparse --apply 'my plan.json'"
        );
        let (directory, file) = edited_file("unwritten");
        let plan = directory.join(std::ffi::OsStr::from_bytes(b"plan-\xff.json"));
        if let Err(error) = std::fs::write(&plan, "") {
            std::fs::remove_dir_all(&directory).unwrap();
            // Apple file systems refuse names that are not UTF-8 with EILSEQ.
            if !(cfg!(target_vendor = "apple") && error.raw_os_error() == Some(92)) {
                panic!("{error}");
            }
            eprintln!(
                "SKIP a_saved_plan_whose_path_is_not_unicode_is_named_lossily_without_a_command: the file system refuses names that are not UTF-8 ({error})"
            );
            return;
        }
        std::fs::remove_file(&plan).unwrap();
        let output = directory.join("missing/out.json");
        let result = run(EditCommand {
            action: EditAction::Prepare {
                source: EditSource::One {
                    operation: Operation::ReplaceBody,
                    target: ShowQuery::Name {
                        name: "start".into(),
                        file: Some(file),
                    },
                    from: directory.join("body.ts"),
                },
                project: None,
                plan: Some(plan.clone()),
            },
            format: delivery::Format::Json,
            pretty: false,
            output: Some(output.to_str().unwrap().into()),
            display: Display::new(
                OperationId::ReplaceBody.operation(),
                delivery::Limit::Default,
                true,
                vec!["tsparse".into()],
            ),
        });
        let saved = plan.exists();
        std::fs::remove_dir_all(&directory).unwrap();
        assert_eq!(result.map_err(|delivered| delivered.code()), Err(2));
        assert!(saved);
    }
}
