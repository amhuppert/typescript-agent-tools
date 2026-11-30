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
            let mut unknown = graph.node_unknown(*node).expect("unknown");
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
        | Filter::Primitives
        | Filter::Defined
        | Filter::DefinedPrimitives => ALL_REASONS,
        Filter::Reason(reason) => 1 << reason as u8,
        Filter::Constructors
        | Filter::Callables
        | Filter::CallableConstructors
        | Filter::Origin(_)
        | Filter::Nulls
        | Filter::Empty => 0,
    }
}
const ALL_REASONS: u8 = (1 << super::graph::REASONS) - 1;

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
///
/// Adopted assumption 7 (`Graph::admits`):
/// - a walk that passes through a full slot, or starts at a view that
///   stands for one, reports the slot's unknown;
/// - a path carries the values still alive on it (`Alive`): past the full
///   slots it crossed, `--sinks` lists a destination only if it holds one of
///   the root's values every one of them held, and goes no further than a
///   full slot that holds none; `--sources` lists an origin only if every
///   one of them held it and the root holds it. So a value a slot turned
///   away is not listed past it;
/// - a relay (`Graph::reason_unknown`) stands for the full slots whose
///   marker reached its operands: `--sources` continues into those operands
///   within the walk, and `--sinks` walks back from them once, after the
///   forward walk, for every relay it met. A relay none of whose operands
///   holds the marker is reported itself, at its operation.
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
    let start = Item {
        node: root,
        filter,
        reasons,
        alive: ALL_ALIVE,
        path: Vec::new(),
    };
    walk_from(graph, root, direction, vec![start], control, work)
}

/// One queued node of a walk: the restriction and reasons it carries, the
/// values still alive on its path (`Alive`), and its steps from the root.
struct Item {
    node: Id,
    filter: Filter,
    reasons: u8,
    alive: u32,
    path: Vec<StepId>,
}

/// No full slot on the path constrains the values.
const ALL_ALIVE: u32 = u32::MAX;

/// Adopted assumption 7: the sets of values still alive on a walk's paths,
/// interned. Past the full slots a path crossed, `--sinks` carries the
/// root's values that every one of them holds, markers included, and
/// `--sources` the values every one of them holds, which a reported origin
/// must be among.
#[derive(Default)]
struct Alive {
    sets: Vec<Vec<Id>>,
    index: std::collections::BTreeMap<Vec<Id>, u32>,
}
impl Alive {
    fn intern(&mut self, set: Vec<Id>) -> u32 {
        if let Some(&id) = self.index.get(&set) {
            return id;
        }
        let id = u32::try_from(self.sets.len()).expect("alive sets fit 32 bits");
        #[cfg(test)]
        ALIVE_INTERNED.with(|count| count.set(count.get() + set.len()));
        self.sets.push(set.clone());
        self.index.insert(set, id);
        id
    }
    fn holds(&self, alive: u32, value: Id) -> bool {
        alive == ALL_ALIVE || self.sets[alive as usize].binary_search(&value).is_ok()
    }
    /// The union of two alive sets.
    fn union(&mut self, a: u32, b: u32) -> u32 {
        if a == ALL_ALIVE || b == ALL_ALIVE {
            return ALL_ALIVE;
        }
        if a == b {
            return a;
        }
        let (left, right) = (&self.sets[a as usize], &self.sets[b as usize]);
        let mut union = Vec::with_capacity(left.len().max(right.len()));
        let (mut i, mut j) = (0, 0);
        while i < left.len() || j < right.len() {
            let next = match (left.get(i), right.get(j)) {
                (Some(&l), Some(&r)) if l == r => {
                    i += 1;
                    j += 1;
                    l
                }
                (Some(&l), Some(&r)) if l < r => {
                    i += 1;
                    l
                }
                (Some(_), Some(&r)) => {
                    j += 1;
                    r
                }
                (Some(&l), None) => {
                    i += 1;
                    l
                }
                (None, Some(&r)) => {
                    j += 1;
                    r
                }
                (None, None) => unreachable!(),
            };
            union.push(next);
        }
        self.intern(union)
    }
}

