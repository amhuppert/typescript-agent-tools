//! Summaries of built-in array methods (V4h-1; docs/flow-design.md Part V,
//! "Built-in method summaries"). The one owner of which built-in members a
//! call carries values through instead of entering external code, and of
//! what each summary carries.
//!
//! A built-in member is a terminus: its body is not examined. Under
//! `unmodified_builtins` the methods of `Array.prototype` keep their
//! ECMA-262 definitions, so where a method call's receiver is an array the
//! project created, the call does what the method's definition does with
//! project values. Such a call has a callee slot of its own, which every
//! result of the member's read reaches; the read's own slot, which a
//! selection of the read answers, holds the terminus for every receiver,
//! and once solved stands for the callee in `--sinks` (`ArrayMethods::finish`).
//! The read hands an array receiver here (`Solver::summarize`), and its
//! terminus reaches the read's slot only; every other receiver's terminus
//! reaches the callee as well, and the call enters external code as it did
//! before (`Solver::enter_external`). A callback is
//! called through the ordinary call machinery: one call record per method
//! call, registered as any call is (`Solver::register_call`), whose
//! arguments are an element, an index and the receiver. A spread argument's
//! slot already holds what its iteration yields (the iteration row). Elements
//! stay index-insensitive, and a new array a method returns is one
//! `array_method_result` origin per call site.
use super::super::graph::{
    Access, Allocation, Argument, Call, Filter, Graph, Id, KeyClass, Report, StepAt, StepName,
    site, step,
};
use super::registry::{SlotTable, Table};
use super::{AnalysisError, Control, FastMap, Solver};

/// The receiver kinds a summary applies to: an array the project created,
/// an array literal, a rest array or an array a summary returns
/// (`Graph::kind` of an `Allocation::Array`). Every other receiver,
/// template strings arrays included, keeps the terminus.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Receiver {
    Array,
}
impl Receiver {
    fn of(graph: &Graph, origin: Id) -> Option<Self> {
        (graph.allocations.get(&origin) == Some(&Allocation::Array)
            && matches!(graph.kind(origin), "array_literal" | "rest" | RESULT))
        .then_some(Self::Array)
    }
}
/// The origin kind of a new array a summary returns.
const RESULT: &str = "array_method_result";

/// What a summarized method does with project values.
struct Summary {
    /// Argument 0 is called with an element, its index and the receiver,
    /// with argument 1 (`thisArg`) as its `this`; neither may be a spread.
    callback: bool,
    /// Every argument, each value a spread yields included, is stored into
    /// the receiver's elements.
    stores_arguments: bool,
    /// The summary applies only to a call without arguments.
    no_arguments: bool,
    result: Output,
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
const fn callback(result: Output) -> Summary {
    Summary {
        callback: true,
        stores_arguments: false,
        no_arguments: false,
        result,
    }
}
const fn plain(result: Output) -> Summary {
    Summary {
        callback: false,
        stores_arguments: false,
        no_arguments: false,
        result,
    }
}
/// The one table: per receiver kind and method name, its summary, each
/// taken from its ECMA-262 definition (`unmodified_builtins` keeps them):
///
/// - `push`: `Array.prototype.push` sets each argument at the receiver's
///   next index and returns the new length.
/// - `map`, `filter`, `find`, `forEach`, `some`, `every`, `flatMap`:
///   `Array.prototype.map` (and so on) perform
///   `Call(callbackfn, thisArg, « kValue, 𝔽(k), O »)` for each element;
///   `map` stores each result in `ArraySpeciesCreate`'s new array (an
///   ordinary array for an ordinary receiver), `flatMap` passes each result
///   to `FlattenIntoArray` with depth 1, `filter` stores the elements in a
///   new array, `find` returns an element (or `undefined`), `some` and
///   `every` return a boolean and `forEach` returns `undefined`.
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
/// The methods are those the reference corpus calls on project arrays
/// (V4h-1 census, docs/value-flow-array-methods-evidence.md); every other
/// name keeps the terminus.
const ARRAY: &[(&str, Summary)] = &[
    (
        "push",
        Summary {
            callback: false,
            stores_arguments: true,
            no_arguments: false,
            result: Output::Computed(KeyClass::Numeric),
        },
    ),
    ("map", callback(Output::NewArray(Contents::Returns))),
    ("filter", callback(Output::NewArray(Contents::Elements))),
    ("find", callback(Output::Element)),
    ("forEach", callback(Output::Undefined)),
    ("some", callback(Output::Computed(KeyClass::Boolean))),
    ("every", callback(Output::Computed(KeyClass::Boolean))),
    ("flatMap", callback(Output::NewArray(Contents::FlatReturns))),
    ("slice", plain(Output::NewArray(Contents::Elements))),
    (
        "flat",
        Summary {
            callback: false,
            stores_arguments: false,
            no_arguments: true,
            result: Output::NewArray(Contents::FlatElements),
        },
    ),
    ("includes", plain(Output::Computed(KeyClass::Boolean))),
    ("indexOf", plain(Output::Computed(KeyClass::Numeric))),
    ("join", plain(Output::Computed(KeyClass::AnyString))),
];
fn summary(receiver: Receiver, name: &str) -> Option<&'static Summary> {
    match receiver {
        Receiver::Array => ARRAY
            .iter()
            .find(|(method, _)| *method == name)
            .map(|(_, summary)| summary),
    }
}
impl Summary {
    /// Whether `call`'s arguments have the shape the summary reads.
    fn fits(&self, call: &Call) -> bool {
        let arguments = &call.arguments;
        if self.no_arguments && !arguments.is_empty() {
            return false;
        }
        !self.callback
            || (arguments.first().is_some_and(|a| !a.spread)
                && arguments.get(1).is_none_or(|a| !a.spread))
    }
    /// Whether the summary reads the receiver's elements.
    fn reads_elements(&self) -> bool {
        self.callback
            || matches!(
                self.result,
                Output::Element | Output::NewArray(Contents::Elements | Contents::FlatElements)
            )
    }
}

