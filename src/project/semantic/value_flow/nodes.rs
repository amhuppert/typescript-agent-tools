//! The value-flow graph's nodes (V7d): one compact record per node that owns
//! no heap block, and the data few nodes carry (presentation metadata, an
//! unknown's reason and message) in side tables the record indexes, one per
//! kind of record, each record the size its kind needs (V7i). Every
//! text is interned once per request (`Texts`). `Graph` reaches nodes only
//! through `Nodes`, and its callers only through `Graph`'s accessors, so no
//! caller sees this layout.
//!
//! `Nodes` is also the request's one owner of interned text and of places
//! (V7e): the graph's location-keyed tables key on a `Place` and hold
//! messages as `Text` handles, both opaque outside this module.
use super::graph::{Id, Reason, Report};
use crate::references::Location;
use crate::source::SourcePosition;
use crate::value_flow::{Owner, Site, Unknown};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::num::NonZeroU32;
use std::sync::Arc;

/// One interned text: its index in `Texts`, plus one, so that an absent
/// text (`Option<Text>`) takes no more room than a present one. Two handles
/// are equal exactly when their texts are.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct Text(NonZeroU32);

/// Request-local interned text: the one owner of turning a text into a
/// handle and back. Each distinct text is stored once, in one block that
/// the table and the index share. Texts are equal only when every byte is
/// (no case or Unicode folding), so distinct names never merge. The table
/// dies with the request; identities are node ids, never texts.
///
/// It holds at most `u32::MAX` texts (owner ruling 1, 2026-11-26): one
/// more fails through `narrow`, as the graph's other 32-bit tables do, and
/// never answers from a truncated table.
#[derive(Default)]
struct Texts {
    texts: Vec<Arc<str>>,
    ids: HashMap<Arc<str>, Text>,
    /// Test-only: handles count from here, as if this many texts were
    /// stored, so a test reaches the limit without storing them.
    #[cfg(test)]
    skipped: usize,
}
impl Texts {
    /// How many handles precede the stored texts: none, but in a test that
    /// starts near the limit.
    fn skipped(&self) -> usize {
        #[cfg(test)]
        return self.skipped;
        #[cfg(not(test))]
        0
    }
    /// The handle of `text`, if it is stored; stores nothing.
    fn find(&self, text: &str) -> Option<Text> {
        self.ids.get(text).copied()
    }
    /// The handle of `text`, interning it on first use. A table that
    /// outgrows 32-bit handles fails (a panic, reported as `Internal`).
    pub fn intern(&mut self, text: &str) -> Text {
        if let Some(&id) = self.ids.get(text) {
            return id;
        }
        let index = self.skipped() + self.texts.len();
        let id = Text(NonZeroU32::new(super::graph::narrow(index + 1)).expect("a nonzero handle"));
        let shared: Arc<str> = Arc::from(text);
        self.texts.push(Arc::clone(&shared));
        self.ids.insert(shared, id);
        id
    }
    /// The text of a handle.
    pub fn get(&self, text: Text) -> &str {
        &self.texts[text.0.get() as usize - 1 - self.skipped()]
    }
    /// How many distinct texts are stored.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.texts.len()
    }
}

/// What a node is beyond its report. Its discriminants are the two bits
/// `Bits` keeps.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[repr(u8)]
pub(super) enum Role {
    /// A runtime slot, a selection view, or an unknown.
    Slot,
    /// An escaped origin's inbound hub: external code writes through it.
    Inbound,
    /// An escaped origin's outbound hub: a terminal, like an unknown.
    Outbound,
    /// The unknown marker of one reason, which inbound hubs hold.
    Marker,
}

/// A `SourcePosition` with each coordinate in 32 bits. It is the position
/// the project's owner computed (`SourceText::position`, through
/// `semantic::location_parts`), kept exactly: nothing here converts between
/// bytes and lines. Each coordinate is stored less one: a program input
/// holds at most `u32::MAX` bytes (`check_length`, `program/capture.rs`),
/// so its one-based lines and UTF-16 columns run from 1 to `u32::MAX + 1`,
/// the exclusive end of a one-line file of that length. A coordinate
/// outside that range, which no input has, fails (a panic, reported as
/// `Internal`), never a wrapped position. The order of stored points is the
/// order of the positions.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct Point {
    line: u32,
    column: u32,
}
impl Point {
    pub fn of(position: SourcePosition) -> Self {
        let coordinate = |value: usize| {
            value
                .checked_sub(1)
                .and_then(|stored| u32::try_from(stored).ok())
                .expect("value-flow position is not a one-based 32-bit coordinate")
        };
        Self {
            line: coordinate(position.line),
            column: coordinate(position.column),
        }
    }
    pub fn public(self) -> SourcePosition {
        SourcePosition {
            line: self.line as usize + 1,
            column: self.column as usize + 1,
        }
    }
}

/// A location by interned file text. It orders as `Location` does: file
/// text, then start, then end (`Nodes::compare_places`). Two places are
/// equal exactly when their locations are, so a place is the key of the
/// graph's location-keyed tables (V7e); its fields stay private here.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct Place {
    file: Text,
    start: Point,
    end: Point,
}

/// One node. It owns no heap block: its file and kind are handles, and the
/// data most nodes lack is in a side table of `Nodes`.
///
/// Size: 28 bytes, pinned by `a_node_is_28_bytes`. A place (file handle
/// and two 32-bit line/column points, 20 B), a 16-bit kind handle, the
/// report and role (1 B each) and a 32-bit record index. The census of
/// V7c counted 8.39 M node slots at 88 B (`docs/value-flow-memory-evidence.md`).
/// Callers read and set its report and role through `Nodes`.
struct Node {
    place: Place,
    /// An index into `Nodes::kinds`.
    kind: u16,
    report: Reported,
    /// The role, and which side table holds the node's record.
    bits: Bits,
    /// The index of this node's record in the table `bits` names, when it
    /// has one. Its range is the node ids' (`rare_handle`).
    rare: u32,
}
/// A node's report, as a value apart from the node: the one view of a node
/// that leaves `Nodes` (`Nodes` indexed, in tests alone).
#[derive(Clone, Copy)]
#[repr(transparent)]
pub(super) struct Reported {
    pub report: Report,
}
/// Which side table holds a node's record (V7i). Its discriminants are the
/// two bits `Bits` keeps.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
#[repr(u8)]
enum Record {
    /// No record: no metadata, not an unknown.
    None,
    /// An unknown's reason and message alone (`Nodes::unknowns`).
    Unknown,
    /// Metadata without a key class, and not an unknown (`Nodes::metadata`).
    Metadata,
    /// Anything else: a key class, or metadata and an unknown together
    /// (`Nodes::full`).
    Full,
}
/// A node's role and which table holds its record, in one byte: the role
/// in the low two bits, the record's table in the high two.
#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
struct Bits(u8);
const RECORD_SHIFT: u32 = 6;
impl Bits {
    fn new(role: Role, record: Record) -> Self {
        Self(role as u8 | (record as u8) << RECORD_SHIFT)
    }
    fn role(self) -> Role {
        match self.0 & 3 {
            0 => Role::Slot,
            1 => Role::Inbound,
            2 => Role::Outbound,
            _ => Role::Marker,
        }
    }
    fn record(self) -> Record {
        match self.0 >> RECORD_SHIFT {
            0 => Record::None,
            1 => Record::Unknown,
            2 => Record::Metadata,
            _ => Record::Full,
        }
    }
}
/// The stored index of the rare record at `index`. A node has at most one
/// record, so record indexes run as far as node ids, to `u32::MAX`
/// (`narrow`); a record past that fails (a panic, reported as `Internal`),
/// as a node id past it does in an edge or a value set.
fn rare_handle(index: usize) -> u32 {
    super::graph::narrow(index)
}
/// The record index of a stored index.
fn rare_index(handle: u32) -> usize {
    handle as usize
}

