//! The values one slot holds: an ordered set of graph ids. Callers see a set
//! that iterates in ascending order; which representation holds it is this
//! module's own decision.
use super::graph::{Id, narrow};
use std::collections::BTreeSet;

/// Most slots hold one value; a few hold tens of thousands. A set keeps up
/// to `INLINE` values in place, up to `SORTED` in one sorted vector, and
/// more in a B-tree, so an insert moves at most `SORTED` values and a large
/// set is not rebuilt for each value it gains. Values are stored as 32-bit
/// ids (`narrow`): a graph that outgrows them fails.
///
/// `SORTED` is 512 (T30-3): while solving, a slot holds at most the value
/// limit's 256 values plus a marker per reason (`Graph::admits`), so a full
/// slot stays one sorted vector. At 256 every full slot became a B-tree for
/// its markers, and the `module-const` corpus root searched those trees
/// about 50 M times; the tree is kept for the larger sets a search builds
/// after solving.
#[derive(Clone, Default)]
pub(super) struct ValueSet(Repr);

const INLINE: usize = 3;
const SORTED: usize = 512;
// One fixed-width slice membership check finishes both sorted searches
// (T30-9). Shorter slices use binary search throughout.
const WINDOW: usize = 16;

#[derive(Clone)]
enum Repr {
    /// The first `len` items, ascending.
    Inline { len: u8, items: [u32; INLINE] },
    /// Ascending, without duplicates; more than `INLINE`, at most `SORTED`.
    Sorted(Vec<u32>),
    /// More than `SORTED`. Boxed, so that a set stays three words.
    #[allow(
        clippy::box_collection,
        reason = "keeps every set, most of which hold one value, at 24 bytes"
    )]
    Tree(Box<BTreeSet<u32>>),
}
impl Default for Repr {
    fn default() -> Self {
        Self::Inline {
            len: 0,
            items: [0; INLINE],
        }
    }
}

impl ValueSet {
    /// Add `value`; whether it was absent.
    pub fn insert(&mut self, value: Id) -> bool {
        let value = narrow(value);
        match &mut self.0 {
            Repr::Inline { len, items } => {
                let held = usize::from(*len);
                let Err(at) = items[..held].binary_search(&value) else {
                    return false;
                };
                if held < INLINE {
                    items.copy_within(at..held, at + 1);
                    items[at] = value;
                    *len += 1;
                    count_steps(held - at + 1);
                } else {
                    let mut sorted = Vec::with_capacity(2 * INLINE);
                    sorted.extend_from_slice(&items[..at]);
                    sorted.push(value);
                    sorted.extend_from_slice(&items[at..]);
                    count_steps(sorted.len());
                    self.0 = Repr::Sorted(sorted);
                }
            }
            Repr::Sorted(sorted) => {
                let Some(at) = insertion(sorted, value) else {
                    return false;
                };
                if sorted.len() < SORTED {
                    count_steps(sorted.len() - at + 1);
                    sorted.insert(at, value);
                } else {
                    let mut tree = tree_of(sorted);
                    tree.insert(value);
                    count_steps(1);
                    self.0 = Repr::Tree(tree);
                }
            }
            Repr::Tree(tree) => {
                let added = tree.insert(value);
                count_steps(1);
                return added;
            }
        }
        true
    }
    pub fn contains(&self, value: Id) -> bool {
        // A value past 32 bits is in no set.
        let Ok(value) = u32::try_from(value) else {
            return false;
        };
        match &self.0 {
            Repr::Inline { len, items } => items[..usize::from(*len)].contains(&value),
            Repr::Sorted(sorted) => holds(sorted, value),
            Repr::Tree(tree) => tree.contains(&value),
        }
    }
    pub fn len(&self) -> usize {
        match &self.0 {
            Repr::Inline { len, .. } => usize::from(*len),
            Repr::Sorted(sorted) => sorted.len(),
            Repr::Tree(tree) => tree.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The values in ascending order.
    pub fn iter(&self) -> Iter<'_> {
        Iter(match &self.0 {
            Repr::Inline { len, items } => IterRepr::Slice(items[..usize::from(*len)].iter()),
            Repr::Sorted(sorted) => IterRepr::Slice(sorted.iter()),
            Repr::Tree(tree) => IterRepr::Tree(tree.iter()),
        })
    }
    /// Test-visible: the address of the B-tree that holds a large set, so
    /// that a test can tell an insert into it from a rebuild.
    #[cfg(test)]
    fn tree_address(&self) -> Option<*const BTreeSet<u32>> {
        match &self.0 {
            Repr::Tree(tree) => Some(&raw const **tree),
            _ => None,
        }
    }
    /// Test-visible: which representation holds the set.
    #[cfg(test)]
    fn representation(&self) -> &'static str {
        match self.0 {
            Repr::Inline { .. } => "inline",
            Repr::Sorted(_) => "sorted",
            Repr::Tree(_) => "tree",
        }
    }
}

