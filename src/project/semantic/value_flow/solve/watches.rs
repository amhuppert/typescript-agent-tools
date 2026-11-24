//! Lookup watches: which property lookups a public change of an allocation
//! runs again, and which lookups have already run. Solver code records and
//! replays lookups only through this owner, which keeps its tables and their
//! indexes consistent.
use super::super::graph::{Id, Key, Member};
use crate::hash::{FastMap, FastSet};
use std::collections::{BTreeSet, HashMap, HashSet};

/// The state of its allocation that one lookup reads, which decides the public
/// changes that run it again (`Solver::access`).
pub(super) enum Reads {
    /// Every public name: an arbitrary-key operation enumerates them.
    Any,
    /// One exact name's definitions, data and descriptors, and the
    /// allocation's arbitrary-key descriptor.
    Name(Key),
    /// One exact name, and also the actual receiver's own descriptor and
    /// definition of that name. OrdinarySet reached through a prototype creates
    /// data on the receiver (`Solver::store_data`), but no watch on the
    /// receiver runs this lookup again, so every change of the allocation does.
    NameAndReceiver(Key),
    /// No public state: only the allocation's escape runs it again (an `in`
    /// traversal, which reads no property).
    Escape,
}

/// The owner state that the owner part of one lookup reads: the part of
/// `Solver::access` that names only the operation and the visited owner, not
/// the receiver. Its edges and records are a function of the operation, the
/// owner and this state, and adding them again adds nothing, so a later
/// receiver that finds the same state skips them (`Watches::owner_part`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OwnerRead {
    /// A dynamic load's own reads (`Solver::dynamic_access`): the owner's
    /// unknown-key field, elements, an enum's reverse mappings and the
    /// built-in member. They read only the owner's allocation kind.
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

/// A dynamic-key lookup's walk of one owner's keys (`Solver::dynamic_access`),
/// once per `(operation, owner)`. It names only the operation and the owner:
/// each walked key's exact child operation, and which children's accesses
/// have a receiver part. A further receiver visits only those; the owner
/// parts of the others already ran, and their edges and records would be
/// duplicates. A replay of a lookup on the owner marks what it changed
/// (`Changed`), once per walk, and the next visit runs those children. A name
/// the owner gains is such a change: each new own name is a named public
/// change of its owner (`Graph::has_public_name`).
#[derive(Default)]
pub(super) struct Walk {
    /// The kinds of visit the walk ran every child for: bit 0 a visit of the
    /// receiver's own storage, bit 1 an inherited one. They differ only on an
    /// escaped owner, where R8a's owner parts run for an inherited visit; a
    /// change of every key clears both.
    pub visits: u8,
    /// How many of the owner's public names the walk has seen
    /// (`Graph::public_names_since`).
    pub names: usize,
    /// Every walked child, in the order walked.
    children: Vec<usize>,
    /// The members of `children`.
    walked: FastSet<usize>,
    /// The children whose access has a receiver part, in key order: all a
    /// further receiver visits when nothing changed.
    receivers: Vec<usize>,
    /// What replays changed on the owner since the last visit.
    pub changed: Changed,
    /// Test-visible entries of the walk examined since the last
    /// `take_examined`: every child or receiver the accessors below yield,
    /// every child added and every probe of a receiver search. The walk's
    /// collections are read only through them, so any pass over them is
    /// counted, however a visit chooses its children.
    #[cfg(test)]
    examined: std::cell::Cell<usize>,
}

impl Walk {
    fn count(&self, entries: usize) {
        #[cfg(test)]
        self.examined.set(self.examined.get() + entries);
        #[cfg(not(test))]
        let _ = entries;
    }
    /// Add `child` to the walk; false if it is already walked.
    pub fn add(&mut self, child: usize) -> bool {
        self.count(1);
        if !self.walked.insert(child) {
            return false;
        }
        self.children.push(child);
        true
    }
    /// Every walked child, in the order walked.
    pub fn children(&self) -> impl Iterator<Item = usize> + '_ {
        self.children.iter().map(|&child| {
            self.count(1);
            child
        })
    }
    /// The children with a receiver part, in key order.
    pub fn receivers(&self) -> impl Iterator<Item = usize> + '_ {
        self.receivers.iter().map(|&child| {
            self.count(1);
            child
        })
    }
    /// Record whether walked `child` has a receiver part, keeping the
    /// receivers in key order (`order` compares two children by key).
    pub fn set_receiver(
        &mut self,
        child: usize,
        receiver: bool,
        order: impl Fn(usize, usize) -> std::cmp::Ordering,
    ) {
        let found = self.receivers.binary_search_by(|&other| {
            self.count(1);
            order(other, child)
        });
        match (found, receiver) {
            (Err(at), true) => self.receivers.insert(at, child),
            (Ok(at), false) => {
                self.receivers.remove(at);
            }
            (Ok(_), true) | (Err(_), false) => {}
        }
    }
    /// Replace the children with a receiver part, given in key order.
    pub fn set_receivers(&mut self, receivers: Vec<usize>) {
        self.receivers = receivers;
    }
    /// The entries examined since the last call (tests).
    #[cfg(test)]
    pub fn take_examined(&self) -> usize {
        self.examined.take()
    }
}

