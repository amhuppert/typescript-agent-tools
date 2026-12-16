//! Request-local identities and edges. No syntax, dispatch or rendering policy.
#[cfg(test)]
use super::edges::Edge;
use super::edges::Edges;
#[cfg(test)]
use super::nodes::Point;
use super::nodes::{Nodes, Place, Role, Text};
use super::value_set::ValueSet;
#[cfg(any(test, feature = "solution-digest"))]
pub(super) mod digest;
use crate::analysis::AnalysisError;
use crate::hash::{FastMap, FastSet};
use crate::references::Location;
use crate::resources::Control;
use crate::source::SourcePosition;
use crate::value_flow::{Owner, Site, Step, Unknown};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

pub(super) type Id = usize;

/// ECMA-262 public Property Keys and lexical Private Names never alias.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Key {
    Text(String),
    Symbol(&'static str),
    Private { class: Location, name: String },
}
impl Key {
    pub fn label(&self) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::Private { name, .. } => name.clone(),
            Self::Symbol(s) => format!("Symbol.{s}"),
        }
    }
    pub fn kind(&self) -> Option<String> {
        match self {
            Self::Symbol(_) => Some("symbol".into()),
            Self::Private { .. } => Some("private".into()),
            _ => None,
        }
    }
    pub fn is_private(&self) -> bool {
        matches!(self, Self::Private { .. })
    }
    pub fn declaring_class(&self) -> Option<Location> {
        match self {
            Self::Private { class, .. } => Some(class.clone()),
            _ => None,
        }
    }
    /// A string key's text.
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }
    pub fn is_text(&self, text: &str) -> bool {
        matches!(self, Self::Text(s) if s == text)
    }
}
impl From<&str> for Key {
    fn from(s: &str) -> Self {
        Self::Text(s.into())
    }
}
impl From<String> for Key {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub(super) enum Report {
    Internal,
    Origin,
    Destination,
}
/// The reasons of unknowns. Propagation and the solver's reason-keyed
/// relations need an unknown's reason, never which unknown it is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(test, derive(Debug))]
pub(super) enum Reason {
    ExternalCode,
    UnsupportedSemanticForm,
    UnrepresentableIdentity,
    /// A slot that more distinct values reach than `VALUE_LIMIT` (adopted
    /// assumption 7): `Graph::admits`.
    TooManyValues,
}
/// How many reasons there are: the length of every reason-indexed table.
pub(super) const REASONS: usize = 4;
impl Reason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ExternalCode => "external_code",
            Self::UnsupportedSemanticForm => "unsupported_semantic_form",
            Self::UnrepresentableIdentity => "unrepresentable_identity",
            Self::TooManyValues => "too_many_values",
        }
    }
    pub fn of(reason: &str) -> Self {
        match reason {
            "external_code" => Self::ExternalCode,
            "unsupported_semantic_form" => Self::UnsupportedSemanticForm,
            "unrepresentable_identity" => Self::UnrepresentableIdentity,
            "too_many_values" => Self::TooManyValues,
            _ => panic!("unknown reason {reason:?}"),
        }
    }
}
/// The messages of unknowns that share a location and reason, in the order
/// in which they win (owner ruling `e3cbfeb6`). An unknown at a location has
/// one message. When several rules report there, it is the first of theirs
/// in this list, never the first rule to run nor the first unknown to
/// arrive. A message the list does not name follows every listed one, in
/// byte order. `Graph::offer_message` applies it. Measured against the
/// pre-change binary over the strict comparison and the token differential,
/// this order gives 72 of 752 observations with more than one offered message
/// a message other than the pre-change one; no claim is made that it is the
/// best order. No order has none, because the pre-change binary kept
/// whichever message was offered first (`docs/value-flow-markers-evidence.md`,
/// "Message precedence").
const MESSAGE_PRECEDENCE: &[&str] = &[
    "writes to function name/length or legacy caller/arguments have special descriptor semantics; their effects are deferred",
    "a non-literal dynamic import may load any module, or code outside the examined universe; its resolution is the summary namespace and this unknown",
    "binding has no examined runtime definition; access may invoke external code with writes or callbacks",
    "binding write has no examined runtime definition; an external setter may retain the value or enter callbacks",
    "runtime identifier has no examined lexical value; access may invoke external code with writes or callbacks",
    "a generator call returns a generator object whose iteration is deferred; its yields are unknown",
    "colliding property definitions require descriptor replacement ordering; descriptor candidates are retained",
    "duplicate/colliding definitions or a nonconfigurable property definition are deferred",
    "iteration of a value other than an array literal or rest array is not modeled; its iterator may run code, so the values it yields are unknown",
    "the JSX factory or runtime the element calls has no examined value; the call runs external code",
    "property lookup may reach external code: an escaped or external object, or a Proxy, may receive the receiver, a stored value and the key here",
    "dynamic property read may reach a built-in prototype member; external code is not examined",
    "call may enter external or deferred runtime code; values, writes and callback effects are unknown",
    "property write to an unknown value or one without modeled own storage: the stored value escapes here",
    "property read of an external value may enter external code; its value and mutations are unknown",
    "built-in prototype member; external code is not examined",
    "the arguments object holds every argument of its function's calls; it is not modeled",
    "the iterated array's own or inherited iterator may be project or external code, which this analysis does not run; its yields are unknown",
    "a class prototype property is non-writable; stores are deferred",
    "data definition replaces an existing accessor descriptor on the actual receiver; descriptor replacement is deferred",
    "free-call this or receiver coercion is not modeled",
    "field initialization on an unexamined receiver: the initial value escapes here",
];
/// Adopted assumption 7: how many distinct values, markers aside, a slot
/// tracks one by one (`Graph::admits`, its one owner).
pub(super) const VALUE_LIMIT: usize = 256;
/// What `Graph::admits` decides for a value arriving at a slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Admission {
    /// Store the value (the slot may hold it already).
    Store,
    /// The slot is at the limit and holds the value: nothing to store.
    Held,
    /// Turned away: the slot is full.
    Refuse,
}
/// The message of a full slot's unknown (`Graph::fill`).
const TOO_MANY_VALUES: &str = "too many distinct values reach this point to track each one; values that arrive beyond the limit are this unknown from here on";
/// The rank of `message` in `MESSAGE_PRECEDENCE`; a smaller rank wins.
pub(super) fn message_precedence(message: &str) -> (usize, &str) {
    let rank = MESSAGE_PRECEDENCE
        .iter()
        .position(|listed| *listed == message)
        .unwrap_or(MESSAGE_PRECEDENCE.len());
    (rank, message)
}
/// What ToPropertyKey can produce from a `computed` origin, by the operator
/// that produced it (design Part V, "Possible keys").
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum KeyClass {
    /// A canonical numeric string: arithmetic, bitwise, shift, unary, update
    /// and compound results.
    Numeric,
    /// `"true"` or `"false"`: comparisons, `!`, `in`, `instanceof`, `delete`.
    Boolean,
    /// One of the eight `typeof` names.
    TypeOf,
    /// `"undefined"`: `void`.
    Undefined,
    /// Any string: string-capable `+`, untagged templates, and every
    /// producer without a narrower class.
    AnyString,
}
/// The possible-key questions special keys decide, as bits: whether a key
/// may be the string `__proto__`, `Symbol.iterator`, or the strings `then`
/// and `constructor` that the resolution lookups read (V4c).
pub(super) const KEY_PROTO: u8 = 1;
pub(super) const KEY_ITERATOR: u8 = 2;
pub(super) const KEY_THEN: u8 = 4;
pub(super) const KEY_CONSTRUCTOR: u8 = 8;
/// Every string a key without a narrower class may spell.
const KEY_STRINGS: u8 = KEY_PROTO | KEY_THEN | KEY_CONSTRUCTOR;
/// One hub pair, by its escaped origin. One pair serves every exit.
pub(super) type HubKey = Id;
/// The chained hubs of one escaped origin (uncertainty design,
/// section 6). Neither hub carries a real origin. The inbound hub holds at
/// most one marker per reason; the outbound hub is a terminal whose arrivals
/// the solver processes as escapes held by this origin.
struct Hub {
    inbound: Id,
    outbound: Id,
    /// Every storage slot, including slots created later, is linked to the
    /// hubs.
    storage: bool,
}
/// A graph id stored in 32 bits. Exceeding them is a checked failure (a
/// panic, which the semantic worker reports as `Internal`), never a
/// wrapped id.
pub(super) fn narrow(id: usize) -> u32 {
    u32::try_from(id).expect("value-flow graph outgrew 32-bit ids")
}
/// The names of witness steps: the one owner of each public `step` text.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
#[repr(u8)]
pub(super) enum StepName {
    Argument,
    Assign,
    Await,
    ElementsLoad,
    ElementsStore,
    Escape,
    FieldLoad,
    FieldStore,
    Getter,
    Import,
    Initialize,
    Namespace,
    NewTarget,
    ParameterDefault,
    Receiver,
    Rest,
    Return,
    Select,
    Setter,
    Spread,
    Throw,
    Catch,
    UnknownKeyLoad,
    UnknownKeyStore,
}
impl StepName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Argument => "argument",
            Self::Assign => "assign",
            Self::Await => "await",
            Self::ElementsLoad => "elements_load",
            Self::ElementsStore => "elements_store",
            Self::Escape => "escape",
            Self::FieldLoad => "field_load",
            Self::FieldStore => "field_store",
            Self::Getter => "getter",
            Self::Import => "import",
            Self::Initialize => "initialize",
            Self::Namespace => "namespace",
            Self::NewTarget => "new_target",
            Self::ParameterDefault => "parameter_default",
            Self::Receiver => "receiver",
            Self::Rest => "rest",
            Self::Return => "return",
            Self::Select => "select",
            Self::Setter => "setter",
            Self::Spread => "spread",
            Self::Throw => "throw",
            Self::Catch => "catch",
            Self::UnknownKeyLoad => "unknown_key_load",
            Self::UnknownKeyStore => "unknown_key_store",
        }
    }
}
/// A step as its producer describes it (`step`, `field_step`, `node_step`).
/// It borrows its key and its place, so describing a step copies no text;
/// the graph interns it into a `StepId` without allocating when an equal
/// step exists. Only search turns a handle back into a public `Step`.
#[derive(Clone, Copy)]
pub(super) struct StepSpec<'k> {
    name: StepName,
    index: Option<usize>,
    key: Option<StepKey<'k>>,
    at: StepAt<'k>,
}
/// A key as a caller names it, for a step or a storage lookup: a key the
/// caller holds, the exact key of a property operation or an initialization,
/// which the graph already holds, or an interned handle. `Graph::key_id`
/// turns each into its `KeyId`: a record's key is interned once per record
/// (`RecordIds`), so naming a record's key hashes no text.
#[derive(Clone, Copy)]
pub(super) enum StepKey<'k> {
    Key(&'k Key),
    Property(usize),
    Initialization(usize),
    Id(KeyId),
}
impl From<KeyId> for StepKey<'_> {
    fn from(key: KeyId) -> Self {
        Self::Id(key)
    }
}
impl<'k> From<&'k Key> for StepKey<'k> {
    fn from(key: &'k Key) -> Self {
        Self::Key(key)
    }
}
/// Where a step is, borrowed: a file's display text and two positions (from
/// a `Location`, or from `semantic::location_parts` without making one), or
/// a graph record whose own location the graph already holds: a node, a
/// property operation, a call, an iteration or an initialization. Producers
/// that hold the graph mutably name the record instead of copying its
/// location.
#[derive(Clone, Copy)]
pub(super) enum StepAt<'k> {
    Text {
        file: &'k str,
        start: SourcePosition,
        end: SourcePosition,
    },
    Node(Id),
    Property(usize),
    Call(usize),
    Iteration(usize),
    Initialization(usize),
    Resolution(usize),
}
impl<'k> From<&'k Location> for StepAt<'k> {
    fn from(location: &'k Location) -> Self {
        Self::Text {
            file: &location.file,
            start: location.start,
            end: location.end,
        }
    }
}
impl<'k> From<(&'k str, SourcePosition, SourcePosition)> for StepAt<'k> {
    fn from((file, start, end): (&'k str, SourcePosition, SourcePosition)) -> Self {
        Self::Text { file, start, end }
    }
}
impl StepSpec<'_> {
    /// An `argument` step's one-based index (`Position::index`).
    pub fn with_index(self, index: Option<usize>) -> Self {
        Self { index, ..self }
    }
}
/// A handle to one interned step. Two steps share a handle exactly when
/// every public field of their `Step` is equal (`Steps::intern`).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct StepId(std::num::NonZeroU32);
/// The interned parts of a step. Each part is injective in the public
/// field it presents: the name is one `StepName`; the key is one `Key`,
/// whose label, kind and declaring class differ for different keys (`Key`);
/// the location is one `Place`, a handle of its file's exact text in the
/// nodes' text table and its positions kept exactly (V7i: it replaced the
/// steps' own file table).
///
/// Compact (V7e): 32 bytes, pinned by `a_step_is_32_bytes_and_its_index_slot_4`,
/// whose comment gives the reason. An absent index or key is a clear bit in
/// `present` with its field zero, so the derived equality and hash are the
/// parts' own; the last value of each 32-bit range stays usable. Build one
/// with `StepParts::new`. A position is a `Point`, which fails (a panic,
/// reported as `Internal`) outside the range a program input can have; an
/// argument index past 32 bits, which needs more arguments than such an
/// input has bytes, fails through `narrow`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
struct StepParts {
    place: Place,
    /// The one-based argument index, when `present` has `HAS_INDEX`.
    index: u32,
    /// A `KeyId`'s index in `Steps::keys`, when `present` has `HAS_KEY`.
    key: u32,
    name: StepName,
    present: u8,
}
const HAS_INDEX: u8 = 1;
const HAS_KEY: u8 = 2;
impl StepParts {
    /// `key` is a `KeyId`'s index (`KeyId::index`).
    fn new(name: StepName, index: Option<usize>, key: Option<u32>, place: Place) -> Self {
        Self {
            place,
            index: index.map_or(0, narrow),
            key: key.unwrap_or(0),
            name,
            present: if index.is_some() { HAS_INDEX } else { 0 }
                | if key.is_some() { HAS_KEY } else { 0 },
        }
    }
    fn index(&self) -> Option<usize> {
        (self.present & HAS_INDEX != 0).then_some(self.index as usize)
    }
    fn key(&self) -> Option<u32> {
        (self.present & HAS_KEY != 0).then_some(self.key)
    }
}
/// The step table's index: each slot holds a step's handle, never a copy of
/// its parts, so each part is stored once, in `Steps::parts` (V7e). Open
/// addressing with linear probing, at most half full; a slot's step is
/// compared through `parts`. Looking up a stored step allocates nothing.
#[derive(Default)]
struct StepIndex {
    slots: Vec<Option<StepId>>,
}
impl StepIndex {
    /// The handle of `step`, appending it to `parts` on first use. Handles
    /// count from one in `parts` order.
    fn intern(&mut self, parts: &mut Vec<StepParts>, step: StepParts) -> StepId {
        let vacant = match self.find(parts, &step) {
            Ok(id) => return id,
            Err(vacant) => vacant,
        };
        let id =
            StepId(std::num::NonZeroU32::new(narrow(parts.len() + 1)).expect("a nonzero handle"));
        // Grow only to insert, so that a lookup never allocates.
        let vacant = if (parts.len() + 1) * 2 > self.slots.len() {
            self.grow(parts);
            match self.find(parts, &step) {
                Err(Some(vacant)) => vacant,
                _ => unreachable!("a new step has a slot after growth"),
            }
        } else {
            vacant.expect("a slot in a table with room")
        };
        parts.push(step);
        self.slots[vacant] = Some(id);
        id
    }
    /// The handle of `step`, or the slot where it would go (none in an
    /// empty table).
    fn find(&self, parts: &[StepParts], step: &StepParts) -> Result<StepId, Option<usize>> {
        if self.slots.is_empty() {
            return Err(None);
        }
        let mask = self.slots.len() - 1;
        let mut at = Self::home(step, self.slots.len());
        loop {
            match self.slots[at] {
                None => return Err(Some(at)),
                Some(id) if parts[id.0.get() as usize - 1] == *step => return Ok(id),
                Some(_) => at = (at + 1) & mask,
            }
        }
    }
    /// A step's first slot: the high bits of its FxHash, which the hash's
    /// final multiplication mixes best.
    fn home(step: &StepParts, slots: usize) -> usize {
        use std::hash::{Hash, Hasher};
        let mut hasher = crate::hash::FxHasher::default();
        step.hash(&mut hasher);
        let bits = slots.trailing_zeros();
        (hasher.finish() >> (u64::BITS - bits)) as usize
    }
    /// Double the slots (at least 16) and place every stored step again.
    fn grow(&mut self, parts: &[StepParts]) {
        let slots = (self.slots.len() * 2).max(16);
        self.slots = vec![None; slots];
        let mask = slots - 1;
        for (index, step) in parts.iter().enumerate() {
            let mut at = Self::home(step, slots);
            while self.slots[at].is_some() {
                at = (at + 1) & mask;
            }
            self.slots[at] = Some(StepId(
                std::num::NonZeroU32::new(narrow(index + 1)).expect("a nonzero handle"),
            ));
        }
    }
}
/// The interned key and place of each record a step or a storage lookup
/// names, by record index, each made at the record's first use
/// (`Graph::key_id`, `Graph::place_at`) and read by index after, so naming a
/// record hashes no text (T30-2). Records are appended and never changed, so
/// an entry stays the record's. Only indexed, never iterated.
#[derive(Default)]
struct RecordIds {
    property_keys: Vec<Option<KeyId>>,
    initialization_keys: Vec<Option<KeyId>>,
    properties: Vec<Option<Place>>,
    calls: Vec<Option<Place>>,
    iterations: Vec<Option<Place>>,
    initializations: Vec<Option<Place>>,
    resolutions: Vec<Option<Place>>,
}
/// The entry of `table` at `index`, made by `make` on first use.
fn once<T: std::marker::Copy>(
    table: &mut Vec<Option<T>>,
    index: usize,
    make: impl FnOnce() -> T,
) -> T {
    if let Some(&Some(value)) = table.get(index) {
        return value;
    }
    let value = make();
    if table.len() <= index {
        table.resize(index + 1, None);
    }
    table[index] = Some(value);
    value
}
/// The graph records a `StepAt` may name. Their fields are borrowed apart
/// from the step table, so a step is interned from a record's location
/// without copying it.
struct Records<'a> {
    nodes: &'a Nodes,
    properties: &'a [Property],
    calls: &'a [Call],
    iterations: &'a [Iteration],
    initializations: &'a [Initialization],
    resolutions: &'a [Resolution],
}
impl<'a> Records<'a> {
    /// The location a record place names, for a table keyed by location.
    fn record_location(&self, at: StepAt<'_>) -> Option<&'a Location> {
        match at {
            StepAt::Property(property) => Some(&self.properties[property].location),
            StepAt::Call(call) => Some(&self.calls[call].location),
            StepAt::Iteration(iteration) => Some(&self.iterations[iteration].location),
            StepAt::Initialization(initialization) => {
                Some(&self.initializations[initialization].location)
            }
            StepAt::Resolution(resolution) => Some(&self.resolutions[resolution].location),
            StepAt::Text { .. } | StepAt::Node(_) => None,
        }
    }
    /// The exact key of the record a place names, when it has one.
    fn record_key(&self, at: StepAt<'_>) -> Option<&'a Key> {
        match at {
            StepAt::Property(property) => self.properties[property].key.as_ref(),
            StepAt::Initialization(initialization) => {
                self.initializations[initialization].key.as_ref()
            }
            StepAt::Text { .. }
            | StepAt::Node(_)
            | StepAt::Call(_)
            | StepAt::Iteration(_)
            | StepAt::Resolution(_) => None,
        }
    }
    /// The one owner of where a place is: its file text and positions.
    fn place(&self, at: StepAt<'a>) -> (&'a str, SourcePosition, SourcePosition) {
        let record =
            |location: &'a Location| (location.file.as_str(), location.start, location.end);
        match at {
            StepAt::Text { file, start, end } => (file, start, end),
            StepAt::Node(node) => self.nodes.place(node),
            StepAt::Property(property) => record(&self.properties[property].location),
            StepAt::Call(call) => record(&self.calls[call].location),
            StepAt::Iteration(iteration) => record(&self.iterations[iteration].location),
            StepAt::Initialization(initialization) => {
                record(&self.initializations[initialization].location)
            }
            StepAt::Resolution(resolution) => record(&self.resolutions[resolution].location),
        }
    }
}
/// A handle to one interned `Key` (`Keys`): its index in first-interning
/// order, plus one, so that an absent key (`Option<KeyId>`) takes no more
/// room than a present one. Two handles are equal exactly when their keys
/// are, so a table keyed by handles compares integers where a table keyed by
/// keys compared and hashed text (T30-2). A handle carries no order: tables
/// that iterate keys in key order keep `Key`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct KeyId(std::num::NonZeroU32);
impl KeyId {
    fn index(self) -> usize {
        self.0.get() as usize - 1
    }
}
/// The request's one key interner: the one owner of turning a `Key` into a
/// `KeyId` and back. V7e made it for step keys; T30-2 extends it to the
/// storage table and to property and initialization records
/// (`Graph::key_id`), so every key the solver's lookups name is interned
/// once. Keys are equal only when they are exactly equal (`Key`'s derived
/// equality: every byte of a name, and a private name's class location), so
/// distinct keys never share a handle, and each handle gives back its exact
/// key for output, messages and the digest. The index keys text, so it keeps
/// the standard hasher (`crate::hash`); it is hashed once per key a caller
/// names by text, never per lookup by handle.
#[derive(Default)]
struct Keys {
    keys: Vec<Key>,
    ids: HashMap<Key, KeyId>,
}
impl Keys {
    /// The handle of `key`, interning it on first use; an existing key is
    /// found without a copy. A table that outgrows 32-bit handles fails (a
    /// panic, reported as `Internal`).
    fn intern(&mut self, key: &Key) -> KeyId {
        if let Some(&id) = self.ids.get(key) {
            return id;
        }
        let id = KeyId(
            std::num::NonZeroU32::new(narrow(self.keys.len() + 1)).expect("a nonzero handle"),
        );
        self.keys.push(key.clone());
        self.ids.insert(key.clone(), id);
        id
    }
    /// The handle of `key`, if it is interned; interns nothing. No table
    /// keyed by handles can hold a key that is not interned.
    fn find(&self, key: &Key) -> Option<KeyId> {
        self.ids.get(key).copied()
    }
    /// The exact key of a handle.
    fn get(&self, id: KeyId) -> &Key {
        self.at(id.index())
    }
    /// The exact key at an index, as a step's parts hold it.
    fn at(&self, index: usize) -> &Key {
        &self.keys[index]
    }
    /// How many distinct keys are interned.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.keys.len()
    }
}
/// The step table. Lookups by key or place borrow the producer's text, so
/// interning an existing step allocates nothing. `keys` is the request's
/// one key interner, which the storage table shares (`Keys`).
#[derive(Default)]
struct Steps {
    parts: Vec<StepParts>,
    ids: StepIndex,
    keys: Keys,
}
impl Steps {
    fn intern(&mut self, parts: StepParts) -> StepId {
        self.ids.intern(&mut self.parts, parts)
    }
}
/// Identity restrictions shared by propagation and witness traversal. The
/// object/receiver predicates contain both callable and constructor sets.
/// Those sets overlap but neither contains the other; Origin is exact.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(test, derive(Debug))]
pub(super) enum Filter {
    All,
    Objects,
    Receivers,
    Constructors,
    Callables,
    CallableConstructors,
    Origin(Id),
    /// Unknowns and markers of one reason. An unknown's identity never
    /// selects a solver transfer; its reason may.
    Reason(Reason),
    Unknowns,
    /// Primitive values and unknowns: what ToPropertyKey can pass on without
    /// calling a conversion hook.
    Primitives,
    /// `null` literals: the prototype a `__proto__` store or literal may set,
    /// which no prototype link holds (rows 14 and 15).
    Nulls,
    Empty,
    /// Every value but a known `undefined` (`Graph::is_undefined`): what a
    /// destructuring element with a default binds from its read or yield,
    /// since an `undefined` one takes the default instead (ECMA-262
    /// `KeyedBindingInitialization`, `IteratorBindingInitialization`).
    Defined,
    /// `Primitives` without a known `undefined`: what a path through both a
    /// `Defined` and a `Primitives` edge carries.
    DefinedPrimitives,
}
/// A zero-based runtime argument position (ECMA-262 ArgumentListEvaluation).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Position {
    /// An argument before its call's first spread.
    Exact(usize),
    /// A spread's values, and every argument after a spread: array lengths
    /// are not tracked, so only the count of ordinary arguments before it
    /// bounds its position. An external caller's arguments are `AtLeast(0)`.
    AtLeast(usize),
}
impl Position {
    /// The one-based index an `argument` step shows: only an exact
    /// position has one.
    pub fn index(self) -> Option<usize> {
        match self {
            Self::Exact(position) => Some(position + 1),
            Self::AtLeast(_) => None,
        }
    }
}
/// A function origin and where its arguments go (ECMA-262
/// FunctionDeclarationInstantiation): argument *i* to fixed parameter *i*,
/// and every later one to the elements of the array its rest parameter
/// holds. Calls, external entries and escapes all bind through it.
pub(super) struct Function {
    pub origin: Id,
    /// The fixed parameters by runtime position; an erased `this` has none.
    pub fixed: Vec<Id>,
    /// The elements of the rest parameter's own array, never the binding,
    /// which holds the array itself.
    rest: Option<Id>,
    /// One non-arrow `this` destination. Arrows read their lexical owner's
    /// existing slot and have no dynamic entry of their own.
    pub receiver: Option<Id>,
    /// The return slot. For an async function it is the resolution slot of
    /// its `async_result`: what its `return` operands resolve to (V4c).
    pub returns: Id,
    pub thrown: Id,
    /// An async function's `async_result` origin (row 3, V4c): the value of
    /// every call, one per function, whose resolution slot is `returns`.
    pub result: Option<Id>,
    /// A generator (row 16): each call's value is a deferral unknown at the
    /// call, and the body's `yield` operands and returns escape at their
    /// sites.
    pub generator: bool,
    /// A generator's return-site deferrals (row 16): its return slot's
    /// `--sinks` reach them, through edges a `--returns` selection adds.
    pub return_exits: Vec<Id>,
    /// The all-arguments target (row 20), when the body or one of its
    /// arrows reads `arguments`: every argument at every position.
    pub arguments: Option<Id>,
    /// The `new.target` slot (row 21), when the program reads `new.target`:
    /// the constructed callee, forwarded by `super(…)`.
    pub new_target: Option<Id>,
}
impl Function {
    pub fn new(
        origin: Id,
        fixed: Vec<Id>,
        rest: Option<Id>,
        receiver: Option<Id>,
        returns: Id,
        thrown: Id,
    ) -> Self {
        Self {
            origin,
            fixed,
            rest,
            receiver,
            returns,
            thrown,
            result: None,
            generator: false,
            return_exits: Vec::new(),
            arguments: None,
            new_target: None,
        }
    }
    /// The slots an argument at `position` may initialize: at an exact
    /// position, its fixed parameter, else the rest elements; from an
    /// at-least position, every fixed parameter from there on and the rest
    /// elements. Without a rest parameter, an argument past the fixed ones
    /// initializes nothing.
    pub fn targets(&self, position: Position) -> Vec<Id> {
        match position {
            Position::Exact(position) => self
                .fixed
                .get(position)
                .copied()
                .or(self.rest)
                .iter()
                .copied()
                .collect(),
            Position::AtLeast(position) => {
                let mut targets: Vec<Id> = self.fixed.iter().skip(position).copied().collect();
                if let Some(rest) = self.rest {
                    targets.push(rest);
                }
                targets
            }
        }
    }
    /// External entry uses the same argument mapping and dynamic receiver as
    /// dispatch. Receiver slots never consume an argument position.
    pub fn external_targets(&self) -> Vec<(Id, StepName)> {
        let mut targets: Vec<_> = self
            .targets(Position::AtLeast(0))
            .iter()
            .map(|&target| (target, StepName::Argument))
            .collect();
        if let Some(receiver) = self.receiver {
            targets.push((receiver, StepName::Receiver));
        }
        if let Some(arguments) = self.arguments {
            targets.push((arguments, StepName::Argument));
        }
        targets
    }
    /// The slot whose values a call of this function produces: an async
    /// function's `async_result`, else its returns.
    pub fn call_value(&self) -> Id {
        self.result.unwrap_or(self.returns)
    }
}
/// One argument of a call, in syntax order.
#[derive(Clone)]
pub(super) struct Argument {
    /// An ordinary argument's value, or the values a spread's iteration
    /// yields.
    pub value: Id,
    pub spread: bool,
}
#[derive(Clone)]
pub(super) struct Call {
    pub callee: Id,
    /// EvaluateNew reserves one instance per site, activated only on admission.
    pub instance: Option<Id>,
    pub receiver: Option<Id>,
    pub arguments: Vec<Argument>,
    pub value: Id,
    pub invoked: Id,
    pub location: Location,
}
impl Call {
    /// Each argument's value and runtime position (ECMA-262
    /// ArgumentListEvaluation): exact before the first spread; from there
    /// on, at least the count of ordinary arguments before it, to which a
    /// spread adds nothing.
    pub fn positions(&self) -> impl Iterator<Item = (Id, Position)> + '_ {
        Argument::positions(&self.arguments)
    }
}
impl Argument {
    pub fn positions(arguments: &[Self]) -> impl Iterator<Item = (Id, Position)> + '_ {
        let (mut ordinary, mut spread) = (0, false);
        arguments.iter().map(move |argument| {
            spread |= argument.spread;
            let position = if spread {
                Position::AtLeast(ordinary)
            } else {
                Position::Exact(ordinary)
            };
            if !argument.spread {
                ordinary += 1;
            }
            (argument.value, position)
        })
    }
}
/// An iteration of one operand (ECMA-262 GetIterator and IteratorStepValue):
/// a call's or an array literal's spread, an array pattern, or a `for … of`
/// (V4e-2). What it yields reaches `yielded` (`Solver::iterate`).
pub(super) struct Iteration {
    pub operand: Id,
    pub yielded: Id,
    /// The spread, the array pattern or the `for … of` statement.
    pub location: Location,
    /// An array pattern's with a default in front of it (a defaulted
    /// parameter, element or key): GetIterator of a known `undefined`, the
    /// value the default replaces, would throw a runtime-created TypeError
    /// (row 9), so it yields nothing (`Solver::iterates`). Without a
    /// default, the iteration's located unknown stays.
    pub defaulted: bool,
    /// Map and Set constructors skip GetIterator for a null or undefined input.
    pub optional_iterable: bool,
}
/// ECMA-262 `CopyDataProperties` (rows 4 and 6, V4e): an object spread's
/// `PropertyDefinitionEvaluation`, a JSX spread attribute's (the props
/// object the transform builds) and an object rest's
/// `RestBindingInitialization` / `RestDestructuringAssignmentEvaluation`.
/// Every own property of each value `source` may hold, other than the
/// `excluded` keys, becomes own data of `target` under its key, a getter
/// called with the source value as receiver (`Solver::copy`). `CreateDataProperty`
/// defines, so an own `"__proto__"` key is a field, never a prototype link
/// (P42). Own properties a value gains later are copied too (flow
/// insensitive); inherited ones never are.
pub(super) struct Copy {
    pub source: Id,
    pub target: Id,
    /// Keys spelled exactly by the rest pattern's other elements. A computed
    /// key without a spelling excludes nothing, which copies a superset.
    pub excluded: Vec<Key>,
    /// A node at the spread or rest, which every copy step names.
    pub at: Id,
    /// `spread` or `rest`.
    pub step: StepName,
}
/// An array literal's own writes into its elements (V4e-2): its leading
/// ordinary elements, before the first hole or spread, always define
/// positions `0..prefix`, and `sources` are the slots it writes from, in
/// order (each element's, each spread's yields), so `sources[p]` writes
/// position `p` for `p < prefix`.
pub(super) struct ArrayLiteral {
    pub prefix: usize,
    pub sources: Box<[Id]>,
}
/// A destructuring default (ECMA-262 `KeyedBindingInitialization` and
/// `KeyedDestructuringAssignmentEvaluation`: the initializer runs only when
/// the property read gives `undefined`). `default` reaches `value` only
/// when the read whose value is `read` may give `undefined`
/// (`Solver::finish_defaults`); `value` always receives `read`.
pub(super) struct PatternDefault {
    pub read: Id,
    pub default: Id,
    pub value: Id,
    /// An array pattern element's default (V4e-2; ECMA-262
    /// `IteratorBindingInitialization`): the pattern's iteration (an index
    /// of `iterations`) and the element's position. `read` is the
    /// iteration's yields, and the default applies unless the iteration
    /// runs only the standard array iterator over values that all define
    /// the position (`Solver::may_yield_undefined`).
    pub element: Option<(usize, usize)>,
}
/// The two resolution operations of the Part V resolution row (V4c), which
/// are not merged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Resolve {
    /// ECMA-262 `Await` and `PromiseResolve`: an `async_result` whose
    /// `constructor` lookup yields only the built-in gives its resolution
    /// slot without consulting `then`; every other value takes thenable
    /// resolution.
    Await,
    /// ECMA-262 `Promise Resolve Functions` and `NewPromiseResolveThenableJob`,
    /// at an async function's `return`: a full `then` read on every value, and
    /// a returned `async_result` gives its resolution slot only when its
    /// `then` and `constructor` yield only the built-ins.
    Return(Id),
    /// The same thenable resolution of a module's namespace at a literal
    /// `import()` (row 11, V4d; ECMA-262 `ContinueDynamicImport`): a
    /// namespace exporting `then` is a deferral at the import (P20).
    Import,
}
/// One resolution site (V4c, V4d): an `await`, an async function's `return`
/// or a literal `import()`.
/// Each value of `operand` is resolved into `value`, or makes the site a
/// deferral.
pub(super) struct Resolution {
    pub operand: Id,
    pub value: Id,
    pub resolve: Resolve,
    /// The `await` expression, the `return` statement or arrow body, or the
    /// `import()` call.
    pub location: Location,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Access {
    /// `[[Get]]`: the field's values reach `value`.
    Load,
    /// `[[Set]]` of a data property: `value`'s values reach the field.
    Store,
}
/// PropertyDefinitionEvaluation distinguishes a data definition from the two
/// callable parts of an own accessor. Definitions never perform [[Set]].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Definition {
    Data,
    Getter,
    Setter,
}
#[derive(Clone, Default)]
pub(super) struct Descriptor {
    pub getter: Option<Id>,
    /// Generated accessor: declaration identity and optional fixed class receiver.
    /// Native/unfixed redirectors use the actual property receiver.
    pub backing: Vec<(Id, Option<Id>)>,
    pub setter: Option<Id>,
}
/// An admitted declaration field: an exact allocation, or a class construction
/// receiver whose actual instances own the storage. Selection projects the
/// readable values without invoking initialization or property access.
pub(super) struct OwnProperty {
    owner: Id,
    key: Option<Key>,
    instances: bool,
    backing: Option<Id>,
    runtime: Option<usize>,
}
/// The allocation kinds whose property lookup is modeled.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Allocation {
    /// A plain object: its own fields, then `Object.prototype`.
    Object,
    /// An array: its own fields and its elements, then `Array.prototype`
    /// and `Object.prototype`.
    Array,
    /// Objects with ECMA-262 [[MapData]] or [[SetData]] internal slots.
    Map,
    Set,
    MapIterator,
    /// A callable object: exact own fields, then `Function.prototype`
    /// and `Object.prototype`. Callability remains owned by `Function`.
    Function,
    /// A class constructor object: ordinary calls are rejected.
    Class,
    /// A class-owned prototype: ordinary object lookup, exact class definitions.
    ClassPrototype,
    /// RegExp literal: exact own fields, then RegExp/Object prototypes.
    RegExp,
    /// An async function's promise or a literal `import()`'s (V4c and V4d,
    /// `async_result`): exact own fields, then `Promise.prototype` and
    /// `Object.prototype`.
    AsyncResult,
    /// A JSON module's value (row 25, `json_module`), standing for every
    /// value of the file: a read under any key yields the origin itself and
    /// its unknown-key field, which every store into it reaches, then the
    /// built-in prototypes of arrays, primitives and objects.
    Json,
    /// A TypeScript enum object (`runtimesyntax.go` enum emit): an ordinary
    /// object whose numeric keys also hold the reverse mappings the emit
    /// stores, a member's name, `computed`.
    Enum,
}
/// What an exact key addresses on a receiver of one allocation kind.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Member {
    /// The receiver's own field under the key. `terminus`: a read also
    /// reaches the kind's built-in chain, which has the key.
    Field {
        terminus: bool,
    },
    /// An array's one index-insensitive elements slot.
    Elements,
    /// Use an authored own class definition when present; otherwise the
    /// language-created computed property.
    DefinedOrComputed,
    DefinedOrDeferred(&'static str),
    /// Annex B setter, unless an own data definition shadows it.
    PrototypeSetter,
    /// A language-defined own value, computed at the read site.
    Computed,
    /// ArraySetLength: numeric conversion effects, without storing RHS identity.
    ArrayLength,
    /// A special write whose semantics remain an explicit effect.
    DeferredWrite(&'static str),
}
/// A property operation on every origin its receiver slot may hold.
/// None is arbitrary public access; runtime-key parents dispatch immutable
/// exact operations when their key has a singleton literal or symbol origin.
#[derive(Clone)]
pub(super) struct Property {
    pub receiver: Id,
    pub key: Option<Key>,
    pub value: Id,
    pub access: Access,
    /// The read, the assignment or the object-literal member.
    pub location: Location,
    /// What the key addresses on each modeled allocation kind.
    pub object: Member,
    pub array: Member,
    pub function: Member,
    pub class: Member,
}
impl Property {
    /// OrdinarySetWithOwnDescriptor checks the receiver's own storage after
    /// lookup resolves a data branch. RegExp prototype accessors cannot veto
    /// that branch; its own lastIndex and ordinary fields are writable data.
    /// Authored own accessors are checked by store_data before this operation.
    pub fn own_store_member(&self, graph: &Graph, receiver: Id) -> Member {
        if graph.allocations[&receiver] == Allocation::RegExp {
            Member::Field { terminus: false }
        } else {
            self.member(graph, receiver)
        }
    }

    pub fn member(&self, graph: &Graph, owner: Id) -> Member {
        Self::resolve(
            graph,
            owner,
            self.key.as_ref().expect("exact member"),
            self.access,
            (self.object, self.array, self.function, self.class),
        )
    }
    /// Whether `member` here is a language-created computed property that a
    /// later own definition of its key replaces (`DefinedOrComputed`, not
    /// defined yet): a read takes both, so the definition's value reaches it
    /// without the read running again (`Solver::access`).
    pub fn replaceable(&self, graph: &Graph, owner: Id) -> bool {
        graph.allocations[&owner] == Allocation::Class
            && self.class == Member::DefinedOrComputed
            && !graph.defined(owner, self.key.as_ref().expect("exact member"))
    }
    /// The member under `key` of `owner`'s kind, from the classification of
    /// the key on each kind (`facts::lookup`), resolved by the owner's own
    /// definitions.
    pub fn resolve(
        graph: &Graph,
        owner: Id,
        key: &Key,
        access: Access,
        (object, array, function, class): (Member, Member, Member, Member),
    ) -> Member {
        let member = match graph.allocations[&owner] {
            Allocation::Object | Allocation::ClassPrototype => object,
            Allocation::Map | Allocation::Set | Allocation::MapIterator => {
                super::solve::builtin_methods::collection_member(
                    graph.allocations[&owner],
                    key,
                    access,
                    object,
                )
            }
            Allocation::Array => array,
            Allocation::Function => function,
            Allocation::Class => class,
            Allocation::RegExp => super::facts::regexp_member(key, access, object),
            Allocation::AsyncResult => super::facts::promise_member(key, access, object),
            // `Solver::json_access` owns every read and store of a JSON
            // value, and `Solver::access` adds an enum's reverse mappings; a
            // probe or protocol lookup reads the own field.
            Allocation::Json | Allocation::Enum => object,
        };
        match member {
            // OrdinarySet skips the standard `__proto__` setter only for an
            // own definition that is guaranteed present (P37).
            Member::PrototypeSetter if graph.guaranteed(owner, key) => {
                Member::Field { terminus: false }
            }
            Member::DefinedOrComputed | Member::DefinedOrDeferred(_)
                if graph.defined(owner, key) =>
            {
                Member::Field { terminus: false }
            }
            Member::DefinedOrComputed => Member::Computed,
            Member::DefinedOrDeferred(message) => Member::DeferredWrite(message),
            member => member,
        }
    }
}
/// Where one allocation stores a property's value. The elements slot is no
/// key, so no authored name can address it. Keys are interned handles
/// (`Keys`), so the storage table compares and hashes integers (T30-2).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Storage {
    Field(KeyId),
    UnknownKey,
    Backing(Id, Option<KeyId>),
    Elements,
    CollectionValues,
    MapKeys,
    Accessor(Option<KeyId>, Definition),
    Prototype,
    /// Row 37: the string and symbol values under which computed or dynamic
    /// keys define or store properties on the owner.
    Keys,
    /// Rows 14 and 15: the `null` values stored as the owner's prototype,
    /// which the standard getter yields. Storage, so it escapes with its owner.
    NullPrototype,
}
/// A class's shared construction receiver, language-created prototype and
/// existing new-expression results. The initialized receiver includes base
/// replacement objects, but not this class's unrelated final returns. Selecting
/// either set never invokes construction.
pub(super) struct Class {
    pub error_base: bool,
    /// InitializeInstanceElements and constructor entry share this slot.
    pub receiver: Id,
    /// Incoming allocation before a derived super call binds this.
    pub input: Id,
    pub base: Option<Id>,
    pub implicit: bool,
    pub prototype: Id,
    pub results: Id,
    pub sites: BTreeSet<Id>,
}
/// DefineField on each actual construction/static receiver. Unlike [[Set]],
/// this bypasses inherited setters; its value may arrive after the receiver.
#[derive(Clone)]
pub(super) struct Initialization {
    pub receiver: Id,
    pub key: Option<Key>,
    pub value: Id,
    /// Generated backing identity, separate from an authored private key.
    /// None installs the data/method/accessor element given by `definition`.
    pub backing: Option<Id>,
    pub definition: Definition,
    pub location: Location,
    /// A computed name's key operand (rows 36 and 37).
    pub key_operand: Option<Id>,
}
/// ECMA-262 DeleteExpression: no Get/Set or storage mutation in the may graph.
#[derive(Clone)]
pub(super) struct Deletion {
    pub receiver: Id,
    /// An element reference's key operand.
    pub key: Option<Id>,
    /// A dot reference's spelled name; None when it has no exact spelling.
    pub name: Option<Key>,
    pub location: Location,
}
/// ECMA-262 EvaluatePropertyAccess / ChainEvaluation: which entry makes an
/// empty receiver implicit undefined, and the earlier chain guards that may
/// bypass the access (`Solver::finish_keys`). A nullish base throws a
/// runtime TypeError and adds nothing (V4b, row 9).
#[derive(Clone)]
pub(super) struct ReferenceEvaluation {
    pub entry: Option<RuntimeEntry>,
    pub guards: Vec<Id>,
    pub optional: bool,
}
/// ToPrimitive request; IsLooselyEqual supplies an opposite-operand gate.
pub(super) struct Conversion {
    pub operand: Id,
    pub result: Option<Id>,
    pub opposite: Option<Id>,
    pub location: Location,
}
/// Entry required before an empty receiver denotes implicit undefined.
#[derive(Clone, Copy)]
pub(super) enum RuntimeEntry {
    Function(usize),
    Initialization(Id),
}
/// Test-visible escape work (see `Graph::escape_counts`).
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct EscapeCounts {
    /// Edges made by escape linking.
    pub links: usize,
    /// Parallel edges and source values `transfer` examined.
    pub transfer_examined: usize,
    /// Calls of `Graph::link`, those that find an existing edge included.
    pub link_calls: usize,
}
/// ECMA-262 ThrowStatement and TryStatement. Only the protected block
/// redirects abrupt completion to the catch. Function bodies and defaults
/// start a new owner. A bindingless catch consumes the value.
/// The ordered boundaries survive syntax release so implicit calls created
/// during solving can use their operation's location exactly like a throw.
#[derive(Default)]
pub(super) struct Handlers {
    files: FastMap<String, Vec<(SourcePosition, Handler)>>,
}
/// A catch changes the destination of a throw. Bodies, parameters and
/// instance initializers also change the function whose locals execute here.
#[derive(Clone, Copy)]
pub(super) enum Region {
    Protected(Option<Id>),
    Body(Id),
}
#[derive(Clone, Copy)]
struct Handler {
    target: Option<Id>,
    function: Id,
}
impl Handlers {
    pub fn file(
        &mut self,
        file: &str,
        top: Id,
        mut regions: Vec<(SourcePosition, SourcePosition, Region)>,
    ) -> bool {
        regions.sort_unstable_by_key(|&(start, end, _)| (start, std::cmp::Reverse(end)));
        let mut current = Handler {
            target: Some(top),
            function: top,
        };
        let mut table = vec![(SourcePosition { line: 0, column: 0 }, current)];
        let mut stack = Vec::new();
        let mut nested = false;
        for (start, end, handler) in regions {
            while let Some((finish, outer)) = stack.last().copied() {
                if finish > start {
                    break;
                }
                stack.pop();
                current = outer;
                table.push((finish, outer));
            }
            if start < end {
                stack.push((end, current));
                match handler {
                    Region::Protected(target) => current.target = target,
                    Region::Body(function) => {
                        nested |= current.function != top;
                        current = Handler {
                            target: Some(function),
                            function,
                        };
                    }
                }
                table.push((start, current));
            }
        }
        #[allow(
            clippy::disallowed_methods,
            reason = "the lexical stack is a Vec, unwound from innermost to outermost"
        )]
        table.extend(stack.into_iter().rev());
        self.files.insert(file.to_owned(), table);
        nested
    }

    fn region(&self, file: &str, start: SourcePosition) -> Option<Handler> {
        let table = self.files.get(file)?;
        Some(table[table.partition_point(|&(boundary, _)| boundary <= start) - 1].1)
    }

    pub fn function(&self, file: &str, start: SourcePosition) -> Option<Id> {
        self.region(file, start).map(|region| region.function)
    }

    pub fn at(&self, location: &Location) -> Result<Option<Id>, AnalysisError> {
        self.region(&location.file, location.start)
            .map(|region| region.target)
            .ok_or_else(|| {
                super::super::internal(&format!(
                    "missing exception handler table for {}",
                    location.file
                ))
            })
    }
}

