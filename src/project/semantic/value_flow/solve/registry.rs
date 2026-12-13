//! Which per-slot tables hold work for a slot. An arrival at a slot does
//! the work registered on it and probes no table that holds nothing for it
//! (`Solver::propagate`, `Solver::arrived`). A `SlotTable` can be changed
//! only through operations that mark the slot, so every registration path
//! records it.
use super::super::graph::Id;
use crate::hash::FastMap;

/// The per-slot tables an arrival consults, one bit each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Table {
    Heritage,
    HeritagePrototypes,
    Calls,
    Receivers,
    Conversions,
    Initializations,
    Keys,
    Properties,
    Prototypes,
    Iterations,
    CopySources,
    DefaultReceivers,
    DefaultValues,
    ResolutionOperands,
    KeyReaders,
    BuiltinHooks,
    KeyHooks,
    DeletionReceivers,
    DeletionKeys,
    ProtocolValues,
    Probes,
    PrototypeValues,
    SuperBases,
    Flattened,
    ArrayFromItems,
}
impl Table {
    const fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// Per slot, the tables that hold work for it.
#[derive(Default)]
pub(super) struct Marks {
    bits: Vec<u32>,
    /// Test-visible: an arrival skips this table's work, as it would if
    /// the table's registrations had not marked their slots.
    #[cfg(test)]
    pub skipped: Option<Table>,
}
impl Marks {
    fn mark(&mut self, slot: Id, table: Table) {
        if self.bits.len() <= slot {
            self.bits.resize(slot + 1, 0);
        }
        self.bits[slot] |= table.bit();
    }
    /// Whether `table` holds work for `slot`.
    fn has(&self, slot: Id, table: Table) -> bool {
        #[cfg(test)]
        if self.skipped == Some(table) {
            return false;
        }
        self.bits
            .get(slot)
            .is_some_and(|bits| bits & table.bit() != 0)
    }
}

/// Work registered per slot in one table. Every change marks its slot.
pub(super) struct SlotTable<V> {
    table: Table,
    map: FastMap<Id, V>,
    /// Test-visible: reads (`get`, `count`) of a slot the table holds
    /// nothing for, which the marks exist to avoid.
    #[cfg(test)]
    misses: std::cell::Cell<usize>,
}
impl<V> SlotTable<V> {
    pub fn new(table: Table) -> Self {
        Self {
            table,
            map: FastMap::default(),
            #[cfg(test)]
            misses: std::cell::Cell::new(0),
        }
    }
    /// Whether this table holds work for `slot`: an arrival reads the table
    /// only then, and reads its own table's mark, never another's.
    pub fn holds(&self, marks: &Marks, slot: Id) -> bool {
        marks.has(slot, self.table)
    }
    pub fn get(&self, slot: Id) -> Option<&V> {
        let value = self.map.get(&slot);
        #[cfg(test)]
        if value.is_none() {
            self.misses.set(self.misses.get() + 1);
        }
        value
    }
    /// Test-visible: how many reads found nothing for their slot.
    #[cfg(test)]
    pub fn misses(&self) -> usize {
        self.misses.get()
    }
    pub fn contains(&self, slot: Id) -> bool {
        self.map.contains_key(&slot)
    }
    pub fn insert(&mut self, marks: &mut Marks, slot: Id, value: V) -> Option<V> {
        marks.mark(slot, self.table);
        self.map.insert(slot, value)
    }
    /// `slot`'s entry, created empty if absent.
    pub fn entry(&mut self, marks: &mut Marks, slot: Id) -> &mut V
    where
        V: Default,
    {
        marks.mark(slot, self.table);
        self.map.entry(slot).or_default()
    }
    #[cfg(test)]
    #[allow(
        clippy::disallowed_methods,
        reason = "test-only totals; order is not observed"
    )]
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.map.values()
    }
}
impl<T: Copy> SlotTable<Vec<T>> {
    /// How many entries `slot` has. Lists only grow, so an arrival reads
    /// the entries registered when it began by index, as a copy taken then
    /// would hold them, while its own work registers more.
    pub fn count(&self, slot: Id) -> usize {
        self.get(slot).map_or(0, Vec::len)
    }
    pub fn at(&self, slot: Id, index: usize) -> T {
        self.map[&slot][index]
    }
}
