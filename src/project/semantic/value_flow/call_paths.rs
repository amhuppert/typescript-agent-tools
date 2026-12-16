//! Project the existing dispatch relation onto source calls. Two reachability
//! walks select the union of paths without enumerating paths or unfolding cycles.
use super::{Returns, Selected, Selection, select};
use crate::analysis::AnalysisError;
use crate::call_paths::*;
use crate::project::{
    Project, references,
    semantic::{Source, internal, resource_failure},
};
use crate::references::{Location, NamedLocation, ReferenceOutcome};
use crate::resources::Control;
use crate::types::TypeQuery;
use std::collections::{HashMap, HashSet};

pub(in crate::project::semantic) fn compare(
    project: &Project,
    request: CallPathsRequest,
    source: &mut Source<'_, '_>,
    control: &Control,
    state: &mut Option<Box<super::State>>,
) -> Result<CallPathsAnswer, AnalysisError> {
    let mut selections = Vec::new();
    #[allow(
        clippy::disallowed_methods,
        reason = "target followed by the entry vector in request order"
    )]
    for query in std::iter::once(&request.target).chain(&request.entries) {
        match select(project, source, query, control)? {
            Selection::One(selected) => {
                if selected.type_only {
                    return Err(super::refused(
                        project,
                        &selected,
                        "select a runtime function, not a type",
                    ));
                }
                source.release_syntax(selected.file);
                selections.push(selected);
            }
            Selection::Other(outcome) => {
                return Ok(CallPathsAnswer::Unselected {
                    operation: Operation::CallPaths,
                    project: project.config.clone(),
                    selection: references::type_selection(project, query)?,
                    outcome,
                });
            }
        }
    }
    let (facts, solver) = super::solve_project(project, source, control, state, None)?;
    let mut resolve = |selected: &Selected| {
        let mut ids = Vec::new();
        if let Returns::Function { file, span } = selected.returns {
            ids = super::declared_functions(facts, selected, file, span);
        }
        if ids.is_empty() {
            let (_, mut roots, _) = super::runtime_roots(facts, selected, control, true)?;
            if roots.is_empty() {
                roots = facts.alias_roots(project, selected);
            }
            if roots.is_empty()
                && let Some(&slot) = facts.expressions.get(&(selected.file, selected.span))
            {
                roots.push(slot);
            }
            for slot in roots {
                if let Some(function) = solver.function_for(slot) {
                    ids.push(function);
                }
                for origin in facts.graph.values[slot].iter() {
                    if let Some(function) = solver.function_for(origin) {
                        ids.push(function);
                    }
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        match ids.as_slice() {
            [only] => Ok(*only),
            [] => Err(super::refused(
                project,
                selected,
                "select a callable with an examined implementation",
            )),
            _ => Err(super::refused(
                project,
                selected,
                "several functions reach this binding; select one declaration",
            )),
        }
    };
    let target = resolve(&selections[0])?;
    let entries = selections[1..]
        .iter()
        .map(resolve)
        .collect::<Result<Vec<_>, _>>()?;
    let graph = &facts.graph;
    let mut names = HashMap::<usize, String>::new();
    #[allow(
        clippy::iter_over_hash_type,
        reason = "each function takes the minimum of its declared names"
    )]
    for (&binding, declared) in &facts.declared {
        if let Some(name) = graph.site(binding).name {
            for &function in declared {
                names
                    .entry(function)
                    .and_modify(|old| {
                        if name < *old {
                            old.clone_from(&name)
                        }
                    })
                    .or_insert_with(|| name.clone());
            }
        }
    }
    #[allow(
        clippy::disallowed_methods,
        reason = "pair the target and entry vectors in the same request order"
    )]
    for (id, query) in std::iter::once(&target)
        .chain(&entries)
        .zip(std::iter::once(&request.target).chain(&request.entries))
    {
        if let TypeQuery::Name { name, .. } = query {
            names.entry(*id).or_insert_with(|| name.clone());
        }
    }
    let callable = |id: usize| {
        let location = graph.location(graph.functions[id].origin);
        let name = names.get(&id).cloned().unwrap_or_else(|| {
            format!(
                "{}:{}:{}",
                location.file, location.start.line, location.start.column
            )
        });
        NamedLocation { name, location }
    };
    let mut calls = vec![Vec::new(); graph.calls.len()];
    #[allow(
        clippy::iter_over_hash_type,
        reason = "targets are sorted per authored call before traversal"
    )]
    for &(call, function) in &graph.dispatched {
        if graph.is_source_call(call) {
            calls[call].push(function);
        }
    }
    let owners: HashMap<_, _> = graph
        .functions
        .iter()
        .enumerate()
        .map(|(id, f)| (f.thrown, id))
        .collect();
    let caller = |at: &Location| {
        graph
            .handlers
            .function(&at.file, at.start)
            .and_then(|owner| owners.get(&owner).copied())
    };
    let mut next = vec![Vec::new(); graph.functions.len()];
    let mut previous = vec![Vec::new(); graph.functions.len()];
    #[allow(
        clippy::disallowed_methods,
        reason = "authored calls paired with targets by call index"
    )]
    for (call, targets) in graph.calls.iter().zip(&mut calls) {
        control.check().map_err(resource_failure)?;
        targets.sort_unstable();
        if let Some(from) = caller(&call.location) {
            for &to in targets.iter() {
                next[from].push(to);
                previous[to].push(from);
            }
        }
    }
    let ancestors = reachable(vec![target], &previous, None);
    let reached = reachable(entries.clone(), &next, Some(target));
    let mut result = Comparison {
        operation: Operation::CallPaths,
        project: project.config.clone(),
        outcome: ReferenceOutcome::Complete,
        target: callable(target),
        entries: entries
            .iter()
            .map(|&id| Entry {
                function: callable(id),
                reaches: ancestors.contains(&id),
            })
            .collect(),
        paths: Vec::new(),
        other_callers: Vec::new(),
        branches: Vec::new(),
        unknowns: Vec::new(),
        coverage: Coverage {
            gaps: references::module_gaps(project),
        },
    };
    let files: HashMap<_, _> = project
        .sources
        .ids()
        .map(|id| {
            let file = project.sources.get(id);
            (file.display.as_str(), &file.text)
        })
        .collect();
    #[allow(
        clippy::disallowed_methods,
        reason = "authored calls paired with targets by call index"
    )]
    for (index, (call, targets)) in graph.calls.iter().zip(calls).enumerate() {
        if !graph.is_source_call(index) {
            continue;
        }
        control.check().map_err(resource_failure)?;
        let at = &call.location;
        let from = caller(at);
        let on_path =
            from.is_some_and(|id| id != target && reached.contains(&id) && ancestors.contains(&id));
        let reason = if solver.open_dispatch(graph, index) {
            Some(if targets.is_empty() {
                Dispatch::Unresolved
            } else {
                Dispatch::UnknownTarget
            })
        } else if targets.len() > 1 {
            Some(Dispatch::MultipleTargets)
        } else {
            None
        };
        if !on_path && !targets.contains(&target) && reason.is_none() {
            continue;
        }
        let (name, caller_definition) = match from.map(callable) {
            Some(caller) => (caller.name, Some(caller.location)),
            None => ("<module>".to_owned(), None),
        };
        let file = files
            .get(at.file.as_str())
            .ok_or_else(|| internal("call file missing from snapshot"))?;
        let site = snippet(file, at)?;
        if let Some(reason) = reason {
            result.unknowns.push(UncertainCall {
                caller: name.clone(),
                caller_definition: caller_definition.clone(),
                reason,
                source: site.source.clone(),
                location: site.location.clone(),
                reachable: from.is_some_and(|id| reached.contains(&id)),
            });
        }
        for to in targets {
            let group = if on_path && ancestors.contains(&to) {
                &mut result.paths
            } else if to == target {
                &mut result.other_callers
            } else if on_path {
                &mut result.branches
            } else {
                continue;
            };
            let function = callable(to);
            group.push(Edge {
                caller: name.clone(),
                caller_definition: caller_definition.clone(),
                callee: function.name,
                definition: function.location,
                call: site.clone(),
                uncertain: reason.is_some(),
            });
        }
    }
    if !result.unknowns.is_empty() || !result.coverage.gaps.is_empty() {
        result.outcome = ReferenceOutcome::Partial;
    }
    for list in [
        &mut result.paths,
        &mut result.other_callers,
        &mut result.branches,
    ] {
        list.sort_by(|a, b| {
            (&a.call.location, &a.definition).cmp(&(&b.call.location, &b.definition))
        });
        list.dedup();
    }
    result
        .unknowns
        .sort_by(|a, b| (!a.reachable, &a.location).cmp(&(!b.reachable, &b.location)));
    result.unknowns.dedup();
    Ok(CallPathsAnswer::Selected(Box::new(result)))
}