/// What replays of lookups on an owner changed since a walk's last visit.
#[derive(Default)]
pub(super) enum Changed {
    #[default]
    Nothing,
    /// The definitions, data or descriptors of these names
    /// (`Watches::replay`): their children run again.
    Names(BTreeSet<Key>),
    /// A change without a name, of the arbitrary-key descriptor, an escape
    /// or a relink: every child runs again.
    Every,
}

impl Changed {
    /// Add `change` to what changed.
    fn add(&mut self, change: Change<'_>) {
        match change {
            Change::Every => *self = Self::Every,
            Change::Names(name, redefined) => {
                if let Self::Every = self {
                    return;
                }
                if let Self::Nothing = self {
                    *self = Self::Names(BTreeSet::new());
                }
                let Self::Names(names) = self else {
                    unreachable!()
                };
                #[allow(clippy::disallowed_methods, reason = "unions into the ordered `names`")]
                for key in std::iter::once(name).chain(redefined.iter().flatten()) {
                    if !key.is_private() && !names.contains(key) {
                        names.insert(key.clone());
                    }
                }
            }
        }
    }
}

/// What one replay of a lookup changed on its owner.
#[derive(Clone, Copy)]
enum Change<'k> {
    /// A change of the name, beside these redefined names.
    Names(&'k Key, &'k HashSet<Option<Key>>),
    Every,
}

/// Lookups are `(property, receiver)` pairs on one allocation, replayed in this
/// order.
pub(super) type Watchers = BTreeSet<(usize, Id)>;

#[derive(Default)]
struct OwnerWatches {
    /// Replayed by every public change of the allocation.
    every: Watchers,
    /// Replayed by a change of the name and by every change without a name.
    names: HashMap<Key, Watchers>,
    /// Replayed only by the allocation's escape.
    escape: Watchers,
}

pub(super) struct Watches {
    owners: FastMap<Id, OwnerWatches>,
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
    /// with. Forgotten with any lookup of the pair, so that a replay caused by
    /// a change on the owner runs the owner part again.
    owner_parts: FastMap<(usize, Id, u8), OwnerRead>,
    /// `(property, receiver, identity)` reads and writes of generated
    /// backing already linked (`Watches::backing`).
    backing: FastSet<(usize, Id, Id)>,
    /// Per dynamic `(property, origin)`, its walk of the owner's keys.
    /// Forgotten with the pair's owner parts.
    walks: FastMap<(usize, Id), Walk>,
    /// Forgetting events, so that a walk taken out while its children run
    /// is not put back after its pair was forgotten (`Watches::put_walk`).
    forgets: u64,
    #[cfg(test)]
    pub counts: Counts,
    /// Test-visible runs of each `(property, origin)` owner part.
    #[cfg(test)]
    pub owner_part_runs: FastMap<(usize, Id), usize>,
    /// Test switch: run every owner part, as before owner parts were shared.
    #[cfg(test)]
    pub every_owner_part: bool,
}

