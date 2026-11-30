//! The value-flow graph's edges, each node's edge lists and the
//! duplicate-edge index (V7f): the one owner of edge layout and adjacency.
//! `Graph` adds edges only through `Edges::add`, and the solver and the
//! search read a node's edges only through a `Walk`, so no caller sees how
//! the lists are stored.
//!
//! Each node's lists are linked through the edges: a node holds its first
//! and last edge in each direction, and an edge holds the next edge leaving
//! its source and the next edge reaching its target. A list costs no heap
//! block of its own, and an edge id is 32 bits.
use super::graph::{Filter, Id, Reason, StepId, narrow};

/// No edge: the end of a list or of a parallel chain. Edge ids stop below it.
const NO_EDGE: u32 = u32::MAX;

/// A transfer between two nodes. It owns no text: its step is a handle into
/// the graph's step table (`Graph::public_step`). Endpoints, edge ids and
/// the filter are stored in 32 bits each; a graph that outgrows them fails
/// (`narrow`, `PackedFilter::new`).
#[derive(Clone, Copy)]
pub(super) struct Edge {
    from: u32,
    to: u32,
    step: Option<StepId>,
    filter: PackedFilter,
    /// The next edge joining the same ordered pair, or `NO_EDGE`.
    parallel: u32,
    /// The next edge leaving `from`, in creation order, or `NO_EDGE`.
    next_out: u32,
    /// The next edge reaching `to`, in creation order, or `NO_EDGE`.
    next_in: u32,
}
impl Edge {
    pub fn from(&self) -> Id {
        self.from as Id
    }
    pub fn to(&self) -> Id {
        self.to as Id
    }
    pub fn step(&self) -> Option<StepId> {
        self.step
    }
    pub fn filter(&self) -> Filter {
        self.filter.get()
    }
}

/// A `Filter` in 32 bits. `Origin(id)` is the id itself; each other filter
/// is one of the `TAGS.len()` values at the top of the range, so an origin
/// filter's id must lie below them. Two packed filters are equal exactly
/// when their filters are.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PackedFilter(u32);
/// Every filter but `Origin`, in the order of their packed values.
const TAGS: [Filter; 16] = [
    Filter::All,
    Filter::Objects,
    Filter::Receivers,
    Filter::Constructors,
    Filter::Callables,
    Filter::CallableConstructors,
    Filter::Reason(Reason::ExternalCode),
    Filter::Reason(Reason::UnsupportedSemanticForm),
    Filter::Reason(Reason::UnrepresentableIdentity),
    Filter::Reason(Reason::TooManyValues),
    Filter::Unknowns,
    Filter::Primitives,
    Filter::Nulls,
    Filter::Empty,
    Filter::Defined,
    Filter::DefinedPrimitives,
];
/// The packed value of `TAGS[0]`; every origin id lies below it.
const FIRST_TAG: u32 = u32::MAX - (TAGS.len() as u32 - 1);
impl PackedFilter {
    fn new(filter: Filter) -> Self {
        let tag = |index: u32| Self(FIRST_TAG + index);
        match filter {
            Filter::Origin(id) => {
                let id = narrow(id);
                assert!(id < FIRST_TAG, "value-flow graph outgrew 32-bit ids");
                Self(id)
            }
            Filter::All => tag(0),
            Filter::Objects => tag(1),
            Filter::Receivers => tag(2),
            Filter::Constructors => tag(3),
            Filter::Callables => tag(4),
            Filter::CallableConstructors => tag(5),
            Filter::Reason(reason) => tag(match reason {
                Reason::ExternalCode => 6,
                Reason::UnsupportedSemanticForm => 7,
                Reason::UnrepresentableIdentity => 8,
                Reason::TooManyValues => 9,
            }),
            Filter::Unknowns => tag(10),
            Filter::Primitives => tag(11),
            Filter::Nulls => tag(12),
            Filter::Empty => tag(13),
            Filter::Defined => tag(14),
            Filter::DefinedPrimitives => tag(15),
        }
    }
    fn get(self) -> Filter {
        match self.0.checked_sub(FIRST_TAG) {
            None => Filter::Origin(self.0 as Id),
            Some(index) => TAGS[index as usize],
        }
    }
}

