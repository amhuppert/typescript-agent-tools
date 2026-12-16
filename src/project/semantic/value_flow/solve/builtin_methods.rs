//! ECMA-262 method summaries for project arrays, maps and sets (V4h).
//! One table chooses the behavior by receiver origin and exact callee name.
//! Every callee read still reports its built-in terminus. A summarized call
//! has a separate slot so other values of the receiver can dispatch as usual.
//! See `BuiltinMethods::finish` for selection of the read itself.
use super::super::graph::{
    Access, Allocation, Argument, Call, Filter, Graph, Id, Iteration, Key, KeyClass, Member,
    Position, Report, StepAt, StepName, site, step,
};
use super::registry::{SlotTable, Table};
use super::{AnalysisError, Control, FastMap, Solver};
use crate::references::Location;
use std::collections::BTreeMap;

/// Allocations whose built-in methods have value summaries. Template
/// strings arrays and collection iterators retain ordinary external calls.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Receiver {
    Array,
    Map,
    Set,
}
impl Receiver {
    fn of(graph: &Graph, origin: Id) -> Option<Self> {
        match graph.allocations.get(&origin) {
            Some(Allocation::Array)
                if matches!(
                    graph.kind(origin),
                    "array_literal" | "rest" | RESULT | "entry_pair"
                ) =>
            {
                Some(Self::Array)
            }
            Some(Allocation::Map) => Some(Self::Map),
            Some(Allocation::Set) => Some(Self::Set),
            _ => None,
        }
    }
}
/// The origin kind of a new array a summary returns.
const RESULT: &str = "array_method_result";
/// A summary's call of a callback value: `callee` called with `this` and
/// `arguments` at `location`, the call record and the slot its returns
/// reach. The caller registers it with the ordinary call machinery
/// (`Solver::register_call`, then `dispatch`) once its returns are routed.
fn call_back(
    graph: &mut Graph,
    location: &Location,
    callee: Id,
    this: Option<Id>,
    arguments: Vec<Id>,
) -> (usize, Id) {
    let returned = graph.node(
        site("expression", None, None, location.clone()),
        Report::Internal,
    );
    let invoked = graph.node(
        site("invoked", None, None, location.clone()),
        Report::Destination,
    );
    let callback = graph.calls.len();
    graph.callback_calls.insert(callback);
    graph.calls.push(Call {
        callee,
        instance: None,
        receiver: this,
        arguments: arguments
            .iter()
            .map(|&value| Argument {
                value,
                spread: false,
            })
            .collect(),
        value: returned,
        invoked,
        location: location.clone(),
    });
    (callback, returned)
}
/// A `computed` origin of `class` at `location`.
fn computed(graph: &mut Graph, class: KeyClass, location: &Location) -> Id {
    let origin = graph.node(
        site("computed", None, None, location.clone()),
        Report::Origin,
    );
    if class != KeyClass::AnyString {
        graph.key_classes.insert(origin, class);
    }
    origin
}
/// One new array origin per call site (`ArraySpeciesCreate` of an ordinary
/// array, `ArrayCreate`), reaching `value`: its elements slot.
fn new_array(graph: &mut Graph, value: Id, location: &Location) -> Id {
    let array = graph.node(site(RESULT, None, None, location.clone()), Report::Origin);
    graph.allocations.insert(array, Allocation::Array);
    graph.edge(array, value, None);
    graph.elements(array)
}

/// The origin kind of the iterator an array's `entries()` returns.
const ARRAY_ITERATOR: &str = "array_iterator";

