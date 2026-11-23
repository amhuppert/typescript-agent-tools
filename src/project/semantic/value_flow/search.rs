//! Deterministic witnesses over solved runtime edges. V6 adds paired returns.
use super::graph::{Filter, Graph, Id, Report, StepId};
use crate::analysis::AnalysisError;
use crate::resources::Control;
use crate::value_flow::{Direction, Relationship, Step, Unknown};

/// A witness in handles; public steps are made only for a reported path.
fn public_path(graph: &Graph, path: &[StepId], direction: Direction) -> Vec<Step> {
    let mut steps: Vec<Step> = path.iter().map(|&step| graph.public_step(step)).collect();
    if direction == Direction::Sources {
        steps.reverse();
    }
    steps
}
use std::collections::{BTreeSet, VecDeque};

pub(super) fn search(
    graph: &Graph,
    root: Id,
    direction: Direction,
    control: &Control,
) -> Result<(Vec<Relationship>, Vec<Unknown>), AnalysisError> {
    search_counted(graph, root, direction, control, &mut 0)
}

/// `search`, adding to `work` each node it takes from the queue and each
/// edge it examines.
pub(super) fn search_counted(
    graph: &Graph,
    root: Id,
    direction: Direction,
    control: &Control,
    work: &mut usize,
) -> Result<(Vec<Relationship>, Vec<Unknown>), AnalysisError> {
    // Carry intersected identity restrictions through the whole witness.
    // A primitive return cannot reach a construction result in either direction;
    // nor can an arrow in a mixed callee slot acquire a constructed sink.
    let mut visited = BTreeSet::from([(root, Filter::All)]);
    let mut queue = VecDeque::from([(root, Filter::All, Vec::<StepId>::new())]);
    let mut reported_nodes = BTreeSet::new();
    let mut results = Vec::new();
    let mut unknowns = Vec::new();
    // Boundaries and deferrals are stored edges and follow the same traversal
    // as authored transfers.
    // Hubs expanded so far, with the filter they were reached under. A
    // second expansion of the same pair would only yield nodes this search
    // has already visited under the same filters, so each pair is expanded
    // once per search.
    let mut expanded = BTreeSet::new();
    let mut ticks = 0usize;
    while let Some((node, filter, path)) = queue.pop_front() {
        if ticks % 65_536 == 0 {
            control.check().map_err(super::super::resource_failure)?;
        }
        ticks += 1;
        *work += 1;
        let value = &graph.nodes[node];
        // A marker is not a located unknown: it stands for the unknowns of
        // its reason that reach inbound hubs, which the search reaches over
        // edges. No edge reaches a marker, so only a marker root gets here.
        if graph.is_marker(node) {
            continue;
        }
        if let Some(unknown) = graph.node_unknown(node) {
            if direction == Direction::Sources && !graph.accepts(filter, node) {
                continue;
            }
            let mut unknown = unknown.clone();
            unknown.path = public_path(graph, &path, direction);
            unknowns.push(unknown);
            continue;
        }
        let reported = match direction {
            Direction::Sources => value.report == Report::Origin && graph.accepts(filter, node),
            Direction::Sinks => node != root && value.report == Report::Destination,
        };
        if reported && reported_nodes.insert(node) {
            results.push(Relationship {
                site: graph.site(node),
                path: public_path(graph, &path, direction),
            });
        }
        let mut next = neighbors(graph, root, node, filter, direction, &mut expanded, work);
        // Fields of one allocation share its location: their key orders them.
        next.sort_by(|a, b| graph.compare_sites(a.0, b.0));
        for (target, filter, steps) in next {
            if filter != Filter::Empty && visited.insert((target, filter)) {
                let mut witness = path.clone();
                // An ordered step list.
                witness.extend_from_slice(&steps);
                queue.push_back((target, filter, witness));
            }
        }
    }
    results.sort_by(|a, b| {
        (
            &a.site.location,
            &a.site.kind,
            &a.site.name,
            &a.site.key,
            &a.site.key_kind,
            &a.site.key_class,
            &a.site.role,
        )
            .cmp(&(
                &b.site.location,
                &b.site.kind,
                &b.site.name,
                &b.site.key,
                &b.site.key_kind,
                &b.site.key_class,
                &b.site.role,
            ))
    });
    unknowns.sort_by(|a, b| (&a.location, &a.reason).cmp(&(&b.location, &b.reason)));
    unknowns.dedup_by(|a, b| a.location == b.location && a.reason == b.reason);
    if direction == Direction::Sources {
        guard(graph, root, &unknowns, control)?;
    }
    Ok((results, unknowns))
}

