//! Text and JSON layout of the same bounded type description. Semantic
//! selection, graph traversal and display budgets belong to the library;
//! an ambiguous selection shows at most its cap of candidates
//! (`super::delivery::Cap`).

use super::delivery::{self, Delivery, Display, write_displayed, write_document};
use super::member_table;
use super::missed_members::{self, Following};
use super::navigation::on_one_line;
use super::paths;
use super::registry::{CANDIDATES, FlagId};
use super::selector;
use std::{collections::HashMap, fmt::Write, path::Path};
use typescript_parser::references::{MissedMember, NamedLocation, ReferenceFilters};
use typescript_parser::types::{
    SelectionFailure, TypeAnswer, TypeCandidate, TypeDescription, TypeKey, TypeMembers,
    TypeNodeData, TypeOutcome, TypeParameter, TypeQuery, TypeRef, TypeResult, TypeSelection,
    TypeSignature, TypeTarget,
};

/// `config` is the request's `--project` spelling, which the commands of a miss
/// repeat.
pub(crate) fn answer<'a>(
    answer: &'a TypeAnswer,
    config: &'a str,
    display: &'a Display,
) -> Delivery<'a> {
    let cap = display.cap(&CANDIDATES);
    let code = match answer {
        TypeAnswer::Selected(result) => match result.outcome {
            TypeOutcome::Found => 0,
            TypeOutcome::Partial => delivery::PARTIAL,
        },
        TypeAnswer::Unselected(_) => delivery::UNSELECTED,
    };
    Delivery {
        code,
        text_is_result: matches!(answer, TypeAnswer::Selected(_)),
        document: Box::new(move |writer, pretty| match answer {
            TypeAnswer::Unselected(selection) => match &selection.outcome {
                SelectionFailure::Ambiguous { candidates } => {
                    let returned = cap.shown(candidates.len());
                    let Some(display) = cap.display(candidates.len(), returned) else {
                        return write_document(writer, answer, pretty);
                    };
                    let mut shown = selection.clone();
                    if let SelectionFailure::Ambiguous { candidates } = &mut shown.outcome {
                        candidates.truncate(returned);
                    }
                    write_displayed(writer, &shown, Some(display), pretty)
                }
                SelectionFailure::NotFound { .. } => {
                    let absolute = |file: &str| {
                        paths::absolute(Some(&selection.project), file)
                            .display()
                            .to_string()
                    };
                    let argv = missed(selection, config).and_then(|(member, following)| {
                        let commands = missed_members::commands(member, &following, absolute);
                        Some(commands.into_iter().next()?.1)
                    });
                    #[derive(serde::Serialize)]
                    struct Next<'a> {
                        #[serde(flatten)]
                        selection: &'a TypeSelection,
                        #[serde(skip_serializing_if = "Option::is_none")]
                        next: Option<serde_json::Value>,
                    }
                    let next = argv.map(|argv| serde_json::json!({ "argv": argv }));
                    write_document(writer, &Next { selection, next }, pretty)
                }
            },
            TypeAnswer::Selected(_) => write_document(writer, answer, pretty),
        }),
        text: Some(Box::new(move || match answer {
            TypeAnswer::Selected(result) => {
                if let Some(table) = &result.description.table {
                    return member_table::text(
                        result,
                        table,
                        some_alternatives(result),
                        config,
                        display,
                    );
                }
                if result.description.is_truncated() {
                    display.mark_cut();
                }
                text(result).into()
            }
            TypeAnswer::Unselected(selection) => unselected(selection, config, display).into(),
        })),
    }
}

