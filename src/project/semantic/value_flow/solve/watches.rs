//! Lookup watches: which property lookups an allocation's escape or a new
//! prototype link runs again, and which lookups have already run. A public
//! change of an allocation, a name or a definition it gains, runs none
//! (V4p-1): what such a change gives a lookup reaches it along edges or
//! through its owner's field union (`Graph::own_fields`). Solver code records
//! and forgets lookups only through this owner, which keeps its tables and
//! their indexes consistent.
use super::super::graph::{Id, Member, narrow};
use crate::hash::{FastMap, FastSet};
use std::collections::{BTreeSet, HashMap, hash_map::Entry};

/// The owner state that the owner part of one lookup reads: the part of
/// `Solver::access` that names only the operation and the visited owner, not
/// the receiver. Its edges and records are a function of the operation, the
/// owner and this state, and adding them again adds nothing, so a later
/// receiver that finds the same state skips them (`Watches::owner_part`).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum OwnerRead {
    /// A dynamic load's own reads (`Solver::dynamic_access`): the owner's
    /// unknown-key field, its field union (`Graph::own_fields`), elements,
    /// an enum's reverse mappings and the built-in member. They read only
    /// the owner's allocation kind.
    Dynamic,
    /// An exact lookup's reads of the owner's field, unknown-key field,
    /// elements, computed value and built-in member, and a deferred write.
    Exact {
        /// The owner's member under the key (`Property::member`).
        member: Member,
        /// Whether the read also consults unknown-key stores.
        unknown_keys: bool,
        /// Whether the owner has a descriptor under the key.
        descriptor: bool,
        /// Whether a data definition or a collision sits beside that
        /// descriptor (row 28).
        field_data: bool,
        /// Whether the owner has own data under the key.
        own_data: bool,
    },
    /// A JSON value's field or unknown-key field and built-in member, read
    /// by the value's own lookup and by any receiver whose chain reaches it
    /// (`Solver::json_access`). They read no state that changes.
    Json,
    /// The value itself, which a receiver whose chain reaches a JSON value
    /// reads through one edge from it (`Solver::json_access`).
    JsonInherited,
    /// A primitive candidate's own and built-in reads (`facts::primitive_read`).
    /// They read only the candidate's kind.
    Primitive,
    /// A lookup that visits an escaped or unknown owner hands a trap its key
    /// (row 36, `Solver::key_escape`).
    KeyEscape,
    /// R8a: where an escaped or unknown owner is an inherited candidate, what
    /// external code yields there for a load, or receives for a store.
    Inherited,
}

impl OwnerRead {
    /// Which of a lookup's owner parts this is. The reads of the owner are
    /// one part, whatever their kind; the key escape, R8a's edges and a JSON
    /// value's identity edge each have their own, because a lookup may have
    /// them beside the reads and beside each other.
    fn part(self) -> u8 {
        match self {
            Self::Dynamic | Self::Exact { .. } | Self::Json | Self::Primitive => 0,
            Self::KeyEscape => 1,
            Self::Inherited => 2,
            Self::JsonInherited => 3,
        }
    }
}

/// The parts `OwnerRead::part` names.
const PARTS: [u8; 4] = [0, 1, 2, 3];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct OwnerPartKey {
    property: u32,
    origin: u32,
    part: u8,
}

impl OwnerPartKey {
    fn new(property: usize, origin: Id, part: u8) -> Self {
        Self {
            property: narrow(property),
            origin: narrow(origin),
            part,
        }
    }
}

/// Only the last state ID lives in each lookup record. States are interned
/// for the lifetime of the request, so forgetting a pair never recycles an ID.
#[derive(Default)]
struct OwnerParts {
    records: FastMap<OwnerPartKey, u16>,
    states: Vec<OwnerRead>,
    ids: HashMap<OwnerRead, u16>,
}