/// For at least `WINDOW` sorted IDs, keep the possible hit or, on a miss,
/// the insertion gap (including either end of the slice). Keep the midpoint
/// on equality. Below the midpoint the last possible gap is just before it.
/// Subtracting the smaller half rounds the retained length up for odd sizes,
/// so neither choice drops a candidate. Widen to `WINDOW` on the right,
/// clamping the start left only when the new end would exceed the slice.
/// The widened slice still covers the entire retained interval.
fn window(sorted: &[u32], value: u32) -> (usize, &[u32]) {
    debug_assert!(sorted.len() >= WINDOW);
    let mut start = 0;
    let mut len = sorted.len();
    while len > WINDOW {
        let half = len / 2;
        if sorted[start + half] <= value {
            start += half;
        }
        len -= half;
    }
    let start = start.min(sorted.len() - WINDOW);
    (start, &sorted[start..start + WINDOW])
}

/// Only a missing value needs a position.
fn insertion(sorted: &[u32], value: u32) -> Option<usize> {
    if sorted.len() < WINDOW {
        return sorted.binary_search(&value).err();
    }
    let (start, values) = window(sorted, value);
    if values.contains(&value) {
        return None;
    }
    values.binary_search(&value).err().map(|at| start + at)
}

fn holds(sorted: &[u32], value: u32) -> bool {
    if sorted.len() < WINDOW {
        sorted.binary_search(&value).is_ok()
    } else {
        window(sorted, value).1.contains(&value)
    }
}

/// The B-tree of a set that outgrew the sorted vector. Every value it is
/// built from counts as a step, as every value an insert writes does.
#[allow(
    clippy::box_collection,
    reason = "the boxed tree is the `Tree` representation itself"
)]
fn tree_of(sorted: &[u32]) -> Box<BTreeSet<u32>> {
    count_steps(sorted.len());
    Box::new(sorted.iter().copied().collect())
}

/// Ascending iteration over a `ValueSet`. Its representation is private.
pub(super) struct Iter<'a>(IterRepr<'a>);
enum IterRepr<'a> {
    Slice(std::slice::Iter<'a, u32>),
    Tree(std::collections::btree_set::Iter<'a, u32>),
}
impl Iterator for Iter<'_> {
    type Item = Id;
    fn next(&mut self) -> Option<Id> {
        match &mut self.0 {
            IterRepr::Slice(values) => values.next(),
            IterRepr::Tree(values) => values.next(),
        }
        .map(|&value| value as Id)
    }
}
impl<'a> IntoIterator for &'a ValueSet {
    type Item = Id;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}
