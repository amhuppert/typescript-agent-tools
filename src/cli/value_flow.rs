//! Runtime relationship presentation; delivery owns channels, files and exits.
use super::delivery::{self, Delivery};
use std::fmt::Write;
use typescript_parser::types::SelectionFailure;
use typescript_parser::value_flow::{
    Direction, Outcome, Site, Step, ValueFlowAnswer, ValueFlowResult,
};

pub(crate) fn answer(answer: &ValueFlowAnswer) -> Delivery<'_> {
    Delivery {
        code: match answer {
            ValueFlowAnswer::Selected(result) if result.outcome == Outcome::Complete => 0,
            ValueFlowAnswer::Selected(_) => delivery::PARTIAL,
            ValueFlowAnswer::Unselected(_) => delivery::UNSELECTED,
        },
        text_is_result: matches!(answer, ValueFlowAnswer::Selected(_)),
        document: Box::new(move |writer, pretty| delivery::write_document(writer, answer, pretty)),
        text: Some(Box::new(move || match answer {
            ValueFlowAnswer::Selected(result) => text(result),
            ValueFlowAnswer::Unselected(selection) => match &selection.outcome {
                SelectionFailure::NotFound { .. } => format!(
                    "{}: no runtime target matches the selection",
                    selection.project.display()
                ),
                SelectionFailure::Ambiguous { candidates } => {
                    let mut text = format!(
                        "{}: selection matches {} runtime targets; select one with --at FILE:LINE:COLUMN",
                        selection.project.display(),
                        candidates.len()
                    );
                    for candidate in candidates {
                        writeln!(
                            text,
                            "\n  {}:{}:{} {}",
                            candidate.anchor.file,
                            candidate.anchor.line,
                            candidate.anchor.column,
                            candidate.selector.as_deref().unwrap_or("(position only)")
                        )
                        .unwrap();
                    }
                    text
                }
            },
        })),
    }
}
fn text(result: &ValueFlowResult) -> String {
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
        identity(&result.root),
        location.file,
        location.start.line,
        location.start.column,
        result.results.len(),
        result.coverage.unknowns.len(),
        result.coverage.universe.files
    );
    for relationship in &result.results {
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
            location.file,
            location.start.line,
            location.start.column,
            site.kind,
            identity(site)
        )
        .unwrap();
        path(&mut text, &relationship.path);
    }
    for unknown in &result.coverage.unknowns {
        let location = &unknown.location;
        write!(
            text,
            "\nunknown {}:{}:{} {}: {}",
            location.file,
            location.start.line,
            location.start.column,
            unknown.reason,
            unknown.message
        )
        .unwrap();
        path(&mut text, &unknown.path);
    }
    text
}
fn path(text: &mut String, path: &[Step]) {
    for step in path {
        let location = &step.location;
        write!(
            text,
            "\n  via {}{}{} at {}:{}:{}",
            step.step,
            step.index.map(|i| format!(" {i}")).unwrap_or_default(),
            key(
                step.key.as_deref(),
                step.key_kind.as_deref(),
                step.key_class.as_ref()
            ),
            location.file,
            location.start.line,
            location.start.column
        )
        .unwrap();
    }
}
/// What follows a site's kind or role: its name, or a field's key and
/// owning allocation, which tells same-key fields apart.
fn identity(site: &Site) -> String {
    format!(
        "{}{}{}{}",
        site.name
            .as_ref()
            .map(|n| format!(" {n}"))
            .unwrap_or_default(),
        key(
            site.key.as_deref(),
            site.key_kind.as_deref(),
            site.key_class.as_ref()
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
                owner.location.file,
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
) -> String {
    key.map(|key| {
        if let Some(class) = class {
            format!(
                " private {} declared at {}:{}:{}",
                serde_json::Value::from(key),
                class.file,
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