/// The nodes one witness step from `node`, in edge order, with their
/// filters and steps. Escape hubs are expanded in place: a chain of hubs
/// between two nodes is one breadth-first level, as the exchange edge it
/// replaces was, so an exit behind a hub keeps its place among the unknowns
/// a search finds first. Hub edges carry no steps of their own beyond the
/// `escape` step at the exit.
fn neighbors(
    graph: &Graph,
    root: Id,
    node: Id,
    filter: Filter,
    direction: Direction,
    expanded: &mut BTreeSet<(Id, Filter)>,
    work: &mut usize,
) -> Vec<(Id, Filter, Vec<StepId>)> {
    let mut found = Vec::new();
    // Search-only origins (`Graph::report_sources`): a node that stands for
    // origins it does not hold reports them.
    if direction == Direction::Sources
        && let Some(origins) = graph.report_sources.get(&node)
    {
        for (origin, step) in origins {
            *work += 1;
            let narrowed = graph.intersect(filter, Filter::Origin(*origin));
            if narrowed != Filter::Empty {
                found.push((*origin, narrowed, vec![*step]));
            }
        }
    }
    // Search-only edges (`Graph::report_edges`), each for one origin, which
    // the root must hold.
    if direction == Direction::Sinks
        && let Some(edges) = graph.report_edges.get(&node)
    {
        for (origin, target, step) in edges {
            *work += 1;
            let narrowed = graph.intersect(filter, Filter::Origin(*origin));
            if narrowed != Filter::Empty && graph.values[root].contains(origin) {
                found.push((*target, narrowed, vec![*step]));
            }
        }
    }
    // Depth-first frames over edge lists, so results keep edge order.
    let mut frames = vec![(node, filter, Vec::<StepId>::new(), 0usize)];
    while let Some((at, filter, steps, index)) = frames.pop() {
        let edges = match direction {
            Direction::Sources => &graph.incoming[at],
            Direction::Sinks => &graph.outgoing[at],
        };
        let Some(&edge) = edges.get(index) else {
            continue;
        };
        frames.push((at, filter, steps.clone(), index + 1));
        *work += 1;
        let edge = &graph.edges[edge];
        let (other, filter) = match direction {
            Direction::Sources => (
                edge.from(),
                graph.intersect(graph.backward_filter(at, filter), edge.filter),
            ),
            Direction::Sinks => (edge.to(), graph.intersect(filter, edge.filter)),
        };
        if direction == Direction::Sinks
            && filter != Filter::All
            && !graph.values[root]
                .iter()
                .any(|&origin| graph.accepts(filter, origin))
        {
            continue;
        }
        let mut steps = steps;
        if let Some(step) = edge.step() {
            steps.push(step);
        }
        if graph.is_hub(other) {
            if filter != Filter::Empty && expanded.insert((other, filter)) {
                frames.push((other, filter, steps, 0));
            }
        } else {
            found.push((other, filter, steps));
        }
    }
    found
}

/// Part V's marker guard. Propagation carries an unknown's reason, not its
/// site, so a `--sources` answer must account for every reason its root's
/// solution holds. When the reported unknowns lack a reason the root holds,
/// one backward traversal over the same edges and filters, without
/// call/return pairing, must reach a located unknown of that reason. A marker
/// that only pairing excludes (V6: `a = identity({})` beside
/// `identity(external())`) is legitimate. A marker that reaches no located
/// unknown is an internal failure, never a `complete` answer.
pub(super) fn guard(
    graph: &Graph,
    root: Id,
    reported: &[Unknown],
    control: &Control,
) -> Result<(), AnalysisError> {
    let missing: BTreeSet<&str> = graph.values[root]
        .iter()
        .filter_map(|&origin| graph.node_unknown(origin))
        .map(|unknown| unknown.reason.as_str())
        .filter(|reason| !reported.iter().any(|unknown| unknown.reason == *reason))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let reached = unpaired_reasons(graph, root, control)?;
    match missing.iter().find(|reason| !reached.contains(**reason)) {
        None => Ok(()),
        Some(reason) => Err(super::super::internal(&format!(
            "value-flow root holds a {reason} marker that reaches no located unknown"
        ))),
    }
}