/// The tag of an empty slot of `Pairs`. Every other tag has its high bit
/// set, so a table allocated zeroed starts empty.
const EMPTY: u8 = 0;

/// A well-mixed 64-bit hash of an ordered node pair (the SplitMix64
/// finalizer): `Pairs` takes its slot from the low bits and its tag from
/// the high ones.
fn hash((from, to): (u32, u32)) -> u64 {
    let mut hash = (u64::from(from) << 32 | u64::from(to)).wrapping_add(0x9e37_79b9_7f4a_7c15);
    hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}
/// The tag a pair's slot holds: the hash's top seven bits, high bit set.
fn tag(hash: u64) -> u8 {
    (hash >> 57) as u8 | 0x80
}

/// The first edge of each ordered node pair, found by the pair (V7i). It
/// replaces a `FastMap<(u32, u32), u32>`, which took 13 B a bucket (436 MB
/// for the 16.4 M pairs of the `module-const` corpus root).
///
/// Open addressing with linear probing over a power-of-two table, at most
/// three quarters full. A slot is an edge id and a one-byte tag from the
/// pair's hash, 5 B; the table stores no pair of its own, since a slot's
/// pair is its edge's, so a probe reads the edge only when the tag
/// matches. Every edge id is usable, because the tag, not the id, says a
/// slot is empty. Nothing is removed and nothing iterates the table, so
/// its layout decides no order.
#[derive(Default)]
struct Pairs {
    /// Per slot, `EMPTY` or the tag of the pair of the edge in `slots`.
    tags: Vec<u8>,
    slots: Vec<u32>,
    /// How many pairs are stored.
    len: usize,
}
impl Pairs {
    /// The first edge joining `pair` among `edges`, if one does; otherwise
    /// `id` becomes the pair's first edge (an edge not yet in `edges`).
    fn first_or_insert(&mut self, edges: &[Edge], pair: (u32, u32), id: u32) -> Option<u32> {
        let hash = hash(pair);
        let (found, mut at) = self.probe(edges, pair, hash);
        if found.is_some() {
            return found;
        }
        if (self.len + 1) * 4 > self.slots.len() * 3 {
            self.grow(edges);
            at = self.vacant(hash);
        }
        self.tags[at] = tag(hash);
        self.slots[at] = id;
        self.len += 1;
        None
    }
    /// The first edge of `pair` if it is stored, and otherwise the first
    /// empty slot of its probe (any slot when the table has none).
    fn probe(&self, edges: &[Edge], pair: (u32, u32), hash: u64) -> (Option<u32>, usize) {
        if self.slots.is_empty() {
            return (None, 0);
        }
        let mask = self.slots.len() - 1;
        let tag = tag(hash);
        let mut at = hash as usize & mask;
        loop {
            match self.tags[at] {
                EMPTY => return (None, at),
                stored if stored == tag => {
                    let first = self.slots[at];
                    let edge = &edges[first as usize];
                    if (edge.from, edge.to) == pair {
                        return (Some(first), at);
                    }
                }
                _ => {}
            }
            at = (at + 1) & mask;
        }
    }
    /// The first empty slot of a probe from `hash`.
    fn vacant(&self, hash: u64) -> usize {
        let mask = self.slots.len() - 1;
        let mut at = hash as usize & mask;
        while self.tags[at] != EMPTY {
            at = (at + 1) & mask;
        }
        at
    }
    /// Double the table (at least 16 slots), placing each stored edge again
    /// by its pair.
    fn grow(&mut self, edges: &[Edge]) {
        let slots = (self.slots.len() * 2).max(16);
        let tags = std::mem::replace(&mut self.tags, vec![EMPTY; slots]);
        let old = std::mem::replace(&mut self.slots, vec![0; slots]);
        // Slot order: where an edge lands depends on it, but no lookup's
        // answer does, and nothing iterates the table.
        for (index, &tag) in tags.iter().enumerate() {
            if tag != EMPTY {
                let first = old[index];
                let edge = &edges[first as usize];
                let hash = hash((edge.from, edge.to));
                let at = self.vacant(hash);
                self.tags[at] = tag;
                self.slots[at] = first;
            }
        }
    }
}

