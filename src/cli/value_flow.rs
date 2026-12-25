//! Runtime relationship presentation; delivery owns channels, files and exits.
//!
//! The library's answer is whole; this owner shows at most the caps of its
//! results, of its unknowns, of the steps of each path it shows, and of an
//! ambiguous selection's candidates (`super::delivery::Cap`), and says so.
//! A cut keeps the first items in the answer's own order (results and
//! unknowns by location, then kind; a path's steps from its start) and
//! changes nothing else: the header's counts, the outcome and the exit code
//! are the whole answer's.
use super::delivery::{self, Cap, Delivery, Display, write_displayed, write_document};
use super::paths::{self, place};
use super::registry::{CANDIDATES, RESULTS, STEPS, UNKNOWNS};
use serde_json::{Value, json};
use std::fmt::Write;
use typescript_parser::types::SelectionFailure;
use typescript_parser::value_flow::{
    Coverage, Direction, Outcome, Relationship, Site, Step, Unknown, ValueFlowAnswer,
    ValueFlowResult,
};

pub(crate) fn answer<'a>(answer: &'a ValueFlowAnswer, display: &'a Display) -> Delivery<'a> {
    let caps = Caps {
        results: display.cap(&RESULTS),
        unknowns: display.cap(&UNKNOWNS),
        steps: display.cap(&STEPS),
    };
    let candidates = display.cap(&CANDIDATES);
    Delivery {
        code: match answer {
            ValueFlowAnswer::Selected(result) if result.outcome == Outcome::Complete => 0,
            ValueFlowAnswer::Selected(_) => delivery::PARTIAL,
            ValueFlowAnswer::Unselected(_) => delivery::UNSELECTED,
        },
        text_is_result: matches!(answer, ValueFlowAnswer::Selected(_)),
        document: Box::new(move |writer, pretty| match answer {
            ValueFlowAnswer::Selected(result) => {
                let shown = Shown::new(result, caps);
                let Some(display) = shown.display(caps) else {
                    return write_document(writer, answer, pretty);
                };
                // Only the shown items are copied and serialized: a cut
                // answer may withhold tens of thousands of unknowns.
                let mut document =
                    serde_json::to_value(shown.result(result)).map_err(std::io::Error::other)?;
                mark(&mut document["results"], &shown.result_steps);
                mark(&mut document["coverage"]["unknowns"], &shown.unknown_steps);
                write_displayed(writer, &document, Some(display), pretty)
            }
            ValueFlowAnswer::Unselected(selection) => match &selection.outcome {
                SelectionFailure::Ambiguous { candidates: all } => {
                    let returned = candidates.shown(all.len());
                    let Some(display) = candidates.display(all.len(), returned) else {
                        return write_document(writer, answer, pretty);
                    };
                    let mut shown = selection.clone();
                    if let SelectionFailure::Ambiguous { candidates } = &mut shown.outcome {
                        candidates.truncate(returned);
                    }
                    write_displayed(writer, &shown, Some(display), pretty)
                }
                SelectionFailure::NotFound { .. } => write_document(writer, answer, pretty),
            },
        }),
        text: delivery::text(move || match answer {
            ValueFlowAnswer::Selected(result) => text(result, caps),
            ValueFlowAnswer::Unselected(selection) => match &selection.outcome {
                SelectionFailure::NotFound { .. } => format!(
                    "{}: no runtime target matches the selection",
                    paths::shown(&selection.project)
                ),
                SelectionFailure::Ambiguous { candidates: all } => {
                    let returned = candidates.shown(all.len());
                    let mut text = format!(
                        "{}: selection matches {} runtime targets; select one with --at FILE:LINE:COLUMN",
                        paths::shown(&selection.project),
                        all.len()
                    );
                    for candidate in &all[..returned] {
                        write!(
                            text,
                            "\n  {}:{}:{} {}",
                            place(Some(&selection.project), &candidate.anchor.file),
                            candidate.anchor.line,
                            candidate.anchor.column,
                            candidate.selector.as_deref().unwrap_or("(position only)")
                        )
                        .unwrap();
                    }
                    candidates.end(&mut text, all.len(), returned, None, None);
                    text
                }
            },
        }),
    }
}

/// The caps of an answer's three lists.
#[derive(Clone, Copy)]
struct Caps<'c> {
    results: Cap<'c>,
    unknowns: Cap<'c>,
    steps: Cap<'c>,
}