/// The reasons of the located unknowns a backward traversal from `root`
/// reaches without call/return pairing, under the witness search's filters.
fn unpaired_reasons(
    graph: &Graph,
    root: Id,
    control: &Control,
) -> Result<BTreeSet<String>, AnalysisError> {
    let mut visited = BTreeSet::from([(root, Filter::All)]);
    let mut queue = VecDeque::from([(root, Filter::All)]);
    let mut reasons = BTreeSet::new();
    let mut ticks = 0usize;
    while let Some((node, filter)) = queue.pop_front() {
        if ticks % 65_536 == 0 {
            control.check().map_err(super::super::resource_failure)?;
        }
        ticks += 1;
        if graph.is_marker(node) {
            continue;
        }
        if let Some(unknown) = graph.node_unknown(node) {
            if graph.accepts(filter, node) {
                reasons.insert(unknown.reason.clone());
            }
            continue;
        }
        let filter = graph.backward_filter(node, filter);
        let next: Vec<(Id, Filter)> = graph.incoming[node]
            .iter()
            .map(|&edge| {
                (
                    graph.edges[edge].from(),
                    graph.intersect(filter, graph.edges[edge].filter),
                )
            })
            .collect();
        for (target, filter) in next {
            if filter != Filter::Empty && visited.insert((target, filter)) {
                queue.push_back((target, filter));
            }
        }
    }
    Ok(reasons)
}

#[cfg(test)]
mod tests {
    use super::super::graph::{Report, site};
    use super::*;
    use crate::references::Location;
    use crate::resources::Limits;
    use crate::source::SourcePosition;

    fn at(line: usize) -> Location {
        let position = SourcePosition { line, column: 1 };
        Location {
            file: "main.ts".into(),
            start: position,
            end: position,
        }
    }
    fn slot(graph: &mut Graph, line: usize) -> Id {
        graph.node(site("expression", None, None, at(line)), Report::Internal)
    }
    fn control() -> Control {
        Control::new(Limits::default(), None)
    }

    /// `a = identity({})` beside `b = identity(external())`: the shared
    /// parameter gives `a` the call's marker.
    fn identity(graph: &mut Graph) -> Id {
        let literal = graph.node(site("object_literal", None, None, at(4)), Report::Origin);
        let external = graph.unknown(at(5), "external_code", "external call");
        let (first, second) = (slot(graph, 4), slot(graph, 5));
        let (parameter, returns, a) = (slot(graph, 3), slot(graph, 3), slot(graph, 4));
        graph.edge(literal, first, None);
        graph.edge(external, second, None);
        graph.edge(first, parameter, None);
        graph.edge(second, parameter, None);
        graph.edge(parameter, returns, None);
        graph.edge(returns, a, None);
        assert!(graph.values[a].contains(&external));
        a
    }

    #[test]
    fn a_marker_that_only_pairing_excludes_is_accepted() {
        let mut graph = Graph::default();
        let a = identity(&mut graph);
        // The unpaired answer reports the call.
        let (_, unknowns) = search(&graph, a, Direction::Sources, &control()).unwrap();
        assert_eq!(unknowns.len(), 1);
        // A paired answer (V6) drops it; the unpaired traversal reaches it.
        guard(&graph, a, &[], &control()).unwrap();
    }

    #[test]
    fn a_marker_that_reaches_no_located_unknown_is_an_internal_failure() {
        let mut graph = Graph::default();
        let root = slot(&mut graph, 1);
        let lost = graph.unknown(at(2), "unsupported_semantic_form", "no edge");
        // A solution entry with no edge to its unknown: a solver defect.
        graph.include(root, lost);
        let error = search(&graph, root, Direction::Sources, &control()).unwrap_err();
        assert!(
            format!("{error:?}").contains("reaches no located unknown"),
            "{error:?}"
        );
        // Sinks report exits only, so a marked root may answer without one.
        let (_, unknowns) = search(&graph, root, Direction::Sinks, &control()).unwrap();
        assert!(unknowns.is_empty());
    }