/// A node's first and last edge in each direction, or `NO_EDGE` for both
/// when it has none.
#[derive(Clone, Copy)]
struct Ends {
    first_out: u32,
    last_out: u32,
    first_in: u32,
    last_in: u32,
}

/// The edges one node had in one direction when the walk began, in
/// creation order. It borrows nothing, so the graph may change while it
/// is walked; an edge added after it began is not in it.
#[derive(Clone, Copy)]
pub(super) struct Walk {
    next: u32,
    last: u32,
    incoming: bool,
}
impl Walk {
    /// The walk's next edge, if any is left.
    pub fn advance(&mut self, edges: &Edges) -> Option<usize> {
        let edge = self.next;
        if edge == NO_EDGE {
            return None;
        }
        #[cfg(test)]
        edges.walked();
        // The walk ends at the list's last edge when it began, whatever
        // was appended after it since.
        self.next = if edge == self.last {
            NO_EDGE
        } else if self.incoming {
            edges.edges[edge as usize].next_in
        } else {
            edges.edges[edge as usize].next_out
        };
        Some(edge as usize)
    }
    pub fn is_empty(&self) -> bool {
        self.next == NO_EDGE
    }
    /// The edges left in the walk, in order.
    pub fn iter(self, edges: &Edges) -> impl Iterator<Item = usize> + '_ {
        let mut walk = self;
        std::iter::from_fn(move || walk.advance(edges))
    }
    /// How many edges are left in the walk: one step per edge.
    #[cfg(test)]
    pub fn count(self, edges: &Edges) -> usize {
        self.iter(edges).count()
    }
}