/// What a summarized method does with project values.
#[derive(Clone, Copy)]
struct ArrayMethod {
    /// The callback the method calls, through the call machinery.
    callback: Option<Callback>,
    /// The arguments from this position on, each value a spread yields
    /// included, are stored into the receiver's elements.
    stores_from: Option<usize>,
    /// The summary applies only to a call without arguments.
    no_arguments: bool,
    /// The method may remove elements or move them to other indices
    /// (`Graph::resized`, which a pattern default reads).
    resizes: bool,
    result: Output,
}
/// How a summarized method calls argument 0. None of the arguments it
/// reads may be a spread.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Callback {
    /// `Call(callbackfn, thisArg, « kValue, 𝔽(k), O »)`: argument 1 is
    /// `thisArg`.
    Each,
    /// `SortCompare`'s `Call(comparefn, undefined, « x, y »)` with two
    /// elements; without argument 0 nothing is called.
    Compare,
    /// `Call(callbackfn, undefined, « accumulator, kValue, 𝔽(k), O »)`:
    /// argument 1 is `initialValue`.
    Reduce,
}
/// The call's value.
#[derive(Clone, Copy)]
enum Output {
    /// A new array of `Contents`.
    NewArray(Contents),
    /// One of the receiver's elements.
    Element,
    /// A primitive of this key class: no project value.
    Computed(KeyClass),
    /// `undefined`: no project value.
    Undefined,
    /// The receiver itself.
    Receiver,
    /// The accumulator: `initialValue`, or without it an element, and
    /// every callback return.
    Accumulator,
    /// An `array_iterator` yielding one `entry_pair` of a `computed` index
    /// and an element.
    Entries,
}
/// What a new array holds.
#[derive(Clone, Copy)]
enum Contents {
    /// The receiver's elements.
    Elements,
    /// The receiver's elements flattened one level (`FlattenIntoArray`
    /// with depth 1).
    FlatElements,
    /// What the callback returns.
    Returns,
    /// What the callback returns, flattened one level.
    FlatReturns,
}
const fn callback(result: Output) -> ArrayMethod {
    ArrayMethod {
        callback: Some(Callback::Each),
        ..plain(result)
    }
}
const fn plain(result: Output) -> ArrayMethod {
    ArrayMethod {
        callback: None,
        stores_from: None,
        no_arguments: false,
        resizes: false,
        result,
    }
}
const fn stores(from: usize, result: Output) -> ArrayMethod {
    ArrayMethod {
        stores_from: Some(from),
        ..plain(result)
    }
}
const fn resizing(method: ArrayMethod) -> ArrayMethod {
    ArrayMethod {
        resizes: true,
        ..method
    }
}
#[derive(Clone, Copy)]
enum Summary {
    Array(ArrayMethod),
    Insert,
    Get,
    Iterator(MapYield),
    Membership,
    Clear,
}
#[derive(Clone, Copy)]
enum MapYield {
    Key,
    Value,
    Entry,
}