    #[test]
    fn a_hub_marker_is_accepted_only_through_its_hub() {
        // An object escapes at an external call; its field holds the
        // marker, and the search recovers the call through the hub.
        let mut graph = Graph::default();
        let object = graph.node(site("object_literal", None, None, at(1)), Report::Origin);
        graph
            .allocations
            .insert(object, super::super::graph::Allocation::Object);
        let call = graph.boundary(at(2), "external call");
        graph.escape_direct(object, call);
        graph.escape_storage(object);
        let field = graph.field(object, &"f".into());
        let read = slot(&mut graph, 3);
        // Selecting the marker by identity, as an accessor receiver does.
        let marker = *graph.values[field].iter().next().unwrap();
        graph.transfer(field, read, None, Filter::Origin(marker));
        let (_, unknowns) = search(&graph, read, Direction::Sources, &control()).unwrap();
        assert_eq!(unknowns.len(), 1);
        assert_eq!(unknowns[0].location, at(2));
        guard(&graph, read, &[], &control()).unwrap();
        // The same marker without its hub's link reaches nothing.
        let orphan = slot(&mut graph, 4);
        graph.include(orphan, marker);
        assert!(search(&graph, orphan, Direction::Sources, &control()).is_err());
    }

    #[test]
    fn one_marker_per_reason_recovers_each_slots_own_sites_through_its_hubs() {
        // Two objects escape at their own calls. Both fields hold the one
        // external-code marker, and each read recovers only its own call,
        // over the edges into its owner's hubs.
        let mut graph = Graph::default();
        let mut reads = Vec::new();
        for line in [1, 3] {
            let object = graph.node(site("object_literal", None, None, at(line)), Report::Origin);
            graph
                .allocations
                .insert(object, super::super::graph::Allocation::Object);
            let call = graph.boundary(at(line + 1), "external call");
            graph.escape_direct(object, call);
            graph.escape_storage(object);
            let field = graph.field(object, &"f".into());
            let read = slot(&mut graph, line + 1);
            graph.edge(field, read, None);
            reads.push((field, read, at(line + 1)));
        }
        let mut markers = BTreeSet::new();
        for &(field, _, _) in &reads {
            #[allow(clippy::disallowed_methods, reason = "an ordered value set")]
            markers.extend(graph.values[field].iter().copied());
        }
        assert_eq!(markers.len(), 1, "one marker per reason");
        let marker = *markers.iter().next().unwrap();
        assert!(graph.is_marker(marker));
        for (_, read, call) in reads {
            let (_, unknowns) = search(&graph, read, Direction::Sources, &control()).unwrap();
            assert_eq!(unknowns.len(), 1, "{unknowns:?}");
            assert_eq!(unknowns[0].location, call);
            assert_eq!(unknowns[0].message, "external call");
            guard(&graph, read, &[], &control()).unwrap();
        }
        // A marker is never a root; as one it reaches no located unknown.
        assert!(search(&graph, marker, Direction::Sources, &control()).is_err());
        // A hub that no located unknown reaches leaves a slot it feeds with
        // a marker the guard rejects.
        let lonely = graph.node(site("object_literal", None, None, at(5)), Report::Origin);
        graph
            .allocations
            .insert(lonely, super::super::graph::Allocation::Object);
        let (inbound, _) = graph.hub(lonely);
        let deferred = graph.unknown(at(6), "unsupported_semantic_form", "deferred");
        graph.include(inbound, deferred);
        let orphan = slot(&mut graph, 7);
        let held = *graph.values[inbound].iter().next().unwrap();
        assert!(graph.is_marker(held));
        graph.include(orphan, held);
        let error = search(&graph, orphan, Direction::Sources, &control()).unwrap_err();
        assert!(
            format!("{error:?}").contains("reaches no located unknown"),
            "{error:?}"
        );
        assert!(guard(&graph, orphan, &[], &control()).is_err());
    }
}
