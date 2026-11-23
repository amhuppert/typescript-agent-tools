//! Deterministic witnesses over solved runtime edges. V6 adds paired returns.
use super::graph::{Filter, Graph, Id, Reason, Report, StepId};
use crate::analysis::AnalysisError;
use crate::resources::Control;
use crate::value_flow::{Direction, Relationship, Unknown};

/// A witness in handles; public steps are made only for a reported path.
fn public_path(
    graph: &Graph,
    path: &[StepId],
    direction: Direction,
) -> Vec<crate::value_flow::Step> {
    let mut steps: Vec<crate::value_flow::Step> =
        path.iter().map(|&step| graph.public_step(step)).collect();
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
    let reached = walk(graph, root, direction, Filter::All, control, work)?;
    let mut results: Vec<Relationship> = reached
        .origins
        .iter()
        .map(|(node, path)| Relationship {
            site: graph.site(*node),
            path: public_path(graph, path, direction),
        })
        .collect();
    let mut unknowns: Vec<Unknown> = reached
        .unknowns
        .iter()
        .map(|(node, path)| {
            let mut unknown = graph.node_unknown(*node).expect("unknown").clone();
            unknown.message = graph.message(*node).to_string();
            unknown.path = public_path(graph, path, direction);
            unknown
        })
        .collect();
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
    // One unknown per location and reason, which reports the location's
    // message (`Graph::message`); the first found keeps its witness.
    unknowns.sort_by(|a, b| (&a.location, &a.reason).cmp(&(&b.location, &b.reason)));
    unknowns.dedup_by(|a, b| a.location == b.location && a.reason == b.reason);
    if direction == Direction::Sources {
        guard(graph, root, &unknowns, control)?;
    }
    Ok((results, unknowns))
}

/// The located unknowns of `reason` whose marker reached `slot`, by the
/// same backward walk as `--sources`. Selection projections use them where
/// a marker stands for external owners.
pub(super) fn sites(
    graph: &Graph,
    slot: Id,
    reason: Reason,
    control: &Control,
) -> Result<BTreeSet<Id>, AnalysisError> {
    let reached = walk(
        graph,
        slot,
        Direction::Sources,
        Filter::Reason(reason),
        control,
        &mut 0,
    )?;
    Ok(reached.unknowns.iter().map(|(node, _)| *node).collect())
}

/// What one walk reached: reportable origins (sources) or destinations
/// (sinks), and located unknowns, each once with the steps from the root,
/// in breadth-first order.
struct Reached {
    origins: Vec<(Id, Vec<StepId>)>,
    unknowns: Vec<(Id, Vec<StepId>)>,
}

/// The reasons `filter` lets through, as `Graph::marker_reasons` bits: no
/// unknown is a constructor, a callable or a `null` literal.
fn filter_reasons(filter: Filter) -> u8 {
    match filter {
        Filter::All
        | Filter::Objects
        | Filter::Receivers
        | Filter::Unknowns
        | Filter::Primitives => ALL_REASONS,
        Filter::Reason(reason) => 1 << reason as u8,
        Filter::Constructors
        | Filter::Callables
        | Filter::CallableConstructors
        | Filter::Origin(_)
        | Filter::Nulls
        | Filter::Empty => 0,
    }
}
const ALL_REASONS: u8 = 0b111;