/// An unknown's (or a marker's) reason and the message it was made with.
/// Its location is its node's; its path is empty until search. 8 B.
type Made = (Reason, Text);

/// A node's presentation metadata but a key class, every supplied field
/// kept, empty texts included. 40 B.
#[derive(Clone, Copy, Default)]
struct Metadata {
    role: Option<Text>,
    name: Option<Text>,
    key: Option<Text>,
    key_kind: Option<Text>,
    owner: Option<(Text, Place)>,
}
impl Metadata {
    fn is_empty(&self) -> bool {
        self.role.is_none()
            && self.name.is_none()
            && self.key.is_none()
            && self.key_kind.is_none()
            && self.owner.is_none()
    }
}
/// The record of a node with a key class, or with metadata and an unknown
/// together: everything a node can carry. 68 B.
#[derive(Default)]
struct Full {
    metadata: Metadata,
    key_class: Option<Place>,
    unknown: Option<Made>,
}

/// The graph's nodes, by id in creation order, and their side tables.
#[derive(Default)]
pub(super) struct Nodes {
    nodes: Vec<Node>,
    /// The records, by kind (`Record`). A node's record moves to `full`
    /// when it outgrows its kind; the record it leaves stays unused.
    unknowns: Vec<Made>,
    metadata: Vec<Metadata>,
    full: Vec<Full>,
    /// Every node text: kinds, files, metadata and unknown messages.
    texts: Texts,
    /// The kinds nodes have, a closed set of code literals, by 16-bit
    /// index: each is a handle into `texts`, so a kind's text is stored
    /// once with every other text.
    kinds: Vec<Text>,
    kind_ids: crate::hash::FastMap<Text, u16>,
    /// Test-only: kind indexes count from here (`Texts::skipped`).
    #[cfg(test)]
    kinds_skipped: usize,
}
/// Tests alone index nodes, and only for a node's report: one existing test
/// prints it by field (`graph.nodes[node].report`, `solve.rs`). The view is
/// the report alone, not the node, so it does not depend on the layout.
#[cfg(test)]
impl std::ops::Index<Id> for Nodes {
    type Output = Reported;
    fn index(&self, node: Id) -> &Reported {
        &self.nodes[node].report
    }
}
impl Nodes {
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    /// The node array's capacity in bytes, for test-visible storage
    /// accounting.
    #[cfg(test)]
    pub fn capacity_bytes(&self) -> usize {
        self.nodes.capacity() * std::mem::size_of::<Node>()
    }
    /// The bytes the nodes' records take, record by record.
    #[cfg(test)]
    fn record_bytes(&self) -> usize {
        self.unknowns.len() * std::mem::size_of::<Made>()
            + self.metadata.len() * std::mem::size_of::<Metadata>()
            + self.full.len() * std::mem::size_of::<Full>()
    }
    /// How many distinct texts the nodes hold, kinds included.
    #[cfg(test)]
    pub fn text_count(&self) -> usize {
        self.texts.len()
    }
    pub fn report(&self, node: Id) -> Report {
        self.nodes[node].report.report
    }
    pub fn set_report(&mut self, node: Id, report: Report) {
        self.nodes[node].report = Reported { report };
    }
    pub fn role(&self, node: Id) -> Role {
        self.nodes[node].bits.role()
    }
    pub fn set_role(&mut self, node: Id, role: Role) {
        let bits = self.nodes[node].bits;
        self.nodes[node].bits = Bits::new(role, bits.record());
    }
    /// A new node presenting `site`, with role `Slot`. Its id is the count
    /// of nodes before it.
    pub fn push(&mut self, site: Site, report: Report) -> Id {
        let id = self.nodes.len();
        let Site {
            kind,
            role,
            name,
            key,
            key_kind,
            key_class,
            owner,
            location,
        } = site;
        let mut text = |value: Option<String>| value.map(|value| self.texts.intern(&value));
        let metadata = Metadata {
            role: text(role),
            name: text(name),
            key: text(key),
            key_kind: text(key_kind),
            owner: owner.map(|owner| {
                (
                    self.texts.intern(&owner.kind),
                    self.place_of(&owner.location),
                )
            }),
        };
        let key_class = key_class.map(|location| self.place_of(&location));
        let (record, index) = if key_class.is_some() {
            self.full.push(Full {
                metadata,
                key_class,
                unknown: None,
            });
            (Record::Full, self.full.len() - 1)
        } else if !metadata.is_empty() {
            self.metadata.push(metadata);
            (Record::Metadata, self.metadata.len() - 1)
        } else {
            (Record::None, 0)
        };
        let node = Node {
            place: self.place_of(&location),
            kind: self.kind_of(&kind),
            report: Reported { report },
            bits: Bits::new(Role::Slot, record),
            rare: rare_handle(index),
        };
        self.nodes.push(node);
        id
    }
    /// A new storage slot of `owner`, with role `Slot`: the node `push`
    /// makes from `Graph::owned_site(owner, kind, key)` with `role` set,
    /// built from the owner's place and kind handle instead of their texts
    /// (T30-2). Its texts are interned in `push`'s order, so the text table
    /// is the one `push` would leave.
    #[allow(clippy::too_many_arguments, reason = "the parts of an owned site")]
    pub fn push_owned(
        &mut self,
        owner: Id,
        kind: &str,
        role: Option<&str>,
        key: Option<&str>,
        key_kind: Option<&str>,
        key_class: Option<&Location>,
        report: Report,
    ) -> Id {
        let id = self.nodes.len();
        let place = self.nodes[owner].place;
        let owner_kind = self.kind_text(owner);
        let mut text = |value: Option<&str>| value.map(|value| self.texts.intern(value));
        let metadata = Metadata {
            role: text(role),
            name: None,
            key: text(key),
            key_kind: text(key_kind),
            owner: Some((owner_kind, place)),
        };
        let key_class = key_class.map(|location| self.place_of(location));
        let (record, index) = if key_class.is_some() {
            self.full.push(Full {
                metadata,
                key_class,
                unknown: None,
            });
            (Record::Full, self.full.len() - 1)
        } else {
            self.metadata.push(metadata);
            (Record::Metadata, self.metadata.len() - 1)
        };
        let node = Node {
            place,
            kind: self.kind_of(kind),
            report: Reported { report },
            bits: Bits::new(Role::Slot, record),
            rare: rare_handle(index),
        };
        self.nodes.push(node);
        id
    }
    /// The handle of a node's kind text.
    fn kind_text(&self, node: Id) -> Text {
        self.kinds[usize::from(self.nodes[node].kind) - self.kinds_skipped()]
    }
    fn kind_of(&mut self, kind: &str) -> u16 {
        let text = self.texts.intern(kind);
        if let Some(&id) = self.kind_ids.get(&text) {
            return id;
        }
        let id = u16::try_from(self.kinds_skipped() + self.kinds.len())
            .expect("value-flow node kinds outgrew 16-bit handles");
        self.kinds.push(text);
        self.kind_ids.insert(text, id);
        id
    }
    /// How many kind indexes precede the stored kinds (`Texts::skipped`).
    fn kinds_skipped(&self) -> usize {
        #[cfg(test)]
        return self.kinds_skipped;
        #[cfg(not(test))]
        0
    }
    fn place_of(&mut self, location: &Location) -> Place {
        Place {
            file: self.texts.intern(&location.file),
            start: Point::of(location.start),
            end: Point::of(location.end),
        }
    }
    /// The location a place names.
    pub fn location_of(&self, place: &Place) -> Location {
        Location {
            file: self.texts.get(place.file).to_owned(),
            start: place.start.public(),
            end: place.end.public(),
        }
    }
    /// `Location` order: file text, then start, then end.
    fn compare_places(&self, a: &Place, b: &Place) -> Ordering {
        let file = if a.file == b.file {
            Ordering::Equal
        } else {
            self.texts.get(a.file).cmp(self.texts.get(b.file))
        };
        file.then_with(|| (a.start, a.end).cmp(&(b.start, b.end)))
    }
    /// The kind of a node's record and its index in that kind's table.
    fn record(&self, node: Id) -> (Record, usize) {
        let node = &self.nodes[node];
        (node.bits.record(), rare_index(node.rare))
    }
    /// Give `node` the record `full`, at the end of its table.
    fn set_full(&mut self, node: Id, full: Full) {
        self.full.push(full);
        let bits = self.nodes[node].bits;
        self.nodes[node].bits = Bits::new(bits.role(), Record::Full);
        self.nodes[node].rare = rare_handle(self.full.len() - 1);
    }
    /// A node's metadata, if it has any record holding metadata.
    fn metadata(&self, node: Id) -> Option<&Metadata> {
        match self.record(node) {
            (Record::Metadata, index) => Some(&self.metadata[index]),
            (Record::Full, index) => Some(&self.full[index].metadata),
            (Record::None | Record::Unknown, _) => None,
        }
    }
    fn key_class(&self, node: Id) -> Option<&Place> {
        match self.record(node) {
            (Record::Full, index) => self.full[index].key_class.as_ref(),
            (Record::None | Record::Unknown | Record::Metadata, _) => None,
        }
    }
    fn made(&self, node: Id) -> Option<Made> {
        match self.record(node) {
            (Record::Unknown, index) => Some(self.unknowns[index]),
            (Record::Full, index) => self.full[index].unknown,
            (Record::None | Record::Metadata, _) => None,
        }
    }
    fn text(&self, text: Option<Text>) -> Option<&str> {
        text.map(|text| self.texts.get(text))
    }
    pub fn kind(&self, node: Id) -> &str {
        self.texts.get(self.kind_text(node))
    }
    pub fn set_kind(&mut self, node: Id, kind: &str) {
        self.nodes[node].kind = self.kind_of(kind);
    }
    /// Set the public `role` of a node's site.
    pub fn set_site_role(&mut self, node: Id, role: &str) {
        let role = Some(self.texts.intern(role));
        match self.record(node) {
            (Record::None, _) => {
                self.metadata.push(Metadata {
                    role,
                    ..Metadata::default()
                });
                let bits = self.nodes[node].bits;
                self.nodes[node].bits = Bits::new(bits.role(), Record::Metadata);
                self.nodes[node].rare = rare_handle(self.metadata.len() - 1);
            }
            (Record::Metadata, index) => self.metadata[index].role = role,
            (Record::Full, index) => self.full[index].metadata.role = role,
            (Record::Unknown, index) => {
                let unknown = Some(self.unknowns[index]);
                let metadata = Metadata {
                    role,
                    ..Metadata::default()
                };
                self.set_full(
                    node,
                    Full {
                        metadata,
                        key_class: None,
                        unknown,
                    },
                );
            }
        }
    }
    pub fn location(&self, node: Id) -> Location {
        self.location_of(&self.nodes[node].place)
    }
    /// A node's location as borrowed parts, for a step at the node.
    pub fn place(&self, node: Id) -> (&str, SourcePosition, SourcePosition) {
        let place = &self.nodes[node].place;
        (
            self.texts.get(place.file),
            place.start.public(),
            place.end.public(),
        )
    }
    /// A node's location as a place, for a table keyed by location.
    pub fn node_place(&self, node: Id) -> Place {
        self.nodes[node].place
    }
    /// The place of `location`, when its file is stored; stores nothing.
    /// No node, step or table entry can be at a file that is not stored.
    pub fn find_place(&self, location: &Location) -> Option<Place> {
        self.find_place_of(&location.file, location.start, location.end)
    }
    /// `find_place` for a location's borrowed parts.
    pub fn find_place_of(
        &self,
        file: &str,
        start: SourcePosition,
        end: SourcePosition,
    ) -> Option<Place> {
        Some(Place {
            file: self.texts.find(file)?,
            start: Point::of(start),
            end: Point::of(end),
        })
    }
    /// The place of a location's parts, its file stored on first use: a
    /// step's place (V7i), so steps keep no file table of their own.
    pub fn intern_place(
        &mut self,
        file: &str,
        start: SourcePosition,
        end: SourcePosition,
    ) -> Place {
        Place {
            file: self.texts.intern(file),
            start: Point::of(start),
            end: Point::of(end),
        }
    }
    /// The place of `location`, its file stored on first use: a record's
    /// place, interned once per record (`Graph::place_at`).
    pub fn intern_location(&mut self, location: &Location) -> Place {
        self.place_of(location)
    }
    /// The handle of `text` in the one text table, stored on first use.
    pub fn intern_text(&mut self, text: &str) -> Text {
        self.texts.intern(text)
    }
    /// The text of a handle.
    pub fn text_of(&self, text: Text) -> &str {
        self.texts.get(text)
    }
    /// `Location` order of two nodes' locations.
    pub fn compare_locations(&self, a: Id, b: Id) -> Ordering {
        self.compare_places(&self.nodes[a].place, &self.nodes[b].place)
    }
    /// The public Site tuple order (location, kind, name, key, key kind,
    /// key class, role), then node id, without making either record.
    pub fn compare_sites(&self, a: Id, b: Id) -> Ordering {
        let empty = Metadata::default();
        let left = self.metadata(a).unwrap_or(&empty);
        let right = self.metadata(b).unwrap_or(&empty);
        let key_class = match (self.key_class(a), self.key_class(b)) {
            (Some(a), Some(b)) => self.compare_places(a, b),
            (a, b) => a.is_some().cmp(&b.is_some()),
        };
        self.compare_locations(a, b)
            .then_with(|| self.kind(a).cmp(self.kind(b)))
            .then_with(|| self.text(left.name).cmp(&self.text(right.name)))
            .then_with(|| self.text(left.key).cmp(&self.text(right.key)))
            .then_with(|| self.text(left.key_kind).cmp(&self.text(right.key_kind)))
            .then(key_class)
            .then_with(|| self.text(left.role).cmp(&self.text(right.role)))
            .then(a.cmp(&b))
    }
    /// The public site of a node, as it was supplied.
    pub fn site(&self, node: Id) -> Site {
        let empty = Metadata::default();
        let metadata = self.metadata(node).unwrap_or(&empty);
        let text = |text: Option<Text>| self.text(text).map(str::to_owned);
        Site {
            kind: self.kind(node).into(),
            role: text(metadata.role),
            name: text(metadata.name),
            key: text(metadata.key),
            key_kind: text(metadata.key_kind),
            key_class: self.key_class(node).map(|place| self.location_of(place)),
            owner: metadata.owner.as_ref().map(|(kind, place)| Owner {
                kind: self.texts.get(*kind).into(),
                location: self.location_of(place),
            }),
            location: self.location(node),
        }
    }
    /// Make `node` an unknown of `reason`, made with `message`.
    pub fn set_unknown(&mut self, node: Id, reason: Reason, message: &str) {
        let made = (reason, self.texts.intern(message));
        match self.record(node) {
            (Record::None, _) => {
                self.unknowns.push(made);
                let bits = self.nodes[node].bits;
                self.nodes[node].bits = Bits::new(bits.role(), Record::Unknown);
                self.nodes[node].rare = rare_handle(self.unknowns.len() - 1);
            }
            (Record::Unknown, index) => self.unknowns[index] = made,
            (Record::Full, index) => self.full[index].unknown = Some(made),
            (Record::Metadata, index) => {
                let metadata = self.metadata[index];
                self.set_full(
                    node,
                    Full {
                        metadata,
                        key_class: None,
                        unknown: Some(made),
                    },
                );
            }
        }
    }
    /// The reason of an unknown or a marker; `None` for any other node.
    pub fn reason(&self, node: Id) -> Option<Reason> {
        self.made(node).map(|(reason, _)| reason)
    }
    /// The message an unknown was made with.
    pub fn unknown_message(&self, node: Id) -> Option<&str> {
        let (_, message) = self.made(node)?;
        Some(self.texts.get(message))
    }
    /// The public record of an unknown as it was made: its reason, its
    /// node's location, its original message and an empty path.
    pub fn unknown(&self, node: Id) -> Option<Unknown> {
        let (reason, message) = self.made(node)?;
        Some(Unknown {
            reason: reason.as_str().into(),
            location: self.location(node),
            message: self.texts.get(message).into(),
            path: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourceText;

    fn located(file: &str, start: (usize, usize), end: (usize, usize)) -> Location {
        Location {
            file: file.into(),
            start: SourcePosition {
                line: start.0,
                column: start.1,
            },
            end: SourcePosition {
                line: end.0,
                column: end.1,
            },
        }
    }

    fn bare(kind: &str, location: Location) -> Site {
        Site {
            kind: kind.into(),
            role: None,
            name: None,
            key: None,
            key_kind: None,
            key_class: None,
            owner: None,
            location,
        }
    }

    /// Reason: the census of V7c counted 8.39 M node slots at 88 bytes
    /// each (738 MB). A node is a place (a 32-bit file handle and two
    /// 32-bit line/column points), a 16-bit kind handle, the report and
    /// role bytes and a 32-bit rare-data index; growing it costs about
    /// 8 MB per byte on the `module-const` corpus request.
    #[test]
    fn a_node_is_28_bytes() {
        assert_eq!(std::mem::size_of::<Node>(), 28);
        assert_eq!(std::mem::size_of::<Option<Text>>(), 4);
    }

    #[test]
    fn texts_store_each_exact_text_once() {
        let mut texts = Texts::default();
        let a = texts.intern("a");
        let upper = texts.intern("A");
        let empty = texts.intern("");
        // U+00E9 and e + U+0301 are canonically equivalent, not equal.
        let composed = texts.intern("\u{e9}");
        let decomposed = texts.intern("e\u{301}");
        assert_eq!(texts.intern("a"), a);
        assert_eq!(texts.intern(""), empty);
        assert_eq!(texts.len(), 5);
        for (handle, text) in [
            (a, "a"),
            (upper, "A"),
            (empty, ""),
            (composed, "\u{e9}"),
            (decomposed, "e\u{301}"),
        ] {
            assert_eq!(texts.get(handle), text);
        }
        assert_ne!(a, upper);
        assert_ne!(composed, decomposed);
    }

    /// A node keeps the position the project's owner (`SourceText`)
    /// computed, at every boundary the line rule distinguishes: CR, LF,
    /// CRLF, U+2028 and U+2029 breaks, a leading byte order mark (not
    /// text, so the first line counts from after it), a character of two
    /// UTF-16 units, and a file's last position with and without a final
    /// break.
    #[test]
    fn a_node_keeps_the_owners_position_at_each_boundary() {
        for contents in [
            "a\rb",
            "a\nb",
            "a\r\nb",
            "a\u{2028}b",
            "a\u{2029}b",
            "\u{feff}a\nb",
            "\u{1f600}a\r\nb\n",
            "a\r\n",
            "",
        ] {
            let text = crate::source::decode(contents.as_bytes()).unwrap();
            let source = SourceText::new(text.into());
            let mut boundaries: Vec<usize> = (0..=text.len())
                .filter(|&byte| text.is_char_boundary(byte))
                .collect();
            boundaries.push(text.len());
            let mut nodes = Nodes::default();
            for &start in &boundaries {
                let end = text.len();
                let location = Location {
                    file: "f.ts".into(),
                    start: source.position(start),
                    end: source.position(end),
                };
                let node = nodes.push(bare("expression", location.clone()), Report::Internal);
                assert_eq!(nodes.location(node), location, "{contents:?} at {start}");
                let (file, start, end) = nodes.place(node);
                assert_eq!((file, start, end), ("f.ts", location.start, location.end));
            }
            // The BOM is not text: the first character after it is at line
            // 1, column 1. Counted as text it would be at column 2.
            if let Some(first) = contents
                .strip_prefix('\u{feff}')
                .and_then(|rest| rest.chars().next())
            {
                let at = source.position(text.find(first).unwrap());
                let location = Location {
                    file: "f.ts".into(),
                    start: at,
                    end: at,
                };
                let node = nodes.push(bare("expression", location), Report::Internal);
                assert_eq!(
                    nodes.location(node).start,
                    SourcePosition { line: 1, column: 1 },
                    "{contents:?}"
                );
            }
        }
    }

    /// A program input holds at most `u32::MAX` bytes (`check_length` in
    /// `program/capture.rs`), so its one-based lines and UTF-16 columns run
    /// from 1 to `u32::MAX + 1`: the exclusive end of a one-line file of
    /// `u32::MAX` bytes is column `u32::MAX + 1`. Each is kept, from the
    /// first to the last, as line and as column.
    #[test]
    fn every_coordinate_of_a_largest_file_is_kept() {
        let last = u32::MAX as usize + 1;
        let mut nodes = Nodes::default();
        for coordinate in [1, 2, last - 2, last - 1, last] {
            for (start, end) in [
                ((coordinate, 1), (coordinate, 1)),
                ((1, coordinate), (1, coordinate)),
                ((1, 1), (coordinate, coordinate)),
            ] {
                let location = located("f.ts", start, end);
                let node = nodes.push(bare("expression", location.clone()), Report::Internal);
                assert_eq!(nodes.location(node), location, "{start:?} {end:?}");
            }
        }
    }

    /// Past the last coordinate a file can have, and at zero, which no
    /// one-based position is, a coordinate fails rather than wraps.
    #[test]
    fn a_coordinate_no_file_has_fails() {
        let over = u32::MAX as usize + 2;
        for (start, end) in [
            ((over, 1), (over, 1)),
            ((1, over), (1, over)),
            ((1, 1), (1, over)),
            ((0, 1), (1, 1)),
            ((1, 0), (1, 1)),
        ] {
            let pushed = std::panic::catch_unwind(|| {
                Nodes::default().push(
                    bare("expression", located("f.ts", start, end)),
                    Report::Internal,
                )
            });
            let payload = pushed.expect_err("a coordinate no file has");
            let message = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied());
            assert_eq!(
                message,
                Some("value-flow position is not a one-based 32-bit coordinate"),
                "{start:?} {end:?}"
            );
        }
    }

    /// A node has at most one record, and node ids run to `u32::MAX`
    /// (`narrow`), so records do too: the record of the last node id has
    /// a handle, distinct from a node without a record. A record past that
    /// fails, as a node id past it does.
    #[test]
    fn the_last_node_ids_record_has_a_handle() {
        for index in [0, 1, u32::MAX as usize - 1, u32::MAX as usize] {
            assert_eq!(rare_index(rare_handle(index)), index);
        }
    }

    /// Every role with each kind of record packs into one byte and back,
    /// and setting a role keeps the record's kind (V7i: the kind replaced
    /// the record flag).
    #[test]
    fn role_and_record_kind_share_a_byte() {
        let roles = [Role::Slot, Role::Inbound, Role::Outbound, Role::Marker];
        let records = [
            Record::None,
            Record::Unknown,
            Record::Metadata,
            Record::Full,
        ];
        for role in roles {
            for record in records {
                let bits = Bits::new(role, record);
                assert_eq!((bits.role(), bits.record()), (role, record));
            }
        }
        let mut nodes = Nodes::default();
        let mut site = bare("expression", located("f.ts", (1, 1), (1, 1)));
        site.name = Some("n".into());
        let named = nodes.push(site, Report::Destination);
        let plain = nodes.push(
            bare("expression", located("f.ts", (1, 1), (1, 1))),
            Report::Internal,
        );
        for role in roles {
            for node in [named, plain] {
                nodes.set_role(node, role);
                assert_eq!(nodes.role(node), role);
            }
            assert_eq!(nodes.site(named).name.as_deref(), Some("n"));
            assert_eq!(nodes.site(plain).name, None);
            assert_eq!(nodes.report(named), Report::Destination);
        }
    }

    #[test]
    #[should_panic(expected = "value-flow graph outgrew 32-bit ids")]
    fn a_rare_record_past_the_last_node_id_fails() {
        rare_handle(u32::MAX as usize + 1);
    }

    /// The text table's limit (owner ruling 1): handles run to `u32::MAX`,
    /// so `u32::MAX` texts are kept, and one more fails the request through
    /// `narrow`, the failure of the graph's other 32-bit tables, rather than
    /// wrapping onto an earlier text. The counter starts near the limit.
    #[test]
    fn the_text_table_keeps_its_last_handle_and_fails_past_it() {
        let mut nodes = Nodes::default();
        nodes.texts.skipped = u32::MAX as usize - 3;
        // The kind, the file and the name take the last three handles.
        let mut site = bare("expression", located("f.ts", (1, 1), (1, 1)));
        site.name = Some("last".into());
        let node = nodes.push(site.clone(), Report::Internal);
        assert_eq!(nodes.site(node), site);
        let mut handles =
            ["last", "f.ts", "expression"].map(|text| nodes.texts.intern(text).0.get());
        handles.sort_unstable();
        assert_eq!(handles, [u32::MAX - 2, u32::MAX - 1, u32::MAX]);
        // Texts stored already take no handle.
        let again = nodes.push(site.clone(), Report::Internal);
        assert_eq!(nodes.site(again), site);
        let mut past = site;
        past.name = Some("one more".into());
        let pushed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            nodes.push(past, Report::Internal)
        }));
        let payload = pushed.expect_err("a text past the last handle");
        let message = payload.downcast_ref::<String>().map(String::as_str);
        assert!(
            message.is_some_and(|m| m.starts_with("value-flow graph outgrew 32-bit ids")),
            "{message:?}"
        );
    }

    /// The kind index's limit (owner ruling 1): 65,536 kinds are kept, and
    /// one more fails the request rather than wrapping onto kind 0. The
    /// counter starts near the limit.
    #[test]
    fn the_kind_index_keeps_its_last_kind_and_fails_past_it() {
        let mut nodes = Nodes {
            kinds_skipped: usize::from(u16::MAX) - 1,
            ..Default::default()
        };
        let location = located("f.ts", (1, 1), (1, 1));
        let a = nodes.push(bare("next to last", location.clone()), Report::Internal);
        let b = nodes.push(bare("last", location), Report::Internal);
        assert_eq!((nodes.kind(a), nodes.kind(b)), ("next to last", "last"));
        assert_eq!(nodes.nodes[b].kind, u16::MAX);
        nodes.set_kind(a, "last");
        assert_eq!(nodes.kind(a), "last");
        let pushed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            nodes.set_kind(a, "one more")
        }));
        let payload = pushed.expect_err("a kind past the last index");
        let message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied());
        assert!(
            message.is_some_and(|m| m.starts_with("value-flow node kinds outgrew 16-bit handles")),
            "{message:?}"
        );
        assert_eq!(nodes.kind(a), "last");
    }

    /// A text that is a kind, a name, a role and a file is stored once.
    #[test]
    fn a_text_in_several_fields_is_stored_once() {
        let mut nodes = Nodes::default();
        let mut site = bare("variable", located("variable", (1, 1), (1, 2)));
        site.name = Some("variable".into());
        site.role = Some("variable".into());
        let node = nodes.push(site.clone(), Report::Internal);
        nodes.set_kind(node, "variable");
        assert_eq!(nodes.site(node), site);
        assert_eq!(nodes.text_count(), 1);
    }

    /// Every combination of present, empty and absent metadata comes back
    /// as supplied; only a node with metadata or an unknown has a record.
    #[test]
    fn a_site_comes_back_as_supplied() {
        let class = located("c.ts", (3, 4), (5, 6));
        let owner = Owner {
            kind: "object_literal".into(),
            location: located("o.ts", (7, 8), (9, 10)),
        };
        let mut nodes = Nodes::default();
        let mut sites = Vec::new();
        for bits in 0..64_u32 {
            let text = |bit: u32, value: &str| (bits & 1 << bit != 0).then(|| value.to_owned());
            let site = Site {
                kind: if bits % 3 == 0 { "field" } else { "expression" }.into(),
                role: text(0, ""),
                name: text(1, "name"),
                key: text(2, "key"),
                key_kind: text(3, "private"),
                key_class: (bits & 1 << 4 != 0).then(|| class.clone()),
                owner: (bits & 1 << 5 != 0).then(|| owner.clone()),
                location: located("f.ts", (1, bits as usize + 1), (2, 1)),
            };
            let node = nodes.push(site.clone(), Report::Origin);
            assert_eq!(node, sites.len());
            sites.push(site);
        }
        for (node, site) in sites.iter().enumerate() {
            assert_eq!(&nodes.site(node), site);
            assert_eq!(nodes.kind(node), site.kind);
            assert_eq!(nodes.report(node), Report::Origin);
            assert_eq!(nodes.role(node), Role::Slot);
            assert_eq!(nodes.reason(node), None);
            assert_eq!(nodes.unknown(node), None);
        }
        // One record per node with metadata, all but the first: the 32
        // with a key class are full records, the other 31 metadata.
        assert_eq!(
            (nodes.unknowns.len(), nodes.metadata.len(), nodes.full.len()),
            (0, 31, 32)
        );
        assert_eq!(nodes.nodes[0].bits.record(), Record::None);
        // Two kinds, field and expression; files f, c, o; texts "", name,
        // key, private and the owner kind object_literal.
        assert_eq!(nodes.kinds.len(), 2);
        assert_eq!(nodes.texts.len(), 10);
    }

    #[test]
    fn kind_and_site_role_changes_keep_the_rest() {
        let mut nodes = Nodes::default();
        let location = located("f.ts", (1, 1), (1, 2));
        let node = nodes.push(bare("invoked", location.clone()), Report::Internal);
        nodes.set_kind(node, "constructed");
        assert_eq!(nodes.kind(node), "constructed");
        assert_eq!(nodes.record(node).0, Record::None);
        nodes.set_site_role(node, "inbound");
        nodes.set_site_role(node, "outbound");
        let mut expected = bare("constructed", location);
        expected.role = Some("outbound".into());
        assert_eq!(nodes.site(node), expected);
        assert_eq!(nodes.record(node).0, Record::Metadata);
        assert_eq!(nodes.metadata.len(), 1);
    }

    #[test]
    fn an_unknown_keeps_its_reason_message_and_metadata() {
        let mut nodes = Nodes::default();
        let location = located("f.ts", (2, 3), (2, 9));
        let mut site = bare("unknown", location.clone());
        site.role = Some("marker".into());
        let marker = nodes.push(site.clone(), Report::Internal);
        let plain = nodes.push(bare("unknown", location.clone()), Report::Internal);
        nodes.set_unknown(marker, Reason::TooManyValues, "marker message");
        nodes.set_unknown(plain, Reason::ExternalCode, "outside");
        assert_eq!(nodes.site(marker), site);
        assert_eq!(nodes.reason(marker), Some(Reason::TooManyValues));
        assert_eq!(nodes.reason(plain), Some(Reason::ExternalCode));
        assert_eq!(nodes.unknown_message(plain), Some("outside"));
        assert_eq!(
            nodes.unknown(plain),
            Some(Unknown {
                reason: "external_code".into(),
                location: location.clone(),
                message: "outside".into(),
                path: Vec::new(),
            })
        );
        assert_eq!(nodes.unknown(marker).unwrap().reason, "too_many_values");
        // The marker's metadata record moves to a full record, the one it
        // leaves unused; the plain unknown gets an unknown's record.
        assert_eq!(
            (nodes.unknowns.len(), nodes.metadata.len(), nodes.full.len()),
            (1, 1, 1)
        );
        assert_eq!(nodes.record(marker).0, Record::Full);
        assert_eq!(nodes.record(plain).0, Record::Unknown);
        // A second unknown with the same message stores no new text.
        let texts = nodes.texts.len();
        let again = nodes.push(bare("unknown", location), Report::Internal);
        nodes.set_unknown(again, Reason::ExternalCode, "outside");
        assert_eq!(nodes.texts.len(), texts);
    }

    /// Reason (V7i): the census of `module-const` after V4h-1 counted
    /// 3,263,683 records at 68 B in a table of 4,194,304 (285 MB): 1,221,657
    /// held only an unknown's reason and message (8 B of the 68), 2,042,023
    /// only metadata (1,244,941 with an owner), 3 both, and none a key
    /// class. A node's record takes what its node needs: 8 B for an
    /// unknown, 40 B for metadata, 68 B for a key class or for metadata and
    /// an unknown together. A record a node outgrows stays behind unused.
    #[test]
    fn a_record_takes_8_bytes_for_an_unknown_40_for_metadata_and_68_for_more() {
        let at = located("f.ts", (1, 1), (1, 2));
        let owner = Owner {
            kind: "object_literal".into(),
            location: located("o.ts", (3, 1), (3, 2)),
        };
        let mut nodes = Nodes::default();
        let mut bytes = Vec::new();
        let unknown = nodes.push(bare("unknown", at.clone()), Report::Internal);
        nodes.set_unknown(unknown, Reason::ExternalCode, "outside");
        bytes.push(nodes.record_bytes());
        let mut owned = bare("field", at.clone());
        owned.name = Some("n".into());
        owned.owner = Some(owner);
        nodes.push(owned, Report::Origin);
        bytes.push(nodes.record_bytes());
        let mut keyed = bare("field", at.clone());
        keyed.key_class = Some(at.clone());
        nodes.push(keyed, Report::Origin);
        bytes.push(nodes.record_bytes());
        let mut marked = bare("unknown", at.clone());
        marked.role = Some("marker".into());
        let marker = nodes.push(marked, Report::Internal);
        nodes.set_unknown(marker, Reason::TooManyValues, "full");
        bytes.push(nodes.record_bytes());
        let hub = nodes.push(bare("unknown", at), Report::Internal);
        nodes.set_unknown(hub, Reason::ExternalCode, "outside");
        nodes.set_site_role(hub, "inbound");
        bytes.push(nodes.record_bytes());
        assert_eq!(bytes, [8, 48, 116, 224, 300]);
    }

    /// Each kind of record, and each change from one kind to another,
    /// gives back what its node was given: its site, its unknown's reason
    /// and message, its role and report, and its place in site order.
    #[test]
    fn a_record_of_each_kind_round_trips_what_its_node_needs() {
        let at = |column| located("f.ts", (1, column), (1, column + 1));
        let owner = Owner {
            kind: "object_literal".into(),
            location: located("o.ts", (3, 1), (3, 2)),
        };
        type Expected = Vec<(Id, Site, Option<(Reason, &'static str)>)>;
        fn add(
            (nodes, expected): (&mut Nodes, &mut Expected),
            site: Site,
            unknown: Option<(Reason, &'static str)>,
            role: Option<&str>,
        ) {
            let node = nodes.push(site.clone(), Report::Internal);
            let mut site = site;
            if let Some((reason, message)) = unknown {
                nodes.set_unknown(node, reason, message);
            }
            if let Some(role) = role {
                nodes.set_site_role(node, role);
                site.role = Some(role.into());
            }
            expected.push((node, site, unknown));
        }
        let mut nodes = Nodes::default();
        // (node, site, reason and message)
        let mut expected = Expected::new();
        // No record.
        add(
            (&mut nodes, &mut expected),
            bare("expression", at(1)),
            None,
            None,
        );
        // An unknown alone, of each reason.
        for (column, reason) in [
            Reason::ExternalCode,
            Reason::UnsupportedSemanticForm,
            Reason::UnrepresentableIdentity,
            Reason::TooManyValues,
        ]
        .iter()
        .copied()
        .enumerate()
        {
            add(
                (&mut nodes, &mut expected),
                bare("unknown", at(column + 2)),
                Some((reason, "m")),
                None,
            );
        }
        // Metadata alone: each field, an empty text, an owner.
        let mut full = bare("field", at(10));
        full.role = Some(String::new());
        full.name = Some("name".into());
        full.key = Some("key".into());
        full.key_kind = Some("private".into());
        full.owner = Some(owner.clone());
        add((&mut nodes, &mut expected), full.clone(), None, None);
        let mut named = bare("field", at(11));
        named.name = Some("only".into());
        add((&mut nodes, &mut expected), named.clone(), None, None);
        // A key class, alone and with every other field and an unknown.
        let mut keyed = bare("field", at(12));
        keyed.key_class = Some(at(13));
        add((&mut nodes, &mut expected), keyed.clone(), None, None);
        let mut everything = full.clone();
        everything.location = at(14);
        everything.key_class = Some(at(15));
        add(
            (&mut nodes, &mut expected),
            everything,
            Some((Reason::ExternalCode, "all")),
            None,
        );
        // Metadata, then an unknown (a marker); an unknown, then a role
        // (an escaped hub); a role on a node with no record, set twice.
        let mut marker = bare("unknown", at(16));
        marker.role = Some("marker".into());
        add(
            (&mut nodes, &mut expected),
            marker,
            Some((Reason::TooManyValues, "cap")),
            None,
        );
        add(
            (&mut nodes, &mut expected),
            bare("unknown", at(17)),
            Some((Reason::ExternalCode, "out")),
            Some("inbound"),
        );
        add(
            (&mut nodes, &mut expected),
            bare("invoked", at(18)),
            None,
            Some("outbound"),
        );
        let twice = expected.last().unwrap().0;
        nodes.set_site_role(twice, "outbound");
        // An owner with an unknown, then a role over the metadata's role.
        let mut owned = named.clone();
        owned.location = at(19);
        owned.owner = Some(owner);
        add(
            (&mut nodes, &mut expected),
            owned,
            Some((Reason::UnsupportedSemanticForm, "own")),
            Some("outbound"),
        );
        // A new unknown over an old one keeps the new.
        add(
            (&mut nodes, &mut expected),
            bare("unknown", at(20)),
            Some((Reason::ExternalCode, "old")),
            None,
        );
        let renewed = expected.last().unwrap().0;
        nodes.set_unknown(renewed, Reason::TooManyValues, "new");
        expected.last_mut().unwrap().2 = Some((Reason::TooManyValues, "new"));
        for (node, site, unknown) in &expected {
            let node = *node;
            assert_eq!(&nodes.site(node), site, "node {node}");
            assert_eq!(
                nodes.reason(node),
                unknown.map(|(reason, _)| reason),
                "node {node}"
            );
            assert_eq!(
                nodes.unknown_message(node),
                unknown.map(|(_, message)| message)
            );
            assert_eq!(
                nodes.unknown(node),
                unknown.map(|(reason, message)| Unknown {
                    reason: reason.as_str().into(),
                    location: site.location.clone(),
                    message: message.into(),
                    path: Vec::new(),
                })
            );
            assert_eq!(nodes.report(node), Report::Internal);
            assert_eq!(nodes.role(node), Role::Slot);
        }
        // Each node's record is of the smallest kind that holds it.
        let kinds: Vec<_> = expected
            .iter()
            .map(|(node, ..)| nodes.record(*node).0)
            .collect();
        let wanted = [
            [Record::None].as_slice(),
            &[Record::Unknown; 4],
            &[Record::Metadata, Record::Metadata],
            &[Record::Full; 4],
            &[Record::Metadata, Record::Full, Record::Unknown],
        ]
        .concat();
        assert_eq!(kinds, wanted);
        for (a, left, _) in &expected {
            for (b, right, _) in &expected {
                let public = |site: &Site| {
                    (
                        site.location.clone(),
                        site.kind.clone(),
                        site.name.clone(),
                        site.key.clone(),
                        site.key_kind.clone(),
                        site.key_class.clone(),
                        site.role.clone(),
                    )
                };
                assert_eq!(
                    nodes.compare_sites(*a, *b),
                    public(left).cmp(&public(right)).then(a.cmp(b)),
                    "{a} {b}"
                );
            }
        }
    }

    /// Order is by text, never by handle: files and metadata interned in
    /// the opposite of their text order still order as public Sites do.
    #[test]
    fn orders_are_the_public_records_orders() {
        let mut nodes = Nodes::default();
        let mut sites = Vec::new();
        for file in ["b.ts", "a.ts"] {
            for (start, end) in [((2, 1), (2, 5)), ((1, 9), (3, 1)), ((1, 9), (2, 1))] {
                for kind in ["literal", "field"] {
                    for name in [Some("z"), None, Some("a")] {
                        for class in [
                            None,
                            Some(located("y.ts", (1, 1), (1, 1))),
                            Some(located("x.ts", (1, 1), (1, 1))),
                        ] {
                            let mut site = bare(kind, located(file, start, end));
                            site.name = name.map(str::to_owned);
                            site.key_class = class;
                            nodes.push(site.clone(), Report::Internal);
                            sites.push(site);
                        }
                    }
                }
            }
        }
        let tuple = |site: &Site| {
            (
                site.location.clone(),
                site.kind.clone(),
                site.name.clone(),
                site.key.clone(),
                site.key_kind.clone(),
                site.key_class.clone(),
                site.role.clone(),
            )
        };
        for a in 0..sites.len() {
            for b in 0..sites.len() {
                assert_eq!(
                    nodes.compare_locations(a, b),
                    sites[a].location.cmp(&sites[b].location),
                    "{a} {b}"
                );
                assert_eq!(
                    nodes.compare_sites(a, b),
                    (tuple(&sites[a]), a).cmp(&(tuple(&sites[b]), b)),
                    "{a} {b}"
                );
            }
        }
    }

    /// Reason: a place is the key of the graph's location-keyed tables
    /// (V7e): a 32-bit file handle and two 32-bit line/column points.
    #[test]
    fn a_place_is_20_bytes() {
        assert_eq!(std::mem::size_of::<Place>(), 20);
        assert_eq!(std::mem::size_of::<[Option<Text>; 4]>(), 16);
    }

    /// A place is found only at a stored file, and finding one stores
    /// nothing; places differing only in file, start or end differ, and a
    /// node's place is the place of its location.
    #[test]
    fn a_place_is_found_only_at_a_stored_file_and_differs_in_each_part() {
        let mut nodes = Nodes::default();
        let locations = [
            located("a.ts", (2, 3), (4, 5)),
            located("b.ts", (2, 3), (4, 5)),
            located("a.ts", (1, 3), (4, 5)),
            located("a.ts", (2, 4), (4, 5)),
            located("a.ts", (2, 3), (3, 5)),
            located("a.ts", (2, 3), (4, 6)),
            located("a.ts", (4, 5), (2, 3)),
        ];
        let ids: Vec<Id> = locations
            .iter()
            .map(|location| nodes.push(bare("expression", location.clone()), Report::Internal))
            .collect();
        let texts = nodes.texts.len();
        for (i, location) in locations.iter().enumerate() {
            let place = nodes.find_place(location).expect("a stored file");
            assert_eq!(place, nodes.node_place(ids[i]));
            assert_eq!(nodes.location_of(&place), *location);
            for (j, &other) in ids[..i].iter().enumerate() {
                assert_ne!(place, nodes.node_place(other), "{i} and {j}");
            }
        }
        assert_eq!(nodes.find_place(&located("c.ts", (2, 3), (4, 5))), None);
        assert_eq!(nodes.find_place(&located("A.ts", (2, 3), (4, 5))), None);
        assert_eq!(nodes.texts.len(), texts);
    }

    /// Message texts share the nodes' one table: a text stored as a kind
    /// or a message has one handle, and a handle gives its text back.
    #[test]
    fn a_message_text_shares_the_one_table() {
        let mut nodes = Nodes::default();
        let node = nodes.push(
            bare("unknown", located("f.ts", (1, 1), (1, 2))),
            Report::Internal,
        );
        nodes.set_unknown(node, Reason::ExternalCode, "outside");
        let texts = nodes.texts.len();
        let outside = nodes.intern_text("outside");
        assert_eq!(nodes.intern_text("unknown"), nodes.texts.intern("unknown"));
        assert_eq!(nodes.texts.len(), texts);
        assert_eq!(nodes.text_of(outside), "outside");
        let other = nodes.intern_text("other");
        assert_ne!(other, outside);
        assert_eq!(nodes.text_of(other), "other");
        assert_eq!(nodes.texts.len(), texts + 1);
    }
}
