//! Patch input and presentation, also for --apply of a saved patch.

use super::*;
use crate::cli::references::{count, spelled};
use typescript_parser::editing::patch::{Patch, PreparedPatch, Refusal, Row, RowAction};
use typescript_parser::navigation::UNSELECTED_LINES;

pub(super) const DOCUMENTS: Documents = Documents {
    operation: "apply-patch",
    fields: &[("effect", "unchanged")],
};

pub(super) fn run(
    command: &EditCommand,
    input: &Path,
    plan: Option<&Path>,
    project: Option<&str>,
) -> Result<(), Delivered> {
    let route = command.route(DOCUMENTS);
    let output = route.output;
    new_outputs(output, plan).map_err(|failure| delivery::fail(route, failure))?;
    let text = batch::read_input(input).map_err(|failure| delivery::fail(route, failure))?;
    let request = Patch::parse(&text).map_err(|message| {
        let failure = Failure::new(Code::Patch, message)
            .with_next(help::help_argv(OperationId::ApplyPatch.operation()));
        delivery::fail(
            Route {
                output: None,
                ..route
            },
            failure,
        )
    })?;
    let reserved: Vec<_> = request
        .paths()
        .chain(project.map(Path::new))
        .chain((input != Path::new("-")).then_some(input))
        .collect();
    unreserved(output, plan, &reserved).map_err(|failure| delivery::fail(route, failure))?;
    let prepared = request
        .prepare()
        .map_err(|error| delivery::fail(route, Failure::new(Code::Read, error.to_string())))?;
    let batch = match prepared {
        Err(refusal) => return delivery::deliver(route, Ok(refused(&refusal))),
        Ok(batch) => batch,
    };
    let before = project.map(|config| {
        let files = batch.changed_paths();
        let names = ask(config, ProjectRequest::NamesBefore(files.clone())).map(|response| {
            let ProjectResponse::NamesBefore(before) = response else {
                unreachable!("names before an edit")
            };
            batch.name_comparison(*before)
        });
        (config, files, names)
    });
    let applied = plan.is_none().then(|| batch.apply());
    // Preview before saving a plan that might itself be in an included directory.
    let report = before
        .filter(|_| {
            applied
                .as_ref()
                .is_none_or(|a| matches!(a.effect, Effect::Applied | Effect::NoChange))
        })
        .map(|(config, files, before)| {
            let display = command.display.patch_names(config, &files);
            let names = match (plan, before) {
                (Some(_), before) => before.and_then(|before| {
                    batch
                        .preview_names(Path::new(config), &before)
                        .map_err(NamesError::Analysis)
                }),
                (None, Ok(before)) => {
                    ask(config, ProjectRequest::NewNames(Box::new(before))).map(|response| {
                        let ProjectResponse::NewNames(names) = response else {
                            unreachable!("names after an edit")
                        };
                        *names
                    })
                }
                // The patch may have repaired the project. Refresh the service
                // even though there is no baseline to compare it with.
                (None, Err(error)) => ask(config, ProjectRequest::CheckLoad).and(Err(error)),
            };
            Report {
                config,
                names,
                display,
            }
        });
    if let Some(plan) = plan {
        batch.save(plan).map_err(|error| {
            delivery::fail(
                route,
                Failure::new(
                    Code::WritePlan,
                    format!("{}: cannot save the plan: {error}", plan.display()),
                ),
            )
        })?;
    }
    present(route, &batch, plan, applied.as_ref(), report.as_ref())
}

fn ask(config: &str, request: ProjectRequest) -> Result<ProjectResponse, NamesError> {
    query::project(config, request, false)
        .map_err(NamesError::Service)?
        .map_err(NamesError::Analysis)
}

pub(super) struct Report<'a> {
    config: &'a str,
    names: Result<NewNames, NamesError>,
    display: Display,
}

impl Report<'_> {
    fn names(&self) -> Names<'_> {
        Names {
            names: &self.names,
            base: Base::Project(self.config),
        }
    }
}