/// The one witness traversal (design section 6, "Totals"; Part V's search).
/// Breadth-first from `root` over stored edges, carrying the intersected
/// identity restriction, with escape hub chains expanded in place
/// (`neighbors`). Backward (`--sources`), a located unknown is reported
/// only when the walk reached it over edges that can have carried its
/// marker: every node between it and the root holds the marker of its
/// reason, as the root does, and every edge's filter accepts the reason.
/// Propagation carries a marker exactly along such edges, so these are the
/// unknowns whose markers the root holds. Forward (`--sinks`), every
/// unknown reached is an exit.
fn walk(
    graph: &Graph,
    root: Id,
    direction: Direction,
    filter: Filter,
    control: &Control,
    work: &mut usize,
) -> Result<Reached, AnalysisError> {
    let reasons = match direction {
        Direction::Sources => graph.marker_reasons(root) & filter_reasons(filter),
        Direction::Sinks => ALL_REASONS,
    };
    // A primitive return cannot reach a construction result in either direction;
    // nor can an arrow in a mixed callee slot acquire a constructed sink.
    let mut visited = BTreeSet::from([(root, filter, reasons)]);
    let mut queue = VecDeque::from([(root, filter, reasons, Vec::<StepId>::new())]);
    let mut reported_nodes = BTreeSet::new();
    let mut reached = Reached {
        origins: Vec::new(),
        unknowns: Vec::new(),
    };
    // Hubs expanded so far, with the filter and reasons they were reached
    // under. A second expansion of the same triple would only yield nodes
    // this walk has already visited, so each is expanded once per walk.
    let mut expanded = BTreeSet::new();
    let mut ticks = 0usize;
    while let Some((node, filter, reasons, path)) = queue.pop_front() {
        if ticks % 65_536 == 0 {
            control.check().map_err(super::super::resource_failure)?;
        }
        ticks += 1;
        *work += 1;
        let value = &graph.nodes[node];
        // A marker is not a located unknown: it stands for the unknowns of
        // its reason whose nodes the walk reaches over edges. No edge
        // reaches a marker, so only a marker root gets here.
        if graph.is_marker(node) {
            continue;
        }
        if graph.node_unknown(node).is_some() {
            if direction == Direction::Sources && (reasons == 0 || !graph.accepts(filter, node)) {
                continue;
            }
            reached.unknowns.push((node, path));
            continue;
        }
        let reported = match direction {
            Direction::Sources => value.report == Report::Origin && graph.accepts(filter, node),
            Direction::Sinks => node != root && value.report == Report::Destination,
        };
        if reported && reported_nodes.insert(node) {
            reached.origins.push((node, path.clone()));
        }
        let step = Step {
            root,
            filter,
            reasons,
            direction,
        };
        let mut next = neighbors(graph, step, node, &mut expanded, work);
        // Fields of one allocation share its location: their key orders them.
        next.sort_by(|a, b| graph.compare_sites(a.0, b.0));
        for (target, filter, reasons, steps) in next {
            // Only unknowns pass a reason filter: without a reason left,
            // nothing beyond is reported.
            let unknowns_only = matches!(filter, Filter::Reason(_) | Filter::Unknowns);
            if filter != Filter::Empty
                && !(unknowns_only && reasons == 0)
                && visited.insert((target, filter, reasons))
            {
                let mut witness = path.clone();
                // An ordered step list.
                witness.extend_from_slice(&steps);
                queue.push_back((target, filter, reasons, witness));
            }
        }
    }
    Ok(reached)
}

/// What a walk carries into one node's neighbors.
#[derive(Clone, Copy)]
struct Step {
    root: Id,
    filter: Filter,
    reasons: u8,
    direction: Direction,
}

/// The reasons left after a backward step onto `node` under `filter`: those
/// that `node` holds the marker of and the filter accepts.
fn carried(graph: &Graph, direction: Direction, node: Id, filter: Filter, reasons: u8) -> u8 {
    match direction {
        Direction::Sources if reasons != 0 => {
            reasons & graph.marker_reasons(node) & filter_reasons(filter)
        }
        Direction::Sources => 0,
        Direction::Sinks => reasons,
    }
}