impl OwnerParts {
    fn record(&mut self, property: usize, origin: Id, read: OwnerRead) -> bool {
        let entry = self
            .records
            .entry(OwnerPartKey::new(property, origin, read.part()));
        if let Entry::Occupied(previous) = &entry
            && self.states[usize::from(*previous.get())] == read
        {
            return false;
        }
        let id = self.ids.entry(read).or_insert_with(|| {
            let id = u16::try_from(self.states.len())
                .expect("value-flow owner states outgrew 16-bit handles");
            self.states.push(read);
            id
        });
        entry.insert_entry(*id);
        true
    }

    fn forget_pair(&mut self, property: usize, origin: Id) {
        for part in PARTS {
            self.records
                .remove(&OwnerPartKey::new(property, origin, part));
        }
    }

    fn forget_operation(&mut self, property: usize) {
        let property = narrow(property);
        #[allow(clippy::disallowed_methods, reason = "removal by a pure predicate")]
        self.records.retain(|key, _| key.property != property);
    }

    #[cfg(test)]
    fn stored(&self, property: usize, origin: Id, part: u8) -> (usize, OwnerRead) {
        let id = usize::from(self.records[&OwnerPartKey::new(property, origin, part)]);
        (id, self.states[id])
    }
}

/// A dynamic lookup's walk of one owner (`Solver::dynamic_access`): its exact
/// children, in key order, and how many of the names the owner gained under
/// which a walk may need a child (`Graph::walk_names_since`) it has
/// examined. The finishing pass examines the later ones, once each
/// (`Solver::complete_walks`).
pub(super) struct Walk {
    pub children: Vec<usize>,
    pub events: usize,
}

/// Lookups are `(property, receiver)` pairs on one allocation, run again in
/// this order.
pub(super) type Watchers = BTreeSet<(usize, Id)>;

pub(super) struct Watches {
    /// Per allocation, every lookup that visited it, which its escape or a
    /// new prototype link runs again.
    owners: FastMap<Id, Watchers>,
    /// `(property, receiver, origin)` lookups that ran since last forgotten.
    looked_up: FastSet<(usize, Id, Id)>,
    /// The looked-up `(receiver, origin)` pairs of each runtime-key operation,
    /// the operations that `forget` forgets whole when their key changes.
    /// Under the current callers this is empty whenever `forget` runs: before
    /// its key is ready an operation records no lookup, a resolved one records
    /// them under its exact child, and a widened one never changes again;
    /// `finish_keys` forgets only operations with an empty key, receiver or
    /// lookup base. Entries for widened operations therefore duplicate
    /// `looked_up` for a forget that finds nothing. The index keeps `forget`
    /// exact if a caller changes; weigh its memory before V7.
    runtime: FastMap<usize, FastSet<(Id, Id)>>,
    /// Per `(property, origin)`, the owner state its owner part last ran
    /// with. Forgotten with any lookup of the pair, so that a lookup run
    /// again by the owner's escape or relink runs the owner part again.
    owner_parts: OwnerParts,
    /// `(property, receiver, identity)` reads and writes of generated
    /// backing already linked (`Watches::backing`).
    backing: FastSet<(usize, Id, Id)>,
    /// Per dynamic `(property, origin)`, the exact children of its key walk
    /// (`Solver::dynamic_access`). Forgotten with the pair's owner parts.
    walks: FastMap<(usize, Id), Walk>,
    /// Forgetting events, so that a walk taken out while its children run
    /// is not put back after its pair was forgotten (`Watches::put_walk`).
    forgets: u64,
    #[cfg(test)]
    pub counts: Counts,
    /// Test-visible runs of each `(property, origin)` owner part.
    #[cfg(test)]
    pub owner_part_runs: FastMap<(usize, Id), usize>,
    /// Test switch: run every owner part, and walk every visit afresh, as
    /// before owner parts and walks were shared.
    #[cfg(test)]
    pub every_owner_part: bool,
}