/// Ascending iteration over an owned `ValueSet`: a copy taken before work
/// that may add to the set it came from.
pub(super) struct IntoIter(IntoRepr);
enum IntoRepr {
    Inline(std::iter::Take<std::array::IntoIter<u32, INLINE>>),
    Sorted(std::vec::IntoIter<u32>),
    Tree(std::collections::btree_set::IntoIter<u32>),
}
impl Iterator for IntoIter {
    type Item = Id;
    fn next(&mut self) -> Option<Id> {
        match &mut self.0 {
            IntoRepr::Inline(values) => values.next(),
            IntoRepr::Sorted(values) => values.next(),
            IntoRepr::Tree(values) => values.next(),
        }
        .map(|value| value as Id)
    }
}
impl IntoIterator for ValueSet {
    type Item = Id;
    type IntoIter = IntoIter;
    #[allow(
        clippy::disallowed_methods,
        reason = "consumes this set's own array, sorted vector or B-tree, never a hash container"
    )]
    fn into_iter(self) -> IntoIter {
        IntoIter(match self.0 {
            Repr::Inline { len, items } => {
                IntoRepr::Inline(items.into_iter().take(usize::from(len)))
            }
            Repr::Sorted(sorted) => IntoRepr::Sorted(sorted.into_iter()),
            Repr::Tree(tree) => IntoRepr::Tree(tree.into_iter()),
        })
    }
}
impl PartialEq for ValueSet {
    fn eq(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        let mut theirs = other.iter();
        self.iter().all(|value| theirs.next() == Some(value))
    }
}
impl Eq for ValueSet {}
/// Printed as a set, as `BTreeSet` prints (`{1, 2}`).
impl std::fmt::Debug for ValueSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