/// The summarized method calls and their solver state.
pub(super) struct ArrayMethods {
    /// Per exact property read that is the callee of a method call whose
    /// name the table lists, with its receiver as the call's receiver: the
    /// call, its summary and the slot through which the array receivers'
    /// terminus reaches the read's own slot.
    reads: FastMap<usize, (usize, &'static Summary, Id)>,
    /// Per such call, in call order, its callee slot and the read's slot.
    views: Vec<(Id, Id)>,
    /// Per such call, once an array receiver reached it: the slot of its
    /// arrays' elements and the slot of the arrays.
    calls: FastMap<usize, (Id, Id)>,
    /// Per slot whose values a summary flattens one level, the targets
    /// (`Solver::flatten`).
    pub flattened: SlotTable<Vec<Id>>,
}
impl ArrayMethods {
    /// The summarized method calls of `graph`, each given a callee slot of
    /// its own: the read's results reach it, and from it the read's slot
    /// (`Solver::summarize`). Made before the solver reads any operation.
    pub fn new(graph: &mut Graph) -> Self {
        let mut by_value = FastMap::default();
        for (index, property) in graph.properties.iter().enumerate() {
            if property.access == Access::Load
                && let Some(key) = &property.key
                && key
                    .text()
                    .is_some_and(|name| summary(Receiver::Array, name).is_some())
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
                && let Some(summary) = summary(Receiver::Array, name)
                && summary.fits(call)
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
                reads.insert(property, (index, summary, builtin));
                views.push((callee, read));
            }
        }
        Self {
            reads,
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
}

impl Solver {
    /// The lookup of `property` on `receiver`, itself the candidate, found
    /// a member of `Array.prototype`. If `property` is a summarized method
    /// call's callee and `receiver` an array the project created, apply the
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
        let Some(&(call, summary, builtin)) = self.array_methods.reads.get(&property) else {
            return Ok(false);
        };
        if Receiver::of(graph, receiver).is_none() {
            return Ok(false);
        }
        // The read still yields the built-in member; only the call skips it.
        let terminus = self.terminus_of(graph, property, super::BUILTIN_MEMBER);
        graph.edge(terminus, builtin, None);
        let (items, arrays) = self.method_call(graph, call, summary, control)?;
        let at = StepAt::Call(call);
        let elements = graph.elements(receiver);
        if summary.reads_elements() {
            graph.edge(elements, items, Some(step(StepName::ElementsLoad, at)));
        }
        if summary.callback {
            let slot = graph.calls[call].receiver.expect("a method call");
            graph.transfer(
                slot,
                arrays,
                Some(step(StepName::Receiver, at)),
                Filter::Origin(receiver),
            );
        }
        if summary.stores_arguments {
            for Argument { value, .. } in graph.calls[call].arguments.clone() {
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
        summary: &'static Summary,
        control: &Control,
    ) -> Result<(Id, Id), AnalysisError> {
        if let Some(&state) = self.array_methods.calls.get(&call) {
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
        self.array_methods.calls.insert(call, (items, arrays));
        let value = graph.calls[call].value;
        let computed = |graph: &mut Graph, class: KeyClass| {
            let origin = graph.node(
                site("computed", None, None, location.clone()),
                Report::Origin,
            );
            if class != KeyClass::AnyString {
                graph.key_classes.insert(origin, class);
            }
            origin
        };
        let mut returns_into = None;
        match summary.result {
            Output::NewArray(contents) => {
                let array = graph.node(site(RESULT, None, None, location.clone()), Report::Origin);
                graph.allocations.insert(array, Allocation::Array);
                graph.edge(array, value, None);
                let elements = graph.elements(array);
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
            Output::Undefined => {}
        }
        if summary.callback {
            // Call(callbackfn, thisArg, « kValue, 𝔽(k), O »), through the
            // ordinary call machinery.
            let arguments = &graph.calls[call].arguments;
            let callee = arguments[0].value;
            let this = arguments.get(1).map(|argument| argument.value);
            let index = computed(graph, KeyClass::Numeric);
            let returned = graph.node(
                site("expression", None, None, location.clone()),
                Report::Internal,
            );
            let invoked = graph.node(
                site("invoked", None, None, location.clone()),
                Report::Destination,
            );
            let argument = |value| Argument {
                value,
                spread: false,
            };
            let callback = graph.calls.len();
            graph.calls.push(Call {
                callee,
                instance: None,
                receiver: this,
                arguments: vec![argument(items), argument(index), argument(arrays)],
                value: returned,
                invoked,
                location,
            });
            match returns_into {
                Some((elements, false)) => {
                    graph.edge(returned, elements, Some(step(StepName::ElementsStore, at)));
                }
                Some((elements, true)) => self.flatten_into(graph, returned, elements),
                None => {}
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
        self.array_methods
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