/// The nodes one witness step from `node`, in edge order, with their
/// filters, reasons and steps. Escape hubs are expanded in place: a chain
/// of hubs between two nodes is one breadth-first level, as the exchange
/// edge it replaces was, so an exit behind a hub keeps its place among the
/// unknowns a search finds first. Hub edges carry no steps of their own
/// beyond the `escape` step at the exit.
fn neighbors(
    graph: &Graph,
    walk: Step,
    node: Id,
    expanded: &mut BTreeSet<(Id, Filter, u8)>,
    work: &mut usize,
) -> Vec<(Id, Filter, u8, Vec<StepId>)> {
    let Step {
        root,
        filter,
        reasons,
        direction,
    } = walk;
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
                let reasons = carried(graph, direction, *origin, narrowed, reasons);
                found.push((*origin, narrowed, reasons, vec![*step]));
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
                found.push((*target, narrowed, reasons, vec![*step]));
            }
        }
    }
    // Depth-first frames over edge lists, so results keep edge order.
    let mut frames = vec![(node, filter, reasons, Vec::<StepId>::new(), 0usize)];
    while let Some((at, filter, reasons, steps, index)) = frames.pop() {
        let edges = match direction {
            Direction::Sources => &graph.incoming[at],
            Direction::Sinks => &graph.outgoing[at],
        };
        let Some(&edge) = edges.get(index) else {
            continue;
        };
        frames.push((at, filter, reasons, steps.clone(), index + 1));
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
        let reasons = carried(graph, direction, other, filter, reasons);
        let mut steps = steps;
        if let Some(step) = edge.step() {
            steps.push(step);
        }
        if graph.is_hub(other) {
            if filter != Filter::Empty && expanded.insert((other, filter, reasons)) {
                frames.push((other, filter, reasons, steps, 0));
            }
        } else {
            found.push((other, filter, reasons, steps));
        }
    }
    found
}