/// The diagnostic of a selection of nothing or of several.
fn unselected(selection: &TypeSelection, config: &str, display: &Display) -> String {
    let cap = display.cap(&CANDIDATES);
    match &selection.outcome {
        SelectionFailure::NotFound { .. } => format!(
            "{}: {}",
            paths::shown(&selection.project),
            match missed(selection, config) {
                Some((member, following)) => missed_members::text(member, &following),
                None => "no type target matches the selection".to_owned(),
            }
        ),
        SelectionFailure::Ambiguous { candidates } => {
            let returned = cap.shown(candidates.len());
            let placed = candidates.iter().filter(|one| one.anchor.is_some());
            let mut text = format!(
                "{}: selection matches {} type targets; {}",
                paths::shown(&selection.project),
                candidates.len(),
                missed_members::select_one(placed.count(), candidates.len()),
            );
            for candidate in &candidates[..returned] {
                write!(
                    text,
                    "\n  {} {}",
                    candidate_place(&selection.project, candidate),
                    match (&candidate.selector, &candidate.anchor) {
                        (Some(selector), _) => selector.clone(),
                        (None, Some(_)) => "(position only)".to_owned(),
                        (None, None) => {
                            let first = candidate.declarations.first();
                            let name = first.map_or("member", |first| &first.name);
                            let named = missed_members::in_file(candidate.named.as_ref());
                            format!(
                                "(no position on it: {})",
                                missed_members::selects(&selection.project, named, name)
                            )
                        }
                    }
                )
                .unwrap();
            }
            cap.end(&mut text, candidates.len(), returned, None, None);
            text
        }
    }
}

/// What was found of a dotted name, and the request that missed it.
fn missed<'a>(
    selection: &'a TypeSelection,
    config: &'a str,
) -> Option<(&'a MissedMember, Following<'a>)> {
    static UNFILTERED: ReferenceFilters = ReferenceFilters {
        calls: false,
        writes: false,
        exclude_tests: false,
        exclude_stories: false,
        file: None,
    };
    let SelectionFailure::NotFound {
        member: Some(member),
        ..
    } = &selection.outcome
    else {
        return None;
    };
    let TypeQuery::Name { name, file } = &selection.selection else {
        return None;
    };
    let following = Following {
        operation: FlagId::Type,
        project: &selection.project,
        config,
        name,
        file: file.as_deref(),
        filters: &UNFILTERED,
    };
    Some((member, following))
}

/// Where `candidate` is, by the position that selects it if one does.
pub(super) fn candidate_place(project: &Path, candidate: &TypeCandidate) -> String {
    match &candidate.anchor {
        Some(anchor) => format!(
            "{}:{}:{}",
            paths::place(Some(project), &anchor.file),
            anchor.line,
            anchor.column
        ),
        None => match candidate.declarations.first() {
            Some(NamedLocation { location, .. }) => {
                selector::at(&paths::place(Some(project), &location.file), location.start)
            }
            None => paths::place(Some(project), &candidate.file),
        },
    }
}

/// How many alternatives of a union have the member that was asked for, by
/// its name.
fn some_alternatives(result: &TypeResult) -> Option<String> {
    let some = missed_members::some("", &result.alternatives)?;
    Some(some.trim_start_matches(", ").to_owned())
}

/// Render already admitted graph records in their document order. A graph ID
/// labels shared/cyclic edges; layout never follows them recursively or asks
/// the semantic model to fill an omitted field.
fn text(result: &TypeResult) -> String {
    let header = match result.outcome {
        TypeOutcome::Found => "TYPE",
        TypeOutcome::Partial => "PARTIAL TYPE — unsupported details",
    };
    let header = match some_alternatives(result) {
        Some(some) => format!("{header} — {some}"),
        None => header.to_owned(),
    };
    let TypeTarget {
        location,
        undeclared,
        ..
    } = &result.target;
    let place = match undeclared {
        // It has no position; `location` is where its name begins.
        Some(name) => format!("- {}", on_one_line(name)),
        None => format!(
            "{}:{}:{}",
            paths::place(Some(&result.project), &location.file),
            location.start.line,
            location.start.column
        ),
    };
    let mut text = format!("{header}\n{place}\n{}", result.description.summary);
    structure(&mut text, &result.description);
    for issue in &result.issues {
        write!(
            text,
            "\nUnsupported at {}:{}:{}: {}",
            paths::place(Some(&result.project), &issue.location.file),
            issue.location.start.line,
            issue.location.start.column,
            issue.message
        )
        .unwrap();
    }
    text
}