fn refused(rejected: &Refusal) -> Delivery<'_> {
    Delivery {
        code: delivery::patch_failure_code(rejected),
        text_is_result: false,
        text: delivery::text(|| failure_text(rejected)),
        document: Box::new(move |writer, pretty| {
            write_document(
                writer,
                &json!({
                    "operation": DOCUMENTS.operation, "effect": "unchanged", "outcome": "rejected",
                    "total": rejected.total, "problems": rejected.problems,
                }),
                pretty,
            )
        }),
    }
}

fn failure_text(rejected: &Refusal) -> String {
    let mut lines = Vec::new();
    let mut remaining = UNSELECTED_LINES;
    let mut omitted = 0;
    let mut numbers = std::collections::BTreeSet::new();
    for problem in &rejected.problems {
        numbers.insert(problem.change);
        let file = paths::shown(&problem.file);
        let here = problem.position.map_or_else(
            || file.clone(),
            |at| format!("{file}:{}:{}", at.line, at.column),
        );
        lines.push(format!(
            "{here}: change {}: {}",
            problem.change,
            paths::message(&problem.message)
        ));
        for place in &problem.places {
            let at = place.position;
            let hint = match &place.header {
                Some(header) => format!("@@ {header}"),
                None => "add more context lines".into(),
            };
            lines.push(format!("{file}:{}:{} {hint}", at.line, at.column));
        }
        for current in &problem.closest {
            if remaining == 0 {
                omitted += 1;
                continue;
            }
            let mark = if current.differs { '!' } else { ' ' };
            lines.push(format!("  {mark} {} | {}", current.line, current.text));
            remaining -= 1;
        }
    }
    if omitted > 0 {
        lines.push(format!(
            "{omitted} more source lines; --json includes all closest lines"
        ));
    }
    let failed = numbers.len();
    let verb = if failed == 1 { "does" } else { "do" };
    lines.push(format!(
        "unchanged: {failed} of {} {verb} not apply; nothing was written",
        count(rejected.total, "change", "changes")
    ));
    lines.join("\n")
}

pub(super) fn present(
    route: Route,
    batch: &PreparedBatch,
    plan: Option<&Path>,
    applied: Option<&Applied>,
    report: Option<&Report>,
) -> Result<(), Delivered> {
    let patch = batch.patch().expect("prepared patch");
    let code = applied.map_or(0, delivery::applied_code);
    let text = || answer(patch, plan, applied, report);
    let outcome = Delivery {
        code,
        text_is_result: code == 0,
        text: Some(Box::new(text)),
        document: Box::new(|writer, pretty| {
            let mut doc = json!({
                "operation": route.operation,
                "changes": patch.changes, "unchecked": patch.unchecked,
                "diffs": batch.files().iter().map(|file| json!({"file": file.path(),"diff":file.diff()})).collect::<Vec<_>>(),
            });
            if let Some(report) = report {
                doc["project"] = json!(paths::project(report.config));
                if let Ok(names) = &report.names {
                    doc["filesOutside"] = json!(names.files_outside);
                    doc["checkedFiles"] = json!(names.checked_files);
                    doc["wholeProject"] = json!(names.whole_project);
                }
                report
                    .names()
                    .name_in(&mut doc, report.display.cap(&NEW_PROBLEMS));
            }
            if let Some(applied) = applied {
                doc["effect"] = json!(applied.effect);
                doc["outcome"] = if code == 0 {
                    json!(applied.effect)
                } else {
                    json!("error")
                };
                doc["files"] = json!(applied.files);
                doc["leftovers"] = json!(applied.leftovers);
                if let Some(error) = &applied.failure {
                    doc["error"] = json!(error);
                }
            } else if let Some(plan) = plan {
                doc["effect"] = json!("none");
                doc["outcome"] = json!("preview");
                doc["plan"] = json!(plan);
                doc["next"] = json!({"argv": apply_command(plan)});
            }
            write_document(writer, &doc, pretty)
        }),
    };
    match delivery::try_deliver(route, Ok(outcome)) {
        Ok(()) => Ok(()),
        Err(Undelivered::Outcome(delivered)) => Err(delivered),
        Err(Undelivered::Write(failure)) => Err(delivery::fail(
            route,
            match plan {
                Some(plan) => plan_saved(failure, plan),
                None => unwritten(failure).with_undelivered(text().body),
            },
        )),
    }
}