/// Part V's marker guard. Propagation carries an unknown's reason, not its
/// site, so a `--sources` answer must account for every reason its root's
/// solution holds. When the reported unknowns lack a reason the root holds,
/// one backward walk over the same edges and filters, without call/return
/// pairing, must reach a located unknown of that reason. A marker that only
/// pairing excludes (V6: `a = identity({})` beside `identity(external())`)
/// is legitimate. A marker that reaches no located unknown is an internal
/// failure, never a `complete` answer.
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
    // The walk is unpaired until V6 pairs `--sources`; this one stays so.
    let reached: BTreeSet<&str> = walk(
        graph,
        root,
        Direction::Sources,
        Filter::All,
        control,
        &mut 0,
    )?
    .unknowns
    .iter()
    .filter_map(|(node, _)| graph.node_unknown(*node))
    .map(|unknown| unknown.reason.as_str())
    .collect();
    match missing.iter().find(|reason| !reached.contains(**reason)) {
        None => Ok(()),
        Some(reason) => Err(super::super::internal(&format!(
            "value-flow root holds a {reason} marker that reaches no located unknown"
        ))),
    }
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
        // The call's unknown stays at its node; `a` holds its marker.
        assert!(!graph.values[a].contains(&external));
        assert_eq!(graph.marker_reasons(a), 1 << Reason::ExternalCode as u8);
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
        // Selecting the marker as an accessor receiver does: by its reason.
        let marker = *graph.values[field].iter().next().unwrap();
        let filter = graph.origin_filter(marker);
        assert!(filter == Filter::Reason(Reason::ExternalCode));
        graph.transfer(field, read, None, filter);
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

    #[test]
    fn an_unknown_is_reported_only_over_edges_that_carried_its_marker() {
        // Two calls feed `root` through `near` and `far`. `far` holds no
        // marker (a solution that lost it), so its call is not one of the
        // root's sites, although an edge reaches it; `near`'s call is.
        let mut graph = Graph::default();
        let first = graph.unknown(at(1), "external_code", "near call");
        let second = graph.unknown(at(2), "external_code", "far call");
        let (near, far, root) = (
            slot(&mut graph, 3),
            slot(&mut graph, 4),
            slot(&mut graph, 5),
        );
        graph.edge(first, near, None);
        graph.edge(second, far, None);
        graph.values[far].clear();
        graph.edge(near, root, None);
        graph.edge(far, root, None);
        let (_, unknowns) = search(&graph, root, Direction::Sources, &control()).unwrap();
        assert_eq!(unknowns.len(), 1, "{unknowns:?}");
        assert_eq!(unknowns[0].message, "near call");
        // A reason the root does not hold reports no site of it.
        let deferred = graph.unknown(at(6), "unsupported_semantic_form", "deferred");
        let blocked = slot(&mut graph, 7);
        graph.transfer(
            deferred,
            blocked,
            None,
            Filter::Reason(Reason::ExternalCode),
        );
        graph.edge(blocked, root, None);
        let (_, unknowns) = search(&graph, root, Direction::Sources, &control()).unwrap();
        assert_eq!(unknowns.len(), 1, "{unknowns:?}");
        // The selection projections' recovery is the same walk.
        let sites = super::sites(&graph, root, Reason::ExternalCode, &control()).unwrap();
        assert_eq!(sites, BTreeSet::from([first]));
        assert!(
            super::sites(&graph, root, Reason::UnsupportedSemanticForm, &control())
                .unwrap()
                .is_empty()
        );
    }

    /// Owner ruling `e3cbfeb6`: the message at a shared location is the
    /// precedence winner, whichever rule reaches it first. At the boundary
    /// (`Graph::boundary`) and at search's one unknown per location and
    /// reason, in both orders.
    #[test]
    fn a_shared_location_reports_the_same_message_whichever_rule_comes_first() {
        let lookup = "property lookup may reach external code: an escaped or external object, or a Proxy, may receive the receiver, a stored value and the key here";
        let read = "property read of an external value may enter external code; its value and mutations are unknown";
        assert!(
            super::super::graph::message_precedence(lookup)
                < super::super::graph::message_precedence(read)
        );
        for (first, second) in [(lookup, read), (read, lookup)] {
            // One boundary, two rules.
            let mut graph = Graph::default();
            let boundary = graph.boundary(at(2), first);
            assert_eq!(graph.boundary(at(2), second), boundary);
            let root = slot(&mut graph, 3);
            graph.edge(boundary, root, None);
            let (_, unknowns) = search(&graph, root, Direction::Sources, &control()).unwrap();
            assert_eq!(unknowns.len(), 1, "{unknowns:?}");
            assert_eq!(unknowns[0].message, lookup, "boundary, {first:?} first");
            // Two unknowns of one reason at one location.
            let mut graph = Graph::default();
            let (a, b) = (
                graph.unknown(at(2), "external_code", first),
                graph.unknown(at(2), "external_code", second),
            );
            let root = slot(&mut graph, 3);
            graph.edge(a, root, None);
            graph.edge(b, root, None);
            let (_, unknowns) = search(&graph, root, Direction::Sources, &control()).unwrap();
            assert_eq!(unknowns.len(), 1, "{unknowns:?}");
            assert_eq!(unknowns[0].message, lookup, "search, {first:?} first");
        }
    }

    /// Review round 3: an unknown registered as a boundary and a boundary
    /// made at its location report one message, the precedence winner,
    /// whichever comes first, also from a root that only the canonical
    /// boundary feeds.
    #[test]
    fn a_registered_unknown_and_a_boundary_at_its_location_share_the_winning_message() {
        let iteration = "iteration of a value other than an array literal or rest array is not modeled; its iterator may run code, so the values it yields are unknown";
        let call = "call may enter external or deferred runtime code; values, writes and callback effects are unknown";
        let winner = std::cmp::min_by_key(iteration, call, |m| {
            super::super::graph::message_precedence(m)
        });
        for registered_first in [true, false] {
            let mut graph = Graph::default();
            let canonical = if registered_first {
                let unknown = graph.unknown(at(2), "external_code", iteration);
                graph.register_boundary(unknown);
                graph.boundary(at(2), call)
            } else {
                let boundary = graph.boundary(at(2), call);
                let unknown = graph.unknown(at(2), "external_code", iteration);
                graph.register_boundary(unknown);
                boundary
            };
            let root = slot(&mut graph, 3);
            graph.edge(canonical, root, None);
            let (_, unknowns) = search(&graph, root, Direction::Sources, &control()).unwrap();
            assert_eq!(unknowns.len(), 1, "{unknowns:?}");
            assert_eq!(
                unknowns[0].message, winner,
                "registered first: {registered_first}"
            );
        }
    }
}
