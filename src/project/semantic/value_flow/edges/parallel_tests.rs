use super::super::graph::{
    Access, Allocation, Graph, Member, Property, Report, StepName, site, step,
};
use super::super::{search, solve};
use super::*;
use crate::references::Location;
use crate::resources::{Control, Limits};
use crate::source::SourcePosition;
use crate::value_flow::Direction;

fn at(line: usize) -> Location {
    Location {
        file: "main.ts".into(),
        start: SourcePosition { line, column: 1 },
        end: SourcePosition { line, column: 2 },
    }
}

#[test]
fn only_distinct_keys_promote_and_existing_walks_keep_their_end() {
    let mut edges = Edges::default();
    for _ in 0..32 {
        edges.add_node();
    }
    for i in 0..15 {
        assert_eq!(edges.add(0, 1, None, Filter::Origin(i)), Some(i));
        for _ in 0..20 {
            assert_eq!(edges.add(0, 1, None, Filter::Origin(i)), None);
        }
        assert!(edges.indexed.is_empty());
    }
    let outgoing = edges.outgoing(0);
    let incoming = edges.incoming(1);
    let before = edges.examined;
    assert_eq!(edges.add(0, 1, None, Filter::Origin(15)), Some(15));
    // Scan 15, copy 15, insert 16 keys.
    assert_eq!(edges.examined - before, 15 + 15 + 16);
    for size in [16, 17] {
        if size == 17 {
            let before = edges.examined;
            assert_eq!(edges.add(0, 1, None, Filter::Origin(16)), Some(16));
            assert_eq!(edges.examined - before, 1);
        }
        assert_eq!(edges.indexed[&0].len(), size);
        let before = edges.examined;
        for i in 0..size {
            assert_eq!(edges.add(0, 1, None, Filter::Origin(i)), None);
        }
        assert_eq!(edges.examined - before, size);
    }
    assert_eq!(
        outgoing.iter(&edges).collect::<Vec<_>>(),
        (0..15).collect::<Vec<_>>()
    );
    assert_eq!(
        incoming.iter(&edges).collect::<Vec<_>>(),
        (0..15).collect::<Vec<_>>()
    );
    assert_eq!(
        edges.outgoing(0).iter(&edges).collect::<Vec<_>>(),
        (0..17).collect::<Vec<_>>()
    );
    assert_eq!(
        edges.incoming(1).iter(&edges).collect::<Vec<_>>(),
        (0..17).collect::<Vec<_>>()
    );
}

#[test]
fn indexed_pairs_match_a_linear_reference_across_growth() {
    let mut graph = Graph::default();
    let steps = [
        None,
        Some(graph.step_id(step(StepName::Catch, &at(1)))),
        Some(graph.step_id(step(StepName::Escape, &at(1)))),
        Some(graph.step_id(step(StepName::Escape, &at(2)))),
    ];
    let mut edges = Edges::default();
    for _ in 0..32 {
        edges.add_node();
    }
    // Grow the pair table after the first promotions, then revisit the
    // same keys on different pairs. Each set also grows several times.
    let mut model = Vec::new();
    for pairs in [2, 32, 32] {
        for i in 0..16 {
            for from in 0..pairs {
                let to = (from + 1) % 32;
                for step in steps {
                    for filter in [Filter::Origin(i), Filter::All] {
                        let key = (from, to, step, filter);
                        let expected = if model.contains(&key) {
                            None
                        } else {
                            model.push(key);
                            Some(model.len() - 1)
                        };
                        assert_eq!(edges.add(from, to, step, filter), expected, "{key:?}");
                    }
                }
            }
        }
    }
    for node in 0..32 {
        let ids = model.iter().enumerate();
        let leaving = ids.clone().filter_map(|(i, e)| (e.0 == node).then_some(i));
        let entering = ids.filter_map(|(i, e)| (e.1 == node).then_some(i));
        assert_eq!(
            edges.first_of(node, (node + 1) % 32),
            leaving.clone().next()
        );
        assert_eq!(
            edges.outgoing(node).iter(&edges).collect::<Vec<_>>(),
            leaving.collect::<Vec<_>>()
        );
        assert_eq!(
            edges.incoming(node).iter(&edges).collect::<Vec<_>>(),
            entering.collect::<Vec<_>>()
        );
    }
    for (id, &key) in model.iter().enumerate() {
        let edge = edges[id];
        assert_eq!((edge.from(), edge.to(), edge.step(), edge.filter()), key);
    }
}

#[test]
fn caught_receivers_escape_on_prototype_replay_with_their_own_witnesses() {
    let mut graph = Graph::default();
    let control = Control::new(Limits::default(), None);
    let mut slot = |line| graph.node(site("expression", None, None, at(line)), Report::Internal);
    let thrown = slot(1);
    let caught = slot(2);
    let result = slot(3);
    let late = slot(4);
    let prototype = graph.node(site("object_literal", None, None, at(5)), Report::Origin);
    graph.allocations.insert(prototype, Allocation::Object);
    let mut receivers = Vec::new();
    for i in 0..21 {
        let id = graph.node(
            site("object_literal", None, None, at(10 + i)),
            Report::Origin,
        );
        graph.allocations.insert(id, Allocation::Object);
        graph.edge(id, thrown, None);
        // The last caught object has no link to the escaping prototype.
        if i < 20 {
            let links = graph.prototype_links(id);
            graph.include(links, prototype);
        }
        receivers.push(id);
    }
    graph.edge(thrown, caught, Some(step(StepName::Catch, &at(2))));
    let field = Member::Field { terminus: false };
    graph.properties.push(Property {
        receiver: caught,
        key: Some("message".into()),
        value: result,
        access: Access::Load,
        location: at(3),
        object: field,
        array: field,
        function: field,
        class: field,
    });
    // The arrival that exposes the prototype follows all the catch
    // arrivals. Its escape replays the lookups on that prototype.
    let exit = graph.unknown(at(4), "external_code", "external call");
    graph.edge(late, exit, None);
    graph.include(late, prototype);
    solve::solve(&mut graph, &control, &mut None).unwrap();
    for (i, &id) in receivers.iter().enumerate() {
        let (_, unknowns) = search::search(&graph, id, Direction::Sinks, &control).unwrap();
        let escapes: Vec<_> = unknowns.iter().filter(|u| u.location == at(3)).collect();
        if i == 20 {
            assert_eq!(escapes.len(), 0, "{unknowns:?}");
        } else {
            assert_eq!(escapes.len(), 1, "receiver {i}: {unknowns:?}");
            assert_eq!(escapes[0].reason, "external_code");
            let witness: Vec<_> = escapes[0]
                .path
                .iter()
                .map(|s| (s.step.as_str(), s.location.start.line))
                .collect();
            assert_eq!(witness, [("catch", 2), ("escape", 3)]);
        }
    }
    let first = graph
        .edges
        .outgoing(caught)
        .iter(&graph.edges)
        .find(|&id| {
            graph.location(graph.edges[id].to()) == at(3) && graph.is_unknown(graph.edges[id].to())
        })
        .expect("caught receiver transfer");
    assert_eq!(graph.edges.indexed[&narrow(first)].len(), 20);
}
