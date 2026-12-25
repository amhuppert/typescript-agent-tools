//! Shared display budget for the authored call edges, independent of
//! dispatch uncertainty and module gaps. All counts precede display cuts.
use super::delivery::{self, Delivery, Display, write_displayed, write_document};
use super::registry::{CALL_EDGES, CANDIDATES, GAPS, UNKNOWNS};
use serde_json::json;
use std::fmt::Write;
use typescript_parser::call_paths::*;
use typescript_parser::references::{Location, ReferenceOutcome};
use typescript_parser::types::{SelectionFailure, TypeQuery};

use super::paths::{self, place};

pub(crate) fn answer<'a>(answer: &'a CallPathsAnswer, display: &'a Display) -> Delivery<'a> {
    let result = match answer {
        CallPathsAnswer::Selected(result) => result,
        CallPathsAnswer::Unselected {
            selection,
            project,
            operation,
            outcome,
        } => {
            let candidates = match outcome {
                SelectionFailure::NotFound { candidates }
                | SelectionFailure::Ambiguous { candidates } => candidates,
            };
            let cap = display.cap(&CANDIDATES);
            let shown = &candidates[..cap.shown(candidates.len())];
            let reason = match outcome {
                SelectionFailure::NotFound { .. } => "not_found",
                SelectionFailure::Ambiguous { .. } => "ambiguous",
            };
            return Delivery {
                code: delivery::UNSELECTED,
                text_is_result: false,
                document: Box::new(move |writer, pretty| {
                    write_displayed(
                        writer,
                        &json!({"operation":operation,"project":project,"selection":selection,"outcome":reason,"candidates":shown}),
                        cap.display(candidates.len(), shown.len()),
                        pretty,
                    )
                }),
                text: delivery::text(move || {
                    let selector = match selection {
                        TypeQuery::Name { name, .. } => name.clone(),
                        TypeQuery::At { file, position } => {
                            format!(
                                "{}:{}:{}",
                                super::references::file_text(project, file),
                                position.line,
                                position.column
                            )
                        }
                    };
                    let mut text = match outcome {
                        SelectionFailure::NotFound { .. } => {
                            format!("{}: no callable matches {selector}", paths::shown(project))
                        }
                        SelectionFailure::Ambiguous { .. } => format!(
                            "{}: {selector} matches {} callables. Use FILE:LINE:COLUMN",
                            paths::shown(project),
                            candidates.len()
                        ),
                    };
                    for candidate in shown {
                        let anchor = &candidate.anchor;
                        write!(
                            text,
                            "\n  {}:{}:{}",
                            place(Some(project), &anchor.file),
                            anchor.line,
                            anchor.column
                        )
                        .unwrap();
                        if let Some(name) = &candidate.selector {
                            write!(text, "  {name}").unwrap();
                        }
                    }
                    cap.end(&mut text, candidates.len(), shown.len(), None, None);
                    text
                }),
            };
        }
    };
    let edges = display.cap(&CALL_EDGES);
    let uncertain = display.cap(&UNKNOWNS);
    let modules = display.cap(&GAPS);
    let total = result.paths.len() + result.other_callers.len() + result.branches.len();
    let shown = edges.shown(total);
    let mut left = shown;
    let mut take = |list: &'a [Edge]| {
        let n = left.min(list.len());
        left -= n;
        &list[..n]
    };
    let paths = take(&result.paths);
    let other = take(&result.other_callers);
    let branches = take(&result.branches);
    let unknowns = &result.unknowns[..uncertain.shown(result.unknowns.len())];
    let gaps = &result.coverage.gaps[..modules.shown(result.coverage.gaps.len())];
    let full = result.outcome == ReferenceOutcome::Complete;
    Delivery {
        code: if full { 0 } else { delivery::PARTIAL },
        text_is_result: true,
        document: Box::new(move |writer, pretty| {
            let mut display = None;
            for cut in [
                edges.display(total, shown),
                uncertain.display(result.unknowns.len(), unknowns.len()),
                modules.display(result.coverage.gaps.len(), gaps.len()),
            ]
            .into_iter()
            .flatten()
            {
                display
                    .get_or_insert_with(|| json!({}))
                    .as_object_mut()
                    .unwrap()
                    .extend(cut.as_object().unwrap().clone());
            }
            if display.is_none() {
                return write_document(writer, result, pretty);
            }
            write_displayed(
                writer,
                &json!({"operation":result.operation,"project":result.project,"target":result.target,"entries":result.entries,"outcome":result.outcome,"paths":paths,"branches":branches,"other_callers":other,"unknowns":unknowns,"coverage":{"gaps":gaps}}),
                display,
                pretty,
            )
        }),
        text: delivery::text(move || {
            let at = |site: &Location| {
                format!(
                    "{}:{}:{}",
                    place(Some(&result.project), &site.file),
                    site.start.line,
                    site.start.column
                )
            };
            let mut text = format!(
                "{} at {}  {} under modeled dispatch",
                result.target.name,
                at(&result.target.location),
                if full { "complete" } else { "partial" }
            );
            for entry in &result.entries {
                write!(
                    text,
                    "\n  {} at {}  {}",
                    entry.function.name,
                    at(&entry.function.location),
                    if entry.reaches {
                        "path found"
                    } else if full {
                        "no path"
                    } else {
                        "no confirmed path"
                    }
                )
                .unwrap();
            }
            for (title, list, count) in [
                ("Paths", paths, result.paths.len()),
                ("Other callers", other, result.other_callers.len()),
                ("Other calls along paths", branches, result.branches.len()),
            ] {
                write!(text, "\n{title} ({count})").unwrap();
                for edge in list {
                    write!(
                        text,
                        "\n  {} {} → {}{}  {}{}",
                        at(&edge.call.location),
                        edge.caller,
                        edge.callee,
                        if edge.uncertain { " ?" } else { "" },
                        edge.call.prefix,
                        edge.call.source
                    )
                    .unwrap();
                }
            }
            edges.end(&mut text, total, shown, None, None);
            if !unknowns.is_empty() {
                write!(text, "\nUncertain dispatch ({})", result.unknowns.len()).unwrap();
                for call in unknowns {
                    write!(
                        text,
                        "\n  {} {}  {}  {}",
                        at(&call.location),
                        call.caller,
                        match call.reason {
                            Dispatch::MultipleTargets => "multiple targets",
                            Dispatch::UnknownTarget => "additional target unknown",
                            Dispatch::Unresolved => "unresolved",
                        },
                        call.source
                    )
                    .unwrap();
                }
                uncertain.end(&mut text, result.unknowns.len(), unknowns.len(), None, None);
            }
            if !gaps.is_empty() {
                write!(text, "\nCoverage gaps ({})", result.coverage.gaps.len()).unwrap();
            }
            for gap in gaps {
                write!(text, "\n  {} {}", at(&gap.location), gap.message).unwrap();
            }
            modules.end(
                &mut text,
                result.coverage.gaps.len(),
                gaps.len(),
                None,
                None,
            );
            text
        }),
    }
}