#[derive(Default)]
pub(super) struct Graph {
    /// The nodes and their side tables: the one owner of node layout.
    pub nodes: Nodes,
    /// Per location and reason, the message every unknown there reports:
    /// the precedence winner among the messages of the rules that report
    /// there (`Graph::offer_message`).
    /// Keyed by place, each message a handle into the nodes' one text table
    /// (V7e), so a message text is stored once however many places offer it.
    messages: FastMap<Place, [Option<Text>; REASONS]>,
    /// The edges, each node's edge lists and the duplicate-edge index: the
    /// one owner of adjacency (`Edges`).
    pub edges: Edges,
    /// The steps edges and search-only relations hold, by handle.
    steps: Steps,
    /// All external thrown slots point here. The incoming escape step names
    /// the actual exit. This terminal holds no values.
    pub thrown_exit: Option<Id>,
    /// The located unknown named by each incoming escape witness.
    pub thrown_sites: FastMap<StepId, Id>,
    pub functions: Vec<Function>,
    pub handlers: Handlers,
    pub calls: Vec<Call>,
    /// Dispatch's existing duplicate index, retained for witness search.
    pub dispatched: FastSet<(usize, usize)>,
    pub authored_calls: usize,
    pub callback_calls: FastSet<usize>,
    /// Calls whose empty callee slot is accounted for by a modeled operation.
    pub summarized_calls: FastSet<usize>,
    /// Calls of the library global's `Array.from` with one to three
    /// ordinary arguments (`BuiltinMethods::new` summarizes them).
    pub array_from_calls: BTreeSet<usize>,
    /// Bindings or receivers a nested function reads or writes.
    pub captured: FastSet<Id>,
    pub conversions: Vec<Conversion>,
    pub deletions: Vec<Deletion>,
    /// Per property read or `delete` value node, its reference evaluation.
    pub references: BTreeMap<Id, ReferenceEvaluation>,
    /// Result slots of property reads/calls guarded by their own ?. token.
    pub optional_evaluations: FastSet<Id>,
    /// IsLooselyEqual excludes known null/undefined even when `void` retains
    /// the public computed origin. Aliases and returns preserve origin identity.
    pub nullish_origins: BTreeSet<Id>,
    conversion_requests: HashSet<(Id, Option<Id>, Location, Option<Id>)>,
    pub properties: Vec<Property>,
    /// HasProperty traversals of `in` (by property operation), with their
    /// key operand slot: they read nothing, but hand the key to a trap.
    pub memberships: BTreeMap<usize, Id>,
    /// InstanceofOperator requires an object RHS before GetMethod; unlike
    /// explicit property reads, these operations cannot box primitives.
    pub instanceof_properties: FastSet<usize>,
    pub resolved_key_names: FastMap<usize, Option<Key>>,
    backings: FastMap<(Id, Id), Id>,
    pub member_operations: FastMap<usize, super::facts::Operation>,
    /// Element keys retained before syntax release: slot, singleton eligibility,
    /// and the key expression location. Literal spellings use Source's owner.
    pub runtime_keys: BTreeMap<usize, (Id, bool, Location)>,
    pub literal_keys: FastMap<Id, Key>,
    pub primitive_kinds: FastMap<Id, super::facts::Primitive>,
    pub unrepresentable_keys: BTreeSet<Id>,
    /// Operations whose name has no exact spelling, each with its own
    /// `unrepresentable_identity` unknown from the facts (row 27).
    pub unrepresentable_operations: BTreeSet<usize>,
    /// Search-only edges for `--sinks`: from a slot that held `origin`, to a
    /// slot `origin` reaches through a relation the solver stores without a
    /// per-origin transfer on that slot (row 21's `new.target`, stored from
    /// the function's own origin). Search crosses one only for an origin its
    /// root holds.
    pub report_edges: BTreeMap<Id, Vec<(Id, Id, StepId)>>,
    /// Search-only origins for `--sources`: the origins a node stands for
    /// without holding them. The summary namespace of non-literal `import()`
    /// (row 18) stands for each module namespace that feeds it; search
    /// reports them through these, never the solver.
    pub report_sources: BTreeMap<Id, Vec<(Id, StepId)>>,
    /// Public changes of owners: a public name (None: arbitrary keys) whose
    /// definitions, data or descriptors changed; creating a slot is none.
    /// Only
    /// `next_public_change` consumes them; they copy a gained own name into
    /// the copies of its owner (`Solver::propagate`) and run no lookup.
    public_changes: VecDeque<(Id, Option<Key>)>,
    /// Private names newly defined on an owner, in definition order: a
    /// private lookup that found none waits for its own (`Solver::propagate`).
    /// Only `next_private_definition` consumes them.
    private_definitions: VecDeque<(Id, Key)>,
    pub initializations: Vec<Initialization>,
    pub private_methods: HashSet<Key>,
    pub private_entries: FastMap<usize, RuntimeEntry>,
    /// ClassDefinitionEvaluation creates private callables before construction.
    /// Declaration projection borrows these slots; this is not installed storage
    /// and cannot establish a receiver brand.
    private_declarations: HashMap<(Id, Key), (Id, Definition)>,
    pub iterations: Vec<Iteration>,
    /// Object spreads, JSX spread attributes and object rests (V4e).
    pub copies: Vec<Copy>,
    /// Defaults of object and array pattern elements (V4e).
    pub pattern_defaults: Vec<PatternDefault>,
    /// Per array literal with a leading ordinary element, its guaranteed
    /// prefix and the values it writes into its elements
    /// (`ArrayLiteral`, `defines_index`).
    pub array_literals: FastMap<Id, ArrayLiteral>,
    /// Arrays whose `length` a store may have written (ArraySetLength),
    /// which may remove elements, or whose elements a summarized method
    /// may remove or move to other indices (`shift`, `pop`, `splice`,
    /// `unshift`, `sort`, `reverse`; `solve/builtin_methods.rs`).
    pub resized: FastSet<Id>,
    /// The `await` and async `return` sites (V4c), in creation order.
    pub resolutions: Vec<Resolution>,
    /// Object literals whose unknown-key field holds a deferral that may be
    /// under any key: a misplaced private member (row 31). The resolution lookups of
    /// `then` and `constructor` count that content (V4c). Lookup only.
    pub any_key_literals: FastSet<Id>,
    /// Module namespace objects (`namespace` origins of ES modules), whose
    /// [[DefineOwnProperty]] and [[Set]] reject every write (ECMA-262
    /// module namespace exotic objects): external code holding one cannot
    /// give it a `then`, so a resolution's lookup ignores its unknown-key
    /// field (V4d). Lookup only.
    pub module_namespaces: FastSet<Id>,
    /// Each `async_result`'s resolution slot: an async function's return
    /// slot, or a literal `import()`'s resolved value (V4c, V4d).
    pub resolution_slots: FastMap<Id, (Id, Option<Id>)>,
    /// Storage that external code holding its owner may read but never
    /// write: an `async_result`'s resolution slot (V4c). Escape links it
    /// outward only.
    read_only: FastSet<Id>,
    /// The origins whose lookup is modeled, by kind.
    pub allocations: FastMap<Id, Allocation>,
    /// MakeConstructor's decision, retained independently of property stores.
    pub constructors: BTreeSet<Id>,
    /// Ordinary-call admission, independent of [[Construct]].
    pub callables: BTreeSet<Id>,
    /// ClassDefinitionEvaluation's class origin and its owned prototype.
    pub classes: FastMap<Id, Class>,
    /// SuperCall uses construction entry without allocating another instance.
    pub super_calls: FastMap<usize, Id>,
    /// MakeSuperPropertyReference: actual receiver slot -> lexical lookup base.
    pub super_lookups: FastMap<Id, Id>,
    pub exports: BTreeSet<Id>,
    pub values: Vec<ValueSet>,
    pub pending: VecDeque<(Id, Id)>,
    /// Edges into unknown nodes, in creation order, for escape propagation.
    pub into_unknowns: Vec<usize>,
    /// Each allocation's storage slots by `Storage`: integer keys, so
    /// FxHash (`crate::hash`). Only looked up, never iterated; `owned` keeps
    /// each owner's slots in creation order.
    storage: FastMap<(Id, Storage), Id>,
    /// The interned key and place of each record a step or a storage lookup
    /// names, made at first use (`RecordIds`).
    record_ids: RecordIds,
    owned: FastMap<Id, Vec<Id>>,
    public_names: FastMap<Id, BTreeSet<Key>>,
    /// Per owner, the one node every public own field of the owner flows
    /// into, made at its first dynamic read (`Graph::own_fields`).
    field_unions: FastMap<Id, Id>,
    /// The fields joined to their owner's union (`Graph::join_union`).
    union_members: FastSet<Id>,
    /// Per owner, the names it gained under which a dynamic walk may need a
    /// child, in order (`Graph::walk_name`).
    walk_names: FastMap<Id, Vec<Key>>,
    prototypes: FastMap<Id, Id>,
    /// Each `{ __proto__: e }`: the slot of `e` and the literal (rows 14
    /// and 15; `Solver::watch_prototype`).
    pub prototype_initializers: Vec<(Id, Id)>,
    /// Per object-literal home of `super` lookups, their lookup bases
    /// (`super_home`).
    super_homes: FastMap<Id, Vec<Id>>,
    descriptors: FastMap<Id, BTreeMap<Option<Key>, Descriptor>>,
    definitions: BTreeSet<(Id, Key)>,
    /// `(owner, key)` definitions that collided (row 28; `collision`).
    collided: BTreeSet<(Id, Option<Key>)>,
    definition_parts: FastMap<Id, Vec<(Option<Key>, Id, Definition)>>,
    pub data_definitions: BTreeSet<(Id, Option<Key>)>,
    /// Located ordinary external boundaries, in creation order. Canonical by
    /// location: implicit-call replay must not manufacture fresh
    /// pseudo-origins indefinitely at the same runtime operation.
    pub boundaries: Vec<Id>,
    /// Per place, its ordinary boundary's node id (32-bit, `narrow`).
    boundary_sites: FastMap<Place, u32>,
    /// Per origin escaped at an exit that is not a boundary, those exits.
    /// Its storage, including storage created later, is exchanged with each.
    /// The members of `boundaries`. Lookup only.
    boundary_set: FastSet<Id>,
    /// Per escaped origin, its hubs. Lookup only.
    hubs: FastMap<HubKey, Hub>,
    /// Per hub node, the hub pair it belongs to. Lookup only.
    hub_owners: FastMap<Id, HubKey>,
    /// The marker of each reason (`marker`), created on first use.
    markers: [Option<Id>; REASONS],
    /// Per full slot, its `too_many_values` unknown and the step of the
    /// edge that gives the slot the unknown's marker (`Graph::admits`).
    full: FastMap<Id, (Id, StepId)>,
    /// Values a full slot turned away, with the slot, for the solver to
    /// send to the slot's unknown (`Solver::reach`). Taken in order.
    pub turned_away: VecDeque<(Id, Id)>,
    /// The first node made after the solver finished: views and
    /// projections a search builds from there on hold every value they are
    /// given (`Graph::admits`). Slots made before keep the limit.
    settled_at: Option<Id>,
    /// Per view or projection that stands for full slots (`copy_outgoing`),
    /// their unknowns and steps, as `full` gives them.
    standing: FastMap<Id, Vec<(Id, StepId)>>,
    /// Per unknown that an operation made from a `too_many_values` marker,
    /// the operand slots that may hold the marker (`Graph::reason_unknown`).
    relays: FastMap<Id, Vec<Id>>,
    /// (origin, exit) direct links and (holder, held) pairs, each linked
    /// once.
    direct_escapes: FastSet<(Id, Id)>,
    held_escapes: FastSet<(HubKey, HubKey)>,
    /// Per escaped origin, the reasons of the exits it escaped to, directly
    /// or through a holder (`Graph::escaped_externally`), as
    /// `marker_reasons` bits; per holder, what it holds.
    escape_reasons: FastMap<HubKey, u8>,
    held_of: FastMap<HubKey, Vec<HubKey>>,
    /// Edges out of outbound hubs, in creation order, for the solver to carry
    /// what already reached their source across them (`Solver::hold`).
    pub outbound_links: Vec<(Id, Id)>,
    /// Test-visible escape links: edges made by escape linking.
    #[cfg(test)]
    pub escape_counts: EscapeCounts,
    /// Test-visible: per slot, how many values were offered to it
    /// (`Graph::include`), stored or not.
    #[cfg(test)]
    pub offered: FastMap<Id, usize>,
    pub immutable_bindings: BTreeSet<Id>,
    /// The key class of each `computed` origin whose operator has a narrower
    /// one than any string (`possible_key`).
    pub key_classes: FastMap<Id, KeyClass>,
    /// The exact values of a tagged template's string pieces, cooked and raw.
    pub exact_keys: FastMap<Id, Vec<Key>>,
    /// Per key operand slot, the slot of the values ToPropertyKey may pass
    /// on: the operand's primitives and its conversion hooks' returns.
    pub key_values: FastMap<Id, Id>,
    /// The key operand of each exact operation whose key is a literal
    /// element or computed name: spelled at collection, still evaluated.
    pub key_operands: FastMap<usize, Id>,
    /// Definitions that exist before any code can reach their owner: an
    /// object literal's own members, a class's methods and accessors, and
    /// MakeConstructor's properties (`guaranteed`).
    definite: HashSet<(Id, Key)>,
    /// Per owner, the keys a `delete` may remove from it, and whether it may
    /// remove any key.
    deleted: FastMap<Id, (BTreeSet<Key>, bool)>,
    /// Origins whose storage became linked to escape hubs, in order, for the
    /// solver's escape replay.
    pub escapes: Vec<Id>,
}
/// External consumers of an uncaught exception.
pub(super) enum ThrownExit {
    File,
    AsyncFunction,
    EscapedFunction,
    ExternalEntry(Id),
}