#[cfg(test)]
thread_local! {
    /// Steps of inserts on this thread: each value written into a set, each
    /// value shifted within one, each value copied into a new
    /// representation, and one per B-tree insert.
    static STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
/// Count `n` steps of an insert (test-visible through `steps`).
fn count_steps(n: usize) {
    #[cfg(test)]
    STEPS.with(|steps| steps.set(steps.get() + n));
    #[cfg(not(test))]
    let _ = n;
}
/// Test-visible: the steps inserts on this thread have taken so far.
#[cfg(test)]
pub(super) fn steps() -> usize {
    STEPS.with(std::cell::Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` distinct values in an order that is neither ascending nor
    /// descending, so inserts land at the front, the back and between.
    fn scrambled(n: usize) -> Vec<Id> {
        let values: Vec<Id> = (0..n).map(|i| i * 7 + 3).collect();
        let mut order = Vec::with_capacity(n);
        let (mut low, mut high) = (0, n);
        while low < high {
            high -= 1;
            order.push(values[high]);
            if low < high {
                order.push(values[low]);
                low += 1;
            }
        }
        // Middle values last, so later inserts land between earlier ones.
        order.rotate_left(n / 3);
        order
    }

    /// Insert `values` one by one, checking the set against a `BTreeSet`
    /// after each insert, and return the set.
    fn checked(values: &[Id]) -> ValueSet {
        let mut set = ValueSet::default();
        let mut model = BTreeSet::new();
        for &value in values {
            assert_eq!(set.insert(value), model.insert(value), "insert {value}");
            assert_eq!(set.len(), model.len());
            assert_eq!(set.is_empty(), model.is_empty());
        }
        assert_eq!(
            set.iter().collect::<Vec<_>>(),
            model.iter().copied().collect::<Vec<_>>()
        );
        for &value in &model {
            assert!(set.contains(value), "{value} missing");
            for absent in [value.wrapping_sub(1), value + 1] {
                assert_eq!(set.contains(absent), model.contains(&absent), "{absent}");
            }
        }
        for absent in [0, 1, 2] {
            assert_eq!(set.contains(absent), model.contains(&absent), "{absent}");
        }
        set
    }

    #[test]
    fn an_empty_set_holds_nothing() {
        let set = ValueSet::default();
        assert_eq!(set.len(), 0);
        assert!(set.is_empty());
        assert!(!set.contains(0));
        assert_eq!(set.iter().next(), None);
        assert_eq!(format!("{set:?}"), "{}");
    }

    #[test]
    fn insert_reports_new_values_and_ignores_duplicates() {
        let mut set = ValueSet::default();
        assert!(set.insert(5));
        assert!(!set.insert(5));
        assert!(set.insert(2));
        assert!(!set.insert(2));
        assert!(!set.insert(5));
        assert_eq!(set.len(), 2);
        assert!(set.contains(2) && set.contains(5) && !set.contains(3));
        assert_eq!(set.iter().collect::<Vec<_>>(), [2, 5]);
        assert_eq!(format!("{set:?}"), "{2, 5}");
    }

    #[test]
    fn iteration_is_ascending_whatever_the_insertion_order() {
        for n in [1, 2, INLINE, 40, SORTED + 40] {
            let ascending: Vec<Id> = (0..n).map(|i| i * 3 + 1).collect();
            let descending: Vec<Id> = ascending.iter().rev().copied().collect();
            for order in [ascending.clone(), descending, scrambled(n)] {
                let set = checked(&order);
                let values: Vec<_> = set.iter().collect();
                assert!(values.windows(2).all(|w| w[0] < w[1]), "{n}: {values:?}");
                let mut borrowed = Vec::new();
                for value in &set {
                    borrowed.push(value);
                }
                let mut owned = Vec::new();
                for value in set.clone() {
                    owned.push(value);
                }
                assert_eq!(borrowed, values, "{n}: borrowed");
                assert_eq!(owned, values, "{n}: owned");
            }
        }
    }

    /// Each representation boundary, just under, at and over it, in each
    /// insertion order: the set's answers, its representation, and that a
    /// duplicate at the boundary changes neither.
    #[test]
    fn representation_boundaries_keep_every_answer() {
        let cases = [
            (INLINE - 1, "inline"),
            (INLINE, "inline"),
            (INLINE + 1, "sorted"),
            (SORTED - 1, "sorted"),
            (SORTED, "sorted"),
            (SORTED + 1, "tree"),
        ];
        for (n, representation) in cases {
            let ascending: Vec<Id> = (0..n).map(|i| i * 7 + 3).collect();
            let descending: Vec<Id> = ascending.iter().rev().copied().collect();
            for order in [ascending, descending, scrambled(n)] {
                let mut set = checked(&order);
                assert_eq!(set.representation(), representation, "{n} values");
                for &value in &order {
                    assert!(!set.insert(value));
                }
                assert_eq!(set.len(), n);
                assert_eq!(set.representation(), representation, "{n} values");
                let copy = set.clone();
                assert_eq!(copy, set);
                assert_eq!(
                    copy.iter().collect::<Vec<_>>(),
                    set.iter().collect::<Vec<_>>()
                );
            }
        }
    }

    #[test]
    fn sets_with_the_same_values_are_equal_however_they_were_built() {
        let values = scrambled(SORTED + 3);
        let mut reversed = values.clone();
        reversed.reverse();
        assert_eq!(checked(&values), checked(&reversed));
        let mut fewer = checked(&values[1..]);
        assert_ne!(fewer, checked(&values));
        fewer.insert(values[0]);
        assert_eq!(fewer, checked(&values));
        assert_ne!(checked(&[1, 2]), checked(&[1, 3]));
    }

    #[test]
    fn the_largest_ids_are_kept_exactly() {
        let largest = u32::MAX as Id;
        let set = checked(&[largest, 0, largest - 1]);
        assert_eq!(set.iter().collect::<Vec<_>>(), [0, largest - 1, largest]);
    }

    #[test]
    #[should_panic(expected = "value-flow graph outgrew 32-bit ids")]
    fn an_id_past_32_bits_fails() {
        ValueSet::default().insert(u32::MAX as Id + 1);
    }

    /// Start each probe at the same length so every gap exercises insertion,
    /// including promotion at SORTED. The larger sets occur after solve.
    #[test]
    #[allow(
        clippy::disallowed_methods,
        reason = "test probes use ranges, arrays and a sorted slice and compare with a BTreeSet"
    )]
    fn every_hit_and_gap_matches_a_btreeset_at_search_boundaries() {
        use super::super::graph::{REASONS, VALUE_LIMIT};
        let largest = u32::MAX as Id;
        let sizes = (WINDOW - 1..=WINDOW + 1)
            .chain(2 * WINDOW - 1..=2 * WINDOW + 1)
            .chain(VALUE_LIMIT - 1..=VALUE_LIMIT + REASONS + 1)
            .chain(SORTED - 1..=SORTED + 1);
        for n in sizes {
            let mut order = scrambled(n);
            let scrambled = checked(&order);
            order.sort_unstable();
            let ordered = checked(&order);
            let held: BTreeSet<_> = order.iter().copied().collect();
            for set in [ordered, scrambled] {
                assert!(!set.contains(largest + 1));
                for value in order
                    .iter()
                    .flat_map(|&id| [id - 1, id])
                    .chain([0, largest])
                {
                    let mut actual = set.clone();
                    let mut expected = held.clone();
                    assert_eq!(actual.contains(value), expected.contains(&value));
                    assert_eq!(actual.insert(value), expected.insert(value));
                    assert!(actual.contains(value));
                    if value == 0 {
                        // Truncating the out-of-range ID would find this zero.
                        assert!(!actual.contains(largest + 1));
                    }
                    assert!(!actual.insert(value));
                    assert!(
                        actual.iter().eq(expected.iter().copied()),
                        "len {n}, id {value}"
                    );
                }
            }
        }
    }

    /// Random inserts, most of them duplicates, against a `BTreeSet`, with
    /// every answer checked after each insert (`checked`) while sets grow
    /// through each representation, the sorted vector's whole range
    /// included (T30-3: `SORTED` is 512).
    #[test]
    fn random_inserts_match_a_btreeset() {
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut below = |n: usize| {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            (state.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33) as usize % n
        };
        for (values, range) in [
            (8, 6),
            (60, 40),
            (2 * SORTED, SORTED + 8),
            (6 * SORTED, 2 * SORTED),
            (4 * SORTED, 8 * SORTED),
        ] {
            let order: Vec<Id> = (0..values).map(|_| below(range) * 3 + 1).collect();
            checked(&order);
        }
    }

    /// While solving, a slot holds at most the value limit's values and a
    /// marker per reason (`Graph::admits`): such a set stays one sorted
    /// vector, which a search of a full slot reads instead of a B-tree.
    #[test]
    fn a_full_slot_stays_a_sorted_vector() {
        use super::super::graph::{REASONS, VALUE_LIMIT};
        let most = VALUE_LIMIT + REASONS;
        assert!(most <= SORTED);
        let set = checked(&scrambled(most));
        assert_eq!(set.representation(), "sorted");
    }

    /// Descending inserts are the sorted vector's worst case: each lands at
    /// the front. Steps per value stay bounded as the set grows, through
    /// every representation: a sorted vector grown without bound, or a
    /// B-tree rebuilt per insert, would multiply them.
    #[test]
    fn inserts_take_a_bounded_number_of_steps_per_value() {
        let sizes = [4 * SORTED, 8 * SORTED, 16 * SORTED];
        let counts: Vec<usize> = sizes
            .iter()
            .map(|&n| {
                let before = steps();
                let mut set = ValueSet::default();
                for value in (0..n).rev() {
                    set.insert(value);
                }
                assert_eq!(set.len(), n);
                steps() - before
            })
            .collect();
        eprintln!("value set steps: sizes {sizes:?}, counts {counts:?}");
        assert!(counts[0] > 0, "the inserts took no steps: {counts:?}");
        for step in 1..sizes.len() {
            assert!(
                counts[step] * 4 <= counts[step - 1] * 9,
                "steps grew faster than linearly: sizes {sizes:?}, counts {counts:?}"
            );
        }
    }

    /// Once a set is a B-tree, an insert adds to that tree: the set never
    /// builds a new one.
    #[test]
    fn a_large_set_keeps_its_tree() {
        let mut set = ValueSet::default();
        for value in (0..=SORTED).rev() {
            set.insert(value * 2);
        }
        let tree = set.tree_address().expect("a tree past SORTED values");
        let before = steps();
        for value in 0..4 * SORTED {
            set.insert(value * 2 + 1);
            assert_eq!(set.tree_address(), Some(tree), "rebuilt at {value}");
        }
        assert_eq!(steps() - before, 4 * SORTED);
        assert_eq!(set.len(), 5 * SORTED + 1);
    }
}