/// The one table: per receiver kind and method name, its summary, each
/// taken from its ECMA-262 definition (`unmodified_builtins` keeps them):
///
/// - `push`, `unshift`: `Array.prototype.push` and `.unshift` set each
///   argument at an index of the receiver and return the new length.
/// - `map`, `filter`, `find`, `findLast`, `findIndex`, `findLastIndex`,
///   `forEach`, `some`, `every`, `flatMap`: `Array.prototype.map` (and so
///   on) perform `Call(callbackfn, thisArg, « kValue, 𝔽(k), O »)` for each
///   element; `map` stores each result in `ArraySpeciesCreate`'s new array
///   (an ordinary array for an ordinary receiver), `flatMap` passes each
///   result to `FlattenIntoArray` with depth 1, `filter` stores the elements
///   in a new array, `find` and `findLast` return an element (or
///   `undefined`), `findIndex` and `findLastIndex` a number, `some` and
///   `every` a boolean and `forEach` `undefined`.
/// - `reduce`: `Array.prototype.reduce` starts the accumulator at
///   `initialValue`, or without it at the first element, performs
///   `Call(callbackfn, undefined, « accumulator, kValue, 𝔽(k), O »)` for
///   each element, makes each result the accumulator, and returns it.
/// - `sort`: `Array.prototype.sort` (`SortIndexedProperties`,
///   `CompareArrayElements`) calls `comparefn` with two elements,
///   `Call(comparefn, undefined, « x, y »)`, writes the sorted elements back
///   and returns the receiver; without `comparefn` it compares with
///   `ToString` (adopted assumption 6). `reverse`: `Array.prototype.reverse`
///   swaps elements in place and returns the receiver.
/// - `at`, `shift`, `pop`: `Array.prototype.at`, `.shift` and `.pop` return
///   an element (or `undefined`); `at`'s index converts to a number, which
///   runs no project code (adopted assumption 6). Removal is not modeled:
///   elements stay index-insensitive, so a removed element stays among the
///   receiver's.
/// - `shift`, `pop`, `splice` and `unshift` remove elements or move them to
///   other indices, and `sort` and `reverse` move them: the receiver is
///   `resized`, as by an `ArraySetLength`, so a pattern default no longer
///   takes an index its literal defined as present.
/// - `splice`: `Array.prototype.splice(start, deleteCount, ...items)`
///   copies the removed elements into `ArraySpeciesCreate`'s new array,
///   which it returns, and sets each item at an index of the receiver.
/// - `entries`: `Array.prototype.entries` returns
///   `CreateArrayIterator(O, key+value)`, whose steps yield
///   `CreateArrayFromList(« 𝔽(index), elementValue »)`.
/// - `slice`: `Array.prototype.slice` copies elements into a new array; its
///   index arguments convert to numbers, which runs no project code
///   (adopted assumption 6).
/// - `flat`: `Array.prototype.flat` with no argument flattens one level
///   (`FlattenIntoArray`, depth 1). A depth argument is not evaluated, so
///   `flat(d)` is not summarized.
/// - `includes`, `indexOf`, `join`: `Array.prototype.includes` and
///   `Array.prototype.indexOf` compare elements by `SameValueZero` and
///   `IsStrictlyEqual`, and `Array.prototype.join` converts each element
///   with `ToString` (adopted assumption 6): no project value flows and no
///   argument escapes.
///
/// - `Map.prototype.set` and `Set.prototype.add` update [[MapData]] and
///   [[SetData]] and return their receiver. `Map.prototype.get` reads a value.
/// - `Map.prototype.keys`, `.values` and `.entries` use CreateMapIterator
///   with key, value and key+value respectively.
/// - `Map.prototype.has` / `.delete` and `Set.prototype.has` / `.delete`
///   return booleans. Both prototypes' `clear` returns undefined. Storage
///   is flow insensitive, so no operation removes an earlier source.
fn summary(receiver: Receiver, name: &str) -> Option<Summary> {
    use Receiver::{Array, Map, Set};
    Some(match (receiver, name) {
        (Map, "set") | (Set, "add") => Summary::Insert,
        (Map, "get") => Summary::Get,
        (Map, "keys") => Summary::Iterator(MapYield::Key),
        (Map, "values") => Summary::Iterator(MapYield::Value),
        (Map, "entries") => Summary::Iterator(MapYield::Entry),
        (Map | Set, "has" | "delete") => Summary::Membership,
        (Map | Set, "clear") => Summary::Clear,
        (Array, name) => Summary::Array(match name {
            "push" => stores(0, Output::Computed(KeyClass::Numeric)),
            "unshift" => resizing(stores(0, Output::Computed(KeyClass::Numeric))),
            "splice" => resizing(stores(2, Output::NewArray(Contents::Elements))),
            "map" => callback(Output::NewArray(Contents::Returns)),
            "filter" => callback(Output::NewArray(Contents::Elements)),
            "find" | "findLast" => callback(Output::Element),
            "findIndex" | "findLastIndex" => callback(Output::Computed(KeyClass::Numeric)),
            "reduce" => ArrayMethod {
                callback: Some(Callback::Reduce),
                ..plain(Output::Accumulator)
            },
            "sort" => resizing(ArrayMethod {
                callback: Some(Callback::Compare),
                ..plain(Output::Receiver)
            }),
            "reverse" => resizing(plain(Output::Receiver)),
            "at" => plain(Output::Element),
            "shift" | "pop" => resizing(plain(Output::Element)),
            "entries" => plain(Output::Entries),
            "forEach" => callback(Output::Undefined),
            "some" | "every" => callback(Output::Computed(KeyClass::Boolean)),
            "flatMap" => callback(Output::NewArray(Contents::FlatReturns)),
            "slice" => plain(Output::NewArray(Contents::Elements)),
            "flat" => ArrayMethod {
                no_arguments: true,
                ..plain(Output::NewArray(Contents::FlatElements))
            },
            "includes" => plain(Output::Computed(KeyClass::Boolean)),
            "indexOf" => plain(Output::Computed(KeyClass::Numeric)),
            "join" => plain(Output::Computed(KeyClass::AnyString)),
            _ => return None,
        }),
        _ => return None,
    })
}
impl Summary {
    fn fits(self, call: &Call) -> bool {
        match self {
            Self::Array(method) => method.fits(call),
            _ => true,
        }
    }
}