/// Test-visible watch work, which the solver's `work` ticks do not count.
#[cfg(test)]
#[derive(Clone, Debug, Default)]
pub(super) struct Counts {
    /// Lookups scheduled again by escapes and relinks.
    pub replayed: usize,
    /// Per forgotten operation, its index lookup and the looked-up entries
    /// examined.
    pub forget_examined: usize,
    /// Owner parts run (`Watches::owner_part`).
    pub owner_parts: usize,
    /// The most runs of one `(property, origin)` owner part.
    pub owner_part_most: usize,
    /// Keys a dynamic-key lookup visited on an owner (`Solver::dynamic_access`).
    pub key_visits: usize,
    /// Exact child accesses those visits started.
    pub child_accesses: usize,
    /// Lookups run: `(property, receiver, origin)` lookups past
    /// `Watches::first`, a lookup run again after it was forgotten included.
    pub lookups_run: usize,
    /// Lookups queued while the solver processed a public change of an
    /// object (`Solver::propagate`).
    pub public_change_lookups: usize,
    /// The slots whose arrivals the worklist has processed.
    pub arrived: FastSet<Id>,
    /// Accessor calls registered before any arrival at the accessor's slot
    /// was processed (`Solver::accessor_call`), each as the slot's kind
    /// (`getter` or `setter`), its key, its owner's kind and line, and the
    /// receiver's line.
    pub early_accessors: BTreeSet<(String, String, String, usize, usize)>,
    /// Exact data-field loads run while the field held no value yet, by
    /// owner and key.
    pub early_field_reads: BTreeSet<(Id, String)>,
    /// Whether the solver is processing a public change.
    pub in_public_change: bool,
    /// `(copy, origin, key)` names a copy has copied.
    pub copied: FastSet<(usize, Id, super::super::graph::Key)>,
    /// Names a copy first copied at a public change of their owner, after
    /// it ran on the owner: each as the copy's line, the key and the owner's
    /// line.
    pub late_copied: BTreeSet<(usize, String, usize)>,
    /// Per dynamic `(property, owner)`, the owner's own properties when the
    /// lookup first visited it (`Solver::dynamic_access`).
    pub first_visit_names: FastMap<(usize, Id), BTreeSet<String>>,
    /// Names a dynamic lookup's walk examined to choose its children
    /// (`Solver::dynamic_access`).
    pub walk_names_examined: usize,
    /// Of those, the names the finishing pass examined
    /// (`Solver::complete_walks`).
    pub finishing_names_examined: usize,
}