/// Test-visible watch work, which the solver's `work` ticks do not count.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Counts {
    /// Name tables visited to find one public change's watchers.
    pub replay_examined: usize,
    /// Lookups scheduled again by public changes.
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
    /// Walked children a visit examined to choose the keys it visits.
    pub walk_examined: usize,
    /// Walks marked by replays (`Watches::forget_and_mark`).
    pub walk_marks: usize,
    /// Names those marks examined.
    pub walk_mark_names: usize,
    /// Visits of a walk that found names the owner gained since its last
    /// visit (`Solver::dynamic_access`).
    pub walk_new_name_visits: usize,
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
            owner_parts: FastMap::default(),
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
        if self
            .owner_parts
            .insert((property, origin, read.part()), read)
            == Some(read)
            && !every
        {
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
    /// Take out the walk of dynamic lookup `property` on `origin`, with the
    /// forgetting count to hand back to `put_walk`; None if the pair has no
    /// walk since it was last forgotten. Under the test switch
    /// `every_owner_part` there is never one, so every visit walks every key,
    /// as before walks were shared.
    pub fn take_walk(&mut self, property: usize, origin: Id) -> (Option<Walk>, u64) {
        #[cfg(test)]
        if self.every_owner_part {
            return (None, self.forgets);
        }
        (self.walks.remove(&(property, origin)), self.forgets)
    }
    /// Put back the walk taken out by `take_walk`, unless something was
    /// forgotten since: a child may relink or replay, and a forgotten pair
    /// must walk again.
    pub fn put_walk(&mut self, property: usize, origin: Id, walk: Walk, taken: u64) {
        if self.forgets == taken {
            self.walks.insert((property, origin), walk);
        }
    }
    /// Forget that one lookup ran, so that a test can run it again.
    #[cfg(test)]
    pub fn unsee(&mut self, property: usize, receiver: Id, origin: Id) {
        self.looked_up.remove(&(property, receiver, origin));
        self.forget_owner_part(property, origin);
        self.walks.remove(&(property, origin));
    }
    /// Forget every owner part of `(property, origin)`.
    fn forget_owner_part(&mut self, property: usize, origin: Id) {
        for part in PARTS {
            self.owner_parts.remove(&(property, origin, part));
        }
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
            #[allow(clippy::disallowed_methods, reason = "removal by a pure predicate")]
            self.owner_parts.retain(|&(p, _, _), _| p != property);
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
            for part in PARTS {
                self.owner_parts.remove(&(property, origin, part));
            }
            self.walks.remove(&(property, origin));
        }
        self.forgets += 1;
    }
    /// Watch the allocation `owner` for this lookup, which reads `reads`.
    pub fn watch(&mut self, owner: Id, property: usize, receiver: Id, reads: Reads) {
        let watches = self.owners.entry(owner).or_default();
        let name = match reads {
            Reads::Any => {
                watches.every.insert((property, receiver));
                return;
            }
            Reads::Escape => {
                watches.escape.insert((property, receiver));
                return;
            }
            Reads::Name(name) => name,
            Reads::NameAndReceiver(name) => {
                watches.every.insert((property, receiver));
                name
            }
        };
        watches
            .names
            .entry(name)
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
    /// Every lookup that visited `owner`, forgotten so that it runs again.
    fn visited(&mut self, owner: Id) -> Watchers {
        let Some(watches) = self.owners.get(&owner) else {
            return Watchers::new();
        };
        let mut lookups = watches.every.clone();
        for &watcher in &watches.escape {
            lookups.insert(watcher);
        }
        #[allow(
            clippy::disallowed_methods,
            reason = "unions into the ordered `lookups`"
        )]
        watches.names.values().for_each(|watchers| {
            for &watcher in watchers {
                lookups.insert(watcher);
            }
        });
        #[cfg(test)]
        {
            self.counts.replayed += lookups.len();
        }
        self.forget_and_mark(owner, &lookups, Change::Every);
        lookups
    }
    /// Forget `lookups` on `owner`, and mark the walk of each of their
    /// operations once with `change`, however many receivers it has.
    fn forget_and_mark(&mut self, owner: Id, lookups: &Watchers, change: Change<'_>) {
        let mut last = None;
        for &(property, receiver) in lookups {
            self.forget_lookup(property, receiver, owner);
            // Watchers are ordered by operation first.
            if last == Some(property) {
                continue;
            }
            last = Some(property);
            if let Some(walk) = self.walks.get_mut(&(property, owner)) {
                #[cfg(test)]
                {
                    self.counts.walk_marks += 1;
                    if let Change::Names(_, redefined) = change {
                        self.counts.walk_mark_names += 1 + redefined.len();
                    }
                }
                walk.changed.add(change);
                if let Change::Every = change {
                    walk.visits = 0;
                }
            }
        }
    }
    /// The lookups on `owner` that the public change `(owner, name)` runs
    /// again, in replay order, forgotten so that they run. `redefined` holds the
    /// names (None: the arbitrary-key descriptor) whose definitions, data or
    /// descriptors on `owner` changed since the last replay of `owner`
    /// (`Graph::next_public_change`).
    ///
    /// A change without a name runs every watcher. A change of one name runs
    /// the watchers that read every public name or receiver state, those of
    /// the changed name, and those of each public name in `redefined`.
    /// Another public name's watcher cannot observe the change: an exact
    /// lookup reads only its own name's state and the arbitrary-key
    /// descriptor. If neither changed since it last ran, running it again adds
    /// nothing. Including `redefined` names runs such a watcher in the same
    /// replay as before, rather than at its own name's later change.
    pub fn replay(
        &mut self,
        owner: Id,
        name: Option<&Key>,
        redefined: HashSet<Option<Key>>,
    ) -> Watchers {
        let Some(watches) = self.owners.get(&owner) else {
            return Watchers::new();
        };
        let mut lookups = watches.every.clone();
        let mut add = |watchers: Option<&Watchers>| {
            if let Some(watchers) = watchers {
                for &watcher in watchers {
                    lookups.insert(watcher);
                }
            }
        };
        match name {
            None => {
                #[cfg(test)]
                {
                    self.counts.replay_examined += watches.names.len();
                }
                #[allow(
                    clippy::disallowed_methods,
                    reason = "unions into the ordered `lookups`"
                )]
                watches
                    .names
                    .values()
                    .for_each(|watchers| add(Some(watchers)));
            }
            Some(name) if redefined.contains(&None) => {
                #[cfg(test)]
                {
                    self.counts.replay_examined += watches.names.len();
                }
                add(watches.names.get(name));
                #[allow(
                    clippy::iter_over_hash_type,
                    reason = "unions into the ordered `lookups`"
                )]
                for (other, watchers) in &watches.names {
                    if !other.is_private() {
                        add(Some(watchers));
                    }
                }
            }
            Some(name) => {
                #[cfg(test)]
                {
                    self.counts.replay_examined += 1 + redefined.len();
                }
                add(watches.names.get(name));
                #[allow(
                    clippy::disallowed_methods,
                    reason = "unions into the ordered `lookups`"
                )]
                for other in redefined.iter().flatten() {
                    if !other.is_private() {
                        add(watches.names.get(other));
                    }
                }
            }
        }
        #[cfg(test)]
        {
            self.counts.replayed += lookups.len();
        }
        let change = match name {
            Some(name) if !redefined.contains(&None) => Change::Names(name, &redefined),
            _ => Change::Every,
        };
        self.forget_and_mark(owner, &lookups, change);
        lookups
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, reason = "test assertions build no answer")]
mod tests {
    use super::*;
    use crate::references::Location;
    use crate::source::SourcePosition;