/// OrdinaryGet on Map.prototype, Set.prototype and %MapIteratorPrototype%.
/// Both `get Map.prototype.size` and `get Set.prototype.size` produce a number.
pub(in crate::project::semantic::value_flow) fn collection_member(
    kind: Allocation,
    key: &Key,
    access: Access,
    object: Member,
) -> Member {
    if access != Access::Load {
        return object;
    }
    let name = match key {
        Key::Text(name) => name.as_str(),
        Key::Symbol("iterator" | "toStringTag") => return Member::Field { terminus: true },
        _ => return object,
    };
    let builtin = match kind {
        Allocation::MapIterator => matches!(
            name,
            "next"
                | "map"
                | "filter"
                | "take"
                | "drop"
                | "flatMap"
                | "reduce"
                | "toArray"
                | "forEach"
                | "some"
                | "every"
                | "find"
        ),
        Allocation::Map | Allocation::Set => {
            if name == "size" {
                return Member::Computed;
            }
            let (receiver, other) = if kind == Allocation::Map {
                (
                    Receiver::Map,
                    matches!(name, "forEach" | "getOrInsert" | "getOrInsertComputed"),
                )
            } else {
                (
                    Receiver::Set,
                    matches!(
                        name,
                        "forEach"
                            | "keys"
                            | "values"
                            | "entries"
                            | "union"
                            | "intersection"
                            | "difference"
                            | "symmetricDifference"
                            | "isSubsetOf"
                            | "isSupersetOf"
                            | "isDisjointFrom"
                    ),
                )
            };
            other || summary(receiver, name).is_some()
        }
        _ => unreachable!("collection member"),
    };
    if builtin {
        Member::Field { terminus: true }
    } else {
        object
    }
}
impl ArrayMethod {
    /// Whether `call`'s arguments have the shape the summary reads.
    fn fits(&self, call: &Call) -> bool {
        let arguments = &call.arguments;
        if self.no_arguments && !arguments.is_empty() {
            return false;
        }
        let ordinary = |index: usize| arguments.get(index).is_none_or(|a| !a.spread);
        match self.callback {
            None => true,
            Some(Callback::Compare) => ordinary(0),
            Some(Callback::Each | Callback::Reduce) => {
                !arguments.is_empty() && ordinary(0) && ordinary(1)
            }
        }
    }
    /// Whether the summary reads the receiver's elements.
    fn reads_elements(&self) -> bool {
        self.callback.is_some()
            || matches!(
                self.result,
                Output::Element
                    | Output::Entries
                    | Output::NewArray(Contents::Elements | Contents::FlatElements)
            )
    }
}