impl Watches {
    #[allow(
        clippy::disallowed_methods,
        reason = "keys collected into a lookup-only map"
    )]
    pub fn new(runtime: impl IntoIterator<Item = usize>) -> Self {
        Self {
            owners: FastMap::default(),
            looked_up: FastSet::default(),
            runtime: runtime
                .into_iter()
                .map(|property| (property, FastSet::default()))
                .collect(),
            owner_parts: OwnerParts::default(),
            backing: FastSet::default(),
            walks: FastMap::default(),
            forgets: 0,
            #[cfg(test)]
            counts: Counts::default(),
            #[cfg(test)]
            owner_part_runs: FastMap::default(),
            #[cfg(test)]
            every_owner_part: false,
        }
    }
    /// Record that a lookup runs; false if it already ran and was not
    /// forgotten since.
    pub fn first(&mut self, property: usize, receiver: Id, origin: Id) -> bool {
        if !self.looked_up.insert((property, receiver, origin)) {
            return false;
        }
        #[cfg(test)]
        {
            self.counts.lookups_run += 1;
        }
        if let Some(entries) = self.runtime.get_mut(&property) {
            entries.insert((receiver, origin));
        }
        true
    }
    /// Record that the owner part of lookup `property` on `origin` runs with
    /// the owner state `read`; false if it already ran with that state since
    /// it was last forgotten. Whatever needs the receiver still runs once per
    /// `(property, receiver, origin)` (`Watches::first`).
    pub fn owner_part(&mut self, property: usize, origin: Id, read: OwnerRead) -> bool {
        #[cfg(test)]
        let every = self.every_owner_part;
        #[cfg(not(test))]
        let every = false;
        if !self.owner_parts.record(property, origin, read) && !every {
            return false;
        }
        #[cfg(test)]
        {
            let runs = self.owner_part_runs.entry((property, origin)).or_default();
            *runs += 1;
            self.counts.owner_parts += 1;
            self.counts.owner_part_most = self.counts.owner_part_most.max(*runs);
        }
        true
    }
    /// Record that operation `property` links the initialized backing of
    /// `identity` on `receiver`; false if it already did. The edge names only
    /// the operation, the backing receiver and the declaration, and an
    /// initialized backing slot never changes, so it is never forgotten. A
    /// fixed backing receiver (a transformed static auto-accessor) is the
    /// same for every receiver that reaches the descriptor.
    pub fn backing(&mut self, property: usize, receiver: Id, identity: Id) -> bool {
        #[cfg(test)]
        let every = self.every_owner_part;
        #[cfg(not(test))]
        let every = false;
        if !self.backing.insert((property, receiver, identity)) && !every {
            return false;
        }
        #[cfg(test)]
        {
            self.counts.owner_parts += 1;
        }
        true
    }
    /// Take out the children of dynamic lookup `property`'s walk of
    /// `origin`, with the forgetting count to hand back to `put_walk`; None
    /// if the pair has no walk since it was last forgotten. Under the test
    /// switch `every_owner_part` there is never one, so every visit walks the
    /// owner's keys afresh, as before walks were shared.
    pub fn take_walk(&mut self, property: usize, origin: Id) -> (Option<Walk>, u64) {
        #[cfg(test)]
        if self.every_owner_part {
            return (None, self.forgets);
        }
        (self.walks.remove(&(property, origin)), self.forgets)
    }
    /// Put back the walk taken out by `take_walk`, unless something was
    /// forgotten since: a child may relink, and a forgotten pair must walk
    /// again. Under the test switch the walk is kept too, so that
    /// `Solver::complete_walks` finds the same walks in both modes.
    pub fn put_walk(&mut self, property: usize, origin: Id, walk: Walk, taken: u64) {
        if self.forgets == taken {
            self.walks.insert((property, origin), walk);
        }
    }
    /// Every kept walk's `(property, origin)`, in order.
    pub fn walk_pairs(&self) -> Vec<(usize, Id)> {
        #[allow(clippy::disallowed_methods, reason = "sorted next")]
        let mut pairs: Vec<_> = self.walks.keys().copied().collect();
        pairs.sort_unstable();
        pairs
    }
    /// The kept walk of `(property, origin)`.
    pub fn walk_mut(&mut self, property: usize, origin: Id) -> Option<&mut Walk> {
        self.walks.get_mut(&(property, origin))
    }
    /// The receivers whose lookup `property` visited `owner`, in order.
    pub fn receivers(&self, owner: Id, property: usize) -> Vec<Id> {
        self.owners.get(&owner).map_or_else(Vec::new, |watchers| {
            watchers
                .range((property, 0)..(property + 1, 0))
                .map(|&(_, receiver)| receiver)
                .collect()
        })
    }
    /// Forget that one lookup ran, so that a test can run it again.
    #[cfg(test)]
    pub fn unsee(&mut self, property: usize, receiver: Id, origin: Id) {
        self.looked_up.remove(&(property, receiver, origin));
        self.forget_owner_part(property, origin);
        self.walks.remove(&(property, origin));
    }
    /// Forget that the private lookup `property` ran on `receiver`, which
    /// found no definition of its name there and waited for one
    /// (`Solver::private_access`): the definition arrived, and the lookup
    /// completes now. It ran once without a result, so this runs it at most
    /// once more.
    pub fn wake(&mut self, property: usize, receiver: Id) {
        self.forget_lookup(property, receiver, receiver);
    }
    /// Forget every owner part of `(property, origin)`.
    fn forget_owner_part(&mut self, property: usize, origin: Id) {
        self.owner_parts.forget_pair(property, origin);
        self.forgets += 1;
    }
    /// Forget lookup `(property, receiver, origin)` and the owner part of
    /// `(property, origin)`, so that both run again.
    fn forget_lookup(&mut self, property: usize, receiver: Id, origin: Id) {
        self.forget_owner_part(property, origin);
        if self.looked_up.remove(&(property, receiver, origin))
            && let Some(entries) = self.runtime.get_mut(&property)
        {
            entries.remove(&(receiver, origin));
        }
    }
    /// Forget every lookup of a runtime-key operation, so that each runs again
    /// with its changed key.
    pub fn forget(&mut self, property: usize) {
        debug_assert!(
            self.runtime.contains_key(&property),
            "forgetting operation {property} without a runtime key"
        );
        let Some(entries) = self.runtime.get_mut(&property) else {
            // Only runtime-key operations change their key. Any other operation
            // is still forgotten whole, by examining every lookup.
            #[allow(clippy::disallowed_methods, reason = "removal by a pure predicate")]
            self.looked_up.retain(|&(p, _, _)| p != property);
            self.owner_parts.forget_operation(property);
            #[allow(clippy::disallowed_methods, reason = "removal by a pure predicate")]
            self.walks.retain(|&(p, _), _| p != property);
            self.forgets += 1;
            return;
        };
        #[cfg(test)]
        {
            self.counts.forget_examined += 1 + entries.len();
        }
        #[allow(
            clippy::iter_over_hash_type,
            clippy::disallowed_methods,
            reason = "set removals only"
        )]
        for (receiver, origin) in entries.drain() {
            self.looked_up.remove(&(property, receiver, origin));
            self.owner_parts.forget_pair(property, origin);
            self.walks.remove(&(property, origin));
        }
        self.forgets += 1;
    }
    /// Record that lookup `(property, receiver)` visited the allocation
    /// `owner`, whose escape or relink runs it again.
    pub fn watch(&mut self, owner: Id, property: usize, receiver: Id) {
        self.owners
            .entry(owner)
            .or_default()
            .insert((property, receiver));
    }
    /// The lookups on `owner` that its escape runs again, in replay order,
    /// forgotten so that they run: every lookup that visited it. Its escape
    /// changes what they find: a lookup that visits an escaped origin other
    /// than the receiver reaches external code there (R8a), and so does the
    /// key of any lookup that visits it (row 36); its definitions are no
    /// longer guaranteed present (P37), and external code may have stored
    /// under any key, an iterator included (P39).
    pub fn escaped(&mut self, owner: Id) -> Watchers {
        self.visited(owner)
    }
    /// The lookups on `owner` that run again when it gains prototype links
    /// (the standard `__proto__` setter, row 14), in replay order, forgotten
    /// so that they run: every lookup that visited it, which now continues
    /// to the linked candidates.
    pub fn relinked(&mut self, owner: Id) -> Watchers {
        self.visited(owner)
    }
    /// Every lookup that visited `owner`, forgotten so that it runs again,
    /// with its operation's walk of `owner`.
    fn visited(&mut self, owner: Id) -> Watchers {
        let Some(lookups) = self.owners.get(&owner).cloned() else {
            return Watchers::new();
        };
        #[cfg(test)]
        {
            self.counts.replayed += lookups.len();
        }
        let mut last = None;
        for &(property, receiver) in &lookups {
            self.forget_lookup(property, receiver, owner);
            // Watchers are ordered by operation first.
            if last != Some(property) {
                last = Some(property);
                self.walks.remove(&(property, owner));
            }
        }
        lookups
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, reason = "test assertions build no answer")]
mod tests {
    use super::*;