fn answer(
    patch: &PreparedPatch,
    plan: Option<&Path>,
    applied: Option<&Applied>,
    report: Option<&Report>,
) -> Text {
    let mut lines = Vec::new();
    if let Some(applied) = applied {
        match applied.effect {
            Effect::NoChange | Effect::Applied => leftover_warnings(applied, &mut lines),
            effect => {
                return format!(
                    "{}\n{}: patch failed",
                    applied_text(applied),
                    spelled(effect)
                )
                .into();
            }
        }
    }
    let mut verdict = String::new();
    let mut notice = String::new();
    let mut problems = String::new();
    if let Some(report) = report {
        match report.names().text(
            &paths::project(report.config),
            report.display.cap(&NEW_PROBLEMS),
        ) {
            Ok((names, total, rows)) => {
                notice = rows.notice;
                problems = rows.body;
                if total > 0 || names.checked_files > 0 {
                    verdict = format!(
                        "; {}",
                        count(total, "new name problem", "new name problems")
                    );
                } else if names.whole_project {
                    verdict = "; no new name problems across the project".into();
                }
                if names.files_outside > 0 {
                    verdict.push_str(&format!("; {}", check::files_outside(names.files_outside)));
                }
            }
            Err(reason) => verdict = format!("; {}", reason.lines().collect::<Vec<_>>().join(" ")),
        }
    }
    if applied.is_some_and(|a| a.effect == Effect::NoChange) {
        return format!("no change: the patch leaves every file as it is{verdict}").into();
    }
    lines.extend(patch.changes.iter().map(row));
    let mut result = format!(
        "{} in {}",
        count(patch.changes.len(), "change", "changes"),
        count(patch.files, "file", "files")
    );
    if patch.unchecked < patch.files {
        result.push_str("; syntax ok");
    }
    if patch.unchecked > 0 {
        result.push_str(&format!(
            "; {} not checked",
            count(patch.unchecked, "file", "files")
        ));
    }
    lines.extend(problems.lines().map(str::to_owned));
    result.push_str(&verdict);
    lines.push(match plan {
        Some(plan) => format!("planned: {result}; {}", saved_plan(plan)),
        None => format!("applied: {result}"),
    });
    Text {
        notice,
        body: lines.join("\n"),
    }
}

fn row(row: &Row) -> String {
    let file = paths::shown(&row.file);
    let (added, removed) = (row.added, row.removed);
    let mut text = match row.action {
        RowAction::Add => format!("{file} added +{added}"),
        RowAction::Delete => format!("{file} deleted -{removed}"),
        RowAction::Move => format!(
            "{file} moved to {} +{added} -{removed}",
            paths::shown(row.to.as_ref().expect("move destination"))
        ),
        RowAction::Update => {
            let at = row.position.expect("update position");
            let declaration = row
                .declaration
                .as_ref()
                .map_or(String::new(), |name| format!(" {name}"));
            format!(
                "{file}:{}:{}{declaration} +{added} -{removed}",
                at.line, at.column
            )
        }
    };
    if !row.checked {
        text.push_str(" not checked");
    }
    text
}

/// The part of a change row after FILE:LINE:COLUMN. A row without a
/// declaration selects nothing, including a JavaScript text change.
pub(in crate::cli) fn changed_row(words: &str) -> Option<Option<&str>> {
    let words = words.strip_suffix(" not checked").unwrap_or(words);
    let (rest, removed) = words.rsplit_once(" -")?;
    removed.parse::<usize>().ok()?;
    let (label, added) = rest.rsplit_once(' ').unwrap_or(("", rest));
    added.strip_prefix('+')?.parse::<usize>().ok()?;
    Some((!label.is_empty()).then_some(label))
}