impl Graph {
    pub fn is_source_call(&self, call: usize) -> bool {
        call < self.authored_calls || self.callback_calls.contains(&call)
    }

    /// ECMA-262 ScriptEvaluation, ThrowStatement and HostPromiseRejectionTracker.
    /// External callers and the host can receive an abrupt completion here.
    /// A search needs one witness that it can leave. Storage escape is
    /// handled once per origin arriving at the shared terminal (Solver::cross).
    pub fn escape_thrown(&mut self, thrown: Id, consumer: ThrownExit) {
        let exit = match self.thrown_exit {
            Some(exit) => exit,
            None => {
                let exit = self.node(
                    site("thrown_exit", None, None, self.location(thrown)),
                    Report::Internal,
                );
                self.thrown_exit = Some(exit);
                exit
            }
        };
        let unknown = match consumer {
            ThrownExit::ExternalEntry(unknown) => unknown,
            ThrownExit::File => self.unknown(
                self.location(thrown),
                "external_code",
                "an uncaught top-level exception reaches the host",
            ),
            ThrownExit::AsyncFunction => self.unknown(
                self.location(thrown),
                "external_code",
                "the host may receive an unhandled rejection from this async function",
            ),
            ThrownExit::EscapedFunction => self.unknown(
                self.location(thrown),
                "external_code",
                "the function can throw to external code",
            ),
        };
        let witness = self.step_id(node_step(StepName::Escape, unknown));
        self.thrown_sites.insert(witness, unknown);
        self.link(thrown, exit, Some(witness), Filter::All);
    }

    #[cfg(test)]
    pub fn storage_counts(&self) -> serde_json::Value {
        // Exact retained collection lengths; direct vector capacity bytes are
        // not allocator usage, nested allocation bytes, or process RSS.
        let bytes = self.nodes.capacity_bytes()
            + self.edges.node_capacity_bytes()
            + self.values.capacity() * std::mem::size_of::<ValueSet>();
        let collections = [
            ("nodes", self.nodes.len()),
            ("node_text", self.nodes.text_count()),
            ("edges", self.edges.len()),
            ("outgoing", self.edges.nodes()),
            ("incoming", self.edges.nodes()),
            ("functions", self.functions.len()),
            ("calls", self.calls.len()),
            ("conversions", self.conversions.len()),
            ("deletions", self.deletions.len()),
            ("references", self.references.len()),
            ("optional_evaluations", self.optional_evaluations.len()),
            ("nullish_origins", self.nullish_origins.len()),
            ("conversion_requests", self.conversion_requests.len()),
            ("properties", self.properties.len()),
            ("instanceof_properties", self.instanceof_properties.len()),
            ("resolved_key_names", self.resolved_key_names.len()),
            ("backings", self.backings.len()),
            ("member_operations", self.member_operations.len()),
            ("runtime_keys", self.runtime_keys.len()),
            ("literal_keys", self.literal_keys.len()),
            ("primitive_kinds", self.primitive_kinds.len()),
            ("unrepresentable_keys", self.unrepresentable_keys.len()),
            ("public_changes", self.public_changes.len()),
            ("private_definitions", self.private_definitions.len()),
            ("initializations", self.initializations.len()),
            ("private_methods", self.private_methods.len()),
            ("private_entries", self.private_entries.len()),
            ("private_declarations", self.private_declarations.len()),
            ("iterations", self.iterations.len()),
            ("copies", self.copies.len()),
            ("pattern_defaults", self.pattern_defaults.len()),
            ("resolutions", self.resolutions.len()),
            ("read_only", self.read_only.len()),
            ("allocations", self.allocations.len()),
            ("constructors", self.constructors.len()),
            ("callables", self.callables.len()),
            ("classes", self.classes.len()),
            ("super_calls", self.super_calls.len()),
            ("super_lookups", self.super_lookups.len()),
            ("exports", self.exports.len()),
            ("values", self.values.len()),
            ("pending", self.pending.len()),
            ("into_unknowns", self.into_unknowns.len()),
            ("parallel", self.edges.pairs()),
            ("storage", self.storage.len()),
            ("owned", self.owned.len()),
            ("public_names", self.public_names.len()),
            ("field_unions", self.field_unions.len()),
            ("prototypes", self.prototypes.len()),
            ("descriptors", self.descriptors.len()),
            ("definitions", self.definitions.len()),
            ("definition_parts", self.definition_parts.len()),
            ("data_definitions", self.data_definitions.len()),
            ("boundaries", self.boundaries.len()),
            ("boundary_sites", self.boundary_sites.len()),
            ("boundary_set", self.boundary_set.len()),
            ("hubs", self.hubs.len()),
            ("hub_owners", self.hub_owners.len()),
            ("direct_escapes", self.direct_escapes.len()),
            ("held_escapes", self.held_escapes.len()),
            ("immutable_bindings", self.immutable_bindings.len()),
        ]
        .iter()
        .map(|&(name, count)| (name.to_owned(), serde_json::json!(count)))
        .collect::<serde_json::Map<_, _>>();
        serde_json::json!({
            "dense_vector_capacity_bytes": bytes,
            "collections": collections,
        })
    }

    pub fn kind(&self, node: Id) -> &str {
        self.nodes.kind(node)
    }
    pub fn set_kind(&mut self, node: Id, kind: &str) {
        self.nodes.set_kind(node, kind);
    }
    pub fn set_role(&mut self, node: Id, role: &str) {
        self.nodes.set_site_role(node, role);
    }
    /// Whether `node` is reported, and as what.
    pub fn report(&self, node: Id) -> Report {
        self.nodes.report(node)
    }
    pub fn set_report(&mut self, node: Id, report: Report) {
        self.nodes.set_report(node, report);
    }
    /// The public record of an unknown as it was made (its own message, an
    /// empty path), built on demand: for search and tests. Semantic readers
    /// ask `is_unknown` and `reason`, which build nothing.
    pub fn node_unknown(&self, node: Id) -> Option<Unknown> {
        self.nodes.unknown(node)
    }
    /// Whether `node` is an unknown or a marker.
    pub fn is_unknown(&self, node: Id) -> bool {
        self.reason(node).is_some()
    }
    pub fn location(&self, node: Id) -> Location {
        self.nodes.location(node)
    }
    pub fn compare_locations(&self, a: Id, b: Id) -> Ordering {
        self.nodes.compare_locations(a, b)
    }
    /// Witness ties use the public Site tuple, then stable node ID. Compare
    /// borrowed fields so search does not reconstruct records while sorting.
    pub fn compare_sites(&self, a: Id, b: Id) -> Ordering {
        self.nodes.compare_sites(a, b)
    }
    /// Reconstruct an owned public record at the query boundary or when a
    /// derived storage Site is required. Semantic readers borrow individual
    /// fields; producers still submit complete Sites through node().
    pub fn site(&self, node: Id) -> Site {
        self.nodes.site(node)
    }