    #[test]
    fn the_owner_part_key_and_record_take_12_and_16_bytes() {
        fn sizes<K, V>(_: &FastMap<K, V>) -> [usize; 2] {
            [size_of::<K>(), size_of::<(K, V)>()]
        }
        let watches = Watches::new([]);
        assert_eq!(
            sizes(&watches.owner_parts.records),
            [12, 16],
            "3.73 million owner parts crossed a capacity step: 56 bytes per record took 478 MB"
        );
    }

    #[test]
    fn owner_parts_round_trip_and_intern_every_distinct_state() {
        let mut reads = vec![
            OwnerRead::Dynamic,
            OwnerRead::Json,
            OwnerRead::Primitive,
            OwnerRead::KeyEscape,
            OwnerRead::Inherited,
            OwnerRead::JsonInherited,
        ];
        for member in [
            Member::Field { terminus: false },
            Member::Field { terminus: true },
            Member::Elements,
            Member::DefinedOrComputed,
            Member::DefinedOrDeferred("a"),
            Member::DefinedOrDeferred("b"),
            Member::PrototypeSetter,
            Member::Computed,
            Member::ArrayLength,
            Member::DeferredWrite("a"),
            Member::DeferredWrite("b"),
        ] {
            for flags in 0..16 {
                reads.push(OwnerRead::Exact {
                    member,
                    unknown_keys: flags & 1 != 0,
                    descriptor: flags & 2 != 0,
                    field_data: flags & 4 != 0,
                    own_data: flags & 8 != 0,
                });
            }
        }
        let mut watches = Watches::new([]);
        let mut distinct = FastSet::default();
        for (property, &read) in reads.iter().enumerate() {
            assert!(watches.owner_part(property, 0, read));
            assert!(!watches.owner_part(property, 0, read));
            let (id, stored) = watches.owner_parts.stored(property, 0, read.part());
            assert!(
                stored == read,
                "stored state differs at property {property}"
            );
            assert!(distinct.insert(id), "different states shared ID {id}");
            assert!(watches.owner_part(property, 1, read));
            assert_eq!(watches.owner_parts.stored(property, 1, read.part()).0, id);
        }
        // Look every state up again after growth, on a new pair.
        for (property, &read) in reads.iter().enumerate().rev() {
            let (id, stored) = watches.owner_parts.stored(property, 0, read.part());
            assert!(stored == read);
            assert!(watches.owner_part(property, 2, read));
            assert_eq!(watches.owner_parts.stored(property, 2, read.part()).0, id);
        }

        // The two string-carrying members compare their contents, including
        // when equal text comes from a different address.
        for member in [Member::DeferredWrite, Member::DefinedOrDeferred] {
            let exact = |text| OwnerRead::Exact {
                member: member(text),
                unknown_keys: true,
                descriptor: false,
                field_data: true,
                own_data: false,
            };
            let property = reads.len();
            let equal = &"ba"[1..];
            assert!(watches.owner_part(property, 0, exact("a")));
            assert!(!watches.owner_part(property, 0, exact(equal)));
            assert!(watches.owner_part(property, 1, exact(equal)));
            assert_eq!(
                watches.owner_parts.stored(property, 0, 0).0,
                watches.owner_parts.stored(property, 1, 0).0
            );
        }
    }