#[cfg(test)]
thread_local! {
    /// Test-visible: the values the alive sets interned on this thread hold,
    /// summed over every set.
    static ALIVE_INTERNED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
/// The values the alive sets interned on this thread so far hold.
#[cfg(test)]
pub(super) fn alive_interned() -> usize {
    ALIVE_INTERNED.with(std::cell::Cell::get)
}

/// What a walk has visited: per node and the restriction and reasons it
/// was reached under, the union of the values alive on the paths that
/// reached it. A path visits a node again only if it brings a value alive
/// that no earlier path did, so a node is visited at most once per root
/// value, however many paths reach it (owner ruling 1 of V7b's fourth
/// review): a value is alive at a node if some path carried it there.
type Visited = std::collections::BTreeMap<(Id, Filter, u8), u32>;

/// Record that a path reached `key` with `alive`: the grown union to visit
/// it with, or `None` when it brings nothing new.
fn admit(
    visited: &mut Visited,
    sets: &mut Alive,
    key: (Id, Filter, u8),
    alive: u32,
) -> Option<u32> {
    match visited.get(&key).copied() {
        None => {
            visited.insert(key, alive);
            Some(alive)
        }
        Some(known) => {
            let union = sets.union(known, alive);
            if union == known {
                None
            } else {
                visited.insert(key, union);
                Some(union)
            }
        }
    }
}

/// The marker bit of `too_many_values`.
const TOO_MANY_VALUES: u8 = 1 << Reason::TooManyValues as u8;

/// The operands of the relay `node` that hold the `too_many_values`
/// marker; empty for any other node.
fn relay_operands(graph: &Graph, node: Id) -> Vec<Id> {
    graph
        .relay_operands(node)
        .iter()
        .copied()
        .filter(|&operand| graph.marker_reasons(operand) & TOO_MANY_VALUES != 0)
        .collect()
}

/// `walk` from the given items, which all start at `root`'s walk.
fn walk_from(
    graph: &Graph,
    root: Id,
    direction: Direction,
    starts: Vec<Item>,
    control: &Control,
    work: &mut usize,
) -> Result<Reached, AnalysisError> {
    // A primitive return cannot reach a construction result in either direction;
    // nor can an arrow in a mixed callee slot acquire a constructed sink.
    let mut visited = Visited::new();
    let mut alive_sets = Alive::default();
    let mut queue = VecDeque::new();
    for mut start in starts {
        if let Some(alive) = admit(
            &mut visited,
            &mut alive_sets,
            (start.node, start.filter, start.reasons),
            start.alive,
        ) {
            start.alive = alive;
            queue.push_back(start);
        }
    }
    let mut reported_nodes = BTreeSet::new();
    // Each located unknown once, with the first witness found, which is
    // the one an answer keeps (`search_counted`).
    let mut reported_unknowns = BTreeSet::new();
    // The relays a `--sinks` walk met, each once, with its witness.
    let mut relays: Vec<(Id, Vec<StepId>)> = Vec::new();
    let mut relays_met = BTreeSet::new();
    let mut reached = Reached {
        origins: Vec::new(),
        unknowns: Vec::new(),
    };
    // Hubs expanded so far, with the filter and reasons they were reached
    // under. A second expansion of the same triple would only yield nodes
    // this walk has already visited, so each is expanded once per walk.
    let mut expanded = BTreeSet::new();
    let mut ticks = 0usize;
    while let Some(Item {
        node,
        filter,
        reasons,
        alive,
        path,
    }) = queue.pop_front()
    {
        // A later path grew this node's union, and its item visits it.
        if visited.get(&(node, filter, reasons)) != Some(&alive) {
            continue;
        }
        if ticks % 65_536 == 0 {
            control.check().map_err(super::super::resource_failure)?;
        }
        ticks += 1;
        *work += 1;
        let report = graph.report(node);
        // A marker is not a located unknown: it stands for the unknowns of
        // its reason whose nodes the walk reaches over edges. No edge
        // reaches a marker, so only a marker root gets here.
        if graph.is_marker(node) {
            continue;
        }
        if graph.is_unknown(node) {
            if direction == Direction::Sources && (reasons == 0 || !graph.accepts(filter, node)) {
                continue;
            }
            let operands = relay_operands(graph, node);
            if !operands.is_empty() {
                match direction {
                    Direction::Sources => {
                        for operand in operands {
                            let filter = Filter::Reason(Reason::TooManyValues);
                            let reasons = carried(graph, direction, operand, filter, reasons);
                            if let Some(alive) = admit(
                                &mut visited,
                                &mut alive_sets,
                                (operand, filter, reasons),
                                alive,
                            ) {
                                queue.push_back(Item {
                                    node: operand,
                                    filter,
                                    reasons,
                                    alive,
                                    path: path.clone(),
                                });
                            }
                        }
                    }
                    Direction::Sinks => {
                        if relays_met.insert(node) {
                            relays.push((node, path));
                        }
                    }
                }
                continue;
            }
            if reported_unknowns.insert(node) {
                reached.unknowns.push((node, path));
            }
            continue;
        }
        // The first incoming edge locates the external completion in this
        // walk. Continue for a thrown constructor's new.target relation.
        if graph.thrown_exit == Some(node)
            && direction == Direction::Sinks
            && reported_unknowns.insert(node)
        {
            let witness = path
                .last()
                .expect("a thrown exit has an incoming escape step");
            reached
                .unknowns
                .push((graph.thrown_sites[witness], path.clone()));
        }
        let full = graph.full(node);
        let standing = graph.standing(node);
        let at_full = full.is_some() || !standing.is_empty();
        if at_full {
            let mut entries = Vec::with_capacity(standing.len() + 1);
            if let Some(entry) = full {
                entries.push(entry);
            }
            entries.extend_from_slice(standing);
            for (unknown, step) in entries {
                if reported_unknowns.insert(unknown) {
                    let mut witness = path.clone();
                    witness.push(step);
                    reached.unknowns.push((unknown, witness));
                }
            }
        }
        let mut alive = alive;
        if at_full {
            match direction {
                // The root's values the path carries into this slot, and
                // those it holds: none, and the walk goes no further.
                Direction::Sinks => {
                    let carried: Vec<Id> = graph.values[root]
                        .iter()
                        .filter(|&origin| {
                            graph.accepts(filter, origin) && alive_sets.holds(alive, origin)
                        })
                        .collect();
                    if !carried.is_empty() {
                        // In the root's ascending order.
                        let mut kept = carried;
                        if node != root {
                            kept.retain(|&origin| graph.values[node].contains(origin));
                        }
                        if kept.is_empty() {
                            continue;
                        }
                        alive = alive_sets.intern(kept);
                    }
                }
                // The root's values that this slot, and every full slot
                // nearer the root on the path, holds and the walk's
                // restriction accepts: only those can be reported past it.
                Direction::Sources => {
                    let held: Vec<Id> = graph.values[node]
                        .iter()
                        .filter(|&origin| {
                            !graph.is_marker(origin)
                                && graph.accepts(filter, origin)
                                && alive_sets.holds(alive, origin)
                                && graph.values[root].contains(origin)
                        })
                        .collect();
                    alive = alive_sets.intern(held);
                }
            }
        }
        let reported = match direction {
            Direction::Sources => {
                report == Report::Origin
                    && graph.accepts(filter, node)
                    && (alive == ALL_ALIVE
                        || alive_sets.holds(alive, node) && graph.values[root].contains(node))
            }
            Direction::Sinks => {
                node != root
                    && report == Report::Destination
                    && (alive == ALL_ALIVE
                        || alive_sets.sets[alive as usize].iter().any(|&origin| {
                            graph.accepts(filter, origin) && graph.values[node].contains(origin)
                        }))
            }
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
                && let Some(alive) = admit(
                    &mut visited,
                    &mut alive_sets,
                    (target, filter, reasons),
                    alive,
                )
            {
                let mut witness = path.clone();
                // An ordered step list.
                witness.extend_from_slice(&steps);
                queue.push_back(Item {
                    node: target,
                    filter,
                    reasons,
                    alive,
                    path: witness,
                });
            }
        }
    }
    // The full slots the relays a `--sinks` walk met stand for: one
    // backward walk of their reason from all their operands, each witness
    // continuing from the relay's own.
    if !relays.is_empty() {
        let mut starts = Vec::new();
        for (relay, path) in relays {
            let operands = relay_operands(graph, relay);
            for operand in operands {
                let filter = Filter::Reason(Reason::TooManyValues);
                let reasons = carried(graph, Direction::Sources, operand, filter, TOO_MANY_VALUES);
                starts.push(Item {
                    node: operand,
                    filter,
                    reasons,
                    alive: ALL_ALIVE,
                    path: path.clone(),
                });
            }
        }
        let behind = walk_from(graph, root, Direction::Sources, starts, control, work)?;
        for (unknown, path) in behind.unknowns {
            if reported_unknowns.insert(unknown) {
                reached.unknowns.push((unknown, path));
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
            if narrowed != Filter::Empty && graph.values[root].contains(*origin) {
                found.push((*target, narrowed, reasons, vec![*step]));
            }
        }
    }
    // Depth-first frames over edge lists, so results keep edge order.
    let list = |at: Id| match direction {
        Direction::Sources => graph.edges.incoming(at),
        Direction::Sinks => graph.edges.outgoing(at),
    };
    let mut frames = vec![(node, filter, reasons, Vec::<StepId>::new(), list(node))];
    while let Some((at, filter, reasons, steps, mut edges)) = frames.pop() {
        let Some(edge) = edges.advance(&graph.edges) else {
            continue;
        };
        frames.push((at, filter, reasons, steps.clone(), edges));
        *work += 1;
        let edge = &graph.edges[edge];
        let (other, filter) = match direction {
            Direction::Sources => (
                edge.from(),
                graph.intersect(graph.backward_filter(at, filter), edge.filter()),
            ),
            Direction::Sinks => (edge.to(), graph.intersect(filter, edge.filter())),
        };
        // A filtered edge carries none of the root's values when the root
        // holds none it accepts. `Defined` (V4e-2) refuses only a known
        // `undefined`: it stops the walk only where the root's every value
        // is one, not at a root that holds none, such as an ambient binding
        // whose external value is located at its read.
        let prunable = match filter {
            Filter::All => false,
            Filter::Defined => !graph.values[root].is_empty(),
            _ => true,
        };
        if direction == Direction::Sinks
            && prunable
            && !graph.values[root]
                .iter()
                .any(|origin| graph.accepts(filter, origin))
        {
            continue;
        }
        // Adopted assumption 7: backward from a full slot, an edge carried
        // only what the slot holds, so a source that holds none of it sent
        // only values the slot turned away.
        if direction == Direction::Sources
            && graph.full(at).is_some()
            && !graph.values[other]
                .iter()
                .any(|origin| graph.accepts(filter, origin) && graph.values[at].contains(origin))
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
                frames.push((other, filter, reasons, steps, list(other)));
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
        .filter_map(|origin| graph.reason(origin))
        .map(Reason::as_str)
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
    .filter_map(|(node, _)| graph.reason(*node))
    .map(Reason::as_str)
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
        assert!(!graph.values[a].contains(external));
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
        let marker = graph.values[field].iter().next().unwrap();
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
            markers.extend(graph.values[field].iter());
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
        let held = graph.values[inbound].iter().next().unwrap();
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
        graph.values[far] = Default::default();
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