    /// Deduplicate ToPrimitive requests by operand and evaluation site. A
    /// logical assignment's GetValue and PutValue share one ToPropertyKey hint;
    /// ArraySetLength's repeated numeric conversions share one may-call site.
    pub fn convert(
        &mut self,
        operand: Id,
        opposite: Option<Id>,
        location: Location,
        result: Option<Id>,
    ) {
        if !self
            .conversion_requests
            .insert((operand, opposite, location.clone(), result))
        {
            return;
        }
        self.conversions.push(Conversion {
            operand,
            result,
            opposite,
            location,
        });
    }
    /// ECMA-262 IsLooselyEqual: object conversion is possible when the
    /// opposite value is a non-nullish primitive, or externally unknown.
    pub fn permits_equality_conversion(&self, origin: Id) -> bool {
        self.is_unknown(origin) || self.primitive(origin) && !self.nullish_origins.contains(&origin)
    }
    /// ECMA-262 ToPrimitive: computed values and symbols are primitives;
    /// literals are primitive except RegExp. Unknowns are never primitives.
    pub fn primitive(&self, origin: Id) -> bool {
        !self.is_unknown(origin)
            && !self.allocations.contains_key(&origin)
            && matches!(self.kind(origin), "computed" | "symbol" | "literal")
    }
    pub fn node(&mut self, site: Site, report: Report) -> Id {
        let id = self.nodes.push(site, report);
        self.added(id, report)
    }
    /// The graph's part of a node `Nodes` just made: its edge lists and
    /// value set, and an origin's own value.
    fn added(&mut self, id: Id, report: Report) -> Id {
        self.edges.add_node();
        self.values.push(ValueSet::default());
        if report == Report::Origin {
            self.include(id, id);
        }
        id
    }
    /// A node that presents solved slots to a search, such as a root over
    /// several bindings.
    pub fn view(&mut self, site: Site) -> Id {
        self.node(site, Report::Internal)
    }
    /// Distinct arbitrary-key storage, never an authored string identity.
    pub fn unknown_key(&mut self, owner: Id) -> Id {
        self.storage(owner, Storage::UnknownKey)
    }
    /// Public OrdinaryGet candidates only: never internal links, descriptor
    /// callables, or generated backing. Descriptors are invoked by the solver.
    pub fn public_keys(&self, owner: Id) -> BTreeSet<Key> {
        self.public_names
            .get(&owner)
            .map(|names| {
                names
                    .iter()
                    .filter(|key| !key.is_private())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }
    /// Whether `owner` has an own property `key`: a definition, own data a
    /// store or definition made, a descriptor or a collision. A slot that a
    /// read reserved is none, so a copy does not copy it (V4p-1).
    pub fn own_property(&self, owner: Id, key: &Key) -> bool {
        self.defined(owner, key)
            || self.has_own_data(owner, key)
            || self.descriptor(owner, key).is_some()
            || self.collided(owner, key)
    }
    /// Whether `key` is one of the own names of `owner`.
    pub fn has_public_name(&self, owner: Id, key: &Key) -> bool {
        self.public_names
            .get(&owner)
            .is_some_and(|names| names.contains(key))
    }
    /// Add `key` to the own names of `owner`.
    fn add_public_name(&mut self, owner: Id, key: &Key) {
        if !self
            .public_names
            .get(&owner)
            .is_some_and(|names| names.contains(key))
        {
            self.public_names
                .entry(owner)
                .or_default()
                .insert(key.to_owned());
            if !key.is_private() && super::facts::special_names().any(|name| key.is_text(name)) {
                self.walk_name(owner, key);
            }
        }
    }
    /// The one node every public own data field of `owner` flows into: the
    /// own properties it has (`Graph::own_property`), and each it gains
    /// later (`Graph::join_union`). A dynamic-key load reads it once per
    /// operation and owner (`Solver::dynamic_access`), so a name the owner
    /// gains after the load first ran reaches it along an edge, and the load
    /// never runs again for it. A slot that a read only reserved does not
    /// join it (V4p-1). Elements, the unknown-key field and private names
    /// are not fields here; the load reads the first two itself.
    pub fn own_fields(&mut self, owner: Id) -> Id {
        if let Some(&union) = self.field_unions.get(&owner) {
            return union;
        }
        let location = self.location(owner);
        let union = self.node(site("fields", None, None, location), Report::Internal);
        self.field_unions.insert(owner, union);
        let names: Vec<Key> = self
            .public_names
            .get(&owner)
            .map(|names| {
                names
                    .iter()
                    .filter(|key| !key.is_private())
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        for key in names {
            self.join_union(owner, &key);
        }
        union
    }
    /// Join the field `key` of `owner` to the owner's union, once it is an
    /// own property and has a field and the union exists. Called where each
    /// of the three becomes true: the union's creation, a field's creation
    /// (`Graph::storage`) and a change of the name's own state
    /// (`Graph::redefine`).
    fn join_union(&mut self, owner: Id, key: &Key) {
        let Some(&union) = self.field_unions.get(&owner) else {
            return;
        };
        // An own `__proto__` field is read under a dynamic key only where
        // the key may spell it (`Solver::dynamic_access`, row 14).
        if key.is_private() || key == proto_key() || !self.own_property(owner, key) {
            return;
        }
        let Some(&field) = self
            .steps
            .keys
            .find(key)
            .and_then(|key| self.storage.get(&(owner, Storage::Field(key))))
        else {
            return;
        };
        if self.union_members.insert(field) {
            self.edge(field, union, None);
        }
    }
    /// The names whose fields joined `owner`'s union (tests).
    #[cfg(test)]
    pub fn union_keys(&self, owner: Id) -> Vec<Key> {
        let Some(names) = self.public_names.get(&owner) else {
            return Vec::new();
        };
        names
            .iter()
            .filter(|key| {
                self.steps
                    .keys
                    .find(key)
                    .and_then(|key| self.storage.get(&(owner, Storage::Field(key))))
                    .is_some_and(|field| self.union_members.contains(field))
            })
            .cloned()
            .collect()
    }
    /// An own data property that an allocation creates with its object, such
    /// as RegExpAlloc's `lastIndex` or a template object's `raw`: own data
    /// from the start (`Graph::own_property`), so copies and dynamic loads
    /// take it. Returns its field, which the caller initializes.
    pub fn initial_data(&mut self, owner: Id, key: &Key) -> Id {
        self.data_definitions.insert((owner, Some(key.to_owned())));
        self.field(owner, key)
    }
    /// The existing own data storage of `owner` under `key` (None: its
    /// unknown-key field), without making any.
    pub fn existing_storage(&self, owner: Id, key: Option<&Key>) -> Option<Id> {
        let storage = match key {
            // An array's element key names its shared elements slot, which
            // exists apart from any spelling of the key, so it is classified
            // before the key's handle is needed (`Graph::elements_key`).
            Some(key) if self.elements_key(owner, || key) => Storage::Elements,
            // Any other key names a field, which only an interned key has.
            Some(key) => Storage::Field(self.steps.keys.find(key)?),
            None => Storage::UnknownKey,
        };
        self.storage.get(&(owner, storage)).copied()
    }
    /// The elements slot of the array `owner`, if one was made.
    pub fn existing_elements(&self, owner: Id) -> Option<Id> {
        self.storage.get(&(owner, Storage::Elements)).copied()
    }
    /// The one exact `(origin, key)` field, located at its owning allocation.
    pub fn field<'k>(&mut self, owner: Id, key: impl Into<StepKey<'k>>) -> Id {
        let key = self.key_id(key.into());
        self.storage(owner, self.data_storage(owner, key))
    }
    /// OrdinarySetWithOwnDescriptor creates writable own data after checking
    /// the actual receiver's descriptor. Reserving a read slot does not do this.
    pub fn store_field(&mut self, owner: Id, key: &Key) -> Id {
        if self.data_definitions.insert((owner, Some(key.to_owned()))) {
            self.redefine(owner, Some(key));
        }
        self.field(owner, key)
    }
    /// A change of an own property's definition, data or descriptor state
    /// is a public change of its owner; a private name's is not.
    fn redefine(&mut self, owner: Id, key: Option<&Key>) {
        if !key.is_some_and(Key::is_private) {
            self.public_changes.push_back((owner, key.cloned()));
        }
        if let Some(key) = key {
            self.join_union(owner, key);
        }
    }
    /// The oldest public change.
    pub fn next_public_change(&mut self) -> Option<(Id, Option<Key>)> {
        self.public_changes.pop_front()
    }
    /// The oldest private name newly defined on its owner.
    pub fn next_private_definition(&mut self) -> Option<(Id, Key)> {
        self.private_definitions.pop_front()
    }
    /// Explicit definitions shadow inherited stores under the reviewed model.
    /// Candidate data stores are recorded separately: another prototype branch
    /// may still invoke a setter on this same receiver.
    fn record_own_definition(&mut self, owner: Id, key: &Key) {
        if self.definitions.insert((owner, key.to_owned())) {
            if key.is_private() {
                self.private_definitions.push_back((owner, key.to_owned()));
            }
            self.redefine(owner, Some(key));
        }
        self.add_public_name(owner, key);
    }
    /// The same Part V numeric-key classification used by property operations
    /// also applies when DefineField receives an array replacement object.
    fn data_storage(&self, owner: Id, key: KeyId) -> Storage {
        if self.elements_key(owner, || self.steps.keys.get(key)) {
            Storage::Elements
        } else {
            Storage::Field(key)
        }
    }
    /// Whether `key` addresses the elements of the array `owner`: the one
    /// owner of that classification, which `data_storage` and
    /// `existing_storage` share. It reads the key itself, never its handle,
    /// so a key that was never interned is classified as one that was. The
    /// key is fetched only for an array owner, so the reads and copies of
    /// every other owner do no more than the allocation probe.
    fn elements_key<'k>(&self, owner: Id, key: impl FnOnce() -> &'k Key) -> bool {
        self.allocations.get(&owner) == Some(&Allocation::Array)
            && super::facts::lookup(key(), Access::Store, false).1 == Member::Elements
    }
    /// Part V's OrdinaryGet storage rule: every exact data-field read also
    /// consults unknown-key stores. This includes GetPrototypeFromConstructor
    /// and ClassDefinitionEvaluation's implicit reads of `prototype`.
    /// Return both slots so semantic consumers can watch unfiltered arrivals.
    pub fn read_field<'k>(
        &mut self,
        owner: Id,
        key: impl Into<StepKey<'k>>,
        target: Id,
        at: StepAt<'_>,
        filter: Filter,
    ) -> [Id; 2] {
        let key = self.key_id(key.into());
        let field = self.field(owner, key);
        self.transfer(
            field,
            target,
            Some(field_step(StepName::FieldLoad, key, at)),
            filter,
        );
        let unknown = if self.key_of(key).is_private() {
            field
        } else {
            self.read_unknown_key(owner, target, at, filter)
        };
        [field, unknown]
    }
    /// The arbitrary-key contribution to [[Get]], including descriptor,
    /// element and language-created property reads handled by the solver.
    pub fn read_unknown_key(
        &mut self,
        owner: Id,
        target: Id,
        at: StepAt<'_>,
        filter: Filter,
    ) -> Id {
        let unknown = self.unknown_key(owner);
        self.transfer(
            unknown,
            target,
            Some(step(StepName::UnknownKeyLoad, at)),
            filter,
        );
        unknown
    }
    /// DefineField / TypeScript transformPropertyWorker creates configurable
    /// own data properties. Language-created nonconfigurable keys cannot be
    /// replaced that way; legacy function descriptor behavior remains staged.
    /// This is a boundary on definitions, distinct from OrdinarySet admission.
    pub fn definition_boundary(&self, owner: Id, key: Option<&Key>) -> Option<&'static str> {
        match self.allocations.get(&owner) {
            Some(Allocation::Class) if key.is_none() || key == Some(&Key::from("prototype")) => {
                Some("definition may replace the nonconfigurable class prototype property")
            }
            Some(Allocation::RegExp)
                if key.is_none() || key == Some(&Key::from(super::facts::REGEXP_LAST_INDEX)) =>
            {
                Some("definition may replace the nonconfigurable RegExp lastIndex property")
            }
            Some(Allocation::Array)
                if key.is_none()
                    || key.is_some_and(|key| {
                        super::facts::lookup(key, Access::Store, false).1 == Member::ArrayLength
                    }) =>
            {
                Some("definition may replace the nonconfigurable array length property")
            }
            Some(Allocation::Function)
                if key.is_none()
                    || key.is_some_and(|key| key.is_text("caller") || key.is_text("arguments"))
                    || key == Some(&Key::from("prototype"))
                        && self.constructors.contains(&owner) =>
            {
                Some(
                    "definition may replace a nonconfigurable function property; legacy descriptor behavior is deferred",
                )
            }
            _ => None,
        }
    }
    /// OrdinaryDefineOwnProperty candidates are monotone. Incompatible
    /// descriptors cannot be ordered by this graph, so retain their transfers
    /// and report replacement uncertainty instead of choosing a winner.
    fn definition_part(
        &mut self,
        owner: Id,
        key: Option<&Key>,
        identity: Id,
        part: Definition,
        at: StepAt<'_>,
    ) {
        let parts = self.definition_parts.entry(owner).or_default();
        let entry = (key.cloned(), identity, part);
        if parts.contains(&entry) {
            return;
        }
        let collision = parts.iter().any(|(other_key, other, other_part)| {
            *other != identity
                && (other_key.as_ref() == key
                    || !key.is_some_and(Key::is_private)
                        && !other_key.as_ref().is_some_and(Key::is_private)
                        && (key.is_none() || other_key.is_none()))
                && !matches!(
                    (part, *other_part),
                    (Definition::Getter, Definition::Setter)
                        | (Definition::Setter, Definition::Getter)
                )
                && (part != Definition::Data
                    || *other_part != Definition::Data
                    || matches!(
                        self.allocations.get(&owner),
                        Some(Allocation::Class | Allocation::ClassPrototype)
                    ))
        });
        parts.push(entry);
        // A collision the facts already recorded has its unknown.
        if collision && !self.collided.contains(&(owner, key.cloned())) {
            self.collision(owner, key, self.located(at), "colliding property definitions require descriptor replacement ordering; descriptor candidates are retained");
        }
    }
    /// Row 28: a definition whose descriptor order the model cannot decide
    /// (a collision, a nonconfigurable redefinition, data replacing an
    /// accessor) keeps every candidate, and one unknown at the definition is
    /// exchanged with the colliding `(owner, key)` data field only, or with
    /// the owner's unknown-key field for a key that is not known. Reads of
    /// that key consult the field even beside accessors (`collided`).
    pub fn collision(
        &mut self,
        owner: Id,
        key: Option<&Key>,
        location: Location,
        message: &str,
    ) -> Id {
        let unknown = self.unknown(location.clone(), "unsupported_semantic_form", message);
        let field = match key {
            Some(key) => self.field(owner, key),
            None => self.unknown_key(owner),
        };
        if self.collided.insert((owner, key.cloned())) {
            self.redefine(owner, key);
        }
        let witness = Some(step(StepName::Escape, &location));
        self.edge(unknown, field, witness);
        self.edge(field, unknown, witness);
        unknown
    }
    /// Whether a definition of `key` on `owner` collided (row 28).
    pub fn collided(&self, owner: Id, key: &Key) -> bool {
        self.collided.contains(&(owner, Some(key.clone())))
    }
    /// Define one collision-free own member. Accessor callable slots join
    /// ownership traversal, but never the data field read by [[Get]].
    pub fn define(
        &mut self,
        owner: Id,
        key: &Key,
        value: Id,
        definition: Definition,
        at: StepAt<'_>,
    ) -> OwnProperty {
        self.define_key(owner, Some(key), value, definition, at);
        Self::field_property(owner, key, false)
    }
    /// PropertyDefinitionEvaluation uses separate accessor and unknown data
    /// storage even when the public key is not known.
    pub fn define_key(
        &mut self,
        owner: Id,
        key: Option<&Key>,
        value: Id,
        definition: Definition,
        at: StepAt<'_>,
    ) {
        // ArraySetLength converts a present [[Value]] before validating the
        // descriptor. DefineField may then fail on configurable: true. Accessor
        // definitions have no [[Value]] and must not invoke these hooks.
        if definition == Definition::Data
            && self.allocations.get(&owner) == Some(&Allocation::Array)
            && (key.is_none()
                || key.is_some_and(|key| {
                    super::facts::lookup(key, Access::Store, false).1 == Member::ArrayLength
                }))
        {
            self.convert(value, None, self.located(at), None);
        }
        if let Some(message) = self.definition_boundary(owner, key) {
            self.collision(owner, key, self.located(at), message);
            if key.is_some() {
                return;
            }
        }
        self.definition_part(owner, key, value, definition, at);
        self.install_definition(owner, key, value, definition, at, true);
    }
    /// MakeConstructor creates replaceable initial properties, not competing
    /// authored definitions. Later definitions can replace this initial shape.
    pub fn define_intrinsic(
        &mut self,
        owner: Id,
        key: &Key,
        value: Id,
        definition: Definition,
        at: StepAt<'_>,
    ) {
        self.definite(owner, key);
        self.install_definition(owner, Some(key), value, definition, at, false);
    }
    /// An authored data definition is also a possible own data branch
    /// (`has_own_data`); a MakeConstructor intrinsic is not.
    fn install_definition(
        &mut self,
        owner: Id,
        key: Option<&Key>,
        value: Id,
        definition: Definition,
        at: StepAt<'_>,
        authored: bool,
    ) {
        if let Some(key) = key {
            self.record_own_definition(owner, key);
        }
        let slot = match definition {
            Definition::Data => {
                // DefineField / OrdinaryDefineOwnProperty can replace an
                // existing accessor on a constructor's replacement receiver.
                // Keep candidate transfers; the collision's unknown exchanges
                // with the (owner, key) field (row 28).
                if self
                    .descriptors_for(owner, key)
                    .iter()
                    .any(|d| d.getter.is_some() || d.setter.is_some() || !d.backing.is_empty())
                {
                    self.collision(owner, key, self.located(at), "data definition replaces an existing accessor descriptor on the actual receiver; descriptor replacement is deferred");
                }
                match key {
                    Some(key) => self.field(owner, key),
                    None => self.unknown_key(owner),
                }
            }
            Definition::Getter | Definition::Setter => {
                let id = key.map(|key| self.steps.keys.intern(key));
                let slot = self.storage(owner, Storage::Accessor(id, definition));
                if let Some(key) = key
                    && !key.is_private()
                    && !self
                        .descriptors
                        .get(&owner)
                        .is_some_and(|descriptors| descriptors.contains_key(&Some(key.clone())))
                {
                    self.walk_name(owner, key);
                }
                let descriptor = self
                    .descriptors
                    .entry(owner)
                    .or_default()
                    .entry(key.cloned())
                    .or_default();
                match definition {
                    Definition::Getter => descriptor.getter = Some(slot),
                    Definition::Setter => descriptor.setter = Some(slot),
                    Definition::Data => unreachable!(),
                }
                slot
            }
        };
        if definition == Definition::Data
            && key.is_none()
            && self.allocations.get(&owner) == Some(&Allocation::Array)
        {
            let elements = self.elements(owner);
            self.edge(value, elements, Some(step(StepName::ElementsStore, at)));
        }
        let witness = if self.kind(slot) == "elements" {
            step(StepName::ElementsStore, at)
        } else {
            match key {
                Some(key) => field_step(StepName::FieldStore, key, at),
                None => step(StepName::UnknownKeyStore, at),
            }
        };
        self.edge(value, slot, Some(witness));
        if authored && definition == Definition::Data {
            self.data_definitions.insert((owner, key.cloned()));
        }
        self.redefine(owner, key);
    }
    /// TypeScript transformAutoAccessor: generated redirectors are transfers,
    /// not authored function origins. The declaration identity keeps distinct
    /// backing fields separate even when their public keys are identical.
    pub fn define_auto(
        &mut self,
        owner: Id,
        key: &Key,
        identity: Id,
        fixed: Option<Id>,
        receiver: Id,
        instances: bool,
    ) -> OwnProperty {
        if !key.is_private() {
            self.define_auto_key(owner, Some(key), identity, fixed);
        }
        OwnProperty {
            owner: receiver,
            key: Some(key.to_owned()),
            instances,
            backing: Some(identity),
            runtime: None,
        }
    }
    pub fn define_auto_key(
        &mut self,
        owner: Id,
        key: Option<&Key>,
        identity: Id,
        fixed: Option<Id>,
    ) {
        if let Some(message) = self.definition_boundary(owner, key) {
            self.collision(owner, key, self.location(identity), message);
            if key.is_some() {
                return;
            }
        }
        let at = StepAt::Node(identity);
        self.definition_part(owner, key, identity, Definition::Getter, at);
        self.definition_part(owner, key, identity, Definition::Setter, at);
        if let Some(key) = key {
            self.record_own_definition(owner, key);
            // The getter and setter pair is a class accessor definition, made
            // before any code reaches the prototype or class.
            if !key.is_private() {
                self.definite(owner, key);
            }
        }
        if let Some(key) = key
            && !key.is_private()
            && !self
                .descriptors
                .get(&owner)
                .is_some_and(|descriptors| descriptors.contains_key(&Some(key.clone())))
        {
            self.walk_name(owner, key);
        }
        let descriptor = self
            .descriptors
            .entry(owner)
            .or_default()
            .entry(key.cloned())
            .or_default();
        if !descriptor.backing.contains(&(identity, fixed)) {
            descriptor.backing.push((identity, fixed));
            self.redefine(owner, key);
        }
    }
    pub fn backing(&mut self, owner: Id, identity: Id, key: &Key) -> Id {
        self.backing_key(owner, identity, Some(key))
    }
    /// The backing slot `backing_key` made for `(owner, identity)`, if any.
    pub fn backing_slot(&self, owner: Id, identity: Id) -> Option<Id> {
        self.backings.get(&(owner, identity)).copied()
    }
    pub fn backing_key(&mut self, owner: Id, identity: Id, key: Option<&Key>) -> Id {
        if let Some(&slot) = self.backings.get(&(owner, identity)) {
            return slot;
        }
        let id = key.map(|key| self.steps.keys.intern(key));
        let slot = self.storage(owner, Storage::Backing(identity, id));
        self.backings.insert((owner, identity), slot);
        slot
    }
    pub fn field_property(owner: Id, key: &Key, instances: bool) -> OwnProperty {
        OwnProperty {
            owner,
            key: Some(key.to_owned()),
            instances,
            backing: None,
            runtime: None,
        }
    }
    /// The field `key` of every object `owner`'s slot holds, as a selection
    /// projects it (`property_root`).
    pub fn instance_field(owner: Id, key: Key) -> OwnProperty {
        OwnProperty {
            owner,
            key: Some(key),
            instances: true,
            backing: None,
            runtime: None,
        }
    }
    pub fn runtime_property(
        owner: Id,
        runtime: usize,
        instances: bool,
        backing: Option<Id>,
    ) -> OwnProperty {
        OwnProperty {
            owner,
            key: None,
            instances,
            backing,
            runtime: Some(runtime),
        }
    }
    /// Explicit own definition, distinct from a candidate data store or a
    /// field slot reserved by a read. Only this state stops prototype stores.
    pub fn defined(&self, owner: Id, key: &Key) -> bool {
        self.definitions.contains(&(owner, key.to_owned()))
    }
    /// A possible own data branch, including ordinary stores. This admits
    /// further data transfers without pruning alternative inherited setters.
    pub fn has_own_data(&self, owner: Id, key: &Key) -> bool {
        self.data_definitions
            .contains(&(owner, Some(key.to_owned())))
    }
    pub fn descriptor(&self, owner: Id, key: &Key) -> Option<Descriptor> {
        self.descriptors
            .get(&owner)
            .and_then(|descriptors| descriptors.get(&Some(key.to_owned())))
            .cloned()
    }
    pub fn unknown_descriptor(&self, owner: Id) -> Option<Descriptor> {
        self.descriptors
            .get(&owner)
            .and_then(|descriptors| descriptors.get(&None))
            .cloned()
    }
    /// Record that `owner` gained `key`, a name under which a dynamic walk
    /// may need an exact child: a special spelling (`facts::special_names`)
    /// or a public descriptor's key.
    fn walk_name(&mut self, owner: Id, key: &Key) {
        self.walk_names
            .entry(owner)
            .or_default()
            .push(key.to_owned());
    }
    /// The names a dynamic walk may need a child for (`Graph::walk_name`)
    /// that `owner` gained after its first `seen`, in the order it gained
    /// them, and how many it has: each is examined once per walk
    /// (`Solver::complete_walks`).
    pub fn walk_names_since(&self, owner: Id, seen: usize) -> (&[Key], usize) {
        let names = self.walk_names.get(&owner).map_or(&[][..], Vec::as_slice);
        (names.get(seen..).unwrap_or(&[]), names.len())
    }
    pub fn descriptors_for(&self, owner: Id, key: Option<&Key>) -> Vec<Descriptor> {
        let Some(descriptors) = self.descriptors.get(&owner) else {
            return Vec::new();
        };
        match key {
            None => descriptors
                .iter()
                .filter(|(key, _)| !key.as_ref().is_some_and(Key::is_private))
                .map(|(_, value)| value.clone())
                .collect(),
            Some(key) => {
                let mut found = Vec::new();
                if let Some(descriptor) = descriptors.get(&Some(key.to_owned())) {
                    found.push(descriptor.clone());
                }
                if !key.is_private()
                    && let Some(descriptor) = descriptors.get(&None)
                {
                    found.push(descriptor.clone());
                }
                found
            }
        }
    }
    /// ClassDefinitionEvaluation creates private callables before installing
    /// them on receivers. Retain only their projection, never an extra brand.
    pub fn private_declaration(&mut self, owner: Id, key: &Key, value: Id, definition: Definition) {
        let entry = self
            .private_declarations
            .entry((owner, key.clone()))
            .or_insert((value, definition));
        if definition != Definition::Setter {
            *entry = (value, definition);
        }
    }