    #[test]
    fn forgetting_owner_parts_preserves_neighboring_pairs_and_operations() {
        let mut watches = Watches::new([1, 2]);
        let parts = |w: &mut Watches, p, o| {
            [
                OwnerRead::Json,
                OwnerRead::KeyEscape,
                OwnerRead::Inherited,
                OwnerRead::JsonInherited,
            ]
            .map(|r| w.owner_part(p, o, r))
        };
        for p in [1, 2] {
            for o in [3, 4] {
                assert!(watches.first(p, o, o));
                assert_eq!(parts(&mut watches, p, o), [true; 4]);
            }
        }
        watches.wake(1, 3);
        assert!(watches.first(1, 3, 3));
        assert_eq!(parts(&mut watches, 1, 3), [true; 4]);
        assert_eq!(parts(&mut watches, 1, 4), [false; 4]);
        assert_eq!(parts(&mut watches, 2, 3), [false; 4]);
        watches.forget(1);
        for o in [3, 4] {
            assert_eq!(parts(&mut watches, 1, o), [true; 4]);
            assert_eq!(parts(&mut watches, 1, o), [false; 4]);
            assert_eq!(parts(&mut watches, 2, o), [false; 4]);
        }
    }

    #[test]
    fn forgetting_an_operation_by_scan_reruns_only_its_parts() {
        let mut parts = OwnerParts::default();
        let reads = [
            OwnerRead::Dynamic,
            OwnerRead::KeyEscape,
            OwnerRead::Inherited,
            OwnerRead::JsonInherited,
        ];
        for property in [1, 2] {
            for origin in [1, 2] {
                for read in reads {
                    assert!(parts.record(property, origin, read));
                }
            }
        }

        parts.forget_operation(1);
        for property in [1, 2] {
            for origin in [1, 2] {
                for read in reads {
                    assert_eq!(parts.record(property, origin, read), property == 1);
                    assert!(!parts.record(property, origin, read));
                }
            }
        }
    }

