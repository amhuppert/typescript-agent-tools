use super::super::super::facts::Operation;
use super::super::super::graph::{Iteration, Property};
use super::super::tests::at;
use super::super::*;
use crate::resources::Limits;

fn slot(graph: &mut Graph) -> Id {
    graph.node(site("expression", None, None, at(1)), Report::Internal)
}

fn literal(graph: &mut Graph, name: &str) -> Id {
    let id = graph.node(site("literal", None, None, at(1)), Report::Origin);
    graph.literal_keys.insert(id, name.into());
    id
}

fn object(graph: &mut Graph, kind: Allocation) -> Id {
    let id = graph.node(site("object", None, None, at(1)), Report::Origin);
    graph.allocations.insert(id, kind);
    id
}

fn field(graph: &mut Graph, owner: Id, key: Key) -> Id {
    let value = literal(graph, "data");
    let storage = graph.store_field(owner, &key);
    graph.include(storage, value);
    value
}

fn read(graph: &mut Graph, receiver: Id, key: Option<Key>) -> usize {
    let value = slot(graph);
    let field = Member::Field { terminus: false };
    graph.properties.push(Property {
        receiver,
        value,
        key,
        access: Access::Load,
        location: at(2),
        object: field,
        array: field,
        function: field,
        class: field,
    });
    graph.properties.len() - 1
}

fn runtime(graph: &mut Graph, receiver: Id) -> (usize, Id) {
    let parent = read(graph, receiver, None);
    let operand = slot(graph);
    graph.runtime_keys.insert(parent, (operand, true, at(3)));
    (parent, operand)
}

fn exits(graph: &Graph, key: Id, control: &Control) -> Vec<crate::value_flow::Unknown> {
    super::super::super::search::search(graph, key, crate::value_flow::Direction::Sinks, control)
        .unwrap()
        .1
}

#[test]
fn only_the_evaluated_key_records_an_escape_on_an_external_read() {
    let mut graph = Graph::default();
    let control = Control::new(Limits::default(), None);
    let receiver = graph.boundary(at(1), "external receiver");
    let dot = read(&mut graph, receiver, Some("a".into()));
    let element = read(&mut graph, receiver, Some("a".into()));
    graph.properties[element].location = at(3);
    let key = literal(&mut graph, "a");
    graph.key_operands.insert(element, key);
    let mut solver = Solver::new(&mut graph, &control).unwrap();
    let late = read(&mut graph, receiver, Some("a".into()));
    graph.properties[late].location = at(4);
    for property in [dot, element, late] {
        solver
            .access(&mut graph, property, receiver, receiver, false, &control)
            .unwrap();
        // On a direct external read the only possible owner part is the trap key.
        assert_eq!(
            solver.watches.owner_part_runs.get(&(property, receiver)),
            (property == element).then_some(&1)
        );
        let result = graph.properties[property].value;
        assert!(
            graph.values[result]
                .iter()
                .any(|id| graph.reason(id) == Some(Reason::ExternalCode))
        );
    }
    let traps = exits(&graph, key, &control);
    assert_eq!(traps.len(), 1);
    assert_eq!(traps[0].location, at(3));
}

#[test]
fn sparse_reference_agrees_before_and_after_growth_and_widening() {
    use PropertyState::*;
    let mut graph = Graph::default();
    assert_eq!(PropertyStates::new(&graph).get(0), Ordinary);
    let receiver = slot(&mut graph);
    let (parent, _) = runtime(&mut graph, receiver);
    read(&mut graph, receiver, Some("x".into()));
    let mut states = PropertyStates::new(&graph);
    let mut reference = BTreeMap::from([(parent, Pending)]);
    let check = |states: &PropertyStates, reference: &BTreeMap<usize, PropertyState>, end| {
        for p in 0..=end {
            let expected = reference.get(&p).copied().unwrap_or(Ordinary);
            assert_eq!(states.get(p), expected, "property {p}");
        }
    };
    check(&states, &reference, 2);
    for (p, state) in [
        (2, Protocol),
        (3, IterationRead),
        (4, Child { written: parent }),
        (33, Child { written: parent }),
        (34, Child { written: parent }),
    ] {
        check(&states, &reference, p);
        states.add(p, state);
        reference.insert(p, state);
        check(&states, &reference, p + 1);
        if p == 4 {
            states.resolve(parent, Some(p));
            reference.insert(parent, Resolved { child: p });
        } else if p == 33 {
            states.resolve(parent, None);
            reference.insert(parent, Wide);
        }
    }
}