#[derive(Default)]
pub(super) struct Edges {
    edges: Vec<Edge>,
    /// Per node id, its lists' ends.
    ends: Vec<Ends>,
    /// The first edge joining each ordered node pair (`Edge::parallel`
    /// chains the rest): a pair with one edge costs one slot and no
    /// allocation.
    parallel: Pairs,
    /// Edge records `add` read through a pair's parallel chain.
    #[cfg(test)]
    pub examined: usize,
    /// Edge and end records `add` read or wrote to keep the lists, and every
    /// step of a walk (each link a walk follows), wherever the owner walks.
    #[cfg(test)]
    touched: std::cell::Cell<usize>,
}
impl Edges {
    /// Give the next node id its (empty) lists.
    pub fn add_node(&mut self) {
        self.ends.push(Ends {
            first_out: NO_EDGE,
            last_out: NO_EDGE,
            first_in: NO_EDGE,
            last_in: NO_EDGE,
        });
    }
    /// How many nodes have lists.
    #[cfg(test)]
    pub fn nodes(&self) -> usize {
        self.ends.len()
    }
    /// How many ordered node pairs an edge joins.
    #[cfg(test)]
    pub fn pairs(&self) -> usize {
        self.parallel.len
    }
    pub fn len(&self) -> usize {
        self.edges.len()
    }
    #[cfg(test)]
    pub fn iter(&self) -> std::slice::Iter<'_, Edge> {
        self.edges.iter()
    }
    /// The bytes the duplicate-edge index's capacity takes.
    #[cfg(test)]
    fn pair_index_bytes(&self) -> usize {
        self.parallel.tags.capacity() * std::mem::size_of::<u8>()
            + self.parallel.slots.capacity() * std::mem::size_of::<u32>()
    }
    /// The first edge joining `from` and `to`, if one does.
    #[cfg(test)]
    fn first_of(&self, from: Id, to: Id) -> Option<usize> {
        let pair = (narrow(from), narrow(to));
        let (found, _) = self.parallel.probe(&self.edges, pair, hash(pair));
        found.map(|edge| edge as usize)
    }
    /// The bytes of the per-node ends' capacity.
    #[cfg(test)]
    pub fn node_capacity_bytes(&self) -> usize {
        self.ends.capacity() * std::mem::size_of::<Ends>()
    }
    /// The edge `from` → `to`, appended to both nodes' lists, unless an edge
    /// with the same step and filter joins them already: then None.
    pub fn add(&mut self, from: Id, to: Id, step: Option<StepId>, filter: Filter) -> Option<usize> {
        let pair = (narrow(from), narrow(to));
        let filter = PackedFilter::new(filter);
        let id = narrow(self.edges.len());
        assert_ne!(id, NO_EDGE, "value-flow graph outgrew 32-bit ids");
        // The pair's parallel edges, in creation order: the first from the
        // index, each later one from its predecessor's `parallel`. Pairs
        // mostly have one edge, so the whole chain is walked, as the scaling
        // tests count it (every parallel edge).
        match self.parallel.first_or_insert(&self.edges, pair, id) {
            None => {}
            Some(first) => {
                let mut at = first;
                let mut duplicate = false;
                loop {
                    let edge = &self.edges[at as usize];
                    duplicate |= edge.step == step && edge.filter == filter;
                    #[cfg(test)]
                    {
                        self.examined += 1;
                    }
                    if edge.parallel == NO_EDGE {
                        break;
                    }
                    at = edge.parallel;
                }
                if duplicate {
                    return None;
                }
                self.edges[at as usize].parallel = id;
            }
        }
        self.edges.push(Edge {
            from: pair.0,
            to: pair.1,
            step,
            filter,
            parallel: NO_EDGE,
            next_out: NO_EDGE,
            next_in: NO_EDGE,
        });
        // Append to the source's outgoing list and the target's incoming
        // list through their last edges: a constant number of records.
        let source = &mut self.ends[from];
        let previous = std::mem::replace(&mut source.last_out, id);
        if previous == NO_EDGE {
            source.first_out = id;
        } else {
            self.edges[previous as usize].next_out = id;
            self.touch();
        }
        self.touch();
        let target = &mut self.ends[to];
        let previous = std::mem::replace(&mut target.last_in, id);
        if previous == NO_EDGE {
            target.first_in = id;
        } else {
            self.edges[previous as usize].next_in = id;
            self.touch();
        }
        self.touch();
        Some(id as usize)
    }
    /// Count one edge or end record `add` read or wrote for the lists.
    fn touch(&mut self) {
        #[cfg(test)]
        {
            self.walked();
        }
    }
    /// Count one record read or written for the lists, a walk's step
    /// included.
    #[cfg(test)]
    fn walked(&self) {
        self.touched.set(self.touched.get() + 1);
    }
    /// The edges leaving `node` now.
    pub fn outgoing(&self, node: Id) -> Walk {
        let ends = &self.ends[node];
        Walk {
            next: ends.first_out,
            last: ends.last_out,
            incoming: false,
        }
    }
    /// The edges reaching `node` now.
    pub fn incoming(&self, node: Id) -> Walk {
        let ends = &self.ends[node];
        Walk {
            next: ends.first_in,
            last: ends.last_in,
            incoming: true,
        }
    }
}
impl std::ops::Index<usize> for Edges {
    type Output = Edge;
    fn index(&self, edge: usize) -> &Edge {
        &self.edges[edge]
    }
}
#[cfg(test)]
impl<'a> IntoIterator for &'a Edges {
    type Item = &'a Edge;
    type IntoIter = std::slice::Iter<'a, Edge>;
    fn into_iter(self) -> Self::IntoIter {
        self.edges.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(nodes: usize) -> Edges {
        let mut edges = Edges::default();
        for _ in 0..nodes {
            edges.add_node();
        }
        edges
    }
    fn out(edges: &Edges, node: Id) -> Vec<usize> {
        edges.outgoing(node).iter(edges).collect()
    }
    fn into(edges: &Edges, node: Id) -> Vec<usize> {
        edges.incoming(node).iter(edges).collect()
    }

    #[test]
    fn edges_come_back_in_insertion_order_in_both_directions() {
        let mut edges = graph(4);
        // Interleaved across nodes, so no list is a contiguous run of ids.
        let added = [
            (0, 1, Filter::All),
            (2, 1, Filter::All),
            (0, 2, Filter::All),
            (1, 0, Filter::All),
            (0, 1, Filter::Receivers),
            (3, 1, Filter::All),
            (0, 3, Filter::All),
            (2, 0, Filter::All),
        ];
        for (id, &(from, to, filter)) in added.iter().enumerate() {
            assert_eq!(edges.add(from, to, None, filter), Some(id));
        }
        assert_eq!(out(&edges, 0), [0, 2, 4, 6]);
        assert_eq!(into(&edges, 1), [0, 1, 4, 5]);
        assert_eq!(out(&edges, 2), [1, 7]);
        assert_eq!(into(&edges, 0), [3, 7]);
        assert_eq!(into(&edges, 2), [2]);
        assert_eq!(out(&edges, 1), [3]);
        for (id, &(from, to, filter)) in added.iter().enumerate() {
            let edge = edges[id];
            assert_eq!((edge.from(), edge.to(), edge.filter()), (from, to, filter));
        }
        assert_eq!(edges.outgoing(0).count(&edges), 4);
        assert_eq!(edges.incoming(1).count(&edges), 4);
    }

    #[test]
    fn a_walk_misses_edges_added_after_it_began() {
        // `Solver::propagate` walks the edges that left a slot when the
        // arrival began, and crossing one may add another (V7a); the
        // added edge is not part of that walk, in either direction.
        let mut edges = graph(4);
        edges.add(0, 1, None, Filter::All);
        edges.add(0, 2, None, Filter::All);
        edges.add(3, 1, None, Filter::All);
        let mut leaving = edges.outgoing(0);
        let mut reaching = edges.incoming(1);
        assert_eq!(leaving.advance(&edges), Some(0));
        assert_eq!(reaching.advance(&edges), Some(0));
        edges.add(0, 3, None, Filter::All);
        edges.add(2, 1, None, Filter::All);
        assert_eq!(leaving.advance(&edges), Some(1));
        assert_eq!(leaving.advance(&edges), None);
        assert_eq!(reaching.advance(&edges), Some(2));
        assert_eq!(reaching.advance(&edges), None);
        // Added while the walk stands on its last edge.
        let mut last = edges.outgoing(0);
        for _ in 0..3 {
            last.advance(&edges);
        }
        edges.add(0, 0, None, Filter::All);
        assert_eq!(last.advance(&edges), None);
        // A walk of an empty list misses an edge added to it.
        let mut empty = edges.outgoing(1);
        edges.add(1, 2, None, Filter::All);
        assert_eq!(empty.advance(&edges), None);
        // A walk begun afterwards has them all, in order.
        assert_eq!(out(&edges, 0), [0, 1, 3, 5]);
        assert_eq!(into(&edges, 1), [0, 2, 4]);
        assert_eq!(out(&edges, 1), [6]);
    }

    #[test]
    fn a_node_with_no_edges_has_empty_walks() {
        let mut edges = graph(3);
        edges.add(0, 2, None, Filter::All);
        for walk in [
            edges.outgoing(1),
            edges.incoming(1),
            edges.incoming(0),
            edges.outgoing(2),
        ] {
            assert!(walk.is_empty());
            assert_eq!(walk.count(&edges), 0);
            assert_eq!(walk.clone().advance(&edges), None);
        }
        assert!(!edges.outgoing(0).is_empty());
        assert!(!edges.incoming(2).is_empty());
    }

    #[test]
    fn the_last_node_id_keeps_its_lists() {
        let mut edges = graph(5);
        edges.add(4, 4, None, Filter::All);
        edges.add(0, 4, None, Filter::All);
        edges.add(4, 0, None, Filter::All);
        edges.add_node();
        edges.add(5, 4, None, Filter::All);
        edges.add(4, 5, None, Filter::All);
        assert_eq!(edges.nodes(), 6);
        assert_eq!(out(&edges, 4), [0, 2, 4]);
        assert_eq!(into(&edges, 4), [0, 1, 3]);
        assert_eq!(out(&edges, 5), [3]);
        assert_eq!(into(&edges, 5), [4]);
        assert_eq!(out(&edges, 0), [1]);
        assert_eq!(into(&edges, 0), [2]);
    }

    #[test]
    fn a_duplicate_edge_is_not_added_and_parallel_edges_keep_their_order() {
        let mut edges = graph(2);
        assert_eq!(edges.add(0, 1, None, Filter::All), Some(0));
        assert_eq!(edges.add(0, 1, None, Filter::All), None);
        assert_eq!(edges.add(0, 1, None, Filter::Origin(1)), Some(1));
        assert_eq!(edges.add(0, 1, None, Filter::Origin(0)), Some(2));
        assert_eq!(edges.add(0, 1, None, Filter::Origin(1)), None);
        assert_eq!(edges.add(1, 0, None, Filter::All), Some(3));
        assert_eq!(out(&edges, 0), [0, 1, 2]);
        assert_eq!(into(&edges, 0), [3]);
        assert_eq!(edges.len(), 4);
    }

    #[test]
    fn a_packed_filter_keeps_every_filter_apart() {
        let origins = [
            Filter::Origin(0),
            Filter::Origin(1),
            Filter::Origin(FIRST_TAG as Id - 1),
        ];
        let filters = [&TAGS[..], &origins].concat();
        for (index, &filter) in filters.iter().enumerate() {
            assert_eq!(PackedFilter::new(filter).get(), filter);
            for &other in &filters[index + 1..] {
                assert!(
                    PackedFilter::new(filter) != PackedFilter::new(other),
                    "{filter:?} {other:?}"
                );
            }
        }
        // `TAGS` lists every filter without a payload, and every reason.
        assert_eq!(TAGS.len(), 12 + super::super::graph::REASONS);
    }

    #[test]
    #[should_panic(expected = "value-flow graph outgrew 32-bit ids")]
    fn an_origin_filter_beyond_its_range_fails_instead_of_wrapping() {
        PackedFilter::new(Filter::Origin(FIRST_TAG as Id));
    }

    #[test]
    fn an_edge_is_28_bytes_and_a_node_s_ends_16() {
        // V7's budget rule assumes compact edges (232 bytes each held about
        // 4 GB on the corpus; V7c counted 537 MB at 32 bytes). An edge holds
        // seven 32-bit fields: its ends, step handle, packed filter, and the
        // next edge of its pair, of its source's list and of its target's
        // list. A node's lists cost four 32-bit edge ids and no heap block
        // (V7c counted 881 MB for a vector per node and direction).
        assert_eq!(std::mem::size_of::<PackedFilter>(), 4);
        assert_eq!(std::mem::size_of::<Option<StepId>>(), 4);
        assert_eq!(std::mem::size_of::<Edge>(), 28);
        assert_eq!(std::mem::size_of::<Ends>(), 16);
        assert_eq!(std::mem::size_of::<Walk>(), 12);
    }

    /// The smallest table the pair index may use for `pairs` pairs: a
    /// power of two of at least 16 slots, at most three quarters full.
    fn least_pair_slots(pairs: usize) -> usize {
        (pairs * 4).div_ceil(3).next_power_of_two().max(16)
    }

    #[test]
    fn the_pair_index_takes_5_bytes_a_slot_and_is_at_most_three_quarters_full() {
        // Reason (V7i): the census of `module-const` after V4h-1 counted
        // 16.4 M joined pairs in a `FastMap<(u32, u32), u32>` of 2^25
        // buckets, 13 B each (436 MB), the largest table of the edge owner.
        // An index of edge ids with a one-byte tag, which stores no pair of
        // its own (a slot's pair is its edge's), takes 5 B a slot: 168 MB
        // for the same pairs at most three quarters full.
        let sizes = [1, 12, 13, 24, 25, 1_000, 49_152, 49_153, 100_000];
        let measured: Vec<_> = sizes
            .iter()
            .map(|&pairs| {
                let mut edges = graph(pairs + 1);
                for node in 0..pairs {
                    assert!(edges.add(node, node + 1, None, Filter::All).is_some());
                }
                assert_eq!(edges.pairs(), pairs);
                (pairs, edges.pair_index_bytes())
            })
            .collect();
        let expected: Vec<_> = sizes
            .iter()
            .map(|&pairs| (pairs, 5 * least_pair_slots(pairs)))
            .collect();
        assert_eq!(measured, expected);
    }

    #[test]
    fn a_pair_is_found_exactly_when_an_edge_joins_it_across_growth() {
        // Pairs that share a source, share a target, are each other's
        // reverse, or join a node to itself, added across many growths;
        // each is found at its first edge, a later parallel edge leaves it
        // there, and a pair no edge joins is not found.
        let n = 20_000;
        let mut edges = graph(n + 2);
        let mut seen = std::collections::BTreeSet::new();
        let mut first = Vec::new();
        for k in 0..n {
            for pair in [(0, k + 1), (k + 1, 0), (k, k), (k, k + 1), (k + 1, k)] {
                let added = edges.add(pair.0, pair.1, None, Filter::All);
                if seen.insert(pair) {
                    let edge = added.expect("a new pair's first edge is added");
                    first.push((pair, edge));
                } else {
                    assert_eq!(added, None, "{pair:?} again");
                }
            }
        }
        assert_eq!(edges.pairs(), first.len());
        for &((from, to), edge) in &first {
            assert_eq!(edges.add(from, to, None, Filter::All), None);
            let parallel = edges.add(from, to, None, Filter::Receivers);
            assert!(parallel.is_some());
            assert_eq!(edges.first_of(from, to), Some(edge), "{from} {to}");
        }
        assert_eq!(edges.pairs(), first.len());
        for k in 2..n {
            assert_eq!(edges.first_of(k + 1, k - 1), None);
            assert_eq!(edges.first_of(k - 1, k + 1), None);
        }
        assert_eq!(edges.first_of(n + 1, n + 1), None);
    }

    /// Records adding touches when `n` edges leave one node and `n` reach
    /// another: list writes, and every walk step `add` takes, so an append
    /// that finds a list's end by walking it is counted.
    fn hub_work(n: usize) -> usize {
        let mut edges = graph(n + 2);
        for other in 2..n + 2 {
            edges.add(0, other, None, Filter::All);
            edges.add(other, 1, None, Filter::All);
        }
        let work = edges.touched.get();
        assert_eq!(edges.outgoing(0).count(&edges), n);
        assert_eq!(edges.incoming(1).count(&edges), n);
        work
    }

    #[test]
    fn adding_n_edges_to_one_node_is_linear() {
        let work: Vec<_> = [1000, 2000, 4000, 8000].map(hub_work).into();
        for pair in work.windows(2) {
            assert!(pair[1] <= 2 * pair[0] + 16, "{work:?}");
        }
        assert!(work[0] > 0, "{work:?}");
    }
}
