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
use crate::hash::{FastMap, FastSet};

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
    /// Next parallel edge, or `NO_EDGE`. A self-link on the first edge marks
    /// an indexed pair. Real links always point to a later edge.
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
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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
/// three quarters full. A slot is a one-byte tag from the pair's hash and
/// an edge id, 5 B, held together (T30-3), so a probe reads one place of
/// the table, not one in each of two arrays; the table stores no pair of
/// its own, since a slot's pair is its edge's, so a probe reads the edge
/// only when the tag matches. Every edge id is usable, because the tag, not
/// the id, says a slot is empty. Nothing is removed and nothing iterates
/// the table, so its layout decides no order.
#[derive(Default)]
struct Pairs {
    /// Per slot, `EMPTY` or the tag of its edge's pair, then the edge id in
    /// little-endian bytes (`Slot`).
    slots: Vec<Slot>,
    /// How many pairs are stored.
    len: usize,
    /// Tests only: added to every edge id a slot stores and taken off when
    /// it is read, so a test stores ids past 16 and 24 bits, every byte of
    /// the id in use, without making that many edges.
    #[cfg(test)]
    base: u32,
}
/// A slot of `Pairs`: its tag, then its edge id. Bytes, so that a slot
/// takes 5 B and the table needs no padding.
type Slot = [u8; 5];
fn slot_tag(slot: &Slot) -> u8 {
    slot[0]
}
fn slot_edge(slot: &Slot) -> u32 {
    u32::from_le_bytes([slot[1], slot[2], slot[3], slot[4]])
}
fn slot_of(tag: u8, edge: u32) -> Slot {
    let [a, b, c, d] = edge.to_le_bytes();
    [tag, a, b, c, d]
}
impl Pairs {
    /// The slot that stores `edge` under `tag`.
    fn slot(&self, tag: u8, edge: u32) -> Slot {
        #[cfg(test)]
        let edge = edge
            .checked_add(self.base)
            .expect("a test id base past 32 bits");
        slot_of(tag, edge)
    }
    /// The edge a stored slot holds.
    fn edge(&self, slot: &Slot) -> u32 {
        let edge = slot_edge(slot);
        #[cfg(test)]
        let edge = edge
            .checked_sub(self.base)
            .expect("a stored id below the test base");
        edge
    }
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
        self.slots[at] = self.slot(tag(hash), id);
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
            let slot = &self.slots[at];
            match slot_tag(slot) {
                EMPTY => return (None, at),
                stored if stored == tag => {
                    let first = self.edge(slot);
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
        while slot_tag(&self.slots[at]) != EMPTY {
            at = (at + 1) & mask;
        }
        at
    }
    /// Double the table (at least 16 slots) and place each pair again at
    /// its first edge. Every stored pair is the pair of an edge in `edges`,
    /// and a pair's first edge comes before its other edges, so one pass
    /// over `edges` in creation order places each pair once, at its first
    /// edge, and skips an edge whose pair is placed (T30-3). It reads the
    /// edges in order instead of reading each stored pair's edge where it
    /// lies, and the old table is freed before the new one is made.
    fn grow(&mut self, edges: &[Edge]) {
        let slots = (self.slots.len() * 2).max(16);
        self.slots = Vec::new();
        self.slots = vec![[EMPTY; 5]; slots];
        // Slot order: where an edge lands depends on it, but no lookup's
        // answer does, and nothing iterates the table.
        let mut placed = 0;
        for (id, edge) in edges.iter().enumerate() {
            let pair = (edge.from, edge.to);
            let hash = hash(pair);
            if let (None, at) = self.probe(edges, pair, hash) {
                self.slots[at] = self.slot(tag(hash), narrow(id));
                placed += 1;
            }
        }
        assert_eq!(placed, self.len, "every stored pair is an edge's");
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

/// Long chains arise when a property lookup transfers many receivers
/// between the same slots, each with its own origin filter.
const INDEX_AT: usize = 16;
type ParallelKey = (Option<StepId>, PackedFilter);

#[derive(Default)]
pub(super) struct Edges {
    edges: Vec<Edge>,
    /// Per node id, its lists' ends.
    ends: Vec<Ends>,
    /// The first edge joining each ordered node pair.
    parallel: Pairs,
    /// Membership only, keyed by the pair's stable first edge id. Edges
    /// are append-only, even across lookup invalidation and replay.
    indexed: FastMap<u32, FastSet<ParallelKey>>,
    /// Parallel records scanned or copied, plus set insert attempts.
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
        self.parallel.slots.capacity() * std::mem::size_of::<Slot>()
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
        if let Some(first) = self.parallel.first_or_insert(&self.edges, pair, id)
            && !self.insert_parallel(first, id, (step, filter))
        {
            return None;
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
    /// Record a new key for an existing pair. Small pairs need no
    /// allocation. On the sixteenth distinct edge, replace the chain
    /// with a set. Neither representation determines traversal order.
    fn insert_parallel(&mut self, first: u32, id: u32, key: ParallelKey) -> bool {
        if self.edges[first as usize].parallel == first {
            #[cfg(test)]
            {
                self.examined += 1;
            }
            return self
                .indexed
                .get_mut(&first)
                .expect("indexed pair")
                .insert(key);
        }
        let mut at = first;
        let mut count = 0;
        let mut duplicate = false;
        loop {
            let edge = &self.edges[at as usize];
            count += 1;
            #[cfg(test)]
            {
                self.examined += 1;
            }
            duplicate |= (edge.step, edge.filter) == key;
            if edge.parallel == NO_EDGE {
                break;
            }
            at = edge.parallel;
        }
        if duplicate {
            return false;
        }
        if count + 1 == INDEX_AT {
            self.index_parallel(first, key);
        } else {
            self.edges[at as usize].parallel = id;
        }
        true
    }

    fn index_parallel(&mut self, first: u32, key: ParallelKey) {
        let mut keys = FastSet::default();
        keys.reserve(INDEX_AT);
        let mut at = first;
        while at != NO_EDGE {
            let edge = &self.edges[at as usize];
            keys.insert((edge.step, edge.filter));
            #[cfg(test)]
            {
                self.examined += 2;
            }
            at = edge.parallel;
        }
        keys.insert(key);
        #[cfg(test)]
        {
            self.examined += 1;
        }
        self.indexed.insert(first, keys);
        self.edges[first as usize].parallel = first;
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
mod parallel_tests;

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

    /// A small deterministic generator (xorshift64*), so a failure repeats.
    struct Random(u64);
    impl Random {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33) as usize % n
        }
    }

    #[test]
    fn random_edges_match_a_reference_across_index_growth() {
        // Every operation of the owner against a plain model, on random
        // edges among few nodes, so pairs repeat (duplicates and parallel
        // edges, a node joined to itself) while the pair index grows from
        // empty through many doublings (T30-3: growth places each pair at
        // its first edge by walking the edges in creation order). Each run
        // stores its ids above a base (`Pairs::base`), so that together
        // they store ids below 16 bits, across 16 and 24 bits, and with the
        // top byte set: a slot that loses or garbles any byte of its id
        // finds another pair's edge, or none.
        for (seed, base) in [
            (1_u64, 0),
            (2, 0xff00),
            (3, 0x00ff_ff00),
            (0x5eed, 0xfffe_0000),
        ] {
            let mut random = Random(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let nodes = 300;
            let mut edges = graph(nodes);
            edges.parallel.base = base;
            // The model: the pair of each edge, its step and filter, the
            // first edge of each pair, and each node's lists.
            let mut model: Vec<(usize, usize, Option<StepId>, Filter)> = Vec::new();
            let mut first: std::collections::BTreeMap<(usize, usize), usize> =
                std::collections::BTreeMap::new();
            let mut outgoing = vec![Vec::new(); nodes];
            let mut incoming = vec![Vec::new(); nodes];
            let mut distinct = std::collections::BTreeSet::new();
            // A step handle is made only by the graph's step table, so
            // edges differ here by filter; `add` compares the step and the
            // filter alike.
            let filters = [
                Filter::All,
                Filter::Receivers,
                Filter::Origin(0),
                Filter::Origin(7),
                Filter::Reason(Reason::TooManyValues),
            ];
            for round in 0..60_000 {
                let (from, to) = (random.below(nodes), random.below(nodes));
                let which = random.below(filters.len());
                let (filter, step) = (filters[which], None);
                let duplicate = !distinct.insert((from, to, which));
                let added = edges.add(from, to, step, filter);
                if duplicate {
                    assert_eq!(added, None, "seed {seed} round {round}: a duplicate");
                    continue;
                }
                let id = model.len();
                assert_eq!(added, Some(id), "seed {seed} round {round}: a new edge");
                model.push((from, to, step, filter));
                first.entry((from, to)).or_insert(id);
                outgoing[from].push(id);
                incoming[to].push(id);
                if round % 4_999 == 0 {
                    for (&(from, to), &edge) in &first {
                        assert_eq!(edges.first_of(from, to), Some(edge), "seed {seed}");
                    }
                }
            }
            assert_eq!(edges.len(), model.len());
            assert_eq!(edges.pairs(), first.len());
            for from in 0..nodes {
                for to in 0..nodes {
                    assert_eq!(
                        edges.first_of(from, to),
                        first.get(&(from, to)).copied(),
                        "seed {seed}: pair {from} {to}"
                    );
                }
                assert_eq!(out(&edges, from), outgoing[from], "seed {seed}: out {from}");
                assert_eq!(into(&edges, from), incoming[from], "seed {seed}: in {from}");
            }
            for (id, &(from, to, step, filter)) in model.iter().enumerate() {
                let edge = edges[id];
                assert_eq!(
                    (edge.from(), edge.to(), edge.step(), edge.filter()),
                    (from, to, step, filter)
                );
                // Every edge is a duplicate of itself now.
                assert_eq!(edges.add(from, to, step, filter), None);
            }
            assert_eq!(edges.len(), model.len());
            // The stored ids reached past the next byte boundary above the
            // base (or, with the top byte set, the base itself), so every
            // byte of a stored id was in use.
            let stored = |slot: &Slot| (slot_tag(slot) != EMPTY).then(|| slot_edge(slot));
            let highest = edges.parallel.slots.iter().filter_map(stored).max();
            let boundary = [1_u32 << 8, 1 << 16, 1 << 24]
                .iter()
                .copied()
                .find(|&bound| bound > base)
                .unwrap_or(base);
            assert!(
                highest.is_some_and(|id| id >= boundary),
                "seed {seed}: highest stored id {highest:?}"
            );
        }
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