#[test]
fn widening_replays_the_parent_and_keeps_the_watched_exact_child() {
    let mut graph = Graph::default();
    let control = Control::new(Limits::default(), None);
    let owner = object(&mut graph, Allocation::Object);
    let a = field(&mut graph, owner, "a".into());
    let b = field(&mut graph, owner, "b".into());
    let (parent, operand) = runtime(&mut graph, owner);
    let result = graph.properties[parent].value;
    let mut solver = Solver::new(&mut graph, &control).unwrap();
    solver.propagate(&mut graph, &control).unwrap();
    assert!(graph.values[result].is_empty());

    let first = literal(&mut graph, "a");
    graph.edge(first, operand, None);
    solver.propagate(&mut graph, &control).unwrap();
    assert!(graph.values[result].contains(a));
    assert!(!graph.values[result].contains(b));
    let child = solver.keyed_operations[&(parent, "a".into())];
    assert_eq!(solver.watches.receivers(owner, child), [owner]);

    let second = literal(&mut graph, "b");
    graph.edge(second, operand, None);
    solver.propagate(&mut graph, &control).unwrap();
    assert!(graph.values[result].contains(b));
    assert_eq!(graph.resolved_key_names[&parent], None);
    assert_eq!(solver.watches.receivers(owner, parent), [owner]);
    assert_eq!(solver.watches.receivers(owner, child), [owner]);

    // Relinking must replay both watches. The wide parent alone can
    // supply both fields, so the values cannot prove the child followed.
    let linked = object(&mut graph, Allocation::Object);
    let linked_a = field(&mut graph, linked, "a".into());
    let linked_b = field(&mut graph, linked, "b".into());
    let links = graph.prototype_links(owner);
    graph.include(links, linked);
    solver.relink(owner);
    solver.propagate(&mut graph, &control).unwrap();
    assert!(graph.values[result].contains(linked_a));
    assert!(graph.values[result].contains(linked_b));
    assert_eq!(solver.watches.receivers(linked, parent), [owner]);
    assert_eq!(solver.watches.receivers(linked, child), [owner]);

    // On a separate candidate the child alone still reads only "a".
    // A trap there would receive the written key operand.
    let proto = object(&mut graph, Allocation::Object);
    let inherited = field(&mut graph, proto, "a".into());
    let unrelated = field(&mut graph, proto, "b".into());
    solver
        .access(&mut graph, child, owner, proto, true, &control)
        .unwrap();
    assert!(graph.values[result].contains(inherited));
    assert!(!graph.values[result].contains(unrelated));
    assert_eq!(solver.key_operand(&graph, child), Some((parent, operand)));

    // Only the retained child visits this separate receiver. Escaping the
    // prototype above would also send the original receiver out, letting
    // the wide parent mask a missing key escape on the child.
    let other = object(&mut graph, Allocation::Object);
    solver
        .access(&mut graph, child, other, other, false, &control)
        .unwrap();
    assert!(exits(&graph, first, &control).is_empty());
    assert!(exits(&graph, second, &control).is_empty());

    // Escape replays the exact read with both values of the written operand.
    let exit = graph.boundary(at(4), "receiver escaped");
    solver.escape_direct(&mut graph, exit, other);
    solver.propagate(&mut graph, &control).unwrap();
    assert!(!graph.values[result].contains(unrelated));
    for key in [first, second] {
        let traps = exits(&graph, key, &control);
        assert_eq!(traps.len(), 1);
        assert_eq!(traps[0].location, at(2));
        assert_eq!(traps[0].path.last().unwrap().step, "escape");
    }
    assert!(
        !solver
            .watches
            .owner_part(child, other, OwnerRead::KeyEscape)
    );
}

