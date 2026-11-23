//! Lookup watches: which property lookups a public change of an allocation
//! runs again, and which lookups have already run. Solver code records and
//! replays lookups only through this owner, which keeps its tables and their
//! indexes consistent.
use super::super::graph::{Id, Key};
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
    #[cfg(test)]
    pub counts: Counts,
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
            #[cfg(test)]
            counts: Counts::default(),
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
    /// Forget that one lookup ran, so that a test can run it again.
    #[cfg(test)]
    pub fn unsee(&mut self, property: usize, receiver: Id, origin: Id) {
        self.looked_up.remove(&(property, receiver, origin));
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
        }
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
        for &(property, receiver) in &lookups {
            if self.looked_up.remove(&(property, receiver, owner))
                && let Some(entries) = self.runtime.get_mut(&property)
            {
                entries.remove(&(receiver, owner));
            }
        }
        lookups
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
        for &(property, receiver) in &lookups {
            if self.looked_up.remove(&(property, receiver, owner))
                && let Some(entries) = self.runtime.get_mut(&property)
            {
                entries.remove(&(receiver, owner));
            }
        }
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