fn structure(text: &mut String, description: &TypeDescription) {
    let Some(graph) = &description.expansion else {
        if description.summary_truncated {
            text.push_str("\nSummary omitted details.");
        }
        return;
    };
    let summaries: HashMap<_, _> = graph
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.summary.as_str()))
        .collect();
    for node in &graph.nodes {
        if node.id != graph.root {
            write!(text, "\n{}: {}", node.id, node.summary).unwrap();
        }
        if let Some(alias) = &node.alias {
            write!(text, "\n  alias {}", quoted(&alias.name)).unwrap();
        }
        if let Some(arguments) = &node.type_arguments {
            for argument in arguments {
                write!(
                    text,
                    "\n  type argument: {}",
                    reference(argument, &summaries)
                )
                .unwrap();
            }
        }
        match &node.data {
            TypeNodeData::Object { members } | TypeNodeData::Function { members } => {
                members_text(text, members, &summaries)
            }
            TypeNodeData::Array {
                element,
                readonly,
                members,
            } => {
                write!(
                    text,
                    "\n  {}element: {}",
                    if *readonly { "readonly " } else { "" },
                    reference(element, &summaries)
                )
                .unwrap();
                members_text(text, members, &summaries);
            }
            TypeNodeData::Tuple {
                elements,
                omitted_elements,
                readonly,
                members,
            } => {
                if *readonly {
                    text.push_str("\n  readonly tuple");
                }
                for (index, element) in elements.iter().enumerate() {
                    write!(
                        text,
                        "\n  element {index}{}{}{}{}: {}",
                        element
                            .label
                            .as_ref()
                            .map(|name| format!(" {}", quoted(name)))
                            .unwrap_or_default(),
                        if element.optional { " optional" } else { "" },
                        if element.rest { " rest" } else { "" },
                        if element.variadic { " variadic" } else { "" },
                        reference(&element.value_type, &summaries)
                    )
                    .unwrap();
                }
                omitted_count(text, "elements", *omitted_elements);
                members_text(text, members, &summaries);
            }
            TypeNodeData::Union {
                alternatives,
                omitted_alternatives,
            }
            | TypeNodeData::Intersection {
                alternatives,
                omitted_alternatives,
            } => {
                for alternative in alternatives {
                    write!(
                        text,
                        "\n  alternative: {}",
                        reference(alternative, &summaries)
                    )
                    .unwrap();
                }
                omitted_count(text, "alternatives", *omitted_alternatives);
            }
            TypeNodeData::TypeParameter {
                name,
                constraint,
                default,
            } => parameter_text(
                text,
                name,
                constraint.as_ref(),
                default.as_ref(),
                None,
                &summaries,
            ),
            TypeNodeData::Operator {
                operator,
                operands,
                parameters,
                omitted_operands,
                omitted_parameters,
            } => {
                write!(text, "\n  operator {operator:?}").unwrap();
                for operand in operands {
                    write!(text, "\n  operand: {}", reference(operand, &summaries)).unwrap();
                }
                for parameter in parameters {
                    type_parameter_text(text, parameter, &summaries);
                }
                omitted_count(text, "operands", *omitted_operands);
                omitted_count(text, "parameters", *omitted_parameters);
            }
            TypeNodeData::Unsupported { message, .. } => {
                write!(text, "\n  unsupported: {message}").unwrap();
            }
            TypeNodeData::Any
            | TypeNodeData::Unknown
            | TypeNodeData::Never
            | TypeNodeData::Void
            | TypeNodeData::Undefined
            | TypeNodeData::Null
            | TypeNodeData::Primitive { .. }
            | TypeNodeData::Literal { .. }
            | TypeNodeData::UniqueSymbol { .. }
            | TypeNodeData::Enum { .. } => {}
        }
        omitted_count(text, "type arguments", node.omitted_type_arguments);
        if let Some(omitted) = &node.omitted {
            write!(
                text,
                "\n  omitted ({:?}): {}",
                omitted.reason,
                omitted.fields.join(", ")
            )
            .unwrap();
        }
        if node.summary_truncated {
            text.push_str("\n  summary omitted details");
        }
    }
    if graph.truncated {
        text.push_str("\nDisplay omitted details; see the marked fields and edges.");
    }
}

fn quoted(text: &str) -> String {
    // JSON quotes preserve every exact key while escaping control characters.
    // Layout needs no second TypeScript identifier-character policy.
    serde_json::to_string(text).expect("serializing a string cannot fail")
}

fn reference(value: &TypeRef, summaries: &HashMap<&str, &str>) -> String {
    match value {
        TypeRef::Ref { r#ref: id } => format!(
            "{} ({id})",
            summaries
                .get(id.as_str())
                .expect("admitted graph edges address a node")
        ),
        TypeRef::Omitted {
            omitted, summary, ..
        } => format!("{summary} [{omitted:?} omitted]"),
    }
}