    fn private(name: &str) -> Key {
        let position = SourcePosition { line: 1, column: 1 };
        Key::Private {
            class: Location {
                file: "app.ts".into(),
                start: position,
                end: position,
            },
            name: name.into(),
        }
    }

    /// Owner 100 is watched by an arbitrary-key lookup (1), exact lookups of
    /// `a` (2), `b` (3) and `#p` (4), and a store of `c` through a prototype
    /// (5). Owner 200's watcher (6) never replays for owner 100.
    fn watched() -> Watches {
        let mut watches = Watches::new([1]);
        for (owner, property, reads) in [
            (100, 1, Reads::Any),
            (100, 2, Reads::Name("a".into())),
            (100, 3, Reads::Name("b".into())),
            (100, 4, Reads::Name(private("#p"))),
            (100, 5, Reads::NameAndReceiver("c".into())),
            (200, 6, Reads::Name("a".into())),
        ] {
            watches.watch(owner, property, 7, reads);
            assert!(watches.first(property, 7, owner));
        }
        watches
    }
    fn properties(lookups: Watchers) -> Vec<usize> {
        lookups.into_iter().map(|(property, _)| property).collect()
    }

    #[test]
    fn a_change_replays_and_forgets_exactly_the_lookups_that_can_observe_it() {
        let none = HashSet::new;
        type Case = (Option<Key>, HashSet<Option<Key>>, &'static [usize]);
        let cases: [Case; 6] = [
            // Every watcher of the owner, including private names.
            (None, none(), &[1, 2, 3, 4, 5]),
            // The changed name, plus arbitrary-key and receiver readers.
            (Some("a".into()), none(), &[1, 2, 5]),
            (Some(private("#p")), none(), &[1, 4, 5]),
            // A public name redefined since the last replay joins it; a
            // private name never joins another name's change.
            (
                Some("a".into()),
                [Some("b".into()), Some(private("#p"))].into(),
                &[1, 2, 3, 5],
            ),
            // A redefined arbitrary-key descriptor joins every public name.
            (Some("a".into()), [None].into(), &[1, 2, 3, 5]),
            (Some("z".into()), none(), &[1, 5]),
        ];
        for (name, redefined, expected) in cases {
            let mut watches = watched();
            assert_eq!(
                properties(watches.replay(100, name.as_ref(), redefined)),
                expected
            );
            for property in 1..=6 {
                let owner = if property == 6 { 200 } else { 100 };
                assert_eq!(
                    watches.first(property, 7, owner),
                    expected.contains(&property),
                    "{name:?}: lookup {property}"
                );
            }
        }
        assert!(watched().replay(300, None, HashSet::new()).is_empty());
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
        let forgets: [(&str, usize, Forget); 6] = [
            ("a change of a", 2, |w| {
                drop(w.replay(100, Some(&"a".into()), HashSet::new()))
            }),
            ("a change without a name", 2, |w| {
                drop(w.replay(100, None, HashSet::new()))
            }),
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
        // A change of another name, or of another owner, forgets nothing.
        let mut watches = fresh(2);
        drop(watches.replay(100, Some(&"z".into()), HashSet::new()));
        drop(watches.replay(200, None, HashSet::new()));
        assert_eq!(parts(&mut watches, 2), [false; 4]);
        // A backing link is made once, whatever the receiver reaching it.
        assert!(watches.backing(2, 100, 5));
        assert!(!watches.backing(2, 100, 5));
        assert!(watches.backing(2, 100, 6));
    }

    #[test]
    fn a_replay_marks_what_it_changed_on_a_walk_and_a_forgotten_key_drops_it() {
        // The arbitrary-key lookup 1 walked owner 100 for receiver 7
        // (`watched`), and its walk is put back.
        let walked = || {
            let mut watches = watched();
            let (walk, taken) = watches.take_walk(1, 100);
            assert!(walk.is_none(), "a fresh pair has no walk");
            watches.put_walk(1, 100, Walk::default(), taken);
            watches
        };
        let changed = |watches: &mut Watches| {
            let (walk, taken) = watches.take_walk(1, 100);
            let walk = walk.expect("the walk is kept");
            let changed = match &walk.changed {
                Changed::Nothing => vec![],
                Changed::Names(names) => names.iter().map(|key| format!("{key:?}")).collect(),
                Changed::Every => vec!["every".to_string()],
            };
            watches.put_walk(1, 100, walk, taken);
            changed
        };
        let mut watches = walked();
        assert!(changed(&mut watches).is_empty());
        // A change of `a`, beside redefined `b` and a private name, marks
        // their public names; another owner's change marks nothing.
        let redefined: HashSet<_> = [Some("b".into()), Some(private("p"))].into();
        drop(watches.replay(100, Some(&"a".into()), redefined));
        drop(watches.replay(200, None, HashSet::new()));
        assert_eq!(
            changed(&mut watches),
            [
                format!("{:?}", Key::from("a")),
                format!("{:?}", Key::from("b"))
            ]
        );
        type Change = fn(&mut Watches);
        let every: [(&str, Change); 4] = [
            ("a change without a name", |w| {
                drop(w.replay(100, None, HashSet::new()))
            }),
            ("a change of the arbitrary-key descriptor", |w| {
                drop(w.replay(100, Some(&"a".into()), [None].into()))
            }),
            ("an escape", |w| drop(w.escaped(100))),
            ("a relink", |w| drop(w.relinked(100))),
        ];
        for (label, change) in every {
            let mut watches = walked();
            drop(watches.replay(100, Some(&"a".into()), HashSet::new()));
            change(&mut watches);
            assert_eq!(changed(&mut watches), ["every"], "{label}");
        }
        // A forgotten runtime key drops the walk.
        let mut watches = walked();
        watches.forget(1);
        assert!(watches.take_walk(1, 100).0.is_none());
        // A walk taken out while something is forgotten is not put back.
        let mut watches = walked();
        let (walk, taken) = watches.take_walk(1, 100);
        drop(watches.replay(100, Some(&"a".into()), HashSet::new()));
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
        // A replay that forgets a lookup also removes it from the index.
        let mut watches = watched();
        watches.replay(100, None, HashSet::new());
        watches.forget(1);
        assert!(watches.first(1, 7, 100));
        assert!(!watches.first(1, 7, 100));
    }
}