fn reachable(mut pending: Vec<usize>, edges: &[Vec<usize>], stop: Option<usize>) -> HashSet<usize> {
    let mut seen = HashSet::new();
    while let Some(id) = pending.pop() {
        if seen.insert(id) && Some(id) != stop {
            pending.extend_from_slice(&edges[id]);
        }
    }
    seen
}

/// Bound copied source on long lines and deeply nested calls. The location
/// always names the complete expression in this generation.
fn snippet(text: &crate::source::SourceText, at: &Location) -> Result<CallSite, AnalysisError> {
    let offset = |position| {
        text.offset(position)
            .map_err(|_| internal("call position outside its captured source"))
    };
    let start = offset(at.start)?;
    let end = offset(at.end)?;
    let source = &text.as_str()[start..end];
    let prefix = &text.as_str()[text.line_start(at.start.line - 1)..start];
    let source = if source.len() > 512 {
        let mut end = 512;
        while !source.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}…", &source[..end])
    } else {
        source.to_owned()
    };
    let prefix = prefix.trim_start();
    let prefix = if prefix.len() > 128 {
        let mut start = prefix.len() - 128;
        while !prefix.is_char_boundary(start) {
            start += 1;
        }
        format!("…{}", &prefix[start..])
    } else {
        prefix.to_owned()
    };
    Ok(CallSite {
        location: at.clone(),
        source,
        prefix,
    })
}