/// A property key in text: quoted, so every exact name reads as itself, with
/// the kind of a key that is not a string.
pub(super) fn key_text(key: &TypeKey) -> String {
    match key {
        TypeKey::String { name } => quoted(name),
        TypeKey::Private { name, .. } => format!("private {}", quoted(name)),
        TypeKey::Symbol { name, .. } => format!("symbol {}", quoted(name)),
    }
}

fn members_text(text: &mut String, members: &TypeMembers, summaries: &HashMap<&str, &str>) {
    if let Some(properties) = &members.properties {
        for property in properties {
            let key = key_text(&property.key);
            write!(
                text,
                "\n  {}{}{}: {}",
                if property.readonly { "readonly " } else { "" },
                key,
                if property.optional { "?" } else { "" },
                reference(&property.read_type, summaries)
            )
            .unwrap();
            if let Some(write_type) = &property.write_type {
                write!(text, "\n    write: {}", reference(write_type, summaries)).unwrap();
            }
        }
    }
    for (label, signatures) in [
        ("call", &members.call_signatures),
        ("construct", &members.construct_signatures),
    ] {
        if let Some(signatures) = signatures {
            for signature in signatures {
                signature_text(text, label, signature, summaries);
            }
        }
    }
    if let Some(indexes) = &members.index_signatures {
        for index in indexes {
            write!(
                text,
                "\n  {}index [{}]: {}",
                if index.readonly { "readonly " } else { "" },
                reference(&index.key_type, summaries),
                reference(&index.value_type, summaries)
            )
            .unwrap();
        }
    }
    if let Some(blocked) = &members.blocked_collections {
        for collection in blocked {
            write!(
                text,
                "\n  blocked {:?}: {}",
                collection.field, collection.issue.message
            )
            .unwrap();
        }
    }
    for (field, count) in [
        ("properties", members.omitted_properties),
        ("call signatures", members.omitted_call_signatures),
        ("construct signatures", members.omitted_construct_signatures),
        ("index signatures", members.omitted_index_signatures),
    ] {
        omitted_count(text, field, count);
    }
}

fn omitted_count(text: &mut String, field: &str, count: Option<usize>) {
    if let Some(count) = count {
        write!(text, "\n  {count} more {field} omitted").unwrap();
    }
}

fn type_parameter_text(
    text: &mut String,
    parameter: &TypeParameter,
    summaries: &HashMap<&str, &str>,
) {
    parameter_text(
        text,
        &parameter.name,
        parameter.constraint.as_ref(),
        parameter.default.as_ref(),
        parameter.variance.as_deref(),
        summaries,
    );
}

fn parameter_text(
    text: &mut String,
    name: &str,
    constraint: Option<&TypeRef>,
    default: Option<&TypeRef>,
    variance: Option<&str>,
    summaries: &HashMap<&str, &str>,
) {
    write!(text, "\n  type parameter {}", quoted(name)).unwrap();
    if let Some(variance) = variance {
        write!(text, " {variance}").unwrap();
    }
    if let Some(constraint) = constraint {
        write!(text, " extends {}", reference(constraint, summaries)).unwrap();
    }
    if let Some(default) = default {
        write!(text, " = {}", reference(default, summaries)).unwrap();
    }
}

fn signature_text(
    text: &mut String,
    label: &str,
    signature: &TypeSignature,
    summaries: &HashMap<&str, &str>,
) {
    write!(
        text,
        "\n  {label} -> {}",
        reference(&signature.return_type, summaries)
    )
    .unwrap();
    for parameter in &signature.type_parameters {
        type_parameter_text(text, parameter, summaries);
    }
    if let Some(parameter) = &signature.this_parameter {
        write!(
            text,
            "\n    this: {}",
            reference(&parameter.value_type, summaries)
        )
        .unwrap();
    }
    for parameter in &signature.parameters {
        write!(
            text,
            "\n    {}{}{}: {}",
            if parameter.rest { "..." } else { "" },
            quoted(&parameter.name),
            if parameter.optional { "?" } else { "" },
            reference(&parameter.value_type, summaries)
        )
        .unwrap();
    }
    if let Some(predicate) = &signature.predicate {
        write!(
            text,
            "\n    predicate {:?} {:?}",
            predicate.kind, predicate.subject
        )
        .unwrap();
        if let Some(value_type) = &predicate.value_type {
            write!(text, ": {}", reference(value_type, summaries)).unwrap();
        }
    }
}