    /// Project an own property's readable value after solving. OrdinaryGet
    /// reads data or the getter's return, and yields implicit undefined for
    /// a setter-only descriptor. Borrow the solved slot with field metadata:
    /// no Get, call, receiver, export reachability or prototype lookup is added.
    /// Reusing the slot preserves receiver filtering, and avoids reporting the getter return as a destination of itself.
    pub fn property_root(
        &mut self,
        property: &OwnProperty,
        control: &Control,
        sinks: bool,
    ) -> Result<(Id, Site), AnalysisError> {
        let OwnProperty {
            owner,
            key,
            instances,
            backing,
            runtime,
        } = property;
        if let Some(index) = runtime {
            let key = self.resolved_key_names.get(index).cloned().flatten();
            return self.project_property(property, key, control, sinks);
        }
        let key = key
            .as_ref()
            .ok_or_else(|| super::super::internal("exact declaration has no key"))?;
        if let Some(&(value, definition)) = self.private_declarations.get(&(*owner, key.clone())) {
            let site = self.property_site(property, Some(key.clone()));
            let root = match definition {
                Definition::Data => value,
                Definition::Getter => {
                    self.functions
                        .iter()
                        .find(|f| f.origin == value)
                        .ok_or_else(|| super::super::internal("private getter lacks its callable"))?
                        .returns
                }
                Definition::Setter => self.node(site.clone(), Report::Internal),
            };
            return Ok((root, site));
        }
        if !*instances
            && backing.is_none()
            && (self.unknown_descriptor(*owner).is_some()
                || self.descriptor(*owner, key).is_some()
                    && self.data_definitions.contains(&(*owner, Some(key.clone()))))
        {
            return self.project_property(property, Some(key.clone()), control, sinks);
        }
        if *instances {
            return self.project_property(property, Some(key.clone()), control, sinks);
        }
        let site = self.owned_site(*owner, "field", Some(key.clone()));
        let root = if let Some(identity) = backing {
            self.backing(*owner, *identity, key)
        } else {
            match self.descriptor(*owner, key) {
                None => self.field(*owner, key),
                Some(Descriptor { getter: None, .. }) => {
                    // Implicit undefined has no origin and no graph edges.
                    self.node(site.clone(), Report::Internal)
                }
                Some(Descriptor {
                    getter: Some(getter),
                    ..
                }) => {
                    let returns: Vec<_> = self
                        .functions
                        .iter()
                        .filter(|function| self.values[getter].contains(function.origin))
                        .map(|f| f.returns)
                        .collect();
                    match returns.as_slice() {
                        [root] => *root,
                        _ => {
                            let root = self.view(site.clone());
                            for from in returns {
                                control.check().map_err(super::super::resource_failure)?;
                                if sinks {
                                    for origin in self.values[from].clone() {
                                        self.include(root, origin);
                                    }
                                    self.copy_outgoing(from, root);
                                } else {
                                    self.edge(from, root, None);
                                }
                            }
                            root
                        }
                    }
                }
            }
        };
        if !key.is_private()
            && let Some(&unknown) = self.storage.get(&(*owner, Storage::UnknownKey))
            && !self.values[unknown].is_empty()
        {
            // A projection, not a write into the exact field. Copy existing
            // outgoing relationships for sinks without reporting the
            // selected field as its own destination.
            let projection = self.node(site.clone(), Report::Internal);
            for source in [root, unknown] {
                if sinks {
                    for origin in self.values[source].clone() {
                        self.include(projection, origin);
                    }
                    self.copy_outgoing(source, projection);
                } else {
                    self.edge(source, projection, None);
                }
            }
            return Ok((projection, site));
        }
        Ok((root, site))
    }
    fn property_site(&self, property: &OwnProperty, key: Option<Key>) -> Site {
        let mut site = if property.instances {
            // The construction receiver is an aggregate, never an allocation.
            // Concrete storage destinations retain their actual owners below.
            let mut site = self.site(property.owner);
            site.kind = "field".into();
            site.key = key.as_ref().map(Key::label);
            site.key_kind = key.as_ref().and_then(Key::kind);
            site.key_class = key.as_ref().and_then(Key::declaring_class);
            site.owner = None;
            site
        } else {
            self.owned_site(property.owner, "field", key.clone())
        };
        if key.is_none() {
            site.role = Some("unknown_key".into());
        }
        site
    }
    /// A declaration projection borrows solved storage and return slots. It
    /// never performs Get, initialization, construction, or an implicit call.
    fn project_property(
        &mut self,
        property: &OwnProperty,
        key: Option<Key>,
        control: &Control,
        sinks: bool,
    ) -> Result<(Id, Site), AnalysisError> {
        let site = self.property_site(property, key.clone());
        let root = self.view(site.clone());
        let owners = if property.instances {
            self.values[property.owner].clone()
        } else {
            let mut owners = ValueSet::default();
            owners.insert(property.owner);
            owners
        };
        let mut targets = BTreeSet::new();
        // An owner's marker stands for the external owners whose unknowns
        // reached the receiver: they are read by reason, never by identity
        // (design section 6).
        let mut markers = BTreeSet::new();
        for owner in owners {
            control.check().map_err(super::super::resource_failure)?;
            if self.is_marker(owner) {
                markers.insert(self.reason(owner).expect("marker"));
                continue;
            }
            if self.is_unknown(owner) {
                targets.insert(owner);
                continue;
            }
            if let Some(identity) = property.backing {
                if let Some(&slot) = self.backings.get(&(owner, identity)) {
                    targets.insert(slot);
                }
            } else {
                let keys = match &key {
                    Some(key) => BTreeSet::from([key.clone()]),
                    None => self.public_keys(owner),
                };
                for key in keys {
                    control.check().map_err(super::super::resource_failure)?;
                    if let Some(slot) = self.existing_storage(owner, Some(&key)) {
                        targets.insert(slot);
                    }
                }
                for descriptor in self.descriptors_for(owner, key.as_ref()) {
                    control.check().map_err(super::super::resource_failure)?;
                    if let Some(getter) = descriptor.getter {
                        for function in &self.functions {
                            control.check().map_err(super::super::resource_failure)?;
                            if self.values[getter].contains(function.origin) {
                                targets.insert(function.returns);
                            }
                        }
                    }
                    for (identity, fixed) in descriptor.backing {
                        control.check().map_err(super::super::resource_failure)?;
                        if let Some(&slot) = self.backings.get(&(fixed.unwrap_or(owner), identity))
                        {
                            targets.insert(slot);
                        }
                    }
                }
            }
            if !key.as_ref().is_some_and(Key::is_private)
                && let Some(&slot) = self.storage.get(&(owner, Storage::UnknownKey))
            {
                targets.insert(slot);
            }
            if key.is_none()
                && let Some(&slot) = self.storage.get(&(owner, Storage::Elements))
            {
                targets.insert(slot);
            }
        }
        for target in targets {
            control.check().map_err(super::super::resource_failure)?;
            if sinks {
                for origin in self.values[target].clone() {
                    control.check().map_err(super::super::resource_failure)?;
                    self.include(root, origin);
                    if property.instances {
                        // Aggregate selection includes each already-solved
                        // concrete destination, even without a later read.
                        let filter = self.origin_filter(origin);
                        self.transfer(root, target, None, filter);
                    }
                }
                if property.instances {
                    continue;
                }
                control.check().map_err(super::super::resource_failure)?;
                self.copy_outgoing(target, root);
            } else {
                self.edge(target, root, None);
            }
        }
        for reason in markers {
            control.check().map_err(super::super::resource_failure)?;
            if sinks {
                // What external code holds may reach each site where the
                // marker's owners escaped.
                let marker = self.markers[reason as usize].expect("marker");
                self.include(root, marker);
                for unknown in super::search::sites(self, property.owner, reason, control)? {
                    let witness = Some(node_step(StepName::Escape, unknown));
                    self.transfer(root, unknown, witness, Filter::Reason(reason));
                }
            } else {
                self.transfer(property.owner, root, None, Filter::Reason(reason));
            }
        }
        Ok((root, site))
    }
    /// Project already-solved class construction results. Reverse selection
    /// exposes existing destinations after solving; it adds no dispatch and
    /// never uses the class's shared construction receiver as a result set.
    pub fn class_root(&mut self, origin: Id, sinks: bool) -> Option<Id> {
        let class = self.classes.get(&origin)?;
        let root = class.results;
        if sinks {
            for value in class.sites.clone() {
                self.edge(root, value, None);
            }
        }
        Some(root)
    }
    /// The keys slot of `owner` (design Part V, row 37). It is storage, so it
    /// escapes with its owner.
    pub fn keys(&mut self, owner: Id) -> Id {
        self.storage(owner, Storage::Keys)
    }
    /// The `null` values stored as `owner`'s prototype (rows 14 and 15),
    /// owned storage, so that an escaped owner's prototype reaches external
    /// code (`Object.getPrototypeOf`) even when it is `null`.
    pub fn null_prototype(&mut self, owner: Id) -> Id {
        self.storage(owner, Storage::NullPrototype)
    }
    /// The slot of the values ToPropertyKey may pass on from the key operand
    /// `slot`: its primitives and unknowns here, its conversion hooks'
    /// returns from the solver.
    pub fn key_value_slot(&mut self, slot: Id) -> Id {
        if let Some(&values) = self.key_values.get(&slot) {
            return values;
        }
        let location = self.location(slot);
        let values = self.node(site("expression", None, None, location), Report::Internal);
        self.key_values.insert(slot, values);
        self.transfer(slot, values, None, Filter::Primitives);
        values
    }
    /// Design Part V "Possible keys": the special keys ToPropertyKey may
    /// produce from one value, as `KEY_*` bits. An unknown may produce any
    /// key; an object only what its conversion hooks return, which reach the
    /// key-values slot separately; a primitive its own spelling or class.
    pub fn possible_key(&self, origin: Id) -> u8 {
        // A full slot's marker stands for project values, which never spell
        // a special key (adopted assumptions 3 and 7).
        if self.reason(origin) == Some(Reason::TooManyValues) {
            return 0;
        }
        if self.is_unknown(origin) {
            return KEY_STRINGS | KEY_ITERATOR;
        }
        match self.allocations.get(&origin) {
            // Design Part V, "Possible keys": a `json_module` value may be any
            // string of the file.
            Some(Allocation::Json) => return KEY_STRINGS,
            Some(_) => return 0,
            None => {}
        }
        let of = |key: &Key| match key {
            Key::Text(text) if text == "__proto__" => KEY_PROTO,
            Key::Text(text) if text == "then" => KEY_THEN,
            Key::Text(text) if text == "constructor" => KEY_CONSTRUCTOR,
            Key::Symbol("iterator") => KEY_ITERATOR,
            _ => 0,
        };
        if let Some(key) = self.literal_keys.get(&origin) {
            return of(key);
        }
        if let Some(keys) = self.exact_keys.get(&origin) {
            return keys.iter().map(of).fold(0, |bits, bit| bits | bit);
        }
        match self.kind(origin) {
            // Spelled string and number literals are `literal_keys`; the
            // others are booleans, `null`, BigInts and unrepresentable
            // strings, of which only the last may spell a special name.
            "literal" if !self.unrepresentable_keys.contains(&origin) => 0,
            // A well-known symbol is a `literal_keys` entry.
            "symbol" => KEY_ITERATOR,
            _ => match self.key_classes.get(&origin) {
                Some(KeyClass::AnyString) | None => KEY_STRINGS,
                Some(_) => 0,
            },
        }
    }
    /// Whether `origin`'s storage is linked to escape hubs: external code
    /// may read, write, delete and enumerate it.
    pub fn escaped(&self, origin: Id) -> bool {
        self.storage_linked(origin)
    }
    /// Whether `origin` escaped to code that may install accessors or
    /// proxies on it: an exit other than a full slot's unknown. A value a
    /// full slot turned away escapes to that slot's unknown (adopted
    /// assumption 7), which stands for project code the analysis does not
    /// follow it through, where accessors come only from syntax (adopted
    /// assumption 2); its storage still carries the unknown's marker.
    pub fn escaped_externally(&self, origin: Id) -> bool {
        self.escaped(origin)
            && self
                .escape_reasons
                .get(&origin)
                .is_none_or(|&bits| bits & !(1 << Reason::TooManyValues as u8) != 0)
    }
    /// `key` escaped to exits of the `bits` reasons. What it holds did too.
    /// An origin whose storage is already linked and that first escapes
    /// externally here has the lookups that visited it run again, as at its
    /// first escape (`escapes`).
    fn add_escape_reasons(&mut self, key: HubKey, bits: u8) {
        let tmv = 1 << Reason::TooManyValues as u8;
        let mut pending = vec![key];
        while let Some(key) = pending.pop() {
            let old = self.escape_reasons.get(&key).copied().unwrap_or(0);
            let new = old | bits;
            if new == old {
                continue;
            }
            self.escape_reasons.insert(key, new);
            if old != 0 && old & !tmv == 0 && new & !tmv != 0 && self.storage_linked(key) {
                self.escapes.push(key);
            }
            // In holding order; the bits a key ends with do not depend on it.
            if let Some(held) = self.held_of.get(&key) {
                for &held in held {
                    pending.push(held);
                }
            }
        }
    }
    /// Record a definition that exists before any code can reach `owner`.
    pub fn definite(&mut self, owner: Id, key: &Key) {
        self.definite.insert((owner, key.clone()));
    }
    /// Design Part V "Possible and guaranteed presence": an own definition
    /// of `key` exists whenever code reaches `owner` only if it was made
    /// before any code could reach it, no `delete` that may remove the key
    /// reaches the owner, and the owner never escaped (external code may
    /// delete it).
    pub fn guaranteed(&self, owner: Id, key: &Key) -> bool {
        self.definite.contains(&(owner, key.clone()))
            && !self
                .deleted
                .get(&owner)
                .is_some_and(|(keys, any)| *any || keys.contains(key))
            && !self.escaped(owner)
    }
    /// Whether the array `owner` always holds an element at index
    /// `position` that its literal defines: a leading ordinary element
    /// (`array_literals`), with no `delete`, no `length` store or summarized
    /// removal or reordering (`resized`) and no escape that could remove it. Whether that element is `undefined` is the
    /// caller's question (`Solver::may_be_undefined`).
    pub fn defines_index(&self, owner: Id, position: usize) -> bool {
        self.array_literals
            .get(&owner)
            .is_some_and(|literal| position < literal.prefix)
            && !self.deleted.contains_key(&owner)
            && !self.resized.contains(&owner)
            && !self.escaped(owner)
    }
    /// A `delete` may remove `key` (None: any key) from `owner`: a
    /// definition may no longer be guaranteed. Lookups that already ran are
    /// not run again (adopted assumption 4: for the analysis, `delete`
    /// removes nothing a read may still find).
    pub fn delete_key(&mut self, owner: Id, key: Option<&Key>) {
        let (keys, any) = self.deleted.entry(owner).or_default();
        match key {
            None => *any = true,
            Some(key) if !*any => {
                keys.insert(key.clone());
            }
            Some(_) => {}
        }
    }
    /// The one elements slot of the array `owner`, located at its
    /// allocation, without a key.
    pub fn elements(&mut self, owner: Id) -> Id {
        self.storage(owner, Storage::Elements)
    }
    /// CreateArrayFromList of a Map entry, at the iterator call or direct iteration.
    pub fn entry_pair(&mut self, at: StepAt<'_>) -> Id {
        let pair = self.node(
            site("entry_pair", None, None, self.located(at)),
            Report::Origin,
        );
        self.allocations.insert(pair, Allocation::Array);
        pair
    }

    /// CreateMapIterator's key+value case. Array positions share one slot.
    pub fn fill_entry(&mut self, map: Id, elements: Id, at: StepAt<'_>) {
        let keys = self.map_keys(map);
        let values = self.collection_values(map);
        self.edge(keys, elements, Some(step(StepName::ElementsStore, at)));
        self.edge(values, elements, Some(step(StepName::ElementsStore, at)));
    }