    fn assert_limit(message: &str, run: impl FnOnce() -> bool) {
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run))
            .expect_err("a compact handle past its limit must fail the request");
        let reason = failure
            .downcast_ref::<String>()
            .expect("checked conversion");
        assert!(reason.starts_with(message), "{reason}");
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn operation_and_origin_keep_their_last_32_bit_index() {
        let last = u32::MAX as usize;
        for operation in [true, false] {
            let mut watches = Watches::new([]);
            let mut record = |i| {
                let (p, o) = if operation { (i, 0) } else { (0, i) };
                watches.owner_part(p, o, OwnerRead::Json)
            };
            for i in [0, last - 1, last] {
                assert!(record(i));
                assert!(!record(i));
            }
            assert_limit("value-flow graph outgrew 32-bit ids", || record(last + 1));
        }
    }

    #[test]
    fn all_65536_states_fit_and_one_more_fails_the_request() {
        let mut watches = Watches::new([]);
        // Occupy earlier ID slots without constructing thousands of static member names.
        watches
            .owner_parts
            .states
            .resize(65534, OwnerRead::Primitive);
        assert!(watches.owner_part(0, 0, OwnerRead::Dynamic));
        assert!(watches.owner_part(0, 0, OwnerRead::Json));
        assert_eq!(watches.owner_parts.stored(0, 0, 0).0, 65535);
        // A known state still works on a new record when every ID is taken.
        assert!(watches.owner_part(1, 0, OwnerRead::Dynamic));
        assert_eq!(watches.owner_parts.stored(1, 0, 0).0, 65534);
        assert_limit("value-flow owner states outgrew 16-bit handles", || {
            watches.owner_part(0, 0, OwnerRead::Inherited)
        });
    }

    /// Owner 100 is watched by lookups 1 to 5 of receiver 7, where 1 is a
    /// runtime-key operation. Owner 200's watcher (6) never runs again for
    /// owner 100.
    fn watched() -> Watches {
        let mut watches = Watches::new([1]);
        for (owner, property) in [(100, 1), (100, 2), (100, 3), (100, 4), (100, 5), (200, 6)] {
            watches.watch(owner, property, 7);
            assert!(watches.first(property, 7, owner));
        }
        watches
    }

    #[test]
    fn an_escape_or_a_relink_forgets_exactly_the_lookups_that_visited_the_owner() {
        for change in [Watches::escaped, Watches::relinked] {
            let mut watches = watched();
            let lookups: Vec<_> = change(&mut watches, 100).into_iter().collect();
            assert_eq!(lookups, [(1, 7), (2, 7), (3, 7), (4, 7), (5, 7)]);
            for property in 1..=6 {
                let owner = if property == 6 { 200 } else { 100 };
                assert_eq!(
                    watches.first(property, 7, owner),
                    property != 6,
                    "lookup {property}"
                );
            }
            assert!(change(&mut watches, 300).is_empty());
        }
    }

    #[test]
    fn a_woken_private_lookup_runs_once_more() {
        let mut watches = Watches::new([]);
        assert!(watches.first(2, 7, 7));
        assert!(!watches.first(2, 7, 7));
        watches.wake(2, 7);
        assert!(watches.first(2, 7, 7));
        assert!(!watches.first(2, 7, 7));
    }

    #[test]
    fn an_owner_part_runs_once_until_a_lookup_of_its_pair_is_forgotten() {
        let exact = |own_data| OwnerRead::Exact {
            member: Member::Field { terminus: false },
            unknown_keys: true,
            descriptor: false,
            field_data: false,
            own_data,
        };
        let parts = |watches: &mut Watches, property| {
            [
                watches.owner_part(property, 100, exact(true)),
                watches.owner_part(property, 100, OwnerRead::KeyEscape),
                watches.owner_part(property, 100, OwnerRead::Inherited),
                watches.owner_part(property, 100, OwnerRead::JsonInherited),
            ]
        };
        // Lookup `property` on owner 100 ran for receiver 7 (`watched`); a
        // second receiver, 8, finds each part already run.
        let fresh = |property| {
            let mut watches = watched();
            assert!(watches.first(property, 8, 100));
            assert!(watches.owner_part(property, 100, exact(false)));
            assert!(watches.owner_part(property, 100, OwnerRead::KeyEscape));
            assert!(watches.owner_part(property, 100, OwnerRead::Inherited));
            assert!(watches.owner_part(property, 100, OwnerRead::JsonInherited));
            assert!(!watches.owner_part(property, 100, exact(false)));
            // A change of the state the part reads runs it again.
            assert!(watches.owner_part(property, 100, exact(true)));
            assert_eq!(parts(&mut watches, property), [false; 4]);
            watches
        };
        type Forget = fn(&mut Watches);
        // The exact lookup 2 of `a`, and the runtime-key operation 1.
        let forgets: [(&str, usize, Forget); 5] = [
            ("a woken private lookup", 2, |w| w.wake(2, 100)),
            ("an escape", 2, |w| drop(w.escaped(100))),
            ("a relink", 2, |w| drop(w.relinked(100))),
            ("a forgotten runtime key", 1, |w| w.forget(1)),
            ("a test's unsee", 2, |w| w.unsee(2, 7, 100)),
        ];
        for (label, property, forget) in forgets {
            let mut watches = fresh(property);
            forget(&mut watches);
            assert_eq!(parts(&mut watches, property), [true; 4], "{label}");
        }
        // Another owner's escape forgets nothing.
        let mut watches = fresh(2);
        drop(watches.escaped(200));
        assert_eq!(parts(&mut watches, 2), [false; 4]);
        // A backing link is made once, whatever the receiver reaching it.
        assert!(watches.backing(2, 100, 5));
        assert!(!watches.backing(2, 100, 5));
        assert!(watches.backing(2, 100, 6));
    }

    #[test]
    fn a_walk_is_kept_until_its_pair_is_forgotten() {
        let walked = || {
            let mut watches = watched();
            let (walk, taken) = watches.take_walk(1, 100);
            assert!(walk.is_none(), "a fresh pair has no walk");
            watches.put_walk(
                1,
                100,
                Walk {
                    children: vec![9],
                    events: 0,
                },
                taken,
            );
            watches
        };
        let mut watches = walked();
        let (walk, taken) = watches.take_walk(1, 100);
        assert_eq!(walk.as_ref().map(|walk| &walk.children[..]), Some(&[9][..]));
        watches.put_walk(1, 100, walk.unwrap(), taken);
        // An escape, a relink and a forgotten runtime key drop it.
        type Forget = fn(&mut Watches);
        let forgets: [(&str, Forget); 3] = [
            ("an escape", |w| drop(w.escaped(100))),
            ("a relink", |w| drop(w.relinked(100))),
            ("a forgotten runtime key", |w| w.forget(1)),
        ];
        for (label, forget) in forgets {
            let mut watches = walked();
            forget(&mut watches);
            assert!(watches.take_walk(1, 100).0.is_none(), "{label}");
        }
        // A walk taken out while something is forgotten is not put back.
        let mut watches = walked();
        let (walk, taken) = watches.take_walk(1, 100);
        drop(watches.escaped(100));
        watches.put_walk(1, 100, walk.unwrap(), taken);
        assert!(watches.take_walk(1, 100).0.is_none());
    }

    #[test]
    fn forgetting_a_runtime_key_operation_reruns_only_its_lookups() {
        let mut watches = watched();
        assert!(watches.first(1, 8, 100));
        watches.forget(1);
        assert!(watches.first(1, 7, 100));
        assert!(watches.first(1, 8, 100));
        assert!(!watches.first(2, 7, 100));
        // An escape that forgets a lookup also removes it from the index.
        let mut watches = watched();
        drop(watches.escaped(100));
        watches.forget(1);
        assert!(watches.first(1, 7, 100));
        assert!(!watches.first(1, 7, 100));
    }
}