#[test]
fn empty_key_waits_for_finish_then_stays_dynamic() {
    let mut graph = Graph::default();
    let control = Control::new(Limits::default(), None);
    let owner = object(&mut graph, Allocation::Object);
    let data = field(&mut graph, owner, "b".into());
    let (parent, operand) = runtime(&mut graph, owner);
    let result = graph.properties[parent].value;
    let mut solver = Solver::new(&mut graph, &control).unwrap();
    solver.propagate(&mut graph, &control).unwrap();
    assert!(graph.values[result].is_empty());
    solver.finish_keys(&mut graph, &control).unwrap();
    assert!(graph.values[result].contains(data));
    let key = literal(&mut graph, "a");
    graph.include(operand, key);
    solver.propagate(&mut graph, &control).unwrap();
    assert_eq!(graph.resolved_key_names[&parent], None);
    assert!(!solver.keyed_operations.contains_key(&(parent, "a".into())));
}

#[test]
fn a_resolved_definition_supplies_the_written_key_to_the_owner() {
    let mut graph = Graph::default();
    let owner = object(&mut graph, Allocation::Object);
    let (parent, operand) = runtime(&mut graph, owner);
    graph.properties[parent].access = Access::Store;
    graph
        .member_operations
        .insert(parent, Operation::Define(Definition::Data));
    let key = literal(&mut graph, "a");
    graph.include(operand, key);
    let value = literal(&mut graph, "value");
    graph.include(graph.properties[parent].value, value);
    solve(
        &mut graph,
        &Control::new(Limits::default(), None),
        &mut None,
    )
    .unwrap();
    let keys = graph.keys(owner);
    assert!(graph.values[keys].contains(key));
    assert!(!graph.values[keys].contains(value));
    let field = graph.field(owner, &"a".into());
    assert!(graph.values[field].contains(value));
}

#[test]
fn late_reads_distinguish_direct_and_inherited_nullish_receivers() {
    let mut graph = Graph::default();
    let control = Control::new(Limits::default(), None);
    let mut solver = Solver::new(&mut graph, &control).unwrap();
    let null = literal(&mut graph, "null");
    graph.nullish_origins.insert(null);
    let proto = object(&mut graph, Allocation::Object);
    let data = field(&mut graph, proto, "x".into());
    for optional in [true, false] {
        let property = read(&mut graph, null, Some("x".into()));
        let result = graph.properties[property].value;
        if optional {
            graph.optional_evaluations.insert(result);
        }
        let before = solver.watches.counts.lookups_run;
        solver
            .access(&mut graph, property, null, null, false, &control)
            .unwrap();
        assert_eq!(solver.watches.counts.lookups_run, before);
        assert!(graph.values[result].is_empty());
        solver
            .access(&mut graph, property, null, proto, true, &control)
            .unwrap();
        assert_eq!(graph.values[result].contains(data), !optional);
        solver
            .access(&mut graph, property, proto, proto, false, &control)
            .unwrap();
        assert!(graph.values[result].contains(data));
    }
}

#[test]
fn iteration_reads_the_protocol_and_only_inherited_numeric_properties() {
    for kind in [Allocation::Array, Allocation::Json, Allocation::Object] {
        let mut graph = Graph::default();
        let control = Control::new(Limits::default(), None);
        let owner = object(&mut graph, kind);
        let protocol = field(&mut graph, owner, Key::Symbol("iterator"));
        let element = literal(&mut graph, "own");
        let elements = graph.elements(owner);
        graph.include(elements, element);
        let proto = object(&mut graph, Allocation::Object);
        let inherited = field(&mut graph, proto, "0".into());
        let yielded = slot(&mut graph);
        graph.iterations.push(Iteration {
            operand: owner,
            yielded,
            location: at(1),
            defaulted: false,
            optional_iterable: false,
        });
        let mut solver = Solver::new(&mut graph, &control).unwrap();
        let found = graph.properties[0].value;
        let admitted = kind != Allocation::Object;
        solver
            .access(&mut graph, 0, owner, owner, false, &control)
            .unwrap();
        assert_eq!(graph.values[found].contains(protocol), admitted);
        solver
            .access(&mut graph, 1, owner, owner, false, &control)
            .unwrap();
        assert!(graph.values[yielded].is_empty());
        solver
            .access(&mut graph, 1, owner, proto, true, &control)
            .unwrap();
        assert_eq!(graph.values[yielded].contains(inherited), admitted);
    }
}