    /// ECMA-262 [[MapData]] keys. OrdinaryGet never addresses these.
    pub fn map_keys(&mut self, owner: Id) -> Id {
        self.storage(owner, Storage::MapKeys)
    }
    /// [[MapData]] values or [[SetData]] elements. As with array storage,
    /// registering these slots links both existing and later external escapes.
    pub fn collection_values(&mut self, owner: Id) -> Id {
        self.storage(owner, Storage::CollectionValues)
    }
    /// Register `slot`, an async function's return slot or a literal
    /// `import()`'s resolved value, as the resolution slot of its
    /// `async_result` `owner` (V4c, V4d): storage, so that it escapes with
    /// its owner and export reachability follows it, but read-only, because
    /// no code other than the function or the host settles the promise.
    pub fn resolution_slot(&mut self, owner: Id, slot: Id, rejected: Option<Id>) {
        self.resolution_slots.insert(owner, (slot, rejected));
        self.read_only.insert(slot);
        self.owned.entry(owner).or_default().push(slot);
        if self.storage_linked(owner) {
            self.link_storage(owner, slot);
        }
    }
    /// GetPrototypeFromConstructor retains object/unknown candidates in an
    /// internal relationship slot, never an own property or identity-copy edge
    /// into the instance. Primitive candidates use its Object.prototype terminus.
    pub fn prototype_links(&mut self, owner: Id) -> Id {
        let slot = self.storage(owner, Storage::Prototype);
        if self.prototypes.insert(owner, slot).is_none()
            && let Some(bases) = self.super_homes.get(&owner).cloned()
        {
            for base in bases {
                self.edge(slot, base, None);
            }
        }
        slot
    }
    /// MakeSuperPropertyReference reads the home object's [[Prototype]] at
    /// each lookup. An object literal's starts as the Object.prototype
    /// terminus `base`; prototype links the home gains from a `__proto__`
    /// literal or store (rows 14 and 15) feed `base` too.
    pub fn super_home(&mut self, home: Id, base: Id) {
        self.super_homes.entry(home).or_default().push(base);
        if let Some(links) = self.prototype_of(home) {
            self.edge(links, base, None);
        }
    }
    /// MakeSuperPropertyReference uses an empty lookup base at a built-in
    /// terminus. OrdinaryGet/Set classify its keys with the shared property
    /// owner; stores still receive the invocation receiver separately.
    pub fn super_terminus(&mut self, location: Location, allocation: Allocation) -> Id {
        let terminal = self.node(site("prototype", None, None, location), Report::Internal);
        self.allocations.insert(terminal, allocation);
        self.include(terminal, terminal);
        terminal
    }
    pub fn prototype_of(&self, owner: Id) -> Option<Id> {
        self.prototypes.get(&owner).copied()
    }
    fn storage(&mut self, owner: Id, storage: Storage) -> Id {
        if let Some(&slot) = self.storage.get(&(owner, storage)) {
            return slot;
        }
        let (kind, key) = match storage {
            Storage::Field(key) => ("field", Some(key)),
            Storage::Backing(_, key) => ("field", key),
            Storage::Elements => ("elements", None),
            Storage::MapKeys => ("map_keys", None),
            Storage::CollectionValues => (
                match self.allocations[&owner] {
                    Allocation::Map => "map_values",
                    Allocation::Set => "set_elements",
                    Allocation::MapIterator => "iterator_values",
                    _ => unreachable!("collection storage"),
                },
                None,
            ),
            Storage::UnknownKey => ("field", None),
            Storage::Prototype => ("prototype_link", None),
            Storage::Keys => ("keys", None),
            Storage::NullPrototype => ("prototype_link", None),
            Storage::Accessor(key, Definition::Getter) => ("getter", key),
            Storage::Accessor(key, Definition::Setter) => ("setter", key),
            Storage::Accessor(_, Definition::Data) => unreachable!(),
        };
        // A new slot is rare beside lookups: its key is copied out here.
        let key = key.map(|key| self.steps.keys.get(key).clone());
        if let (Storage::Field(_) | Storage::Accessor(Some(_), _), Some(key)) = (storage, &key) {
            self.add_public_name(owner, key);
        }
        let union_key = match (storage, &key) {
            (Storage::Field(_), Some(key))
                if !key.is_private() && self.field_unions.contains_key(&owner) =>
            {
                Some(key.clone())
            }
            _ => None,
        };
        let role = matches!(storage, Storage::UnknownKey | Storage::Backing(_, None))
            .then_some("unknown_key");
        let report = if kind == "iterator_values"
            || matches!(
                storage,
                Storage::Accessor(..) | Storage::Prototype | Storage::Keys | Storage::NullPrototype
            ) {
            Report::Internal
        } else {
            Report::Destination
        };
        // The slot is at its owner's place, presented as `owned_site` would
        // present it, built from the owner's place and kind (T30-2).
        let label = key.as_ref().map(Key::label);
        let key_kind = key.as_ref().and_then(Key::kind);
        let key_class = key.as_ref().and_then(Key::declaring_class);
        let id = self.nodes.push_owned(
            owner,
            kind,
            role,
            label.as_deref(),
            key_kind.as_deref(),
            key_class.as_ref(),
            report,
        );
        let slot = self.added(id, report);
        self.storage.insert((owner, storage), slot);
        if let Some(key) = union_key {
            self.join_union(owner, &key);
        }
        self.owned.entry(owner).or_default().push(slot);
        if self.storage_linked(owner) {
            self.link_storage(owner, slot);
        }
        slot
    }
    pub fn owned_site(&self, owner: Id, kind: &str, key: Option<Key>) -> Site {
        Site {
            kind: kind.into(),
            role: None,
            name: None,
            key: key.as_ref().map(Key::label),
            key_kind: key.as_ref().and_then(Key::kind),
            key_class: key.as_ref().and_then(Key::declaring_class),
            owner: Some(Owner {
                kind: self.kind(owner).into(),
                location: self.location(owner),
            }),
            location: self.location(owner),
        }
    }
    /// Owned data, accessor callables and internal prototype links, in creation order.
    /// Export/escape reachability follows these without making links public fields.
    pub fn storage_of(&self, owner: Id) -> &[Id] {
        self.owned.get(&owner).map_or(&[], Vec::as_slice)
    }
    /// Add `origin` to `slot`'s solution (design section 6, "Totals"). A
    /// located unknown is a node, never a value: what any slot receives from
    /// it, its own node included (`Graph::unknown`), is the marker of its
    /// reason, so a slot holds its modeled origins plus at most one marker
    /// per reason, and no solver table keyed by arriving values can name a
    /// located unknown. Search recovers the located sites from the edges
    /// (`search::sites`).
    pub fn include(&mut self, slot: Id, origin: Id) {
        #[cfg(test)]
        {
            *self.offered.entry(slot).or_default() += 1;
        }
        // A terminal: its arrivals are escapes, which the solver processes.
        if self.nodes.role(slot) == Role::Outbound {
            return;
        }
        // An uncertainty node is a terminal for arriving identities. It
        // holds only its own marker; escape cannot invent real dispatch.
        if self.is_unknown(slot) && slot != origin {
            return;
        }
        let origin = match self.reason(origin) {
            Some(reason) if !self.is_marker(origin) => self.marker_of(reason, slot),
            // An inbound hub holds only markers.
            None if self.nodes.role(slot) == Role::Inbound => return,
            _ => origin,
        };
        // A value the slot already holds, which `admits` may have found,
        // is not searched for again (T30-3): storing it changes nothing.
        if self.admits(slot, origin) != Admission::Store {
            return;
        }
        // A slot holding an unknown is no exit of it: a value external code
        // supplies is an entry where it arrives (uncertainty design, R5).
        if self.values[slot].insert(origin) {
            self.pending.push_back((slot, origin));
        }
    }
    /// Adopted assumption 7 (`docs/flow-design.md`, Part V): the one owner
    /// of the value-set limit and of a slot's fullness. A slot counts the
    /// values it holds that are not markers. A value that arrives at a slot
    /// already holding `VALUE_LIMIT` of them is not stored: the slot becomes
    /// full, with one `too_many_values` unknown at its own location whose
    /// marker it holds from then on, and the value is turned away to that
    /// unknown, which the solver treats as a value reaching an exit
    /// (`Solver::reach`). Markers are always stored. Which values a full
    /// slot keeps follows the order of arrival. After the solver has
    /// finished, a slot keeps the limit, and a value it turns away is not
    /// sent anywhere: it got its treatment when it first arrived. A view or
    /// projection a search builds then holds what it is given, since it
    /// stands for solved slots (`copy_outgoing` records the full ones).
    ///
    /// The answer is `Store` when the value is to be stored, which it may
    /// already be; `Held` when the slot is at the limit and already holds
    /// it, so storing it would change nothing; `Refuse` when it is turned
    /// away.
    fn admits(&mut self, slot: Id, origin: Id) -> Admission {
        if self.values[slot].len() < VALUE_LIMIT || self.is_marker(origin) {
            return Admission::Store;
        }
        if self.settled_at.is_some_and(|first| slot >= first) {
            return Admission::Store;
        }
        if self.values[slot].contains(origin) {
            return Admission::Held;
        }
        // After solving, a query may replay a view's values into a solved
        // slot (`copy_outgoing`); a slot that did not fill while solving
        // takes them as it did before the limit, and never fills then.
        if self.settled_at.is_some() && !self.full.contains_key(&slot) {
            return Admission::Store;
        }
        if !self.full.contains_key(&slot) {
            let markers = self
                .markers
                .iter()
                .filter(|marker| marker.is_some_and(|marker| self.values[slot].contains(marker)))
                .count();
            if self.values[slot].len() - markers < VALUE_LIMIT {
                return Admission::Store;
            }
            self.fill(slot);
        }
        if self.settled_at.is_none() {
            self.turned_away.push_back((slot, origin));
        }
        Admission::Refuse
    }
    /// `slot` becomes full: its own `too_many_values` unknown, whose marker
    /// it holds, so flows onward from it carry the unknown.
    fn fill(&mut self, slot: Id) {
        let location = self.location(slot);
        let unknown = self.unknown(location, Reason::TooManyValues.as_str(), TOO_MANY_VALUES);
        let step = node_step(StepName::Escape, unknown);
        let witness = self.step_id(step);
        self.full.insert(slot, (unknown, witness));
        self.edge(unknown, slot, Some(step));
    }
    /// The `too_many_values` unknown of a full slot, with the step that
    /// reaches it from the slot (`Graph::admits`).
    pub fn full(&self, slot: Id) -> Option<(Id, StepId)> {
        if self.values[slot].len() < VALUE_LIMIT {
            return None;
        }
        self.full.get(&slot).copied()
    }
    /// The full slots that the view or projection `node` stands for
    /// (`copy_outgoing`), with their unknowns and steps.
    pub fn standing(&self, node: Id) -> &[(Id, StepId)] {
        self.standing.get(&node).map_or(&[], Vec::as_slice)
    }
    /// The solver has finished (`Graph::admits`).
    pub fn settle(&mut self) {
        self.settled_at = Some(self.nodes.len());
    }
    /// The unknown of `reason` that an operation at `location` makes from a
    /// marker its `operand` slot holds. For `too_many_values` it is a relay:
    /// it stands for the full slots whose marker reached `operand`, which a
    /// search reports in its place (`search::walk`), so that the answer
    /// names where values were turned away, not the operation that met
    /// their marker.
    pub fn reason_unknown(
        &mut self,
        location: Location,
        reason: Reason,
        message: &str,
        operand: Option<Id>,
    ) -> Id {
        let unknown = self.unknown(location, reason.as_str(), message);
        if reason == Reason::TooManyValues
            && let Some(operand) = operand
        {
            self.relays.insert(unknown, vec![operand]);
        }
        unknown
    }
    /// The relay `unknown` also stands for the full slots whose marker
    /// reached `operand`.
    pub fn add_relay_operand(&mut self, unknown: Id, operand: Id) {
        if let Some(operands) = self.relays.get_mut(&unknown)
            && !operands.contains(&operand)
        {
            operands.push(operand);
        }
    }
    /// The operand slots whose full slots the relay `unknown` stands for;
    /// empty for any other node.
    pub fn relay_operands(&self, unknown: Id) -> &[Id] {
        self.relays.get(&unknown).map_or(&[], Vec::as_slice)
    }
    pub fn edge(&mut self, from: Id, to: Id, step: Option<StepSpec<'_>>) {
        self.transfer(from, to, step, Filter::All);
    }
    /// A receiver identity transfer; both propagation and witness search
    /// apply the same restriction. The solver supplies a local unknown for
    /// every other receiver rather than inventing a boxed object.
    /// A `--sinks` view of `from` at `to`: every relation leaving `from`,
    /// its edges and its search-only edges (`report_edges`), leaves `to`
    /// too. Every projection or view that stands for a slot copies through
    /// here.
    /// Whether any fact connects `slot`: it holds a value, or an edge leaves
    /// or reaches it.
    pub fn connected(&self, slot: Id) -> bool {
        !self.values[slot].is_empty()
            || !self.edges.outgoing(slot).is_empty()
            || !self.edges.incoming(slot).is_empty()
    }
    pub fn copy_outgoing(&mut self, from: Id, to: Id) {
        // A view of a full slot stands for it: `--sinks` from the view
        // reports the slot's unknown (adopted assumption 7).
        let mut inherited = Vec::new();
        if let Some(entry) = self.full(from) {
            inherited.push(entry);
        }
        inherited.extend_from_slice(self.standing(from));
        if !inherited.is_empty() {
            let standing = self.standing.entry(to).or_default();
            for entry in inherited {
                if !standing.contains(&entry) {
                    standing.push(entry);
                }
            }
        }
        // The edges that left `from` when the copy began: one copied to a
        // view of itself is not copied again.
        let mut edges = self.edges.outgoing(from);
        while let Some(edge) = edges.advance(&self.edges) {
            let edge = self.edges[edge];
            self.link(to, edge.to(), edge.step(), edge.filter());
        }
        if let Some(edges) = self.report_edges.get(&from).cloned() {
            let copied = self.report_edges.entry(to).or_default();
            for edge in edges {
                copied.push(edge);
            }
        }
    }
    pub fn receiver_edge(&mut self, from: Id, to: Id, step: StepSpec<'_>) {
        self.transfer(from, to, Some(step), Filter::Receivers);
    }
    pub fn receiver_identity(&self, origin: Id) -> bool {
        self.allocations.contains_key(&origin) || self.is_unknown(origin)
    }
    /// ECMA-262 [[Construct]] return filtering uses runtime objectness,
    /// including RegExp literals, through the shared allocation decision.
    pub fn accepts(&self, filter: Filter, origin: Id) -> bool {
        match filter {
            Filter::All => true,
            Filter::Objects => self.receiver_identity(origin),
            Filter::Receivers => self.receiver_identity(origin),
            Filter::Constructors => self.constructors.contains(&origin),
            Filter::Callables => self.callables.contains(&origin),
            Filter::CallableConstructors => {
                self.callables.contains(&origin) && self.constructors.contains(&origin)
            }
            Filter::Origin(expected) => origin == expected,
            Filter::Reason(reason) => self.reason(origin) == Some(reason),
            Filter::Unknowns => self.is_unknown(origin),
            Filter::Primitives => self.primitive(origin) || self.is_unknown(origin),
            Filter::Nulls => {
                self.nullish_origins.contains(&origin) && self.kind(origin) == "literal"
            }
            Filter::Empty => false,
            Filter::Defined => !self.is_undefined(origin),
            Filter::DefinedPrimitives => {
                (self.primitive(origin) || self.is_unknown(origin)) && !self.is_undefined(origin)
            }
        }
    }
    /// Whether `origin` is a value known to be `undefined`: a `computed`
    /// origin of the `Undefined` class (`void e`).
    pub fn is_undefined(&self, origin: Id) -> bool {
        self.key_classes.get(&origin) == Some(&KeyClass::Undefined)
    }
    /// Whether `value`, stored somewhere, is never `undefined`: an origin no
    /// other value reaches, an allocation or a written literal. The one
    /// answer pattern defaults ask of a stored value
    /// (`Solver::may_be_undefined`, `Solver::may_yield_undefined`).
    pub fn never_undefined(&self, value: Id) -> bool {
        self.report(value) == Report::Origin
            && !self.is_unknown(value)
            && self.edges.incoming(value).is_empty()
            && (self.allocations.contains_key(&value) || self.kind(value) == "literal")
    }
    pub fn intersect(&self, left: Filter, right: Filter) -> Filter {
        match (left, right) {
            (Filter::Empty, _) | (_, Filter::Empty) => Filter::Empty,
            (Filter::Origin(origin), filter) | (filter, Filter::Origin(origin)) => {
                if self.accepts(filter, origin) {
                    Filter::Origin(origin)
                } else {
                    Filter::Empty
                }
            }
            // No object, callable, unknown or `null` is `undefined`.
            (Filter::Defined, filter) | (filter, Filter::Defined) => match filter {
                Filter::All | Filter::Defined => Filter::Defined,
                Filter::Primitives | Filter::DefinedPrimitives => Filter::DefinedPrimitives,
                other => other,
            },
            (Filter::DefinedPrimitives, filter) | (filter, Filter::DefinedPrimitives) => {
                match filter {
                    Filter::All | Filter::Primitives | Filter::DefinedPrimitives => {
                        Filter::DefinedPrimitives
                    }
                    Filter::Objects | Filter::Receivers | Filter::Unknowns => Filter::Unknowns,
                    Filter::Reason(reason) => Filter::Reason(reason),
                    Filter::Nulls => Filter::Nulls,
                    _ => Filter::Empty,
                }
            }
            (Filter::Reason(reason), filter) | (filter, Filter::Reason(reason)) => match filter {
                Filter::All
                | Filter::Objects
                | Filter::Receivers
                | Filter::Unknowns
                | Filter::Primitives => Filter::Reason(reason),
                Filter::Reason(other) if other == reason => Filter::Reason(reason),
                _ => Filter::Empty,
            },
            (Filter::Unknowns, filter) | (filter, Filter::Unknowns) => match filter {
                Filter::All
                | Filter::Objects
                | Filter::Receivers
                | Filter::Unknowns
                | Filter::Primitives => Filter::Unknowns,
                _ => Filter::Empty,
            },
            // `null` literals are primitives, so this arm precedes
            // `Primitives`: either order of the two keeps the `null`s.
            (Filter::Nulls, filter) | (filter, Filter::Nulls) => match filter {
                Filter::All | Filter::Primitives | Filter::Nulls => Filter::Nulls,
                _ => Filter::Empty,
            },
            (Filter::Primitives, filter) | (filter, Filter::Primitives) => match filter {
                Filter::All | Filter::Primitives => Filter::Primitives,
                Filter::Objects | Filter::Receivers => Filter::Unknowns,
                _ => Filter::Empty,
            },
            (Filter::Constructors, Filter::Callables)
            | (Filter::Callables, Filter::Constructors) => Filter::CallableConstructors,
            _ => left.max(right),
        }
    }
    pub fn transfers(&self, edge: usize, origin: Id) -> bool {
        self.accepts(self.edges[edge].filter(), origin)
    }
    pub fn transfer(&mut self, from: Id, to: Id, step: Option<StepSpec<'_>>, filter: Filter) {
        let step = step.map(|step| self.step_id(step));
        self.link(from, to, step, filter);
    }
    /// Intern a step: equal public steps share one handle, and an existing
    /// step is found without allocating.
    pub fn step_id(&mut self, step: StepSpec<'_>) -> StepId {
        let StepSpec {
            name,
            index,
            key,
            at,
        } = step;
        let key = key.map(|key| narrow(self.key_id(key).index()));
        let place = self.place_at(at);
        self.steps.intern(StepParts::new(name, index, key, place))
    }
    /// The interned handle of a key as a caller names it (`StepKey`). A
    /// record's key is interned at its first use and read by index after
    /// (`RecordIds`); a held key is looked up by its text.
    pub fn key_id(&mut self, key: StepKey<'_>) -> KeyId {
        let keys = &mut self.steps.keys;
        match key {
            StepKey::Id(id) => id,
            StepKey::Key(key) => keys.intern(key),
            StepKey::Property(property) => {
                once(&mut self.record_ids.property_keys, property, || {
                    keys.intern(
                        self.properties[property]
                            .key
                            .as_ref()
                            .expect("an exact property key"),
                    )
                })
            }
            StepKey::Initialization(initialization) => once(
                &mut self.record_ids.initialization_keys,
                initialization,
                || {
                    keys.intern(
                        self.initializations[initialization]
                            .key
                            .as_ref()
                            .expect("an exact initialization key"),
                    )
                },
            ),
        }
    }
    /// The exact key of a handle.
    pub fn key_of(&self, key: KeyId) -> &Key {
        self.steps.keys.get(key)
    }
    /// The place of the record `at` names, when its file is stored; stores
    /// no text. A found place is the record's (`RecordIds`), so a later
    /// lookup reads it by index. None for a place that is no record.
    fn record_place(&mut self, at: StepAt<'_>) -> Option<Place> {
        let (table, index) = match at {
            StepAt::Node(_) | StepAt::Text { .. } => return None,
            StepAt::Property(index) => (&mut self.record_ids.properties, index),
            StepAt::Call(index) => (&mut self.record_ids.calls, index),
            StepAt::Iteration(index) => (&mut self.record_ids.iterations, index),
            StepAt::Initialization(index) => (&mut self.record_ids.initializations, index),
            StepAt::Resolution(index) => (&mut self.record_ids.resolutions, index),
        };
        if let Some(&Some(place)) = table.get(index) {
            return Some(place);
        }
        let records = Records {
            nodes: &self.nodes,
            properties: &self.properties,
            calls: &self.calls,
            iterations: &self.iterations,
            initializations: &self.initializations,
            resolutions: &self.resolutions,
        };
        let place = self.nodes.find_place(records.record_location(at)?)?;
        Some(once(table, index, || place))
    }
    /// The place a step is at. A node's is its own place, and a record's is
    /// interned at its first use (`RecordIds`), so neither hashes a file
    /// text; a place given as text is looked up by its file, which is
    /// stored once.
    fn place_at(&mut self, at: StepAt<'_>) -> Place {
        let nodes = &mut self.nodes;
        let ids = &mut self.record_ids;
        match at {
            StepAt::Node(node) => nodes.node_place(node),
            StepAt::Text { file, start, end } => nodes.intern_place(file, start, end),
            StepAt::Property(index) => once(&mut ids.properties, index, || {
                nodes.intern_location(&self.properties[index].location)
            }),
            StepAt::Call(index) => once(&mut ids.calls, index, || {
                nodes.intern_location(&self.calls[index].location)
            }),
            StepAt::Iteration(index) => once(&mut ids.iterations, index, || {
                nodes.intern_location(&self.iterations[index].location)
            }),
            StepAt::Initialization(index) => once(&mut ids.initializations, index, || {
                nodes.intern_location(&self.initializations[index].location)
            }),
            StepAt::Resolution(index) => once(&mut ids.resolutions, index, || {
                nodes.intern_location(&self.resolutions[index].location)
            }),
        }
    }
    /// The records a place may name, borrowed apart from the step table.
    fn records(&self) -> Records<'_> {
        Records {
            nodes: &self.nodes,
            properties: &self.properties,
            calls: &self.calls,
            iterations: &self.iterations,
            initializations: &self.initializations,
            resolutions: &self.resolutions,
        }
    }
    /// The location of the record a place names, borrowed for a lookup in a
    /// table keyed by location.
    pub fn record_location(&self, at: StepAt<'_>) -> Option<&Location> {
        self.records().record_location(at)
    }
    /// The exact key of the property operation or initialization a place
    /// names, borrowed.
    pub fn record_key(&self, at: StepAt<'_>) -> Option<&Key> {
        self.records().record_key(at)
    }
    /// A place as an owned location, for a producer that creates a node or
    /// an unknown there; steps never need one.
    pub fn located(&self, at: StepAt<'_>) -> Location {
        let (file, start, end) = self.records().place(at);
        Location {
            file: file.to_owned(),
            start,
            end,
        }
    }
    pub fn argument_place(&self, step: StepId) -> Option<Place> {
        let parts = &self.steps.parts[step.0.get() as usize - 1];
        matches!(parts.name, StepName::Argument | StepName::Receiver).then_some(parts.place)
    }
    /// The public step of a handle, made where search reports a witness.
    pub fn public_step(&self, id: StepId) -> Step {
        let parts = &self.steps.parts[id.0.get() as usize - 1];
        let key = parts.key().map(|key| self.steps.keys.at(key as usize));
        Step {
            step: parts.name.as_str().into(),
            index: parts.index(),
            key: key.map(Key::label),
            key_kind: key.and_then(Key::kind),
            key_class: key.and_then(Key::declaring_class),
            location: self.nodes.location_of(&parts.place),
        }
    }
    /// The edge `from` → `to` with an interned step, unless an edge with the
    /// same step and filter joins them already.
    fn link(&mut self, from: Id, to: Id, step: Option<StepId>, filter: Filter) {
        // Nothing is keyed by an unknown's identity (design section 6): a
        // transfer selects unknowns by reason (`origin_filter`).
        if let Filter::Origin(origin) = filter {
            debug_assert!(
                self.reason(origin).is_none(),
                "a transfer selects the unknown {origin} by identity"
            );
        }
        #[cfg(test)]
        let examined = self.edges.examined;
        let added = self.edges.add(from, to, step, filter);
        // Each parallel edge `add` examined, plus one, as the scaling tests
        // count it.
        #[cfg(test)]
        {
            self.escape_counts.transfer_examined += 1 + self.edges.examined - examined;
            self.escape_counts.link_calls += 1;
        }
        let Some(id) = added else {
            return;
        };
        if self.terminal(to) {
            self.into_unknowns.push(id);
            // Unknown destinations already contain their sole pseudo-origin.
            // Their incoming edges serve escape and witness traversal only;
            // include would reject every other identity. Solver replays real
            // escaping objects/functions through into_unknowns.
            return;
        }
        #[cfg(test)]
        {
            self.escape_counts.transfer_examined += self.values[from].len();
        }
        for origin in self.values[from].clone() {
            if self.transfers(id, origin) {
                self.include(to, origin);
            }
        }
    }
    pub fn unknown(&mut self, location: Location, reason: &str, message: &str) -> Id {
        let id = self.node(site("unknown", None, None, location), Report::Internal);
        let reason = Reason::of(reason);
        let place = self.nodes.node_place(id);
        self.offer_message(place, reason, message);
        self.nodes.set_unknown(id, reason, message);
        // The unknown's own value is its reason's marker (`include`).
        self.include(id, id);
        id
    }
    /// The boundary at a place, if one is there. A place's file is stored
    /// before anything is made there (`Nodes::find_place`), so a lookup
    /// stores nothing.
    fn boundary_site(&self, location: &Location) -> Option<Id> {
        let place = self.nodes.find_place(location)?;
        self.boundary_sites.get(&place).map(|&id| id as Id)
    }
    /// `boundary` at a place. A record place looks the boundary up with the
    /// record's own location, so only a new boundary copies it.
    pub fn boundary_at(&mut self, at: StepAt<'_>, message: &str) -> Id {
        if let Some(place) = self.record_place(at)
            && let Some(id) = self.boundary_sites.get(&place).map(|&id| id as Id)
        {
            self.offer_message_at(id, at, message);
            return id;
        }
        let location = self.located(at);
        self.boundary(location, message)
    }
    /// Store a closed ordinary boundary as an unknown. Solver owns which
    /// runtime relationships it affects. Every rule that reports at the
    /// location shares it, and offers its message (`offer_message`).
    pub fn boundary(&mut self, location: Location, message: &str) -> Id {
        if let Some(id) = self.boundary_site(&location) {
            let place = self.nodes.node_place(id);
            self.offer_message(place, Reason::ExternalCode, message);
            return id;
        }
        let id = self.unknown(location, "external_code", message);
        let place = self.nodes.node_place(id);
        self.boundary_sites.insert(place, narrow(id));
        self.boundaries.push(id);
        self.boundary_set.insert(id);
        id
    }
    /// A rule reports `message` at `place` for `reason`. The one owner of
    /// an unknown's message (owner ruling `e3cbfeb6`): every unknown at a
    /// location and reason reports the precedence winner among the messages
    /// offered there (`message_precedence`), whichever rule offered first,
    /// whichever unknown node a search reaches, and in every answer. A
    /// winner's text is stored once, in the nodes' text table; an offer that
    /// loses stores nothing.
    fn offer_message(&mut self, place: Place, reason: Reason, message: &str) {
        let slots = self.messages.entry(place).or_default();
        let wins = match slots[reason as usize] {
            Some(current) => {
                message_precedence(message) < message_precedence(self.nodes.text_of(current))
            }
            None => true,
        };
        if wins {
            slots[reason as usize] = Some(self.nodes.intern_text(message));
        }
    }
    /// A rule that shares the existing unknown `id`, made at `at`, reports
    /// `message` there. The table is keyed by the unknown's own place, so a
    /// repeated offer copies no location.
    pub fn offer_message_at(&mut self, id: Id, at: StepAt<'_>, message: &str) {
        let reason = self.reason(id).expect("an unknown");
        debug_assert!(
            self.record_location(at).is_none_or(|location| {
                self.nodes.place(id) == (location.file.as_str(), location.start, location.end)
            }),
            "an unknown offered at a place it was not made at"
        );
        let place = self.nodes.node_place(id);
        self.offer_message(place, reason, message);
    }
    /// The message unknown `id` reports: its location and reason's.
    pub fn message(&self, id: Id) -> &str {
        let reason = self.reason(id).expect("an unknown");
        self.messages
            .get(&self.nodes.node_place(id))
            .and_then(|slots| slots[reason as usize])
            .map(|text| self.nodes.text_of(text))
            .unwrap_or_else(|| self.nodes.unknown_message(id).expect("an unknown"))
    }
    pub fn register_boundary(&mut self, unknown: Id) {
        let place = self.nodes.node_place(unknown);
        if self.reason(unknown) == Some(Reason::ExternalCode)
            && !self.boundary_sites.contains_key(&place)
        {
            self.boundary_sites.insert(place, narrow(unknown));
            self.boundaries.push(unknown);
            self.boundary_set.insert(unknown);
        }
    }
    /// Scoped entry and escape are ordinary edges, so propagation, selection
    /// projections and both search directions consume the same relation.
    pub fn exchange(&mut self, unknown: Id, slot: Id) {
        let witness = Some(node_step(StepName::Escape, unknown));
        self.edge(unknown, slot, witness);
        self.edge(slot, unknown, witness);
    }
    /// A binding shared with external code (a script-global binding, R4):
    /// external code may read it and, unless it is a declarative immutable
    /// binding, replace it. Its held identities stay reachable either way.
    pub fn expose_binding(&mut self, unknown: Id, slot: Id) {
        if self.immutable_bindings.contains(&slot) {
            self.edge(slot, unknown, Some(node_step(StepName::Escape, unknown)));
        } else {
            self.exchange(unknown, slot);
        }
    }
    /// Whether `unknown` is a located ordinary boundary.
    pub fn is_boundary(&self, unknown: Id) -> bool {
        self.boundary_set.contains(&unknown)
    }
    /// Whether `node` is the marker of a reason, which no edge reaches.
    pub fn is_marker(&self, node: Id) -> bool {
        self.nodes.role(node) == Role::Marker
    }
    /// The reason of an unknown or a marker.
    pub fn reason(&self, origin: Id) -> Option<Reason> {
        self.nodes.reason(origin)
    }
    /// The filter that selects `origin` from a slot: the origin itself, or
    /// for an unknown or a marker, every unknown and marker of its reason,
    /// since a slot holds a marker for each unknown of its reason that
    /// reached it. An unknown's identity never selects a transfer.
    pub fn origin_filter(&self, origin: Id) -> Filter {
        match self.reason(origin) {
            Some(reason) => Filter::Reason(reason),
            None => Filter::Origin(origin),
        }
    }
    /// Whether arrivals at `node` are escapes rather than values: an unknown
    /// or an outbound hub.
    pub fn terminal(&self, node: Id) -> bool {
        self.nodes.role(node) == Role::Outbound
            || self.is_unknown(node)
            || self.thrown_exit == Some(node)
    }
    /// The hub pair whose outbound hub `node` is.
    pub fn outbound_owner(&self, node: Id) -> Option<HubKey> {
        (self.nodes.role(node) == Role::Outbound).then(|| self.hub_owners[&node])
    }
    /// The filter a backward search continues with beyond `node`. An
    /// inbound hub holds only markers, so a search selecting a real origin
    /// ends there. (`Filter::Origin` never names an unknown or a marker.)
    pub fn backward_filter(&self, node: Id, filter: Filter) -> Filter {
        match (self.nodes.role(node), filter) {
            (Role::Inbound, Filter::Origin(_)) => Filter::Empty,
            _ => filter,
        }
    }
    /// The reasons whose marker `node` holds, as bits (`1 << Reason`); an
    /// unknown holds its own reason. Search reports an unknown only over
    /// edges whose sources hold its marker (`search::sites`).
    pub fn marker_reasons(&self, node: Id) -> u8 {
        if let Some(reason) = self.reason(node)
            && !self.is_marker(node)
        {
            return 1 << reason as u8;
        }
        let mut reasons = 0;
        for (index, marker) in self.markers.iter().enumerate() {
            if marker.is_some_and(|marker| self.values[node].contains(marker)) {
                reasons |= 1 << index;
            }
        }
        reasons
    }
    /// Whether a hub node: search expands hub chains in place.
    pub fn is_hub(&self, node: Id) -> bool {
        matches!(self.nodes.role(node), Role::Inbound | Role::Outbound)
    }
    /// Whether the storage of the pair's origin is linked to its hubs.
    pub fn storage_linked(&self, key: HubKey) -> bool {
        self.hubs.get(&key).is_some_and(|hub| hub.storage)
    }
    /// The hubs of an escaped origin, created on first use.
    pub fn hub(&mut self, key: HubKey) -> (Id, Id) {
        if let Some(hub) = self.hubs.get(&key) {
            return (hub.inbound, hub.outbound);
        }
        let location = self.location(key);
        let node = |graph: &mut Self, role: Role, label: &str| {
            let id = graph.node(
                site("escape_hub", Some(label), None, location.clone()),
                Report::Internal,
            );
            graph.nodes.set_role(id, role);
            graph.hub_owners.insert(id, key);
            id
        };
        let inbound = node(self, Role::Inbound, "inbound");
        let outbound = node(self, Role::Outbound, "outbound");
        self.hubs.insert(
            key,
            Hub {
                inbound,
                outbound,
                storage: false,
            },
        );
        (inbound, outbound)
    }
    /// The marker of `reason`, one per reason for the request (design
    /// section 6): an unknown node that no edge reaches, which every slot
    /// holds for the unknowns of that reason reaching it, each unknown's own
    /// node included. Search recovers the located unknowns it stands for
    /// over the edges (`search::sites`). Made at its first use, at `slot`'s
    /// location, which no answer reports.
    fn marker_of(&mut self, reason: Reason, slot: Id) -> Id {
        let index = reason as usize;
        if let Some(marker) = self.markers[index] {
            return marker;
        }
        let location = self.location(slot);
        let id = self.node(
            site("unknown", Some("marker"), None, location),
            Report::Internal,
        );
        self.nodes.set_role(id, Role::Marker);
        self.nodes
            .set_unknown(id, reason, "marker of the located unknowns of its reason");
        self.markers[index] = Some(id);
        self.include(id, id);
        id
    }
    /// An edge made by escape linking, counted for the scaling tests.
    fn escape_edge(&mut self, from: Id, to: Id, step: Option<StepSpec<'_>>) {
        #[cfg(test)]
        let before = self.edges.len();
        let edges = self.edges.len();
        self.edge(from, to, step);
        if self.nodes.role(from) == Role::Outbound && self.edges.len() > edges {
            self.outbound_links.push((from, to));
        }
        #[cfg(test)]
        {
            self.escape_counts.links += self.edges.len() - before;
        }
    }
    /// Escape rule 1: `origin` arrived directly at the exit `unknown`. Its
    /// outbound hub reaches the unknown, and the unknown feeds its inbound
    /// hub, each through an `escape` step at the unknown. Linked once.
    pub fn escape_direct(&mut self, origin: Id, unknown: Id) {
        if !self.direct_escapes.insert((origin, unknown)) {
            return;
        }
        if let Some(reason) = self.reason(unknown) {
            self.add_escape_reasons(origin, 1 << reason as u8);
        }
        let (inbound, outbound) = self.hub(origin);
        let witness = Some(node_step(StepName::Escape, unknown));
        self.escape_edge(outbound, unknown, witness);
        self.escape_edge(unknown, inbound, witness);
    }
    /// Escape rule 3: `origin` arrived in storage of the escaped `holder`.
    /// The pair is linked hub to hub once, however many sites the holder
    /// escapes at; the origin's sites are found through the chain.
    pub fn escape_held(&mut self, holder: HubKey, held: HubKey) {
        if !self.held_escapes.insert((holder, held)) {
            return;
        }
        self.held_of.entry(holder).or_default().push(held);
        // A holder that escaped by an unrecorded route (an export, a
        // search's projection) counts as external.
        let bits = self.escape_reasons.get(&holder).copied().unwrap_or(1);
        self.add_escape_reasons(held, bits);
        let (holder_inbound, holder_outbound) = self.hub(holder);
        let (inbound, outbound) = self.hub(held);
        self.escape_edge(holder_inbound, inbound, None);
        self.escape_edge(outbound, holder_outbound, None);
    }
    /// Escape rule 2: every storage slot of an escaped origin, including
    /// slots created later, is linked to its hubs. External code may write
    /// any key, so the unknown-key slot exists from here on.
    pub fn escape_storage(&mut self, key: HubKey) {
        self.hub(key);
        if self.storage_linked(key) {
            return;
        }
        if !self.escaped(key) {
            self.escapes.push(key);
        }
        self.hubs.get_mut(&key).expect("hub").storage = true;
        self.unknown_key(key);
        for slot in self.storage_of(key).to_vec() {
            self.link_storage(key, slot);
        }
    }
    fn link_storage(&mut self, key: HubKey, slot: Id) {
        let (inbound, outbound) = self.hub(key);
        if !self.read_only.contains(&slot) {
            self.escape_edge(inbound, slot, None);
        }
        self.escape_edge(slot, outbound, None);
    }
    /// Row 19's environment hubs: the read hub of the scope `parent`
    /// feeds that of its child scope `child`, and the child's write hub
    /// feeds the parent's, so an eval in a scope reaches its ancestors'
    /// bindings and never a sibling's.
    pub fn link_hubs(&mut self, child: HubKey, parent: HubKey) {
        let (child_inbound, child_outbound) = self.hub(child);
        let (parent_inbound, parent_outbound) = self.hub(parent);
        self.escape_edge(parent_outbound, child_outbound, None);
        self.escape_edge(child_inbound, parent_inbound, None);
    }
    /// Escape rule 4: an escaped function's inbound hub feeds `target` (a
    /// parameter, the receiver, class results, a captured binding).
    pub fn enter_hub(&mut self, key: HubKey, target: Id) {
        let (inbound, _) = self.hub(key);
        self.escape_edge(inbound, target, None);
    }
    /// Escape rule 4: `source` (a return, class results, a captured binding)
    /// feeds an escaped function's outbound hub.
    pub fn leave_hub(&mut self, key: HubKey, source: Id) {
        let (_, outbound) = self.hub(key);
        self.escape_edge(source, outbound, None);
    }
}
pub(super) fn site(
    kind: &str,
    role: Option<&str>,
    name: Option<String>,
    location: Location,
) -> Site {
    Site {
        kind: kind.into(),
        role: role.map(str::to_owned),
        name,
        key: None,
        key_kind: None,
        key_class: None,
        owner: None,
        location,
    }
}
pub(super) fn step<'k>(name: StepName, at: impl Into<StepAt<'k>>) -> StepSpec<'k> {
    StepSpec {
        name,
        index: None,
        key: None,
        at: at.into(),
    }
}
/// A step at `node`'s own location.
pub(super) fn node_step(name: StepName, node: Id) -> StepSpec<'static> {
    StepSpec {
        name,
        index: None,
        key: None,
        at: StepAt::Node(node),
    }
}
/// A `field_store` or `field_load` step under `key`.
pub(super) fn field_step<'k>(
    name: StepName,
    key: impl Into<StepKey<'k>>,
    at: impl Into<StepAt<'k>>,
) -> StepSpec<'k> {
    StepSpec {
        key: Some(key.into()),
        ..step(name, at)
    }
}
/// The key `__proto__`, shared, so that a step under it borrows its key
/// instead of making one.
pub(super) fn proto_key() -> &'static Key {
    static KEY: std::sync::LazyLock<Key> = std::sync::LazyLock::new(|| Key::from("__proto__"));
    &KEY
}
/// The key `raw` of a tagged template's strings array, shared likewise.
pub(super) fn raw_key() -> &'static Key {
    static KEY: std::sync::LazyLock<Key> = std::sync::LazyLock::new(|| Key::from("raw"));
    &KEY
}
/// The key `prototype`, which construction and class heritage read, shared
/// likewise.
pub(super) fn prototype_key() -> &'static Key {
    static KEY: std::sync::LazyLock<Key> = std::sync::LazyLock::new(|| Key::from("prototype"));
    &KEY
}
/// The key `constructor` of a function's own prototype, shared likewise.
pub(super) fn constructor_key() -> &'static Key {
    static KEY: std::sync::LazyLock<Key> = std::sync::LazyLock::new(|| Key::from("constructor"));
    &KEY
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::SourcePosition;

    fn at(line: usize) -> Location {
        let position = SourcePosition { line, column: 1 };
        Location {
            file: "app.ts".into(),
            start: position,
            end: position,
        }
    }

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

    /// The borrowed place of `located(file, start, end)`.
    fn parts(
        file: &'static str,
        start: (usize, usize),
        end: (usize, usize),
    ) -> (&'static str, SourcePosition, SourcePosition) {
        let location = located(file, start, end);
        (file, location.start, location.end)
    }

    /// The public step of each edge, in creation order.
    fn edge_steps(graph: &Graph) -> Vec<Option<Step>> {
        graph
            .edges
            .iter()
            .map(|edge| edge.step().map(|step| graph.public_step(step)))
            .collect()
    }

    /// A public step written out field by field, independently of the graph.
    fn public(
        name: &str,
        index: Option<usize>,
        key: Option<(&str, Option<&str>, Option<Location>)>,
        location: Location,
    ) -> Step {
        Step {
            step: name.into(),
            index,
            key: key.as_ref().map(|(label, _, _)| (*label).into()),
            key_kind: key.as_ref().and_then(|(_, kind, _)| kind.map(Into::into)),
            key_class: key.and_then(|(_, _, class)| class),
            location,
        }
    }

    /// Every message of the precedence is one a rule reports, verbatim.
    #[test]
    fn every_ranked_message_is_a_reported_message() {
        // The table's own entry is one occurrence in this file.
        let sources = [
            include_str!("graph.rs"),
            include_str!("solve.rs"),
            include_str!("facts.rs"),
            include_str!("../value_flow.rs"),
        ];
        for message in super::MESSAGE_PRECEDENCE {
            let quoted = format!("\"{message}\"");
            let uses: usize = sources
                .iter()
                .map(|source| source.matches(&quoted).count())
                .sum();
            assert!(uses > 1, "{message:?} is not a reported message");
        }
    }
    #[test]
    fn an_edge_is_at_most_forty_bytes() {
        // V7's budget rule assumes compact edges; 232 bytes each held about
        // 4 GB on the corpus. An edge holds 32-bit endpoints, a step handle,
        // a packed filter and its three chain links (`Edges`, V7f).
        assert!(
            std::mem::size_of::<Edge>() <= 40,
            "{}",
            std::mem::size_of::<Edge>()
        );
        assert_eq!(std::mem::size_of::<Edge>(), 28);
    }

    /// Random arrivals at one slot, through `include` and so `admits`, the
    /// one owner of the cap, against a plain model of the cap (adopted
    /// assumption 7): a marker is always stored, and an unknown arrives as
    /// its reason's marker; a value the slot holds changes nothing; below
    /// the limit, markers aside, a value is stored; otherwise the slot
    /// fills once, taking its `too_many_values` marker, and the value is
    /// turned away. Pools just under, at and over the limit, most arrivals
    /// duplicates (T30-3: at the limit `admits` answers `Held` for a value
    /// the slot holds, and `include` does not search for it again).
    #[test]
    fn random_arrivals_at_one_slot_follow_the_cap() {
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut below = |n: usize| {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            (state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33) as usize % n
        };
        let reasons = [
            Reason::ExternalCode,
            Reason::UnsupportedSemanticForm,
            Reason::UnrepresentableIdentity,
            Reason::TooManyValues,
        ];
        for pool in [
            VALUE_LIMIT - 1,
            VALUE_LIMIT,
            VALUE_LIMIT + 1,
            VALUE_LIMIT + 64,
        ] {
            let mut graph = Graph::default();
            let slot = graph.node(site("expression", None, None, at(1)), Report::Internal);
            let mut arriving: Vec<Id> = (0..pool)
                .map(|index| graph.node(site("literal", None, None, at(index + 2)), Report::Origin))
                .collect();
            // Every reason's marker exists before the slot can fill.
            let unknowns: Vec<Id> = reasons
                .iter()
                .map(|reason| graph.unknown(at(1), reason.as_str(), "unknown"))
                .collect();
            let markers: Vec<Id> = reasons
                .iter()
                .map(|&reason| graph.markers[reason as usize].expect("made with its unknown"))
                .collect();
            arriving.extend_from_slice(&unknowns);
            arriving.extend_from_slice(&markers);
            graph.pending.clear();
            // The model.
            let mut held = std::collections::BTreeSet::new();
            let mut stored = Vec::new();
            let mut refused = Vec::new();
            let mut full = false;
            for _ in 0..16 * pool {
                let origin = arriving[below(arriving.len())];
                graph.include(slot, origin);
                let value = match reasons.iter().position(|&reason| {
                    unknowns.contains(&origin) && graph.reason(origin) == Some(reason)
                }) {
                    Some(index) => markers[index],
                    None => origin,
                };
                if markers.contains(&value) || held.contains(&value) {
                    if held.insert(value) {
                        stored.push(value);
                    }
                } else if held.iter().filter(|held| !markers.contains(held)).count() < VALUE_LIMIT {
                    held.insert(value);
                    stored.push(value);
                } else {
                    if !full {
                        full = true;
                        let marker = markers[Reason::TooManyValues as usize];
                        if held.insert(marker) {
                            stored.push(marker);
                        }
                    }
                    refused.push((slot, value));
                }
            }
            let arrivals: Vec<Id> = graph
                .pending
                .iter()
                .filter(|&&(at, _)| at == slot)
                .map(|&(_, value)| value)
                .collect();
            assert_eq!(arrivals, stored, "pool {pool}: values stored, in order");
            assert_eq!(
                graph.turned_away.iter().copied().collect::<Vec<_>>(),
                refused,
                "pool {pool}"
            );
            assert_eq!(
                graph.values[slot].iter().collect::<Vec<_>>(),
                held.iter().copied().collect::<Vec<_>>(),
                "pool {pool}"
            );
            assert_eq!(graph.full(slot).is_some(), full, "pool {pool}");
            assert_eq!(
                full,
                pool > VALUE_LIMIT,
                "pool {pool}: the pool decides fullness"
            );
        }
    }

    #[test]
    #[should_panic(expected = "value-flow graph outgrew 32-bit ids")]
    fn an_id_beyond_32_bits_fails_instead_of_wrapping() {
        assert_eq!(narrow(u32::MAX as usize), u32::MAX);
        narrow(u32::MAX as usize + 1);
    }

    #[test]
    fn describing_and_interning_an_existing_step_allocates_nothing() {
        // Every kind of place and key a producer uses: a borrowed location,
        // borrowed location parts (`semantic::location_parts`), a node, a
        // property operation, the operation's own key and a shared key.
        let mut graph = Graph::default();
        let here = located("app.ts", (4, 1), (4, 9));
        let node = graph.node(
            site("expression", None, None, here.clone()),
            Report::Internal,
        );
        let other = graph.node(site("expression", None, None, at(2)), Report::Internal);
        let slot = graph.node(site("expression", None, None, at(3)), Report::Internal);
        let unknown = graph.unknown(here.clone(), "external_code", "outside");
        let key = Key::from("x");
        graph.properties.push(Property {
            receiver: node,
            key: Some(key.clone()),
            value: other,
            access: Access::Load,
            location: here.clone(),
            object: Member::Computed,
            array: Member::Computed,
            function: Member::Computed,
            class: Member::Computed,
        });
        fn specs<'k>(here: &'k Location, key: &'k Key, node: Id) -> [StepSpec<'k>; 9] {
            let parts = (here.file.as_str(), here.start, here.end);
            [
                step(StepName::Escape, here),
                step(StepName::Escape, parts),
                node_step(StepName::Escape, node),
                step(StepName::Escape, StepAt::Property(0)),
                step(StepName::Argument, here).with_index(Some(1)),
                field_step(StepName::FieldLoad, key, here),
                field_step(StepName::FieldLoad, StepKey::Property(0), here),
                field_step(StepName::FieldLoad, key, StepAt::Node(node)),
                field_step(StepName::FieldStore, proto_key(), parts),
            ]
        }
        let handles = specs(&here, &key, node).map(|spec| graph.step_id(spec));
        for spec in specs(&here, &key, node) {
            graph.edge(node, other, Some(spec));
        }
        graph.exchange(unknown, slot);
        // Equal places and keys made differently share one handle.
        assert!(handles[..4].iter().all(|&handle| handle == handles[0]));
        assert!(handles[5..8].iter().all(|&handle| handle == handles[5]));
        let edges = graph.edges.len();
        let steps = graph.steps.parts.len();
        let ((), allocations) = crate::test_allocations::counted(|| {
            let specs = specs(&here, &key, node);
            for index in 0..specs.len() {
                assert!(graph.step_id(specs[index]) == handles[index]);
                graph.edge(node, other, Some(specs[index]));
            }
            graph.exchange(unknown, slot);
        });
        assert_eq!(allocations, 0);
        assert_eq!((graph.edges.len(), graph.steps.parts.len()), (edges, steps));
    }

    #[test]
    fn an_edge_repeated_between_two_nodes_is_one_edge() {
        let mut graph = Graph::default();
        let from = graph.node(site("expression", None, None, at(1)), Report::Internal);
        let to = graph.node(site("expression", None, None, at(2)), Report::Internal);
        let other = graph.node(site("expression", None, None, at(3)), Report::Internal);
        let here = located("app.ts", (4, 1), (4, 9));
        let assign = || Some(step(StepName::Assign, &here));
        graph.transfer(from, to, assign(), Filter::All);
        graph.transfer(from, to, assign(), Filter::All);
        graph.edge(from, to, assign());
        graph.transfer(from, to, None, Filter::All);
        graph.transfer(from, to, None, Filter::All);
        // A different filter between the same nodes is another edge.
        graph.transfer(from, to, assign(), Filter::Receivers);
        graph.transfer(from, to, assign(), Filter::Receivers);
        graph.transfer(from, to, None, Filter::Origin(other));
        graph.transfer(from, to, None, Filter::Origin(to));
        // The same step between other nodes is another edge.
        graph.transfer(to, from, assign(), Filter::All);
        graph.transfer(from, other, assign(), Filter::All);
        let edges: Vec<_> = graph
            .edges
            .iter()
            .map(|edge| (edge.from(), edge.to(), edge.filter()))
            .collect();
        assert_eq!(
            edges,
            [
                (from, to, Filter::All),
                (from, to, Filter::All),
                (from, to, Filter::Receivers),
                (from, to, Filter::Origin(other)),
                (from, to, Filter::Origin(to)),
                (to, from, Filter::All),
                (from, other, Filter::All),
            ]
        );
        let assigned = Some(public("assign", None, None, here.clone()));
        assert_eq!(
            edge_steps(&graph),
            [
                assigned.clone(),
                None,
                assigned.clone(),
                None,
                None,
                assigned.clone(),
                assigned
            ]
        );
        let outgoing: Vec<_> = graph.edges.outgoing(from).iter(&graph.edges).collect();
        let incoming: Vec<_> = graph.edges.incoming(to).iter(&graph.edges).collect();
        assert_eq!(outgoing, [0, 1, 2, 3, 4, 6]);
        assert_eq!(incoming, [0, 1, 2, 3, 4]);
    }

    /// Steps that differ from the first in exactly one public field (name,
    /// index, key, key kind, key class, or one part of the location), and
    /// steps made differently that are equal, each with its public record.
    fn step_cases<'k>(graph: &mut Graph, keys: &'k [Key]) -> Vec<(StepSpec<'k>, Step)> {
        let here = located("app.ts", (4, 1), (4, 9));
        let here_at = parts("app.ts", (4, 1), (4, 9));
        let class = located("app.ts", (1, 1), (9, 2));
        let other_class = located("app.ts", (10, 1), (19, 2));
        let node = graph.node(
            site("expression", None, None, here.clone()),
            Report::Internal,
        );
        let [
            x,
            y,
            symbol_text,
            symbol,
            private_text,
            private,
            other_private,
        ] = keys
        else {
            panic!("seven keys");
        };
        let text = |label| Some((label, None, None));
        vec![
            (
                step(StepName::Assign, here_at),
                public("assign", None, None, here.clone()),
            ),
            (
                step(StepName::Select, here_at),
                public("select", None, None, here.clone()),
            ),
            (
                step(StepName::Argument, here_at).with_index(None),
                public("argument", None, None, here.clone()),
            ),
            (
                step(StepName::Argument, here_at).with_index(Some(1)),
                public("argument", Some(1), None, here.clone()),
            ),
            (
                step(StepName::Argument, here_at).with_index(Some(2)),
                public("argument", Some(2), None, here.clone()),
            ),
            (
                step(StepName::Argument, here_at),
                public("argument", None, None, here.clone()),
            ),
            (
                node_step(StepName::Assign, node),
                public("assign", None, None, here.clone()),
            ),
            (
                node_step(StepName::Escape, node),
                public("escape", None, None, here.clone()),
            ),
            (
                step(StepName::Assign, parts("other.ts", (4, 1), (4, 9))),
                public("assign", None, None, located("other.ts", (4, 1), (4, 9))),
            ),
            (
                step(StepName::Assign, parts("app.ts", (5, 1), (4, 9))),
                public("assign", None, None, located("app.ts", (5, 1), (4, 9))),
            ),
            (
                step(StepName::Assign, parts("app.ts", (4, 2), (4, 9))),
                public("assign", None, None, located("app.ts", (4, 2), (4, 9))),
            ),
            (
                step(StepName::Assign, parts("app.ts", (4, 1), (5, 9))),
                public("assign", None, None, located("app.ts", (4, 1), (5, 9))),
            ),
            (
                step(StepName::Assign, parts("app.ts", (4, 1), (4, 8))),
                public("assign", None, None, located("app.ts", (4, 1), (4, 8))),
            ),
            (
                field_step(StepName::FieldLoad, x, here_at),
                public("field_load", None, text("x"), here.clone()),
            ),
            (
                field_step(StepName::FieldLoad, y, here_at),
                public("field_load", None, text("y"), here.clone()),
            ),
            (
                field_step(StepName::FieldStore, x, here_at),
                public("field_store", None, text("x"), here.clone()),
            ),
            // The same label under three kinds of key.
            (
                field_step(StepName::FieldLoad, symbol_text, here_at),
                public("field_load", None, text("Symbol.iterator"), here.clone()),
            ),
            (
                field_step(StepName::FieldLoad, symbol, here_at),
                public(
                    "field_load",
                    None,
                    Some(("Symbol.iterator", Some("symbol"), None)),
                    here.clone(),
                ),
            ),
            (
                field_step(StepName::FieldLoad, private_text, here_at),
                public("field_load", None, text("#x"), here.clone()),
            ),
            (
                field_step(StepName::FieldLoad, private, here_at),
                public(
                    "field_load",
                    None,
                    Some(("#x", Some("private"), Some(class.clone()))),
                    here.clone(),
                ),
            ),
            // The same private name declared by another class.
            (
                field_step(StepName::FieldLoad, other_private, here_at),
                public(
                    "field_load",
                    None,
                    Some(("#x", Some("private"), Some(other_class))),
                    here.clone(),
                ),
            ),
            (
                field_step(StepName::FieldLoad, x, parts("b.ts", (4, 1), (4, 9))),
                public(
                    "field_load",
                    None,
                    text("x"),
                    located("b.ts", (4, 1), (4, 9)),
                ),
            ),
        ]
    }

    fn case_keys() -> Vec<Key> {
        let private = |class| Key::Private {
            class,
            name: "#x".into(),
        };
        vec![
            Key::from("x"),
            Key::from("y"),
            Key::from("Symbol.iterator"),
            Key::Symbol("iterator"),
            Key::from("#x"),
            private(located("app.ts", (1, 1), (9, 2))),
            private(located("app.ts", (10, 1), (19, 2))),
        ]
    }

    /// T30-2: the one key interner (`Keys`) that steps, storage and records
    /// share. A handle gives back exactly the key it was made from; keys
    /// that differ in any way (case, canonically equivalent spellings, a
    /// symbol and the string of its label, a private name and the string of
    /// its spelling, private names of two classes) get different handles,
    /// though several present the same label; and handles count in
    /// first-interning order, repeats taking none.
    #[test]
    fn keys_round_trip_exactly_apart_in_first_seen_order() {
        let mut keys = Keys::default();
        let mut distinct = case_keys();
        for key in ["X", "", "\u{e9}", "e\u{301}"] {
            distinct.push(Key::from(key));
        }
        assert!(keys.find(&distinct[0]).is_none());
        // Each key, then all of them again, interleaved with repeats.
        let mut sequence = Vec::new();
        for (index, key) in distinct.iter().enumerate() {
            sequence.push(key.clone());
            sequence.push(distinct[index / 2].clone());
        }
        let mut seen: Vec<Key> = Vec::new();
        for key in &sequence {
            let id = keys.intern(key);
            let first = seen
                .iter()
                .position(|other| other == key)
                .unwrap_or_else(|| {
                    seen.push(key.clone());
                    seen.len() - 1
                });
            assert_eq!(id.index(), first, "{key:?} is numbered in first-seen order");
            assert_eq!(keys.get(id), key, "{key:?} round-trips");
            assert_eq!(keys.find(key), Some(id));
        }
        assert_eq!(keys.len(), distinct.len());
        let ids: Vec<KeyId> = distinct.iter().map(|key| keys.intern(key)).collect();
        for (i, left) in distinct.iter().enumerate() {
            assert_eq!(keys.get(ids[i]), left);
            for (j, right) in distinct.iter().enumerate() {
                assert_eq!(ids[i] == ids[j], i == j, "{left:?} and {right:?}");
            }
        }
        // Labels alone would merge some of these keys.
        assert_eq!(keys.get(ids[2]).label(), keys.get(ids[3]).label());
        assert_eq!(keys.get(ids[5]).label(), keys.get(ids[6]).label());
        assert_ne!(ids[2], ids[3]);
        assert_ne!(ids[5], ids[6]);
        assert!(keys.find(&Key::from("z")).is_none());
        assert_eq!(keys.len(), distinct.len());
    }

    #[test]
    fn steps_differing_in_one_public_field_are_different_edges() {
        let mut graph = Graph::default();
        let keys = case_keys();
        let cases = step_cases(&mut graph, &keys);
        let from = graph.node(site("expression", None, None, at(1)), Report::Internal);
        let to = graph.node(site("expression", None, None, at(2)), Report::Internal);
        for _ in 0..2 {
            for (spec, _) in &cases {
                graph.edge(from, to, Some(*spec));
            }
        }
        // One edge per distinct public step, in first-creation order.
        let mut expected: Vec<Option<Step>> = Vec::new();
        for (_, public) in &cases {
            if !expected.contains(&Some(public.clone())) {
                expected.push(Some(public.clone()));
            }
        }
        assert_eq!(expected.len(), cases.len() - 2, "two cases repeat a step");
        assert_eq!(edge_steps(&graph), expected);
    }

    #[test]
    fn two_steps_share_a_handle_exactly_when_their_public_steps_are_equal() {
        let mut graph = Graph::default();
        let keys = case_keys();
        let cases = step_cases(&mut graph, &keys);
        let handles: Vec<_> = cases.iter().map(|(spec, _)| graph.step_id(*spec)).collect();
        for (i, (_, left)) in cases.iter().enumerate() {
            assert_eq!(&graph.public_step(handles[i]), left, "case {i}");
            for (j, (_, right)) in cases.iter().enumerate() {
                assert_eq!(handles[i] == handles[j], left == right, "cases {i} and {j}");
            }
        }
        // Interning an existing step adds nothing to the table.
        let before = graph.steps.parts.len();
        for (spec, _) in &cases {
            graph.step_id(*spec);
        }
        assert_eq!(graph.steps.parts.len(), before);
        assert_eq!(graph.steps.keys.len(), 7);
        // V7i: steps keep no file table; their files are the nodes' texts,
        // and interning the steps again stores none.
        let texts = graph.nodes.text_count();
        for (spec, _) in &cases {
            graph.step_id(*spec);
        }
        assert_eq!(graph.nodes.text_count(), texts);
    }

    #[test]
    fn defined_filters_intersect_every_filter_exactly_in_both_orders() {
        // V4e-2: a default's element takes every value but a known
        // `undefined` (`Filter::Defined`); a search composing it with any
        // other filter keeps exactly what both accept.
        let mut graph = Graph::default();
        let null = graph.node(site("literal", None, None, at(1)), Report::Origin);
        graph.nullish_origins.insert(null);
        let number = graph.node(site("literal", None, None, at(2)), Report::Origin);
        let computed = graph.node(site("computed", None, None, at(3)), Report::Origin);
        let undefined = graph.node(site("computed", None, None, at(6)), Report::Origin);
        graph.key_classes.insert(undefined, KeyClass::Undefined);
        let function = graph.node(site("function", None, None, at(4)), Report::Origin);
        graph.callables.insert(function);
        graph.constructors.insert(function);
        graph.allocations.insert(function, Allocation::Function);
        let unknown = graph.unknown(at(5), "external_code", "unknown");
        let filters = [
            Filter::All,
            Filter::Objects,
            Filter::Receivers,
            Filter::Constructors,
            Filter::Callables,
            Filter::CallableConstructors,
            Filter::Origin(null),
            Filter::Origin(undefined),
            Filter::Origin(function),
            Filter::Reason(Reason::of("external_code")),
            Filter::Unknowns,
            Filter::Primitives,
            Filter::Nulls,
            Filter::Empty,
            Filter::Defined,
            Filter::DefinedPrimitives,
        ];
        for defined in [Filter::Defined, Filter::DefinedPrimitives] {
            for filter in filters {
                for (left, right) in [(defined, filter), (filter, defined)] {
                    let both = graph.intersect(left, right);
                    for origin in [null, number, computed, undefined, function, unknown] {
                        assert_eq!(
                            graph.accepts(both, origin),
                            graph.accepts(left, origin) && graph.accepts(right, origin),
                            "{left:?} and {right:?} on {origin}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn nulls_intersect_every_filter_exactly_in_both_orders() {
        // A search composes edge filters by intersection; it must keep
        // exactly what both filters accept, whichever comes first, or a
        // `null` admitted by propagation is lost on the way back.
        let mut graph = Graph::default();
        let null = graph.node(site("literal", None, None, at(1)), Report::Origin);
        graph.nullish_origins.insert(null);
        let number = graph.node(site("literal", None, None, at(2)), Report::Origin);
        let computed = graph.node(site("computed", None, None, at(3)), Report::Origin);
        let function = graph.node(site("function", None, None, at(4)), Report::Origin);
        graph.callables.insert(function);
        graph.constructors.insert(function);
        let unknown = graph.unknown(at(5), "external_code", "unknown");
        let filters = [
            Filter::All,
            Filter::Objects,
            Filter::Receivers,
            Filter::Constructors,
            Filter::Callables,
            Filter::CallableConstructors,
            Filter::Origin(null),
            Filter::Origin(number),
            Filter::Reason(Reason::of("external_code")),
            Filter::Unknowns,
            Filter::Primitives,
            Filter::Nulls,
            Filter::Empty,
        ];
        for filter in filters {
            for (left, right) in [(Filter::Nulls, filter), (filter, Filter::Nulls)] {
                let both = graph.intersect(left, right);
                for origin in [null, number, computed, function, unknown] {
                    assert_eq!(
                        graph.accepts(both, origin),
                        graph.accepts(left, origin) && graph.accepts(right, origin),
                        "{left:?} and {right:?} on {origin}"
                    );
                }
            }
        }
        assert_eq!(
            graph.intersect(Filter::Nulls, Filter::Primitives),
            Filter::Nulls
        );
        assert_eq!(
            graph.intersect(Filter::Primitives, Filter::Nulls),
            Filter::Nulls
        );
    }

    /// Places that differ in one part only (the file, the start's line or
    /// column, or the end's) are different keys: each has its own boundary
    /// and its own message, and a lookup with an equal location made anew
    /// finds the same one (V7e).
    #[test]
    fn places_differing_in_one_part_keep_their_own_boundary_and_message() {
        let mut graph = Graph::default();
        let places = [
            located("a.ts", (2, 3), (4, 5)),
            located("b.ts", (2, 3), (4, 5)),
            located("a.ts", (1, 3), (4, 5)),
            located("a.ts", (2, 4), (4, 5)),
            located("a.ts", (2, 3), (3, 5)),
            located("a.ts", (2, 3), (4, 6)),
            // Start and end swapped: the same points, in other roles.
            located("a.ts", (4, 5), (2, 3)),
        ];
        let messages: Vec<String> = (0..places.len()).map(|i| format!("message {i}")).collect();
        let ids: Vec<Id> = places
            .iter()
            .enumerate()
            .map(|(i, place)| graph.boundary(place.clone(), &messages[i]))
            .collect();
        for (i, place) in places.iter().enumerate() {
            for j in 0..i {
                assert_ne!(ids[i], ids[j], "{i} and {j}");
            }
            assert_eq!(graph.message(ids[i]), messages[i]);
            assert_eq!(graph.location(ids[i]), *place);
            // A later offer that loses keeps the winner; the same id comes
            // back.
            assert_eq!(graph.boundary(place.clone(), "zz loses"), ids[i]);
            assert_eq!(graph.message(ids[i]), messages[i]);
        }
        assert_eq!(graph.boundaries, ids);
        assert_eq!(
            (graph.boundary_sites.len(), graph.messages.len()),
            (places.len(), places.len())
        );
        // A boundary found through a record's own location is the same one.
        graph.properties.push(Property {
            receiver: ids[0],
            key: None,
            value: ids[0],
            access: Access::Load,
            location: places[3].clone(),
            object: Member::Computed,
            array: Member::Computed,
            function: Member::Computed,
            class: Member::Computed,
        });
        assert_eq!(graph.boundary_at(StepAt::Property(0), "zz loses"), ids[3]);
        // An unknown registered at a place with a boundary is not a second
        // boundary; one at a new place is.
        let shared = graph.unknown(places[1].clone(), "external_code", "other");
        graph.register_boundary(shared);
        assert_eq!(graph.boundaries, ids);
        let fresh = graph.unknown(located("c.ts", (2, 3), (4, 5)), "external_code", "c");
        graph.register_boundary(fresh);
        assert_eq!(graph.boundaries.last(), Some(&fresh));
        assert_eq!(graph.boundary(located("c.ts", (2, 3), (4, 5)), "zz"), fresh);
    }

    /// The same message offered at many places is stored once: an offer of
    /// a stored text, winning or losing, allocates nothing and stores no
    /// text, and each place reports its precedence winner (V7e).
    #[test]
    fn a_message_offered_at_many_places_is_stored_once() {
        let mut graph = Graph::default();
        let unknowns: Vec<Id> = (1..=200)
            .map(|line| graph.unknown(at(line), "external_code", "outside"))
            .collect();
        let listed = "built-in prototype member; external code is not examined";
        assert!(message_precedence(listed) < message_precedence("outside"));
        graph.offer_message_at(unknowns[0], StepAt::Node(unknowns[0]), listed);
        let texts = graph.nodes.text_count();
        let ((), allocations) = crate::test_allocations::counted(|| {
            for &unknown in &unknowns {
                graph.offer_message_at(unknown, StepAt::Node(unknown), listed);
                graph.offer_message_at(unknown, StepAt::Node(unknown), "outside");
            }
        });
        assert_eq!(allocations, 0);
        assert_eq!(graph.nodes.text_count(), texts);
        for &unknown in &unknowns {
            assert_eq!(graph.message(unknown), listed);
            assert_eq!(graph.node_unknown(unknown).unwrap().message, "outside");
        }
        // Each reason at a place has its own winner.
        let other = graph.reason_unknown(at(1), Reason::of("too_many_values"), "full", None);
        assert_eq!(graph.message(other), "full");
        assert_eq!(graph.message(unknowns[0]), listed);
    }

    /// V7i: a step's file is the file its place names, held as the nodes'
    /// text handle, so the step table keeps no file table of its own. A
    /// step at a file a node already stores stores no text and allocates
    /// nothing; files differing only in case, separator or normalization
    /// stay apart, and each step gives back its own file exactly.
    #[test]
    fn a_step_at_a_stored_file_stores_no_text_and_names_its_places_file() {
        let files = [
            "app.ts",
            "App.ts",
            "dir/app.ts",
            "dir\\app.ts",
            "\u{e9}.ts",
            "e\u{301}.ts",
        ];
        let mut graph = Graph::default();
        for file in files {
            graph.node(
                site("expression", None, None, located(file, (1, 1), (1, 2))),
                Report::Internal,
            );
        }
        // Size the step table past the steps below, so that interning them
        // grows nothing.
        for line in 1..=48 {
            graph.step_id(step(
                StepName::Assign,
                parts("app.ts", (line, 1), (line, 2)),
            ));
        }
        let texts = graph.nodes.text_count();
        let locations = files.map(|file| located(file, (7, 3), (7, 9)));
        let (handles, allocations) = crate::test_allocations::counted(|| {
            [0, 1, 2, 3, 4, 5].map(|i| graph.step_id(step(StepName::Assign, &locations[i])))
        });
        assert_eq!(allocations, 0);
        assert_eq!(graph.nodes.text_count(), texts);
        for (i, file) in files.iter().enumerate() {
            assert_eq!(
                graph.public_step(handles[i]).location,
                located(file, (7, 3), (7, 9))
            );
        }
        for (i, left) in handles.iter().enumerate() {
            for right in &handles[i + 1..] {
                assert!(left != right);
            }
        }
        // A step at a file no node stores keeps that file too.
        let new = graph.step_id(step(StepName::Assign, parts("new.ts", (1, 1), (1, 2))));
        assert_eq!(graph.public_step(new).location.file, "new.ts");
        assert_eq!(graph.nodes.text_count(), texts + 1);
    }

    /// Reason: the V7d census counted 4.19 M step slots at 64 bytes, plus
    /// a second copy of each as the index's key (306 MB and 268 MB). A step
    /// is a place (a file text handle and two 32-bit line/column points,
    /// 20 B; V7i, in place of a file index and the points), an index and a
    /// key index (4 B each, absent by a bit in `present`, so the last of
    /// each 32-bit range stays usable), and the name and presence bytes,
    /// aligned to 4. The index holds a 4-byte handle per slot, no parts.
    #[test]
    fn a_step_is_32_bytes_and_its_index_slot_4() {
        assert_eq!(std::mem::size_of::<StepParts>(), 32);
        assert_eq!(std::mem::size_of::<StepName>(), 1);
        assert_eq!(std::mem::size_of::<Option<StepId>>(), 4);
        assert_eq!(std::mem::size_of::<Point>(), 8);
    }

    /// Parts that differ in one field only are different steps, an absent
    /// index or key differs from every present one (zero and the last
    /// 32-bit value included), and every field comes back as given. V7i: a
    /// step's file is its place's, so the file variants are three files
    /// (one differing only in case) rather than three file indexes.
    #[test]
    fn compact_step_parts_keep_every_field_apart() {
        const FILES: [&str; 3] = ["a.ts", "b.ts", "A.ts"];
        let position = |line, column| SourcePosition { line, column };
        let last = u32::MAX as usize;
        let base = (
            StepName::Argument,
            Some(1),
            None,
            0,
            position(2, 3),
            position(4, 5),
        );
        let variants = [
            base,
            (
                StepName::Escape,
                Some(1),
                None,
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                None,
                None,
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(0),
                None,
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(2),
                None,
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(last),
                None,
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                Some(0),
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                Some(u32::MAX),
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                None,
                Some(0),
                0,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                1,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                2,
                position(2, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                0,
                position(1, 3),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                0,
                position(2, 4),
                position(4, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                0,
                position(2, 3),
                position(3, 5),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                0,
                position(2, 3),
                position(4, 6),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                0,
                position(4, 5),
                position(2, 3),
            ),
            (
                StepName::Argument,
                Some(1),
                None,
                0,
                position(last + 1, 1),
                position(1, last + 1),
            ),
        ];
        let mut nodes = Nodes::default();
        let parts = variants.map(|(name, index, key, file, start, end)| {
            StepParts::new(
                name,
                index,
                key,
                nodes.intern_place(FILES[file], start, end),
            )
        });
        for (i, (name, index, key, file, start, end)) in variants.iter().copied().enumerate() {
            let step = &parts[i];
            assert_eq!(
                (step.name, step.index(), step.key()),
                (name, index, key),
                "{i}"
            );
            assert_eq!(
                nodes.location_of(&step.place),
                Location {
                    file: FILES[file].into(),
                    start,
                    end
                },
                "{i}"
            );
            for j in 0..i {
                assert_ne!(parts[i], parts[j], "{i} and {j}");
            }
        }
    }

    /// The index returns each step's handle when it is looked up again,
    /// across every growth of the index, and stores no part: handles count
    /// from one in first-interning order, and the slots stay at most half
    /// full (V7e).
    #[test]
    fn the_step_index_returns_the_same_handle_across_growth() {
        let mut steps = Steps::default();
        let mut nodes = Nodes::default();
        let files: Vec<String> = (0..7).map(|file| format!("{file}.ts")).collect();
        let position = |line| SourcePosition { line, column: 1 };
        let mut step = |n: usize| {
            let place = nodes.intern_place(&files[n % 7], position(n + 1), position(n + 2));
            StepParts::new(
                StepName::Assign,
                (n % 3 == 0).then_some(n),
                (n % 5 == 0).then_some(narrow(n)),
                place,
            )
        };
        let count = 5000;
        let mut handles = Vec::new();
        for n in 0..count {
            let handle = steps.intern(step(n));
            assert_eq!(handle.0.get() as usize, n + 1);
            handles.push(handle);
            // Looked up again at once, and the first step after each growth.
            assert!(steps.intern(step(n)) == handle);
            assert!(steps.intern(step(0)) == handles[0]);
        }
        for (n, &handle) in handles.iter().enumerate() {
            assert!(steps.intern(step(n)) == handle, "{n}");
            assert_eq!(steps.parts[n], step(n));
        }
        assert_eq!(steps.parts.len(), count);
        let slots = steps.ids.slots.len();
        assert!(slots.is_power_of_two() && slots >= 2 * count, "{slots}");
        assert_eq!(
            steps.ids.slots.iter().filter(|slot| slot.is_some()).count(),
            count
        );
        // A lookup of a stored step allocates nothing.
        let ((), allocations) = crate::test_allocations::counted(|| {
            for n in 0..count {
                steps.intern(step(n));
            }
        });
        assert_eq!(allocations, 0);
    }
}