/// The summarized method calls and their solver state.
pub(super) struct BuiltinMethods {
    /// Per exact property read that is the callee of a method call whose
    /// name the table lists, with its receiver as the call's receiver: the
    /// call and the slot through which the summarized receivers'
    /// terminus reaches the read's own slot.
    reads: FastMap<usize, (usize, Id)>,
    /// Direct Map iteration allocates its pair at the iteration site.
    pub(super) pairs: FastMap<usize, Id>,
    /// Per iterator-producing call, the slot collecting keys, values or pair elements.
    iterator_targets: FastMap<usize, Id>,
    /// Per such call, in call order, its callee slot and the read's slot.
    views: Vec<(Id, Id)>,
    /// Per such call, once an array receiver reached it: the slot of its
    /// arrays' elements and the slot of the arrays.
    calls: FastMap<usize, (Id, Id)>,
    /// Per slot whose values a summary flattens one level, the targets
    /// (`Solver::flatten`).
    pub flattened: SlotTable<Vec<Id>>,
    /// Per `Array.from` call (`Graph::array_from_calls`), its state.
    froms: BTreeMap<usize, ArrayFrom>,
    /// Per `items` argument slot of an `Array.from` call, its calls
    /// (`Solver::array_from`).
    pub from_items: SlotTable<Vec<usize>>,
}
/// One `Array.from` call. Its callee slot is its own, reached from the
/// read of `Array.from` only once a value other than a project iterable
/// reaches `items` (or none does): the external call of today.
struct ArrayFrom {
    /// The read's slot, the callee before the call had its own.
    read: Id,
    /// The project iterables of `items`, the operand of the call's
    /// iteration (`Solver::iterate`).
    iterable: Id,
    /// What that iteration yields.
    yielded: Id,
    /// Whether the new array is made.
    made: bool,
    /// Whether the read reaches the callee.
    external: bool,
}
impl BuiltinMethods {
    /// The summarized method calls of `graph`, each given a callee slot of
    /// its own: the read's results reach it, and from it the read's slot
    /// (`Solver::summarize`). Made before the solver reads any operation.
    pub fn new(graph: &mut Graph) -> Self {
        #[allow(clippy::disallowed_methods, reason = "existence only")]
        let collections = graph
            .allocations
            .values()
            .any(|a| matches!(a, Allocation::Map | Allocation::Set));
        #[allow(clippy::disallowed_methods, reason = "fixed array in receiver order")]
        let eligible = |name: &str, call: Option<&Call>| {
            [Receiver::Array, Receiver::Map, Receiver::Set]
                .into_iter()
                .filter(move |r| collections || *r == Receiver::Array)
                .filter_map(|r| summary(r, name))
                .any(|s| call.is_none_or(|c| s.fits(c)))
        };
        let mut by_value = FastMap::default();
        for (index, property) in graph.properties.iter().enumerate() {
            if property.access == Access::Load
                && let Some(key) = &property.key
                && key.text().is_some_and(|name| eligible(name, None))
            {
                by_value.insert(property.value, index);
            }
        }
        let (mut reads, mut views) = (FastMap::default(), Vec::new());
        for index in 0..graph.calls.len() {
            let call = &graph.calls[index];
            // The read's slot holds nothing yet and nothing reaches it, so
            // the read's results can be moved to the callee as a whole.
            if call.instance.is_none()
                && let Some(&property) = by_value.get(&call.callee)
                && call.receiver == Some(graph.properties[property].receiver)
                && let Some(name) = graph.properties[property]
                    .key
                    .as_ref()
                    .and_then(|k| k.text())
                && eligible(name, Some(call))
                && graph.values[call.callee].is_empty()
                && graph.edges.incoming(call.callee).is_empty()
            {
                let read = call.callee;
                let location = graph.properties[property].location.clone();
                let callee = graph.node(site("callee", None, None, location), Report::Internal);
                graph.edge(callee, read, None);
                if graph.optional_evaluations.contains(&read) {
                    graph.optional_evaluations.insert(callee);
                }
                graph.properties[property].value = callee;
                graph.calls[index].callee = callee;
                // After the callee's edge, so that a search from the read
                // meets the callee's unknowns, at a read's place, before
                // this terminus, as when the read's slot was the callee.
                let builtin = graph.node(
                    site(
                        "callee",
                        None,
                        None,
                        graph.properties[property].location.clone(),
                    ),
                    Report::Internal,
                );
                graph.edge(builtin, read, None);
                reads.insert(property, (index, builtin));
                views.push((callee, read));
            }
        }
        // ECMA-262 Array.from: `items`' iterator (GetIterator, through the
        // one iteration owner) for a project iterable; today's external
        // call for any other value.
        let mut froms = BTreeMap::new();
        for call in graph.array_from_calls.clone() {
            let location = graph.calls[call].location.clone();
            let read = graph.calls[call].callee;
            let callee = graph.node(
                site("callee", None, None, location.clone()),
                Report::Internal,
            );
            if graph.optional_evaluations.contains(&read) {
                graph.optional_evaluations.insert(callee);
            }
            graph.calls[call].callee = callee;
            let iterable = graph.node(
                site("expression", None, None, location.clone()),
                Report::Internal,
            );
            let yielded = graph.node(
                site("elements", None, None, location.clone()),
                Report::Internal,
            );
            graph.iterations.push(Iteration {
                operand: iterable,
                yielded,
                location,
                defaulted: false,
                optional_iterable: false,
            });
            froms.insert(
                call,
                ArrayFrom {
                    read,
                    iterable,
                    yielded,
                    made: false,
                    external: false,
                },
            );
        }
        Self {
            reads,
            froms,
            from_items: SlotTable::new(Table::ArrayFromItems),
            iterator_targets: FastMap::default(),
            pairs: FastMap::default(),
            views,
            calls: FastMap::default(),
            flattened: SlotTable::new(Table::Flattened),
        }
    }
    /// Once solved, the read's slot stands for the callee in `--sinks`: it
    /// takes every relation leaving the callee (`Graph::copy_outgoing`, as a
    /// selection's view does), so a selection of the read answers where its
    /// values go as it did when the read's slot was the callee, whatever the
    /// receiver. Its `--sources` are the callee's and the terminus.
    pub fn finish(&self, graph: &mut Graph) {
        for &(callee, read) in &self.views {
            graph.copy_outgoing(callee, read);
        }
    }
    /// After the first fixpoint, an `Array.from` call whose `items` no value
    /// reached is today's external call. Whether any became one.
    pub fn unreached_froms(&mut self, graph: &mut Graph) -> bool {
        let mut any = false;
        for (&call, from) in &mut self.froms {
            let items = graph.calls[call].arguments[0].value;
            if !from.external && graph.values[items].is_empty() {
                from.external = true;
                graph.edge(from.read, graph.calls[call].callee, None);
                any = true;
            }
        }
        any
    }
}