/// What the caps show of an answer: its first `results` and `unknowns`,
/// and `(kept, total)` steps of the path of each one shown.
struct Shown {
    results: usize,
    unknowns: usize,
    result_steps: Vec<(usize, usize)>,
    unknown_steps: Vec<(usize, usize)>,
    total_results: usize,
    total_unknowns: usize,
}

impl Shown {
    fn new(result: &ValueFlowResult, caps: Caps<'_>) -> Self {
        let steps = |path: &[Step]| (caps.steps.shown(path.len()), path.len());
        let results = caps.results.shown(result.results.len());
        let unknowns = caps.unknowns.shown(result.coverage.unknowns.len());
        Self {
            results,
            unknowns,
            result_steps: result.results[..results]
                .iter()
                .map(|relationship| steps(&relationship.path))
                .collect(),
            unknown_steps: result.coverage.unknowns[..unknowns]
                .iter()
                .map(|unknown| steps(&unknown.path))
                .collect(),
            total_results: result.results.len(),
            total_unknowns: result.coverage.unknowns.len(),
        }
    }

    /// What is shown of `whole`: its first results and unknowns, each with
    /// the first steps of its path, and everything else as it is.
    fn result(&self, whole: &ValueFlowResult) -> ValueFlowResult {
        let first = |path: &[Step], (kept, _): (usize, usize)| path[..kept].to_vec();
        ValueFlowResult {
            operation: whole.operation,
            outcome: whole.outcome,
            project: whole.project.clone(),
            selection: whole.selection.clone(),
            root: whole.root.clone(),
            results: whole.results[..self.results]
                .iter()
                .zip(&self.result_steps)
                .map(|(relationship, &steps)| Relationship {
                    site: relationship.site.clone(),
                    path: first(&relationship.path, steps),
                })
                .collect(),
            coverage: Coverage {
                universe: whole.coverage.universe.clone(),
                assumptions: whole.coverage.assumptions.clone(),
                status: whole.coverage.status,
                unknowns: whole.coverage.unknowns[..self.unknowns]
                    .iter()
                    .zip(&self.unknown_steps)
                    .map(|(unknown, &steps)| Unknown {
                        reason: unknown.reason.clone(),
                        location: unknown.location.clone(),
                        message: unknown.message.clone(),
                        path: first(&unknown.path, steps),
                    })
                    .collect(),
            },
        }
    }

    /// Steps shown and listed, across the paths shown.
    fn steps(&self) -> (usize, usize) {
        self.result_steps
            .iter()
            .chain(&self.unknown_steps)
            .fold((0, 0), |(kept, total), (k, t)| (kept + k, total + t))
    }

    /// One `display` member naming each list the caps cut, or `None` when
    /// every item is shown.
    fn display(&self, caps: Caps<'_>) -> Option<Value> {
        let (kept, total) = self.steps();
        let mut display: Option<Value> = None;
        for (cut, name) in [
            (
                caps.results.display(self.total_results, self.results),
                RESULTS.list.name(),
            ),
            (
                caps.unknowns.display(self.total_unknowns, self.unknowns),
                UNKNOWNS.list.name(),
            ),
            (caps.steps.display(total, kept), STEPS.list.name()),
        ] {
            match (&mut display, cut) {
                (Some(display), Some(cut)) => display[name] = cut[name].clone(),
                (None, Some(cut)) => display = Some(cut),
                (_, None) => {}
            }
        }
        display
    }
}

/// Mark each cut path of `items`, a document's shown results or unknowns,
/// with the number of steps it omits.
fn mark(items: &mut Value, steps: &[(usize, usize)]) {
    let items = items.as_array_mut().expect("the list serializes as a list");
    for (item, &(kept, total)) in items.iter_mut().zip(steps) {
        if kept < total {
            item["omitted_steps"] = json!(total - kept);
        }
    }
}