impl Solver {
    /// Watch each `Array.from` call's `items` (`Solver::array_from`).
    pub(super) fn watch_froms(&mut self, graph: &Graph) {
        for &call in self.builtin_methods.froms.keys() {
            let items = graph.calls[call].arguments[0].value;
            self.builtin_methods
                .from_items
                .entry(&mut self.marks, items)
                .push(call);
        }
    }
    /// `origin` reached `items` of `Array.from` `call`. ECMA-262
    /// Array.from: for a project iterable (an array, `Map`, `Set` or
    /// iterator the project created) the value is a new array, one
    /// `array_method_result` per call site, of what iterating it yields
    /// (`Solver::iterate`), or with `mapfn` of what
    /// `Call(mapfn, thisArg, « nextValue, 𝔽(k) »)` returns. Any other value
    /// makes the call today's external call, its `items` slot escaping as
    /// a whole, as a mixed receiver's call does.
    pub(super) fn array_from(
        &mut self,
        graph: &mut Graph,
        call: usize,
        origin: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let iterable = Receiver::of(graph, origin).is_some()
            || graph.allocations.get(&origin) == Some(&Allocation::MapIterator);
        let from = self
            .builtin_methods
            .froms
            .get_mut(&call)
            .expect("Array.from");
        if !iterable {
            if !from.external {
                from.external = true;
                graph.edge(from.read, graph.calls[call].callee, None);
            }
            return Ok(());
        }
        graph.summarized_calls.insert(call);
        let (iterable, yielded) = (from.iterable, from.yielded);
        let made = std::mem::replace(&mut from.made, true);
        let items = graph.calls[call].arguments[0].value;
        graph.transfer(items, iterable, None, Filter::Origin(origin));
        if made {
            return Ok(());
        }
        let location = graph.calls[call].location.clone();
        let at = StepAt::Call(call);
        let elements = new_array(graph, graph.calls[call].value, &location);
        let arguments = &graph.calls[call].arguments;
        match arguments.get(1).map(|argument| argument.value) {
            None => graph.edge(yielded, elements, Some(step(StepName::ElementsStore, at))),
            Some(mapfn) => {
                let this = arguments.get(2).map(|argument| argument.value);
                let index = computed(graph, KeyClass::Numeric, &location);
                let (callback, returned) =
                    call_back(graph, &location, mapfn, this, vec![yielded, index]);
                graph.edge(returned, elements, Some(step(StepName::ElementsStore, at)));
                self.register_call(graph, callback, control)?;
            }
        }
        Ok(())
    }
    /// The lookup of `property` on `receiver`, itself the candidate, found
    /// a built-in prototype member. If `property` is a summarized method
    /// call's callee and `receiver` matches that summary, apply the
    /// summary for that receiver and answer `true`: the terminus reaches the
    /// read's own slot, not the call's callee. Otherwise answer `false`, and
    /// the terminus reaches the callee too (`Solver::builtin`), as every
    /// other receiver's does.
    pub(super) fn summarize(
        &mut self,
        graph: &mut Graph,
        property: usize,
        receiver: Id,
        control: &Control,
    ) -> Result<bool, AnalysisError> {
        let Some(&(call, builtin)) = self.builtin_methods.reads.get(&property) else {
            return Ok(false);
        };
        let Some(kind) = Receiver::of(graph, receiver) else {
            return Ok(false);
        };
        let name = graph.properties[property]
            .key
            .as_ref()
            .and_then(|k| k.text())
            .expect("summarized name");
        let Some(summary) = summary(kind, name).filter(|s| s.fits(&graph.calls[call])) else {
            return Ok(false);
        };
        graph.summarized_calls.insert(call);
        // The read still yields the built-in member; only the call skips it.
        let terminus = self.terminus_of(graph, property, super::BUILTIN_MEMBER);
        graph.edge(terminus, builtin, None);
        let summary = match summary {
            Summary::Array(method) => method,
            Summary::Get => {
                let values = graph.collection_values(receiver);
                graph.edge(
                    values,
                    graph.calls[call].value,
                    Some(step(StepName::ElementsLoad, StepAt::Call(call))),
                );
                return Ok(true);
            }
            Summary::Insert => {
                let values = graph.collection_values(receiver);
                let map = kind == Receiver::Map;
                let first = if map {
                    graph.map_keys(receiver)
                } else {
                    values
                };
                let arguments = graph.calls[call].arguments.clone();
                let at = StepAt::Call(call);
                for (arg, pos) in Argument::positions(&arguments) {
                    if matches!(pos, Position::Exact(0) | Position::AtLeast(0)) {
                        graph.edge(arg, first, Some(step(StepName::ElementsStore, at)));
                    }
                    if map && matches!(pos, Position::Exact(1) | Position::AtLeast(0..=1)) {
                        graph.edge(arg, values, Some(step(StepName::ElementsStore, at)));
                    }
                }
                let slot = graph.calls[call].receiver.expect("method receiver");
                graph.transfer(
                    slot,
                    graph.calls[call].value,
                    Some(step(StepName::Receiver, at)),
                    Filter::Origin(receiver),
                );
                return Ok(true);
            }
            Summary::Iterator(yields) => {
                let at = StepAt::Call(call);
                let target = *self
                    .builtin_methods
                    .iterator_targets
                    .entry(call)
                    .or_insert_with(|| {
                        let iter = graph.node(
                            site("map_iterator", None, None, graph.located(at)),
                            Report::Origin,
                        );
                        graph.allocations.insert(iter, Allocation::MapIterator);
                        graph.edge(iter, graph.calls[call].value, None);
                        let target = graph.collection_values(iter);
                        if matches!(yields, MapYield::Entry) {
                            let pair = graph.entry_pair(at);
                            graph.edge(pair, target, None);
                            graph.elements(pair)
                        } else {
                            target
                        }
                    });
                match yields {
                    MapYield::Entry => graph.fill_entry(receiver, target, at),
                    MapYield::Key | MapYield::Value => {
                        let source = if matches!(yields, MapYield::Key) {
                            graph.map_keys(receiver)
                        } else {
                            graph.collection_values(receiver)
                        };
                        graph.edge(source, target, Some(step(StepName::ElementsLoad, at)));
                    }
                }
                return Ok(true);
            }
            Summary::Membership => {
                // The call site's one computed result across Map and Set receivers.
                self.method_call(
                    graph,
                    call,
                    plain(Output::Computed(KeyClass::Boolean)),
                    control,
                )?;
                return Ok(true);
            }
            Summary::Clear => return Ok(true),
        };
        let (items, arrays) = self.method_call(graph, call, summary, control)?;
        let at = StepAt::Call(call);
        let elements = graph.elements(receiver);
        if summary.reads_elements() {
            graph.edge(elements, items, Some(step(StepName::ElementsLoad, at)));
        }
        if summary.resizes {
            graph.resized.insert(receiver);
        }
        let slot = graph.calls[call].receiver.expect("a method call");
        if matches!(summary.callback, Some(Callback::Each | Callback::Reduce)) {
            graph.transfer(
                slot,
                arrays,
                Some(step(StepName::Receiver, at)),
                Filter::Origin(receiver),
            );
        }
        if matches!(summary.result, Output::Receiver) {
            graph.transfer(
                slot,
                graph.calls[call].value,
                Some(step(StepName::Receiver, at)),
                Filter::Origin(receiver),
            );
        }
        if let Some(from) = summary.stores_from {
            for (value, position) in Argument::positions(&graph.calls[call].arguments.clone()) {
                // A spread may yield any number of values, at any later
                // position.
                if matches!(position, Position::Exact(index) if index < from) {
                    continue;
                }
                graph.edge(value, elements, Some(step(StepName::ElementsStore, at)));
            }
        }
        Ok(true)
    }
    /// The state of summarized `call`, made when its first array receiver
    /// arrives: its value, and for a callback method the callback's call.
    fn method_call(
        &mut self,
        graph: &mut Graph,
        call: usize,
        summary: ArrayMethod,
        control: &Control,
    ) -> Result<(Id, Id), AnalysisError> {
        if let Some(&state) = self.builtin_methods.calls.get(&call) {
            return Ok(state);
        }
        let location = graph.calls[call].location.clone();
        let at = StepAt::Call(call);
        let items = graph.node(
            site("elements", None, None, location.clone()),
            Report::Internal,
        );
        let arrays = graph.node(
            site("receiver", None, None, location.clone()),
            Report::Internal,
        );
        self.builtin_methods.calls.insert(call, (items, arrays));
        let value = graph.calls[call].value;
        let computed = |graph: &mut Graph, class: KeyClass| computed(graph, class, &location);
        let mut returns_into = None;
        let mut accumulator = None;
        match summary.result {
            Output::NewArray(contents) => {
                let elements = new_array(graph, value, &location);
                match contents {
                    Contents::Elements => {
                        graph.edge(items, elements, Some(step(StepName::ElementsStore, at)));
                    }
                    Contents::FlatElements => self.flatten_into(graph, items, elements),
                    Contents::Returns => returns_into = Some((elements, false)),
                    Contents::FlatReturns => returns_into = Some((elements, true)),
                }
            }
            Output::Element => {
                graph.edge(items, value, Some(step(StepName::ElementsLoad, at)));
            }
            Output::Computed(class) => {
                let origin = computed(graph, class);
                graph.edge(origin, value, None);
            }
            Output::Undefined | Output::Receiver => {}
            Output::Accumulator => {
                let slot = graph.node(
                    site("expression", None, None, location.clone()),
                    Report::Internal,
                );
                // Without `initialValue` the first element starts it.
                match graph.calls[call].arguments.get(1) {
                    Some(initial) => graph.edge(initial.value, slot, None),
                    None => graph.edge(items, slot, Some(step(StepName::ElementsLoad, at))),
                };
                graph.edge(slot, value, None);
                accumulator = Some(slot);
            }
            Output::Entries => {
                let iterator = graph.node(
                    site(ARRAY_ITERATOR, None, None, location.clone()),
                    Report::Origin,
                );
                graph.allocations.insert(iterator, Allocation::MapIterator);
                graph.edge(iterator, value, None);
                let yields = graph.collection_values(iterator);
                let pair = graph.entry_pair(at);
                graph.edge(pair, yields, None);
                let pair_elements = graph.elements(pair);
                let index = computed(graph, KeyClass::Numeric);
                graph.edge(index, pair_elements, None);
                graph.edge(
                    items,
                    pair_elements,
                    Some(step(StepName::ElementsStore, at)),
                );
            }
        }
        let arguments = &graph.calls[call].arguments;
        let first = arguments.first().map(|argument| argument.value);
        let second = arguments.get(1).map(|argument| argument.value);
        let invocation = match (summary.callback, first) {
            (Some(Callback::Each), Some(callee)) => {
                let index = computed(graph, KeyClass::Numeric);
                Some((callee, second, vec![items, index, arrays]))
            }
            (Some(Callback::Compare), Some(callee)) => Some((callee, None, vec![items, items])),
            (Some(Callback::Reduce), Some(callee)) => {
                let index = computed(graph, KeyClass::Numeric);
                let accumulator = accumulator.expect("reduce's accumulator");
                Some((callee, None, vec![accumulator, items, index, arrays]))
            }
            _ => None,
        };
        if let Some((callee, this, arguments)) = invocation {
            let (callback, returned) = call_back(graph, &location, callee, this, arguments);
            match (returns_into, accumulator) {
                (Some((elements, false)), _) => {
                    graph.edge(returned, elements, Some(step(StepName::ElementsStore, at)));
                }
                (Some((elements, true)), _) => self.flatten_into(graph, returned, elements),
                (None, Some(accumulator)) => graph.edge(returned, accumulator, None),
                (None, None) => {}
            }
            self.register_call(graph, callback, control)?;
        }
        Ok((items, arrays))
    }
    /// ECMA-262 `FlattenIntoArray` with depth 1, from the values of `from`
    /// into the elements slot `into`: an array gives its elements, every
    /// other value itself. Primitives and unknowns pass on one edge, any
    /// other object on an edge of its own as it arrives (`flatten`).
    fn flatten_into(&mut self, graph: &mut Graph, from: Id, into: Id) {
        graph.transfer(from, into, None, Filter::Primitives);
        self.builtin_methods
            .flattened
            .entry(&mut self.marks, from)
            .push(into);
        for origin in graph.values[from].clone() {
            self.flatten(graph, from, into, origin);
        }
    }
    /// `origin` arrived at `from`, which `into` flattens (`flatten_into`).
    /// `IsArray` holds for an array (its elements), and for a JSON value
    /// it may (the value and its unknown-key field, as its iteration
    /// yields).
    pub(super) fn flatten(&mut self, graph: &mut Graph, from: Id, into: Id, origin: Id) {
        if graph.primitive(origin) || graph.is_unknown(origin) {
            return;
        }
        let at = Some(step(StepName::ElementsLoad, StepAt::Node(from)));
        match graph.allocations.get(&origin) {
            Some(Allocation::Array) => {
                let elements = graph.elements(origin);
                graph.edge(elements, into, at);
            }
            Some(Allocation::Json) => {
                graph.transfer(from, into, None, Filter::Origin(origin));
                let stored = graph.unknown_key(origin);
                graph.edge(stored, into, at);
            }
            _ => graph.transfer(from, into, None, Filter::Origin(origin)),
        }
    }
}