fn text(result: &ValueFlowResult, caps: Caps<'_>) -> String {
    let shown = Shown::new(result, caps);
    let place = |file: &str| place(Some(&result.project), file);
    let direction = match result.selection.direction {
        Direction::Sources => "sources",
        Direction::Sinks => "sinks",
    };
    let outcome = match result.outcome {
        Outcome::Complete => "complete",
        Outcome::Partial => "partial",
    };
    let location = &result.root.location;
    // The design's header names the root by its role when it has one
    // (`parameter deps`), else by its kind (`return`).
    // Unknown-key is field identity metadata, rendered once by identity().
    let label = result
        .root
        .role
        .as_deref()
        .filter(|role| *role != "unknown_key")
        .unwrap_or(&result.root.kind);
    let mut text = format!(
        "value-flow {direction} of {label}{} ({}:{}:{}): {outcome} — {} results, {} unknowns; universe: {} searched files, closed project, unmodified built-ins, source semantics",
        identity(&result.root, &place),
        place(&location.file),
        location.start.line,
        location.start.column,
        result.results.len(),
        result.coverage.unknowns.len(),
        result.coverage.universe.files
    );
    for (relationship, &(kept, _)) in result.results.iter().zip(&shown.result_steps) {
        let site = &relationship.site;
        let location = &site.location;
        write!(
            text,
            "\n{} {}:{}:{} {}{}",
            if result.selection.direction == Direction::Sources {
                "origin"
            } else {
                "destination"
            },
            place(&location.file),
            location.start.line,
            location.start.column,
            site.kind,
            identity(site, &place)
        )
        .unwrap();
        path(&mut text, &relationship.path, kept, &place);
    }
    for (unknown, &(kept, _)) in result.coverage.unknowns.iter().zip(&shown.unknown_steps) {
        let location = &unknown.location;
        write!(
            text,
            "\nunknown {}:{}:{} {}: {}",
            place(&location.file),
            location.start.line,
            location.start.column,
            unknown.reason,
            unknown.message
        )
        .unwrap();
        path(&mut text, &unknown.path, kept, &place);
    }
    let (kept, total) = shown.steps();
    caps.steps
        .end(&mut text, total, kept, Some("across the paths shown"), None);
    caps.unknowns
        .end(&mut text, shown.total_unknowns, shown.unknowns, None, None);
    caps.results
        .end(&mut text, shown.total_results, shown.results, None, None);
    text
}
/// The first `kept` steps of `path`, and how many it omits.
fn path(text: &mut String, path: &[Step], kept: usize, place: &impl Fn(&str) -> String) {
    for step in &path[..kept] {
        let location = &step.location;
        write!(
            text,
            "\n  via {}{}{} at {}:{}:{}",
            step.step,
            step.index.map(|i| format!(" {i}")).unwrap_or_default(),
            key(
                step.key.as_deref(),
                step.key_kind.as_deref(),
                step.key_class.as_ref(),
                place
            ),
            place(&location.file),
            location.start.line,
            location.start.column
        )
        .unwrap();
    }
    match path.len() - kept {
        0 => {}
        1 => text.push_str("\n  … 1 more step"),
        omitted => write!(text, "\n  … {omitted} more steps").unwrap(),
    }
}
/// What follows a site's kind or role: its name, or a field's key and
/// owning allocation, which tells same-key fields apart.
fn identity(site: &Site, place: &impl Fn(&str) -> String) -> String {
    format!(
        "{}{}{}{}",
        site.name
            .as_ref()
            .map(|n| format!(" {n}"))
            .unwrap_or_default(),
        key(
            site.key.as_deref(),
            site.key_kind.as_deref(),
            site.key_class.as_ref(),
            place
        ),
        if site.role.as_deref() == Some("unknown_key") {
            " unknown_key"
        } else {
            ""
        },
        site.owner
            .as_ref()
            .map(|owner| format!(
                " of {} {}:{}:{}",
                owner.kind,
                place(&owner.location.file),
                owner.location.start.line,
                owner.location.start.column
            ))
            .unwrap_or_default()
    )
}
/// A property key as a JSON string, so every exact key (spaces, quotes,
/// control characters, the empty key) reads unambiguously.
fn key(
    key: Option<&str>,
    kind: Option<&str>,
    class: Option<&typescript_parser::references::Location>,
    place: &impl Fn(&str) -> String,
) -> String {
    key.map(|key| {
        if let Some(class) = class {
            format!(
                " private {} declared at {}:{}:{}",
                serde_json::Value::from(key),
                place(&class.file),
                class.start.line,
                class.start.column
            )
        } else if kind == Some("symbol") {
            format!(" [{key}]")
        } else {
            format!(" {}", serde_json::Value::from(key))
        }
    })
    .unwrap_or_default()
}
