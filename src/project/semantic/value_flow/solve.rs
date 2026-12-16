//! Inclusion constraints and runtime dispatch, independent of syntax and search.
//! One FIFO worklist with difference propagation: each (slot, origin) arrival
//! transfers along the slot's edges and adds the dynamic constraints it enables:
//! calls dispatch to arriving functions, property operations address the
//! storage that the arriving receiver's kind gives the key: its `(origin,
//! key)` field or an array's elements, and iterations yield an arriving
//! array's elements.
use super::graph::Key;
use super::graph::{
    Access, Allocation, Argument, Call, Definition, Filter, Graph, HubKey, Id, KEY_CONSTRUCTOR,
    KEY_ITERATOR, KEY_PROTO, KEY_THEN, Member, PatternDefault, Reason, Report, Resolve, StepAt,
    StepKey, StepName, StepSpec, constructor_key, field_step, node_step, proto_key, prototype_key,
    site, step,
};
use crate::analysis::AnalysisError;
use crate::hash::{FastMap, FastSet};
use crate::resources::Control;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use watches::{OwnerRead, Watches};

pub(super) mod builtin_methods;
mod property_state;
mod registry;
mod watches;
use builtin_methods::BuiltinMethods;
use property_state::{PropertyState, PropertyStates};
use registry::{Marks, SlotTable, Table};

pub(super) fn solve(
    graph: &mut Graph,
    control: &Control,
    state: &mut Option<Solver>,
) -> Result<(), AnalysisError> {
    #[cfg(test)]
    crate::allocator::tests::solving();
    let solver = state.insert(Solver::allocate(graph));
    solver.initialize_solver(graph, control)?;
    run(solver, graph, control)
}
/// Solve, then settle the graph: what a search builds afterwards holds
/// every value it is given (`Graph::admits`).
fn run(solver: &mut Solver, graph: &mut Graph, control: &Control) -> Result<(), AnalysisError> {
    propagate_all(solver, graph, control)?;
    graph.settle();
    solver.builtin_methods.finish(graph);
    Ok(())
}
fn propagate_all(
    solver: &mut Solver,
    graph: &mut Graph,
    control: &Control,
) -> Result<(), AnalysisError> {
    for (slot, owner) in graph.prototype_initializers.clone() {
        solver.watch_prototype(graph, slot, owner, true);
    }
    solver.propagate(graph, control)?;
    if solver.builtin_methods.unreached_froms(graph) {
        solver.propagate(graph, control)?;
    }
    // Classify uncalled exports only after the in-project dispatch fixpoint.
    // External code may call an exported function, one returned by an
    // export-reachable function, or one held in a field or the elements of an
    // export-reachable object or array, nested containers included.
    let mut exported = BTreeSet::new();
    // Every export-reachable slot holding each origin (row 21: an external
    // construction's `new.target` arrives from each of them).
    let mut holders: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for &slot in &graph.exports {
        for value in &graph.values[slot] {
            exported.insert(value);
            holders.entry(value).or_default().push(slot);
        }
    }
    let mut queue: Vec<_> = exported.iter().copied().collect();
    while let Some(origin) = queue.pop() {
        solver.tick(control)?;
        let mut held: Vec<Id> = graph.storage_of(origin).to_vec();
        if let Some(class) = graph.classes.get(&origin) {
            held.push(class.results);
        }
        if let Some(&function) = solver.functions.get(&origin) {
            held.push(graph.functions[function].call_value());
        }
        for slot in held {
            for value in &graph.values[slot] {
                if graph.is_unknown(value) {
                    continue;
                }
                holders.entry(value).or_default().push(slot);
                if exported.insert(value) {
                    queue.push(value);
                }
            }
        }
    }
    for index in 0..graph.functions.len() {
        let function = &graph.functions[index];
        if !exported.contains(&function.origin) || solver.called.contains(&index) {
            continue;
        }
        let location = graph.location(function.origin);
        let unknown = graph.unknown(location.clone(), "external_code", "exported and not called inside the project; callers outside the project are not examined");
        let held = holders
            .get(&graph.functions[index].origin)
            .cloned()
            .unwrap_or_default();
        solver.external_entry(graph, unknown, index, StepName::Argument, &held);
    }
    solver.propagate(graph, control)?;
    solver.finish_keys(graph, control)?;
    solver.finish_descriptors(graph, control)?;
    while solver.finish_references(graph, control)? || solver.finish_defaults(graph, control)? {
        solver.propagate(graph, control)?;
        solver.finish_descriptors(graph, control)?;
    }
    Ok(())
}

/// The message of a built-in terminus read.
const BUILTIN_MEMBER: &str = "built-in prototype member; external code is not examined";
/// What a prototype value slot may hold besides objects: `null` (an empty
/// chain), or another primitive (no change), as bits.
const PROTOTYPE_NULL: u8 = 1;
const PROTOTYPE_OTHER: u8 = 2;
/// What one conversion receiver holds: one real origin, or every unknown
/// and marker of one reason.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Candidate {
    Origin(Id),
    Reason(Reason),
}
impl Candidate {
    fn of(graph: &Graph, origin: Id) -> Self {
        match graph.reason(origin) {
            Some(reason) => Self::Reason(reason),
            None => Self::Origin(origin),
        }
    }
    fn filter(self) -> Filter {
        match self {
            Self::Origin(origin) => Filter::Origin(origin),
            Self::Reason(reason) => Filter::Reason(reason),
        }
    }
}
/// Who reads the possible keys (design Part V, row 38) of one slot.
#[derive(Clone, Copy)]
enum KeyReader {
    /// A dynamic read or store: whether it takes the standard `__proto__`
    /// getter or setter branch.
    Property(usize),
    /// The keys slot of an origin: whether a dynamic store may have
    /// installed its iterator, or the `then` or `constructor` that a
    /// resolution reads (V4c). A bit that arrives after such a lookup ran
    /// completes it without running it again (`Solver::keys_arrived`).
    Keys(Id),
}
/// What one DefineField or generated-backing initialization installs. Its
/// place names the initialization or the property operation it came from,
/// which also holds its key.
struct Installed {
    value: Id,
    backing: Option<Id>,
    definition: Definition,
    key_operand: Option<Id>,
}
/// One conversion hook's lookup: its hook call, the conversion's key values
/// if a key conversion, and the callee slot that the hook's built-in
/// terminus reaches, once its lookup found one (`Solver::builtin`).
#[derive(Clone, Copy)]
struct HookLookup {
    call: usize,
    values: Option<Id>,
    builtin: Option<Id>,
}
pub(super) struct Solver {
    /// Which per-slot tables below hold work for each slot.
    marks: Marks,
    functions: FastMap<Id, usize>,
    /// Derived classes of each base slot, inherited in ascending origin order.
    heritage: SlotTable<Vec<Id>>,
    heritage_prototypes: SlotTable<Vec<Id>>,
    heritage_unknowns: FastMap<Id, Id>,
    /// Allocations whose chain may still end at a built-in prototype beside
    /// their links: links a `__proto__` store created (the prototype was a
    /// built-in before it), or a `__proto__` literal whose value may be a
    /// non-object (`proto_getter`, `access`).
    builtin_prototypes: BTreeSet<Id>,
    /// Row 24: per class, the external `super(…)` unknowns its constructor
    /// chain reaches; its dispatched constructions; and the classes whose
    /// `super(…)` dispatched to it.
    external_supers: FastMap<Id, BTreeSet<Id>>,
    new_calls: FastMap<Id, Vec<usize>>,
    derived_of: FastMap<Id, BTreeSet<Id>>,
    /// Allocations whose prototype may be `null`: their chain may be empty.
    empty_chains: BTreeSet<Id>,
    /// Per value slot stored as a prototype, its owners and whether by a
    /// literal (`watch_prototype`); the pairs watched.
    prototype_values: SlotTable<Vec<(Id, bool)>>,
    prototype_watched: FastSet<(Id, Id)>,
    /// Per prototype owner, the slot of the `null` values stored as its
    /// prototype; per prototype value slot, the null slots it feeds; per
    /// receiver, the getter reads of its prototype.
    null_slots: FastMap<Id, Id>,
    prototype_reads: FastMap<Id, Vec<usize>>,
    prototype_read_set: FastSet<(Id, usize)>,
    /// Per watched prototype value slot, the kinds of value it holds
    /// (`PROTOTYPE_*`) and the view of its `null` values.
    slot_kinds: FastMap<Id, u8>,
    slot_nulls: FastMap<Id, Id>,
    #[cfg(test)]
    prototype_work: usize,
    /// Test-visible: outgoing edges examined for arriving values.
    #[cfg(test)]
    edges_examined: usize,
    /// Implicit derived constructors' `super(…)` calls, whose external
    /// construction is located at the class declaration (row 24).
    implicit_supers: FastSet<usize>,
    /// Per field initializer and receiver reason, its unknown (row 29).
    /// Per initializer location, its unknown of each reason (`Reason as
    /// usize`), looked up with the record's own location.
    initializer_unknowns: HashMap<crate::references::Location, [Option<Id>; super::graph::REASONS]>,
    forwarded: HashSet<(Id, Vec<(Id, bool)>)>,
    calls: SlotTable<Vec<usize>>,
    receivers: SlotTable<Vec<usize>>,
    receiver_targets: FastMap<usize, Vec<Id>>,
    receiver_unknowns: FastMap<usize, Id>,
    properties: SlotTable<Vec<usize>>,
    keys: SlotTable<Vec<usize>>,
    property_states: PropertyStates,
    conversions: SlotTable<Vec<(usize, bool)>>,
    enabled_conversions: FastSet<usize>,
    /// Per conversion, the receiver of each real origin, and one receiver
    /// per unknown reason.
    conversion_receivers: FastMap<(usize, Candidate), Id>,
    conversion_hints: FastMap<usize, Id>,
    registered_conversions: usize,
    /// Row 16: each generator call's deferral unknown.
    generator_calls: FastMap<usize, Id>,
    /// Row 21: the functions whose origin is in their `new.target` slot.
    new_targets: FastSet<(Id, usize)>,
    /// Row 21: the functions whose origin is in their `new.target` slot.
    new_target_origins: FastSet<usize>,
    keyed_operations: HashMap<(usize, Key), usize>,
    initializations: SlotTable<Vec<usize>>,
    initialized: FastSet<(usize, Id)>,
    /// Actual generated-backing initialization, independent of slot creation.
    initialized_backing: FastSet<(Id, Id)>,
    pending_backing: BTreeMap<(Id, Id), BTreeSet<usize>>,
    missing_backing: FastSet<(usize, Id, Id)>,
    pending_private: BTreeSet<(usize, Id)>,
    /// Per receiver and private name, the private lookups that found no
    /// definition of it there, waiting for one (`Solver::private_access`).
    private_waiting: HashMap<(Id, Key), Vec<usize>>,
    missing_private: FastSet<(usize, Id)>,
    empty_private: FastSet<usize>,
    external_deletions: FastSet<usize>,
    iterations: SlotTable<Vec<usize>>,
    /// Copies (`graph.copies`, V4e) by source slot, and by each source
    /// origin they copy from, into which a public change of it copies the
    /// changed own name.
    copy_sources: SlotTable<Vec<usize>>,
    copy_owners: FastMap<Id, Vec<usize>>,
    /// `(copy, origin)` pairs already copied from.
    copy_registered: FastSet<(usize, Id)>,
    /// The own read of each `(copy, key)`: a property operation whose value
    /// the copy defines on its target.
    copy_reads: HashMap<(usize, Key), usize>,
    /// The read of each copy's getters under unknown keys.
    copy_unknown_reads: FastMap<usize, usize>,
    /// The characters of a string, or an enum's reverse mappings, a copy
    /// receives, by copy (`computed`).
    copy_computed: FastMap<usize, Id>,
    /// The property operation of each pattern default's read, by its value;
    /// the defaults by their read's receiver slot and by their read's value,
    /// whose arrivals decide them (`decide_default`); and the defaults
    /// applied.
    default_reads: FastMap<Id, usize>,
    default_receivers: SlotTable<Vec<usize>>,
    default_values: SlotTable<Vec<usize>>,
    applied_defaults: FastSet<usize>,
    /// Edges the array pattern defaults' decisions inspected
    /// (`may_yield_undefined`), counted for the scaling tests.
    default_work: usize,
    implicit: FastSet<(usize, Id, Id)>,
    /// Lookup watches internal links with the original receiver, including
    /// candidates that arrive after the operation was first dispatched.
    prototypes: SlotTable<BTreeSet<(usize, Id)>>,
    /// Lookups to run: the operation, its receiver, the candidate on its
    /// chain, and whether the candidate came from a prototype chain or a
    /// `super` base rather than being the receiver itself.
    lookups: VecDeque<(usize, Id, Id, bool)>,
    watches: Watches,
    called: FastSet<usize>,
    entered: FastSet<usize>,
    external: FastMap<usize, Id>,
    /// Per call through a full slot's marker, its relay (`enter_relay`).
    relay_calls: FastMap<usize, Id>,
    /// Escaped functions entered through their own hubs.
    hub_entered: FastSet<usize>,
    /// Origins already seen at the shared thrown exit. Each exposes its storage and callable entry once.
    thrown_escapes: FastSet<Id>,
    /// The outbound hubs a function reached through a holder. Each exit
    /// such a hub reaches is registered as a boundary once.
    held: FastSet<Id>,

    /// The summarized built-in array method calls (V4h-1).
    builtin_methods: BuiltinMethods,
    /// Per property operation, its built-in member read, its computed own
    /// value, its deferred special writes and its deferred receiver
    /// read; per store and receiver reason, its unmodeled-receiver effect.
    terminus: FastMap<usize, Id>,
    /// One language-created value per producing read site, across key candidates.
    computed: HashMap<crate::references::Location, Id>,
    special_writes: HashSet<(usize, &'static str)>,
    /// Ordered: `finish_descriptors` creates one effect per entry in this
    /// order, and same-site effects are reported by creation order.
    pending_writes: BTreeSet<(usize, Id)>,
    deferred: FastMap<usize, Id>,
    stores: FastMap<(usize, Reason), Id>,
    /// Per iteration and operand reason, its unmodeled-iteration effect.
    iterated: HashMap<(usize, String), Id>,
    into_unknowns: usize,
    work: usize,
    /// Per slot whose possible keys a decision reads, the `KEY_*` bits of
    /// its values so far, and its readers.
    possible: FastMap<Id, u8>,
    key_readers: SlotTable<Vec<KeyReader>>,
    /// Per conversion-hook callee of a key operand, its key-values slot and
    /// the hook call's value.
    key_hooks: SlotTable<Vec<(Id, Id)>>,
    /// Per conversion hook lookup, its hook (`Solver::builtin`).
    hook_lookups: FastMap<usize, HookLookup>,
    /// Per built-in callee slot of a key conversion's hook, the
    /// conversion's key values.
    builtin_hooks: SlotTable<Id>,
    /// Per key values slot, the `computed` any-string origin that built-in
    /// hooks found by their own lookups return.
    builtin_strings: FastMap<Id, Id>,
    /// Per property operation (before key resolution) and reason, the
    /// unknown where its lookup may reach external code: R8a and row 36.
    lookup_unknowns: FastMap<(usize, Reason), Id>,
    /// Deletions by receiver slot and by key operand slot (guaranteed
    /// presence, P37).
    deletion_receivers: SlotTable<Vec<usize>>,
    deletion_keys: SlotTable<Vec<usize>>,
    /// The iteration of each Symbol.iterator lookup's value slot.
    protocol_values: SlotTable<usize>,
    /// Per iteration and reason, its deferral unknown; and the iterations
    /// deferred for any reason, which an array pattern's default asks
    /// (`may_yield_undefined`).
    deferred_iterations: FastMap<(usize, Reason), Id>,
    iterations_deferred: FastSet<usize>,
    /// The resolution row (V4c): resolution sites by operand slot; the
    /// (resolution, origin) pairs already resolved or probed.
    resolution_operands: SlotTable<Vec<usize>>,
    /// `graph.super_lookups` as a table an arrival consults, and the one
    /// holder of these bases while solving (`super_base`): per receiver
    /// slot of a `super` property, the slot of its home object's base.
    super_bases: SlotTable<Id>,
    resolved: FastSet<(usize, Id)>,
    /// The watched `then` and `constructor` lookups: per probe operation, its
    /// resolution and the possible-key bit of its name; per probe value slot,
    /// the (resolution, origin) pair whose lookup found its values.
    probe_reads: FastMap<usize, (usize, u8)>,
    probes: SlotTable<(usize, Id)>,
    /// Per owner, the protocol and resolution lookups that ran on it before
    /// its keys could spell their name, with the possible-key bit they wait
    /// for (`Solver::keys_arrived`); the pairs recorded.
    key_waiting: FastMap<Id, Vec<(usize, u8)>>,
    key_waiting_set: FastSet<(Id, usize)>,
    /// New possible-key bits of owners, in arrival order, completed by
    /// `Solver::keys_arrived` once lookups and arrivals have drained.
    key_changes: VecDeque<(Id, u8)>,
    /// Per `async_result`, its resolution probes (`Solver::keys_arrived`).
    owner_probes: FastMap<Id, Vec<usize>>,
    /// Probed pairs awaiting their decision, in arrival order. They are
    /// decided together once nothing else is pending, so that every
    /// candidate the program defines has been found first.
    undecided: Vec<(usize, Id)>,
    /// Per resolution and reason, its deferral unknown; the pairs whose origin
    /// made its site a deferral.
    deferred_resolutions: FastMap<(usize, Reason), Id>,
    deferred_pairs: FastSet<(usize, Id)>,
    /// The probed pairs already decided.
    decided: FastSet<(usize, Id)>,
    #[cfg(test)]
    finish_counts: FinishCounts,
    /// Test schedule: arrivals at these slots wait until no other arrival
    /// is pending.
    #[cfg(test)]
    delayed: Option<FastSet<Id>>,
    /// Test-visible: per slot, the arrivals the worklist processed there.
    #[cfg(test)]
    arrivals: FastMap<Id, usize>,
}
/// Test-visible work of the finishing passes, which classify pending state
/// after propagation settles.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
struct FinishCounts {
    /// Passes of `finish_descriptors`'s loop.
    descriptor_rounds: usize,
    /// Pending writes, properties, pending private reads and pending backing
    /// accesses examined, over all passes.
    descriptor_examined: usize,
    /// References and deletions examined by `finish_references`.
    reference_examined: usize,
}
impl Solver {
    pub(super) fn function_for(&self, origin: Id) -> Option<usize> {
        self.functions.get(&origin).copied()
    }

    /// Use dispatch's actual external edges. A nullish optional call or
    /// a known nonconstructor can have no targets without being unknown.
    pub(super) fn open_dispatch(&self, graph: &Graph, call: usize) -> bool {
        self.external.contains_key(&call)
            || self.relay_calls.contains_key(&call)
            || (graph.values[graph.calls[call].callee].is_empty()
                && !graph.summarized_calls.contains(&call))
    }

    #[cfg(test)]
    fn new(graph: &mut Graph, control: &Control) -> Result<Self, AnalysisError> {
        let mut solver = Self::allocate(graph);
        solver.initialize_solver(graph, control)?;
        Ok(solver)
    }

    fn allocate(graph: &mut Graph) -> Self {
        graph.authored_calls = graph.calls.len();
        // First: it gives summarized method calls their own callee slots.
        let builtin_methods = BuiltinMethods::new(graph);
        // ECMA-262 GetIterator over each spread argument's operand: one full
        // `Symbol.iterator` lookup, then the standard array iterator's
        // `Get(O, index)`, a numeric known-key read (rows 6 and 8).
        let mut marks = Marks::default();
        let mut protocol_values = SlotTable::new(Table::ProtocolValues);
        let mut property_states = PropertyStates::new(graph);
        for iteration in 0..graph.iterations.len() {
            let (operand, yielded, location) = (
                graph.iterations[iteration].operand,
                graph.iterations[iteration].yielded,
                graph.iterations[iteration].location.clone(),
            );
            let found = graph.node(
                site("expression", None, None, location.clone()),
                Report::Internal,
            );
            let field = Member::Field { terminus: false };
            property_states.add(graph.properties.len(), PropertyState::Protocol);
            protocol_values.insert(&mut marks, found, iteration);
            graph.properties.push(super::graph::Property {
                receiver: operand,
                key: Some(Key::Symbol("iterator")),
                value: found,
                access: Access::Load,
                location: location.clone(),
                object: field,
                array: field,
                function: field,
                class: field,
            });
            let (object, array, function, class) =
                super::facts::lookup(&Key::from("0"), Access::Load, false);
            property_states.add(graph.properties.len(), PropertyState::IterationRead);
            graph.properties.push(super::graph::Property {
                receiver: operand,
                key: Some(Key::from("0")),
                value: yielded,
                access: Access::Load,
                location,
                object,
                array,
                function,
                class,
            });
        }
        let mut properties: SlotTable<Vec<usize>> = SlotTable::new(Table::Properties);
        for (index, property) in graph.properties.iter().enumerate() {
            properties.entry(&mut marks, property.receiver).push(index);
        }
        let mut initializations: SlotTable<Vec<usize>> = SlotTable::new(Table::Initializations);
        for (index, initialization) in graph.initializations.iter().enumerate() {
            initializations
                .entry(&mut marks, initialization.receiver)
                .push(index);
        }
        let mut iterations: SlotTable<Vec<usize>> = SlotTable::new(Table::Iterations);
        for (index, iteration) in graph.iterations.iter().enumerate() {
            iterations.entry(&mut marks, iteration.operand).push(index);
        }
        let mut copy_sources: SlotTable<Vec<usize>> = SlotTable::new(Table::CopySources);
        for (index, copy) in graph.copies.iter().enumerate() {
            copy_sources.entry(&mut marks, copy.source).push(index);
        }
        // An array pattern's default reads the iteration's yields, which
        // the iteration's numeric read also writes: it is decided by its
        // operand (`may_be_undefined`), not by a property read.
        let reads: FastSet<Id> = graph
            .pattern_defaults
            .iter()
            .filter(|default| default.element.is_none())
            .map(|default| default.read)
            .collect();
        let mut default_reads: FastMap<Id, usize> = FastMap::default();
        for (index, property) in graph.properties.iter().enumerate() {
            if reads.contains(&property.value) {
                default_reads.insert(property.value, index);
            }
        }
        let (mut default_receivers, mut default_values): (
            SlotTable<Vec<usize>>,
            SlotTable<Vec<usize>>,
        ) = (
            SlotTable::new(Table::DefaultReceivers),
            SlotTable::new(Table::DefaultValues),
        );
        for (index, default) in graph.pattern_defaults.iter().enumerate() {
            default_values.entry(&mut marks, default.read).push(index);
            let receiver = match default.element {
                Some((iteration, _)) => Some(graph.iterations[iteration].operand),
                None => default_reads
                    .get(&default.read)
                    .map(|&property| graph.properties[property].receiver),
            };
            if let Some(receiver) = receiver {
                default_receivers.entry(&mut marks, receiver).push(index);
            }
        }
        let mut resolution_operands: SlotTable<Vec<usize>> =
            SlotTable::new(Table::ResolutionOperands);
        for (index, resolution) in graph.resolutions.iter().enumerate() {
            resolution_operands
                .entry(&mut marks, resolution.operand)
                .push(index);
        }
        let mut super_bases = SlotTable::new(Table::SuperBases);
        #[allow(
            clippy::iter_over_hash_type,
            reason = "inserts into a table keyed by slot; no order reaches the graph"
        )]
        for (&slot, &base) in &graph.super_lookups {
            super_bases.insert(&mut marks, slot, base);
        }
        Self {
            marks,
            super_bases,
            functions: graph
                .functions
                .iter()
                .enumerate()
                .map(|(index, function)| (function.origin, index))
                .collect(),
            heritage: SlotTable::new(Table::Heritage),
            heritage_prototypes: SlotTable::new(Table::HeritagePrototypes),
            heritage_unknowns: FastMap::default(),
            initializer_unknowns: HashMap::new(),
            builtin_prototypes: BTreeSet::new(),
            external_supers: FastMap::default(),
            new_calls: FastMap::default(),
            derived_of: FastMap::default(),
            empty_chains: BTreeSet::new(),
            prototype_values: SlotTable::new(Table::PrototypeValues),
            prototype_watched: FastSet::default(),
            null_slots: FastMap::default(),
            prototype_reads: FastMap::default(),
            prototype_read_set: FastSet::default(),
            slot_kinds: FastMap::default(),
            slot_nulls: FastMap::default(),
            #[cfg(test)]
            prototype_work: 0,
            #[cfg(test)]
            edges_examined: 0,
            implicit_supers: FastSet::default(),
            forwarded: HashSet::new(),
            calls: SlotTable::new(Table::Calls),
            receivers: SlotTable::new(Table::Receivers),
            receiver_targets: FastMap::default(),
            receiver_unknowns: FastMap::default(),
            properties,
            keys: SlotTable::new(Table::Keys),
            property_states,
            conversions: SlotTable::new(Table::Conversions),
            enabled_conversions: FastSet::default(),
            conversion_receivers: FastMap::default(),
            conversion_hints: FastMap::default(),
            registered_conversions: 0,
            generator_calls: FastMap::default(),
            new_targets: FastSet::default(),
            new_target_origins: FastSet::default(),
            keyed_operations: HashMap::new(),
            initializations,
            initialized: FastSet::default(),
            initialized_backing: FastSet::default(),
            pending_backing: BTreeMap::new(),
            missing_backing: FastSet::default(),
            pending_private: BTreeSet::new(),
            private_waiting: HashMap::new(),
            missing_private: FastSet::default(),
            empty_private: FastSet::default(),
            external_deletions: FastSet::default(),
            iterations,
            copy_sources,
            copy_owners: FastMap::default(),
            copy_registered: FastSet::default(),
            copy_reads: HashMap::new(),
            copy_unknown_reads: FastMap::default(),
            copy_computed: FastMap::default(),
            default_reads,
            default_receivers,
            default_values,
            applied_defaults: FastSet::default(),
            default_work: 0,
            implicit: FastSet::default(),
            prototypes: SlotTable::new(Table::Prototypes),
            lookups: VecDeque::new(),
            watches: Watches::new(graph.runtime_keys.keys().copied()),
            called: FastSet::default(),
            entered: FastSet::default(),
            external: FastMap::default(),
            relay_calls: FastMap::default(),
            hub_entered: FastSet::default(),
            thrown_escapes: FastSet::default(),
            held: FastSet::default(),

            builtin_methods,
            terminus: FastMap::default(),
            computed: HashMap::new(),
            special_writes: HashSet::new(),
            pending_writes: BTreeSet::new(),
            deferred: FastMap::default(),
            stores: FastMap::default(),
            iterated: HashMap::new(),
            into_unknowns: 0,
            work: 0,
            possible: FastMap::default(),
            key_readers: SlotTable::new(Table::KeyReaders),
            key_hooks: SlotTable::new(Table::KeyHooks),
            hook_lookups: FastMap::default(),
            builtin_hooks: SlotTable::new(Table::BuiltinHooks),
            builtin_strings: FastMap::default(),
            lookup_unknowns: FastMap::default(),
            deletion_receivers: SlotTable::new(Table::DeletionReceivers),
            deletion_keys: SlotTable::new(Table::DeletionKeys),
            protocol_values,
            deferred_iterations: FastMap::default(),
            iterations_deferred: FastSet::default(),
            resolution_operands,
            resolved: FastSet::default(),
            probe_reads: FastMap::default(),
            probes: SlotTable::new(Table::Probes),
            key_waiting: FastMap::default(),
            key_waiting_set: FastSet::default(),
            key_changes: VecDeque::new(),
            owner_probes: FastMap::default(),
            undecided: Vec::new(),
            deferred_resolutions: FastMap::default(),
            deferred_pairs: FastSet::default(),
            decided: FastSet::default(),
            #[cfg(test)]
            finish_counts: FinishCounts::default(),
            #[cfg(test)]
            delayed: None,
            #[cfg(test)]
            arrivals: FastMap::default(),
        }
    }

    fn initialize_solver(
        &mut self,
        graph: &mut Graph,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let solver = self;
        for (&property, &(slot, _, _)) in &graph.runtime_keys {
            solver.keys.entry(&mut solver.marks, slot).push(property);
        }
        // Possible keys (row 38): what each key operand may pass on, read by
        // its operation's `__proto__` branch and the keys slots it reaches.
        let runtime: Vec<_> = graph
            .runtime_keys
            .iter()
            .map(|(&property, &(slot, _, _))| (property, slot))
            .collect();
        for (property, slot) in runtime {
            let values = graph.key_value_slot(slot);
            solver
                .key_readers
                .entry(&mut solver.marks, values)
                .push(KeyReader::Property(property));
        }
        let memberships: Vec<_> = graph.memberships.values().copied().collect();
        for slot in memberships {
            graph.key_value_slot(slot);
        }
        for index in 0..graph.deletions.len() {
            let (receiver, key) = (graph.deletions[index].receiver, graph.deletions[index].key);
            solver
                .deletion_receivers
                .entry(&mut solver.marks, receiver)
                .push(index);
            if let Some(key) = key {
                graph.key_value_slot(key);
                solver
                    .deletion_keys
                    .entry(&mut solver.marks, key)
                    .push(index);
            }
        }
        for property in graph.runtime_keys.keys().copied().collect::<Vec<_>>() {
            solver.resolve_key(graph, property, None, control)?;
        }
        let mut heritage: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
        #[allow(
            clippy::iter_over_hash_type,
            reason = "set inserts; `heritage` orders each base's classes"
        )]
        for (&origin, class) in &graph.classes {
            if let Some(base) = class.base {
                heritage.entry(base).or_default().insert(origin);
            }
        }
        for (base, classes) in heritage {
            solver
                .heritage
                .insert(&mut solver.marks, base, classes.iter().copied().collect());
        }
        // Install known static definitions before any dispatch can observe
        // their shape. Instance definitions use the same operation at entry.
        let receivers: BTreeSet<_> = graph
            .initializations
            .iter()
            .map(|initialization| initialization.receiver)
            .collect();
        for receiver in receivers {
            for origin in graph.values[receiver].clone() {
                solver.initialize(graph, receiver, origin, control)?;
            }
        }
        solver.watch_froms(graph);
        for call in 0..graph.calls.len() {
            solver.register_call(graph, call, control)?;
        }
        Ok(())
    }
    /// Complete call registration, shared by initial and implicit calls:
    /// watch later arrivals and dispatch values already present. Dispatch's
    /// (call, function) identity makes queued arrivals harmless duplicates.
    fn register_call(
        &mut self,
        graph: &mut Graph,
        call: usize,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let callee = graph.calls[call].callee;
        self.calls.entry(&mut self.marks, callee).push(call);
        if let Some(receiver) = graph.calls[call].receiver {
            self.receivers.entry(&mut self.marks, receiver).push(call);
        }
        for origin in graph.values[callee].clone() {
            self.dispatch(graph, call, origin, control)?;
        }
        Ok(())
    }
    fn entry_entered(&self, graph: &Graph, entry: Option<&super::graph::RuntimeEntry>) -> bool {
        match entry {
            Some(super::graph::RuntimeEntry::Function(function)) => self.entered.contains(function),
            Some(super::graph::RuntimeEntry::Initialization(receiver)) => {
                !graph.values[*receiver].is_empty()
            }
            None => true,
        }
    }
    /// ECMA-262 ChainEvaluation: only earlier guards can bypass this access.
    fn reference_required(
        &self,
        graph: &Graph,
        reference: &super::graph::ReferenceEvaluation,
    ) -> bool {
        !reference.optional
            && reference.guards.iter().all(|guard| {
                graph.values[*guard]
                    .iter()
                    .any(|origin| !graph.nullish_origins.contains(&origin))
            })
    }
    /// [[Delete]] / DeleteExpression: ordinary objects (including
    /// non-configurable own names) and boxed primitives transfer no payload;
    /// the result is the `computed` boolean. A receiver that may hold an
    /// unknown may be a Proxy, whose `deleteProperty` trap receives the target
    /// and the key (P9, P17): the key's string and symbol values, with its
    /// conversion hooks' returns, escape at the `delete` (rows 12 and 36).
    /// A nullish base throws a runtime-created TypeError, which is no project
    /// value (row 9, P11), so a nullish reference adds nothing.
    fn finish_references(
        &mut self,
        graph: &mut Graph,
        control: &Control,
    ) -> Result<bool, AnalysisError> {
        let mut added = false;
        for index in 0..graph.deletions.len() {
            let (receiver, key) = (graph.deletions[index].receiver, graph.deletions[index].key);
            self.tick(control)?;
            #[cfg(test)]
            {
                self.finish_counts.reference_examined += 1;
            }
            let Some(key) = key else {
                continue;
            };
            // A full slot's marker stands for project values, never a Proxy
            // (adopted assumption 7).
            let external = graph.values[receiver].iter().any(|origin| {
                graph.is_unknown(origin) && graph.reason(origin) != Some(Reason::TooManyValues)
            });
            if external && self.external_deletions.insert(index) {
                added = true;
                let unknown = graph.unknown(
                    graph.deletions[index].location.clone(),
                    "external_code",
                    "delete may reach an external Proxy deleteProperty trap, which receives the key",
                );
                let values = graph.key_value_slot(key);
                graph.edge(values, unknown, Some(node_step(StepName::Escape, unknown)));
            }
        }
        Ok(added)
    }
    fn tick(&mut self, control: &Control) -> Result<(), AnalysisError> {
        if self.work % 65_536 == 0 {
            control.check().map_err(super::super::resource_failure)?;
        }
        self.work += 1;
        Ok(())
    }
    fn propagate(&mut self, graph: &mut Graph, control: &Control) -> Result<(), AnalysisError> {
        loop {
            // A new link out of an outbound hub carries what already reached
            // that hub through holders, however the link was made: a direct
            // escape or a held pair.
            for (from, to) in std::mem::take(&mut graph.outbound_links) {
                if !self.held.contains(&from) {
                    continue;
                }
                if graph.outbound_owner(to).is_some() {
                    self.hold(graph, to);
                } else if graph.is_unknown(to) {
                    self.register(graph, to);
                }
            }
            // An origin that escaped changes every lookup that visited it.
            for owner in std::mem::take(&mut graph.escapes) {
                for (property, receiver) in self.watches.escaped(owner) {
                    self.lookups
                        .push_back((property, receiver, owner, owner != receiver));
                }
            }
            // Property admission and initialization can request conversion after
            // solver startup. Register watches and replay already arrived values.
            if self.registered_conversions < graph.conversions.len() {
                let index = self.registered_conversions;
                self.registered_conversions += 1;
                self.tick(control)?;
                let conversion = &graph.conversions[index];
                let (operand, opposite) = (conversion.operand, conversion.opposite);
                self.conversions
                    .entry(&mut self.marks, operand)
                    .push((index, false));
                if let Some(opposite) = opposite {
                    self.conversions
                        .entry(&mut self.marks, opposite)
                        .push((index, true));
                }
                if opposite.is_none_or(|slot| {
                    graph.values[slot]
                        .iter()
                        .any(|origin| graph.permits_equality_conversion(origin))
                }) {
                    self.enabled_conversions.insert(index);
                    for origin in graph.values[operand].clone() {
                        self.convert(graph, index, origin, control)?;
                    }
                }
            } else if let Some((property, receiver, owner, chain)) = self.lookups.pop_front() {
                self.tick(control)?;
                self.access(graph, property, receiver, owner, chain, control)?;
            } else if let Some((slot, origin)) = graph.pending.pop_front() {
                #[cfg(test)]
                if let Some(delayed) = &self.delayed
                    && delayed.contains(&slot)
                    && graph
                        .pending
                        .iter()
                        .any(|(other, _)| !delayed.contains(other))
                {
                    graph.pending.push_back((slot, origin));
                    continue;
                }
                self.tick(control)?;
                #[cfg(test)]
                self.watches.counts.arrived.insert(slot);
                #[cfg(test)]
                {
                    *self.arrivals.entry(slot).or_default() += 1;
                }
                // A store or return can expose a function or an object even
                // without an explicit external call. Unknown destinations are
                // terminals for real origins, so their incoming edges carry
                // the escape rather than mixing those identities into
                // pseudo-origins.
                #[cfg(test)]
                {
                    self.edges_examined += graph.edges.outgoing(slot).count(&graph.edges);
                }
                // The edges that left the slot when the arrival began: lists
                // only grow, and crossing an edge may add one, which this
                // arrival does not cross (`Walk`).
                let mut edges = graph.edges.outgoing(slot);
                while let Some(edge) = edges.advance(&graph.edges) {
                    if !graph.transfers(edge, origin) {
                        continue;
                    }
                    let to = graph.edges[edge].to();
                    if graph.terminal(to) {
                        self.cross(graph, edge, origin);
                    } else {
                        graph.include(to, origin);
                    }
                }
                // Only the tables that hold work for the slot are read. Each
                // table's mark is read when its work begins, as each table
                // was read before: earlier work may register on the slot.
                if self.heritage.holds(&self.marks, slot) {
                    for index in 0..self.heritage.count(slot) {
                        let class = self.heritage.at(slot, index);
                        self.inherit(graph, class, origin);
                    }
                }
                if self.heritage_prototypes.holds(&self.marks, slot) {
                    for index in 0..self.heritage_prototypes.count(slot) {
                        let class = self.heritage_prototypes.at(slot, index);
                        self.inherit_prototype(graph, class, origin);
                    }
                }
                if self.calls.holds(&self.marks, slot) {
                    for index in 0..self.calls.count(slot) {
                        let call = self.calls.at(slot, index);
                        self.dispatch(graph, call, origin, control)?;
                    }
                }
                if self.receivers.holds(&self.marks, slot) {
                    for index in 0..self.receivers.count(slot) {
                        let call = self.receivers.at(slot, index);
                        if graph.super_calls.contains_key(&call) {
                            // SuperCall becomes reachable only after construction
                            // supplies an incoming receiver. Callee and receiver
                            // arrivals may occur in either order.
                            for candidate in graph.values[graph.calls[call].callee].clone() {
                                self.dispatch(graph, call, candidate, control)?;
                            }
                        } else if !graph.receiver_identity(origin) {
                            self.deferred_receiver(graph, call);
                        }
                    }
                }
                if self.conversions.holds(&self.marks, slot) {
                    for index in 0..self.conversions.count(slot) {
                        let (conversion, gate) = self.conversions.at(slot, index);
                        if gate {
                            // IsLooselyEqual: known null/undefined cannot
                            // enable object conversion. An empty slot represents
                            // implicit undefined; unknowns may hold other primitives.
                            if graph.permits_equality_conversion(origin)
                                && self.enabled_conversions.insert(conversion)
                            {
                                let operand = graph.conversions[conversion].operand;
                                for candidate in graph.values[operand].clone() {
                                    self.convert(graph, conversion, candidate, control)?;
                                }
                            }
                        } else if self.enabled_conversions.contains(&conversion) {
                            self.convert(graph, conversion, origin, control)?;
                        }
                    }
                }
                self.initialize(graph, slot, origin, control)?;
                if self.keys.holds(&self.marks, slot) {
                    for index in 0..self.keys.count(slot) {
                        let property = self.keys.at(slot, index);
                        self.resolve_key(graph, property, Some(origin), control)?;
                    }
                }
                // Queues lookups and records watched links; registers no
                // property operation, so the list is read in place.
                if self.properties.holds(&self.marks, slot)
                    && let Some(properties) = self.properties.get(slot)
                {
                    // A `super` property's receiver slot has its home
                    // object's base; any other has none.
                    let base = self.super_base(slot);
                    for &property in properties {
                        if let Some(base) = base {
                            self.prototypes
                                .entry(&mut self.marks, base)
                                .insert((property, origin));
                            for candidate in &graph.values[base] {
                                self.lookups.push_back((property, origin, candidate, true));
                            }
                        } else {
                            self.lookups.push_back((property, origin, origin, false));
                        }
                    }
                }
                if self.prototypes.holds(&self.marks, slot)
                    && let Some(watched) = self.prototypes.get(slot)
                {
                    for &(property, receiver) in watched {
                        self.lookups.push_back((property, receiver, origin, true));
                    }
                }
                if self.iterations.holds(&self.marks, slot) {
                    for index in 0..self.iterations.count(slot) {
                        let iteration = self.iterations.at(slot, index);
                        self.iterate(graph, iteration, origin);
                    }
                }
                if self.builtin_methods.from_items.holds(&self.marks, slot) {
                    for index in 0..self.builtin_methods.from_items.count(slot) {
                        let call = self.builtin_methods.from_items.at(slot, index);
                        self.array_from(graph, call, origin, control)?;
                    }
                }
                if self.copy_sources.holds(&self.marks, slot) {
                    for index in 0..self.copy_sources.count(slot) {
                        let copy = self.copy_sources.at(slot, index);
                        self.copy(graph, copy, origin, control)?;
                    }
                }
                if self.default_receivers.holds(&self.marks, slot) {
                    for index in 0..self.default_receivers.count(slot) {
                        let default = self.default_receivers.at(slot, index);
                        self.decide_default(graph, default, Some(origin));
                    }
                }
                if self.default_values.holds(&self.marks, slot) && graph.is_unknown(origin) {
                    for index in 0..self.default_values.count(slot) {
                        let default = self.default_values.at(slot, index);
                        self.decide_default(graph, default, None);
                    }
                }
                if self.resolution_operands.holds(&self.marks, slot) {
                    for index in 0..self.resolution_operands.count(slot) {
                        let resolution = self.resolution_operands.at(slot, index);
                        self.resolve(graph, resolution, origin)?;
                    }
                }
                self.arrived(graph, slot, origin);
            } else if let Some((owner, key)) = graph.next_public_change() {
                // V4p-1: a public change runs no lookup again. A lookup was
                // resolved into edges and calls when its receiver arrived:
                // a field's later values follow its edges, a dynamic load
                // reads the owner's field union, and syntactic members were
                // on their owner before any lookup could visit it. What
                // reached a lookup only through running it again is dropped
                // under the adopted assumptions (`docs/flow-design.md`,
                // Part V). Only copies take the change.
                self.tick(control)?;
                #[cfg(test)]
                let queued = self.lookups.len();
                #[cfg(test)]
                {
                    self.watches.counts.in_public_change = true;
                }
                // V4e: an own property a copied value gains is copied too.
                for copy in self.copy_owners.get(&owner).cloned().unwrap_or_default() {
                    match &key {
                        Some(key) => self.copy_key(graph, copy, owner, key.clone(), control)?,
                        None => self.copy_unknown_descriptor(graph, copy, owner, control)?,
                    }
                }
                #[cfg(test)]
                {
                    self.watches.counts.public_change_lookups += self.lookups.len() - queued;
                    self.watches.counts.in_public_change = false;
                }
            } else if let Some((owner, new)) = self.key_changes.pop_front() {
                self.tick(control)?;
                self.keys_arrived(graph, owner, new);
            } else if let Some((owner, key)) = graph.next_private_definition() {
                // A private lookup that found no definition of its name on
                // its receiver waited for this one, and completes now.
                self.tick(control)?;
                for property in self
                    .private_waiting
                    .remove(&(owner, key))
                    .unwrap_or_default()
                {
                    self.watches.wake(property, owner);
                    self.lookups.push_back((property, owner, owner, false));
                }
            } else if let Some((slot, origin)) = graph.turned_away.pop_front() {
                // Adopted assumption 7: a value a full slot turned away
                // reaches the slot's unknown, as a value reaching an exit
                // does (`Graph::admits`).
                self.tick(control)?;
                let (unknown, _) = graph.full(slot).expect("a full slot");
                self.reach(graph, slot, unknown, origin);
            } else if self.into_unknowns < graph.into_unknowns.len() {
                // An edge into an unknown created after its source already held
                // origins: those functions and objects escape there too.
                self.tick(control)?;
                let edge = graph.into_unknowns[self.into_unknowns];
                self.into_unknowns += 1;
                for origin in graph.values[graph.edges[edge].from()].clone() {
                    if graph.transfers(edge, origin) {
                        self.cross(graph, edge, origin);
                    }
                }
            } else if !self.undecided.is_empty() {
                // The resolution row (V4c): every lookup has settled, so each
                // probe holds every candidate found so far.
                for (resolution, origin) in std::mem::take(&mut self.undecided) {
                    self.tick(control)?;
                    self.decide(graph, resolution, origin);
                }
            } else {
                return Ok(());
            }
        }
    }
    /// The V4a relations an arrival at `slot` feeds: possible keys, key
    /// conversion hooks, deletions and the iteration protocol.
    fn arrived(&mut self, graph: &mut Graph, slot: Id, origin: Id) {
        // As in `propagate`: each table is read only if it holds work for
        // the slot, and each table's mark when its work begins.
        if self.key_readers.holds(&self.marks, slot) {
            let bits = graph.possible_key(origin);
            let known = self.possible.entry(slot).or_default();
            let new = bits & !*known;
            *known |= new;
            if new != 0 {
                for index in 0..self.key_readers.count(slot) {
                    match self.key_readers.at(slot, index) {
                        KeyReader::Property(property) if new & KEY_PROTO != 0 => {
                            self.replay_property(graph, property);
                        }
                        // Completed where a public change would have run
                        // the lookups again: once lookups and arrivals
                        // have drained (`Solver::keys_arrived`).
                        KeyReader::Keys(owner) => self.key_changes.push_back((owner, new)),
                        KeyReader::Property(_) => {}
                    }
                }
            }
        }
        // A built-in hook found by its own lookup returns any string.
        if self.builtin_hooks.holds(&self.marks, slot)
            && let Some(&values) = self.builtin_hooks.get(slot)
            && graph.is_unknown(origin)
        {
            let any = *self.builtin_strings.entry(values).or_insert_with(|| {
                let location = graph.location(values);
                let any = graph.node(site("computed", None, None, location), Report::Internal);
                graph.include(any, any);
                any
            });
            graph.edge(any, values, None);
        }
        // Adds edges only, so the list is read in place.
        if self.key_hooks.holds(&self.marks, slot)
            && let Some(hooks) = self.key_hooks.get(slot)
        {
            for &(values, call) in hooks {
                // ToPropertyKey passes on a hook's primitive return. A project
                // hook's returns are its function's; any unknown hook, any key.
                // A hook its own lookup found on a built-in terminus returns any
                // string (`Solver::builtin`), and never arrives here.
                if let Some(&function) = self.functions.get(&origin) {
                    let returns = graph.functions[function].call_value();
                    graph.transfer(returns, values, None, Filter::Primitives);
                } else if graph.is_unknown(origin) {
                    graph.transfer(call, values, None, Filter::Unknowns);
                }
            }
        }
        if self.deletion_receivers.holds(&self.marks, slot) {
            for index in 0..self.deletion_receivers.count(slot) {
                let deletion = self.deletion_receivers.at(slot, index);
                self.delete_from(graph, deletion, origin);
            }
        }
        if self.deletion_keys.holds(&self.marks, slot) {
            for index in 0..self.deletion_keys.count(slot) {
                let deletion = self.deletion_keys.at(slot, index);
                let receiver = graph.deletions[deletion].receiver;
                for owner in graph.values[receiver].clone() {
                    self.delete_from(graph, deletion, owner);
                }
            }
        }
        // A JSON value is never callable (ECMA-262 `ParseJSONModule` makes
        // only objects, arrays and primitives), so as an iterator or `then`
        // it runs no code: GetIterator throws, and thenable resolution
        // fulfills with the value itself (V4d).
        let json = |graph: &Graph| graph.allocations.get(&origin) == Some(&Allocation::Json);
        if self.protocol_values.holds(&self.marks, slot)
            && let Some(&iteration) = self.protocol_values.get(slot)
            && !json(graph)
        {
            self.defer_iteration(graph, iteration, origin);
            // The protocol read found the marker here, so the relay stands
            // for the full slots behind this slot too.
            if let Some(&unknown) = self
                .deferred_iterations
                .get(&(iteration, Reason::TooManyValues))
                && graph.reason(origin) == Some(Reason::TooManyValues)
            {
                graph.add_relay_operand(unknown, slot);
            }
        }
        if self.probes.holds(&self.marks, slot)
            && let Some(&(resolution, resolved)) = self.probes.get(slot)
            && !json(graph)
        {
            // A `then` or `constructor` candidate other than the built-in.
            let reason = graph
                .reason(origin)
                .unwrap_or(Reason::UnsupportedSemanticForm);
            self.defer_resolution(graph, resolution, resolved, reason);
            // The probe found the marker here, for instance on a promise a
            // full slot turned away: the relay stands for the full slots
            // behind this slot too.
            if reason == Reason::TooManyValues
                && let Some(&unknown) = self.deferred_resolutions.get(&(resolution, reason))
            {
                graph.add_relay_operand(unknown, slot);
            }
        }
        if self.prototype_values.holds(&self.marks, slot) {
            self.prototype_value(graph, slot, origin);
        }
        // Adds edges only: V4h-1's one-level flattening.
        if self.builtin_methods.flattened.holds(&self.marks, slot) {
            for index in 0..self.builtin_methods.flattened.count(slot) {
                let into = self.builtin_methods.flattened.at(slot, index);
                self.flatten(graph, slot, into, origin);
            }
        }
    }
    /// ECMA-262 DeleteExpression on `owner`: the keys it may remove, by its
    /// name or key operand. A key without an exact property key may be any.
    fn delete_from(&mut self, graph: &mut Graph, deletion: usize, owner: Id) {
        if !graph.allocations.contains_key(&owner) {
            return;
        }
        let (key, name) = (
            graph.deletions[deletion].key,
            graph.deletions[deletion].name.clone(),
        );
        let Some(slot) = key else {
            graph.delete_key(owner, name.as_ref());
            return;
        };
        for value in graph.values[slot].clone() {
            let exact = (!graph.is_unknown(value))
                .then(|| graph.literal_keys.get(&value).cloned())
                .flatten();
            graph.delete_key(owner, exact.as_ref());
        }
    }
    /// New possible-key bits `new` of `owner`'s keys (V4c, rows 2, 3 and 8).
    /// What the bits change for the protocol and resolution lookups that
    /// already ran on `owner` arrives here, without running them again
    /// (V4p-1): a lookup that ran before a key could spell its name now
    /// also reads the owner's unknown-key field, which is all such a key
    /// adds to it (`Solver::access`), and a decided `async_result` whose
    /// `then` or `constructor` a key may now spell is a deferral
    /// (`nonstandard_promise`). The bits may come from a dynamic store or
    /// from external code after an escape. It runs where the public change
    /// that a new key used to queue ran those lookups again: after lookups
    /// and arrivals have drained, so an escape's own deferral of a pair, and
    /// its reason, comes first, as before (`Solver::defer_resolution` keeps
    /// the first reason's escape).
    fn keys_arrived(&mut self, graph: &mut Graph, owner: Id, new: u8) {
        for (property, bit) in self.key_waiting.get(&owner).cloned().unwrap_or_default() {
            if new & bit == 0 {
                continue;
            }
            let value = graph.properties[property].value;
            graph.read_unknown_key(owner, value, StepAt::Property(property), Filter::All);
        }
        if graph.allocations.get(&owner) != Some(&Allocation::AsyncResult) {
            return;
        }
        for property in self.owner_probes.get(&owner).cloned().unwrap_or_default() {
            let (resolution, bit) = self.probe_reads[&property];
            if new & bit != 0 && self.decided.contains(&(resolution, owner)) {
                self.defer_resolution(graph, resolution, owner, Reason::UnsupportedSemanticForm);
            }
        }
    }
    /// The keys slot of `owner`, whose possible keys decide whether a
    /// dynamic store may have installed its iterator.
    fn keys_slot(&mut self, graph: &mut Graph, owner: Id) -> Id {
        let keys = graph.keys(owner);
        let readers = self.key_readers.entry(&mut self.marks, keys);
        if readers.is_empty() {
            readers.push(KeyReader::Keys(owner));
            for value in graph.values[keys].clone() {
                self.arrived(graph, keys, value);
            }
        }
        keys
    }
    /// Operation `property`'s lookup reached a built-in terminus (design
    /// Part V, built-in terminus table): its value is the terminus, one
    /// `external_code` unknown per read site. A conversion hook's own lookup
    /// is decided by that site instead ("Possible keys": a hook found on a
    /// built-in terminus returns any string; owner answer `b574756f` and
    /// ruling `43bb32f2`). The terminus reaches a callee slot of its own
    /// (`builtin_callee`), through the worklist as any value reaches a
    /// callee, so the hook call is entered when it was before markers. That
    /// slot's arrival gives a key conversion's values any string. A built-in
    /// function that reaches a hook through storage arrives at the hook's
    /// ordinary callee as a marker: an unknown hook, any key. No unknown's
    /// identity selects this (design section 6).
    fn builtin(&mut self, graph: &mut Graph, property: usize, message: &'static str) {
        let builtin = self.terminus_of(graph, property, message);
        let target = match self.hook_lookups.get(&property).copied() {
            Some(hook) => self.builtin_callee(graph, property, hook),
            None => graph.properties[property].value,
        };
        graph.edge(builtin, target, None);
    }
    /// Operation `property`'s built-in terminus: one per read site; a
    /// second rule reaching it offers its message (`Graph::offer_message`).
    fn terminus_of(&mut self, graph: &mut Graph, property: usize, message: &'static str) -> Id {
        let at = StepAt::Property(property);
        match self.terminus.get(&property) {
            Some(&builtin) => {
                graph.offer_message_at(builtin, at, message);
                builtin
            }
            None => {
                let builtin = graph.unknown(graph.located(at), "external_code", message);
                self.terminus.insert(property, builtin);
                builtin
            }
        }
    }
    /// The callee slot of hook lookup `property` that its built-in terminus
    /// reaches, made once: a second record of the same hook call, with the
    /// same receiver, arguments and value, whose dispatch enters it as
    /// external.
    fn builtin_callee(&mut self, graph: &mut Graph, property: usize, hook: HookLookup) -> Id {
        if let Some(callee) = hook.builtin {
            return callee;
        }
        let location = graph.calls[hook.call].location.clone();
        let callee = graph.node(site("callee", None, None, location), Report::Internal);
        let call = graph.calls.len();
        let record = Call {
            callee,
            ..graph.calls[hook.call].clone()
        };
        graph.calls.push(record);
        self.calls.entry(&mut self.marks, callee).push(call);
        // Only a key conversion's hook has work at its callee: the key
        // values its built-in returns reach. A numeric or string
        // conversion's has none, and is not registered.
        if let Some(values) = hook.values {
            self.builtin_hooks.insert(&mut self.marks, callee, values);
        }
        self.hook_lookups.insert(
            property,
            HookLookup {
                builtin: Some(callee),
                ..hook
            },
        );
        callee
    }
    /// The unknown where operation `property`'s lookup may reach external
    /// code: a candidate other than the receiver that escaped or is unknown
    /// (R8a), or a key handed to a possible trap (row 36). One per operation
    /// and reason; an escaped candidate's is external code.
    fn lookup_unknown(&mut self, graph: &mut Graph, property: usize, reason: Reason) -> Id {
        // A resolution's own lookup reaches external code at its deferral.
        if let Some(&(resolution, _)) = self.probe_reads.get(&property) {
            return self.resolution_unknown(graph, resolution, reason);
        }
        let message = "property lookup may reach external code: an escaped or external object, or a Proxy, may receive the receiver, a stored value and the key here";
        *self
            .lookup_unknowns
            .entry((property, reason))
            .or_insert_with(|| match reason {
                // The operation's external boundary, which a read of an
                // external receiver shares.
                Reason::ExternalCode => graph.boundary_at(StepAt::Property(property), message),
                _ => graph.reason_unknown(
                    graph.located(StepAt::Property(property)),
                    reason,
                    message,
                    Some(graph.properties[property].receiver),
                ),
            })
    }
    /// Rows 6 and 8: a value the `Symbol.iterator` lookup of an iteration
    /// found makes the iteration a deferral at its site. The operand escapes
    /// there and the yields take its unknown, beside the elements the
    /// standard iterator may still yield.
    fn defer_iteration(&mut self, graph: &mut Graph, iteration: usize, found: Id) {
        let reason = graph
            .reason(found)
            .unwrap_or(Reason::UnsupportedSemanticForm);
        if self.deferred_iterations.contains_key(&(iteration, reason)) {
            return;
        }
        let (operand, yielded, location) = (
            graph.iterations[iteration].operand,
            graph.iterations[iteration].yielded,
            graph.iterations[iteration].location.clone(),
        );
        let unknown = graph.reason_unknown(
            location.clone(),
            reason,
            "the iterated array's own or inherited iterator may be project or external code, which this analysis does not run; its yields are unknown",
            Some(operand),
        );
        self.deferred_iterations
            .insert((iteration, reason), unknown);
        self.iterations_deferred.insert(iteration);
        graph.edge(operand, unknown, Some(step(StepName::Escape, &location)));
        graph.edge(unknown, yielded, Some(step(StepName::Spread, &location)));
    }
    /// ECMA-262 ToPrimitive / OrdinaryToPrimitive, shared by ToNumeric,
    /// ArraySetLength's ToNumber, template ToString and ToPropertyKey. Conservatively call all three
    /// hooks, ignoring early stopping and order. Results never feed the
    /// operator or key identity. Ordinary lookup/call owners retain getters,
    /// prototype candidates, built-in termini, external calls and escapes.
    fn convert(
        &mut self,
        graph: &mut Graph,
        conversion: usize,
        origin: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        self.tick(control)?;
        let candidate = Candidate::of(graph, origin);
        if graph.primitive(origin)
            || self
                .conversion_receivers
                .contains_key(&(conversion, candidate))
        {
            return Ok(());
        }
        let operand = graph.conversions[conversion].operand;
        let location = graph.conversions[conversion].location.clone();
        let receiver = graph.node(
            site("expression", None, None, location.clone()),
            Report::Internal,
        );
        self.conversion_receivers
            .insert((conversion, candidate), receiver);
        for key in [
            Key::Symbol("toPrimitive"),
            Key::from("valueOf"),
            Key::from("toString"),
        ] {
            let callee = graph.node(
                site("callee", None, None, location.clone()),
                Report::Internal,
            );
            let result = graph.node(
                site("expression", None, None, location.clone()),
                Report::Internal,
            );
            // Conversion creates a fresh computed value, but retains unknown
            // dependencies from the invoked hook in both propagation and search.
            if let Some(output) = graph.conversions[conversion].result {
                graph.transfer(result, output, None, Filter::Unknowns);
            }
            let invoked = graph.node(
                site("invoked", None, None, location.clone()),
                Report::Destination,
            );
            let arguments = if key == Key::Symbol("toPrimitive") {
                let hint = *self.conversion_hints.entry(conversion).or_insert_with(|| {
                    graph.node(
                        site("computed", None, None, location.clone()),
                        Report::Origin,
                    )
                });
                vec![Argument {
                    value: hint,
                    spread: false,
                }]
            } else {
                Vec::new()
            };
            let (object, array, function, class) = super::facts::lookup(&key, Access::Load, false);
            let property = graph.properties.len();
            graph.properties.push(super::graph::Property {
                receiver,
                key: Some(key),
                value: callee,
                access: Access::Load,
                location: location.clone(),
                object,
                array,
                function,
                class,
            });
            self.properties
                .entry(&mut self.marks, receiver)
                .push(property);
            let values = graph.key_values.get(&operand).copied();
            if let Some(values) = values {
                self.key_hooks
                    .entry(&mut self.marks, callee)
                    .push((values, result));
            }
            let call = graph.calls.len();
            self.hook_lookups.insert(
                property,
                HookLookup {
                    call,
                    values,
                    builtin: None,
                },
            );
            graph.calls.push(Call {
                callee,
                instance: None,
                receiver: Some(receiver),
                arguments,
                value: result,
                invoked,
                location: location.clone(),
            });
            self.register_call(graph, call, control)?;
        }
        // Like accessor entry, preserve the authored operand witness while
        // selecting the candidate that supplied these hooks. Distinct hook
        // bodies must not receive another candidate's receiver.
        graph.transfer(operand, receiver, None, candidate.filter());
        Ok(())
    }
    /// Part V's singleton entity rule. No expression evaluation: the only
    /// exact candidates are Source-spelled string/number origins and canonical
    /// well-known symbol origins.
    /// Once widened, an operation never becomes exact again.
    fn resolve_key(
        &mut self,
        graph: &mut Graph,
        property: usize,
        arrived: Option<Id>,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let (slot, singleton) = (
            graph.runtime_keys[&property].0,
            graph.runtime_keys[&property].1,
        );
        let values = &graph.values[slot];
        if values.is_empty() {
            return Ok(());
        }
        let state = self.property_states.get(property);
        let exact = if singleton && values.len() == 1 && state != PropertyState::Wide {
            graph
                .literal_keys
                .get(&values.iter().next().unwrap())
                .cloned()
        } else {
            None
        };
        // Retained origins are inspected once at registration, then only the
        // arriving difference. A wide key must not rescan its entire value set
        // on every arrival, and this work shares the request check cadence.
        let arrivals = match arrived {
            Some(origin) => vec![origin],
            None => values.iter().collect(),
        };
        for origin in arrivals {
            self.tick(control)?;
            // Row 27: the key is dynamic, and one unknown at the operation's
            // key exchanges with its value (load) or stored value (store).
            if graph.unrepresentable_keys.contains(&origin)
                && graph.unrepresentable_operations.insert(property)
            {
                let location = graph.runtime_keys[&property].2.clone();
                let unknown = graph.unknown(
                    location,
                    "unrepresentable_identity",
                    "property name has no exact scalar spelling",
                );
                let (access, value) = (
                    graph.properties[property].access,
                    graph.properties[property].value,
                );
                match access {
                    Access::Load => graph.edge(unknown, value, None),
                    Access::Store => graph.edge(value, unknown, None),
                }
            }
        }
        let previous = state
            .child()
            .and_then(|child| graph.properties[child].key.as_ref());
        if state == PropertyState::Pending || previous != exact.as_ref() {
            graph.resolved_key_names.insert(property, exact.clone());
            if let Some(super::facts::Operation::Auto {
                identity,
                owner,
                fixed,
            }) = graph.member_operations.get(&property).copied()
            {
                graph.define_auto_key(owner, exact.as_ref(), identity, fixed);
            }
            let child = exact.map(|key| self.exact_property(graph, property, key));
            self.property_states.resolve(property, child);
            self.replay_property(graph, property);
        }
        Ok(())
    }
    /// Exact operations have immutable keys: pending generated-backing watches
    /// must retain their original key when a runtime parent later widens.
    /// Dynamic descriptor candidates use these same operations.
    fn exact_property(&mut self, graph: &mut Graph, property: usize, key: Key) -> usize {
        *self
            .keyed_operations
            .entry((property, key.clone()))
            .or_insert_with(|| {
                self.property_states.add(
                    graph.properties.len(),
                    PropertyState::Child { written: property },
                );
                let operation = graph.properties[property].clone();
                let (object, array, function, class) =
                    super::facts::lookup(&key, operation.access, false);
                let index = graph.properties.len();
                if let Some(&definition) = graph.member_operations.get(&property) {
                    graph.member_operations.insert(index, definition);
                }
                graph.properties.push(super::graph::Property {
                    key: Some(key),
                    object,
                    array,
                    function,
                    class,
                    ..operation
                });
                index
            })
    }
    /// The base slot of a `super` property's receiver slot, read from the
    /// marked table, the one holder of these bases while solving.
    fn super_base(&self, slot: Id) -> Option<Id> {
        if self.super_bases.holds(&self.marks, slot) {
            self.super_bases.get(slot).copied()
        } else {
            None
        }
    }
    fn replay_property(&mut self, graph: &Graph, property: usize) {
        self.watches.forget(property);
        let slot = graph.properties[property].receiver;
        let base = self.super_base(slot);
        for receiver in &graph.values[slot] {
            if let Some(base) = base {
                for owner in &graph.values[base] {
                    self.lookups.push_back((property, receiver, owner, true));
                }
            } else {
                self.lookups
                    .push_back((property, receiver, receiver, false));
            }
        }
    }
    /// Empty key, receiver and super base slots are implicit undefined (row
    /// 10). An empty receiver or base throws, as a nullish one does (row 9),
    /// and adds nothing. An empty key converts to a key that no exact
    /// operation names, so the operation becomes dynamic: a superset that
    /// keeps the dynamic read's own built-in member unknown.
    fn finish_keys(&mut self, graph: &mut Graph, control: &Control) -> Result<(), AnalysisError> {
        let properties: Vec<_> = graph.runtime_keys.keys().copied().collect();
        for property in properties {
            self.tick(control)?;
            let empty_key = self.property_states.get(property) == PropertyState::Pending;
            let receiver = graph.properties[property].receiver;
            // An unused class has no construction receiver. Definitions and
            // projections do not invent construction merely to obtain one.
            let empty_receiver = graph.values[receiver].is_empty()
                && !graph.member_operations.contains_key(&property)
                && graph
                    .references
                    .get(&graph.properties[property].value)
                    .is_none_or(|reference| {
                        self.entry_entered(graph, reference.entry.as_ref())
                            && self.reference_required(graph, reference)
                    });
            let empty_base = self
                .super_base(receiver)
                .is_some_and(|base| graph.values[base].is_empty());
            if empty_key || empty_receiver || empty_base {
                if empty_key {
                    self.property_states.resolve(property, None);
                    graph.resolved_key_names.insert(property, None);
                    if let Some(super::facts::Operation::Auto {
                        identity,
                        owner,
                        fixed,
                    }) = graph.member_operations.get(&property).copied()
                    {
                        graph.define_auto_key(owner, None, identity, fixed);
                    }
                }
                self.replay_property(graph, property);
            }
        }
        // Row 15: `{ __proto__: e }` whose `e` is implicit undefined keeps
        // Object.prototype.
        for (slot, owner) in graph.prototype_initializers.clone() {
            if graph.values[slot].is_empty() && self.builtin_prototypes.insert(owner) {
                self.relink(owner);
            }
        }
        self.propagate(graph, control)
    }
    /// OrdinaryGet on an unknown receiver: the read yields what external
    /// code holds, which arrived through the receiver slot under the
    /// receiver's reason. An unknown candidate other than the receiver is
    /// R8a's (`Solver::access`).
    fn unknown_read(graph: &mut Graph, property: usize, owner: Id, witness: StepSpec<'_>) {
        let operation = &graph.properties[property];
        let reason = graph.reason(owner).expect("unknown owner");
        graph.transfer(
            operation.receiver,
            operation.value,
            Some(witness),
            Filter::Reason(reason),
        );
    }

    /// Arbitrary OrdinaryGet/OrdinarySet uses the same descriptor calls and
    /// exact member classification. Only public storage is enumerated; internal
    /// prototype links and generated backing remain behind their owners.
    fn dynamic_access(
        &mut self,
        graph: &mut Graph,
        property: usize,
        receiver: Id,
        owner: Id,
        chain: bool,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let (value, access) = (
            graph.properties[property].value,
            graph.properties[property].access,
        );
        let at = StepAt::Property(property);
        if !graph.allocations.contains_key(&owner) {
            if receiver != owner && graph.is_unknown(owner) {
                // R8a: `Solver::access` sent the receiver out here.
            } else if access == Access::Store {
                self.unknown_store(graph, property, owner);
            } else if graph.is_unknown(owner) {
                Self::unknown_read(graph, property, owner, step(StepName::UnknownKeyLoad, at));
            } else {
                let unknown = *self.deferred.entry(property).or_insert_with(|| graph.unknown(graph.located(at), "unsupported_semantic_form", "property read of a value without modeled own storage; its built-in lookup is not modeled yet"));
                graph.edge(unknown, value, None);
            }
            return Ok(());
        }
        #[cfg(test)]
        self.watches
            .counts
            .first_visit_names
            .entry((property, owner))
            .or_insert_with(|| {
                #[allow(
                    clippy::disallowed_methods,
                    reason = "an ordered set, collected into an ordered set"
                )]
                graph
                    .public_keys(owner)
                    .into_iter()
                    .filter(|key| graph.own_property(owner, key))
                    .filter_map(|key| match key {
                        Key::Text(name) => Some(name.to_string()),
                        _ => None,
                    })
                    .collect()
            });
        if access == Access::Load {
            // The owner part: once per operation and owner until the owner
            // changes, however many receivers reach the owner.
            if self.watches.owner_part(property, owner, OwnerRead::Dynamic) {
                graph.read_unknown_key(owner, value, at, Filter::All);
                // Every own field, those the owner gains later included
                // (`Graph::own_fields`).
                let fields = graph.own_fields(owner);
                graph.edge(fields, value, Some(step(StepName::UnknownKeyLoad, at)));
                if graph.allocations[&owner] == Allocation::Array {
                    let elements = graph.elements(owner);
                    graph.edge(elements, value, Some(step(StepName::ElementsLoad, at)));
                }
                // An enum object's reverse mappings (`transformEnumMember`).
                if graph.allocations[&owner] == Allocation::Enum {
                    let computed = self.computed_read(graph, property);
                    graph.edge(computed, value, None);
                }
                self.builtin(
                    graph,
                    property,
                    "dynamic property read may reach a built-in prototype member; external code is not examined",
                );
            }
            // Row 14 (P32): a key that may be `__proto__` also takes the
            // standard getter, which reads the receiver's prototype links.
            if self.may_be_proto(graph, property) {
                if let Some(links) = graph.prototype_of(receiver) {
                    graph.transfer(
                        links,
                        value,
                        Some(field_step(StepName::FieldLoad, proto_key(), at)),
                        Filter::All,
                    );
                }
                self.read_null_prototypes(graph, property, receiver);
            }
        } else if graph.allocations.contains_key(&receiver) {
            self.own_key(graph, property, receiver);
            let stored = graph.unknown_key(receiver);
            graph.edge(value, stored, Some(step(StepName::UnknownKeyStore, at)));
            if graph.allocations[&receiver] == Allocation::Array {
                let elements = graph.elements(receiver);
                graph.edge(value, elements, Some(step(StepName::ElementsStore, at)));
            }
        } else {
            self.unknown_store(graph, property, receiver);
        }
        // The key walk, owner work: the exact children the lookup needs on
        // this owner beside its owner part, chosen once per operation and
        // owner from the owner's names when it first visits it. They are the
        // keys with a descriptor, whose getter, setter or backing takes each
        // receiver, and the keys the owner's kind does not hold as plain
        // data or elements, such as a function's `name` or an array's
        // `length`. A data key needs no child: a load reads every own field
        // through the field union above, and a store creates on the
        // receiver. So a name the owner gains later needs none either: its
        // field joins the union once it is an own property, and the facts
        // install every accessor with a literal key before solving (one
        // under a computed key resolved later is not seen: V4p-1's
        // removal, `docs/flow-design.md`, Part V). Every visit runs every child; each child
        // runs once per receiver (`Watches::first`).
        let (taken, forgets) = self.watches.take_walk(property, owner);
        let walk = match taken {
            Some(walk) => walk,
            None => {
                let events = graph.walk_names_since(owner, 0).1;
                let mut keys = graph.public_keys(owner);
                for key in super::facts::dynamic_keys(graph.allocations[&owner], access) {
                    keys.insert(Key::from(key));
                }
                // The `__proto__` branches are decided at each visit, below.
                keys.remove(proto_key());
                #[cfg(test)]
                {
                    self.watches.counts.walk_names_examined += keys.len();
                }
                let mut children = Vec::new();
                for key in keys {
                    if Self::walk_child(graph, owner, &key, access) {
                        children.push(self.exact_property(graph, property, key));
                    }
                }
                watches::Walk { children, events }
            }
        };
        // Keys of this visit only, merged into key order: a store's keys of
        // the receiver's kind, and `__proto__` where the key may spell it.
        let mut extra = BTreeSet::new();
        if access == Access::Store
            && let Some(&kind) = graph.allocations.get(&receiver)
        {
            for key in super::facts::dynamic_keys(kind, access) {
                if key != "__proto__" {
                    extra.insert(Key::from(key));
                }
            }
        }
        if self.may_be_proto(graph, property)
            && (access == Access::Store || graph.has_public_name(owner, proto_key()))
        {
            extra.insert(proto_key().clone());
        }
        let merged;
        let visits = if extra.is_empty() {
            &walk.children
        } else {
            let mut keyed = Vec::with_capacity(walk.children.len() + extra.len());
            #[allow(clippy::disallowed_methods, reason = "a vector in key order")]
            let mut walked = walk.children.iter().copied().peekable();
            for key in extra {
                while let Some(child) =
                    walked.next_if(|&child| graph.properties[child].key.as_ref() < Some(&key))
                {
                    keyed.push(child);
                }
                if walked
                    .peek()
                    .is_some_and(|&child| graph.properties[child].key.as_ref() == Some(&key))
                {
                    continue;
                }
                keyed.push(self.exact_property(graph, property, key));
            }
            #[allow(clippy::disallowed_methods, reason = "a vector in key order")]
            keyed.extend(walked);
            merged = keyed;
            &merged
        };
        for &child in visits {
            self.tick(control)?;
            #[cfg(test)]
            {
                self.watches.counts.key_visits += 1;
            }
            let descriptor = graph.properties[child]
                .key
                .as_ref()
                .is_some_and(|key| graph.descriptor(owner, key).is_some());
            if access == Access::Store
                && !descriptor
                && !graph.allocations.get(&receiver).is_some_and(|_| {
                    graph.properties[child].own_store_member(graph, receiver) == Member::ArrayLength
                })
                && matches!(
                    graph.properties[child].member(graph, owner),
                    Member::Field { .. } | Member::Elements
                )
            {
                continue;
            }
            #[cfg(test)]
            {
                self.watches.counts.child_accesses += 1;
            }
            self.access(graph, child, receiver, owner, chain, control)?;
        }
        self.watches.put_walk(property, owner, walk, forgets);
        Ok(())
    }
    /// Whether a dynamic lookup's walk of `owner` needs an exact child under
    /// `key`: a descriptor, whose accessor or backing takes each receiver, or
    /// a member that is not plain data or elements on the owner's kind.
    fn walk_child(graph: &Graph, owner: Id, key: &Key, access: Access) -> bool {
        graph.descriptor(owner, key).is_some()
            || !matches!(
                super::graph::Property::resolve(
                    graph,
                    owner,
                    key,
                    access,
                    super::facts::lookup(key, access, false),
                ),
                Member::Field { .. } | Member::Elements
            )
    }
    /// Complete every kept walk with the names its owner gained after the
    /// walk chose its children (`Watches::Walk`), once propagation has
    /// settled: a name that needs a child, such as one a later read reserved
    /// that is a special write on the owner's kind (a RegExp's `flags`),
    /// gets it, and the child runs once for each receiver whose lookup
    /// visited the owner. The walk chose its children from every name the
    /// owner had, so this gives each walk the names the owner has at the
    /// end, which is what the walk saw when every public change ran it
    /// again. No lookup runs again: each child is new. True if a child ran.
    fn complete_walks(
        &mut self,
        graph: &mut Graph,
        control: &Control,
    ) -> Result<bool, AnalysisError> {
        let mut ran = false;
        for (property, owner) in self.watches.walk_pairs() {
            self.tick(control)?;
            let Some(walk) = self.watches.walk_mut(property, owner) else {
                continue;
            };
            // Only a special spelling or a descriptor's key can need a child,
            // and the owner records each it gains (`Graph::walk_name`): a
            // walk examines the ones gained since it last looked, once, and
            // never a plain data name or a name it already examined.
            let (gained, count) = graph.walk_names_since(owner, walk.events);
            if gained.is_empty() {
                continue;
            }
            walk.events = count;
            let gained = gained.to_vec();
            let access = graph.properties[property].access;
            let mut added = Vec::new();
            for key in gained {
                // Children are kept in key order: a kind's own key (a class's
                // `name`, which its own reads reserve) may already be one,
                // and is then not examined again.
                let Some(walk) = self.watches.walk_mut(property, owner) else {
                    break;
                };
                let Err(at) = walk.children.binary_search_by(|&other| {
                    graph.properties[other].key.as_ref().cmp(&Some(&key))
                }) else {
                    continue;
                };
                #[cfg(test)]
                {
                    self.watches.counts.walk_names_examined += 1;
                    self.watches.counts.finishing_names_examined += 1;
                }
                if key == *proto_key() || !Self::walk_child(graph, owner, &key, access) {
                    continue;
                }
                let child = self.exact_property(graph, property, key);
                if let Some(walk) = self.watches.walk_mut(property, owner) {
                    walk.children.insert(at, child);
                }
                added.push(child);
            }
            if added.is_empty() {
                continue;
            }
            for receiver in self.watches.receivers(owner, property) {
                for &child in &added {
                    #[cfg(test)]
                    {
                        self.watches.counts.key_visits += 1;
                        self.watches.counts.child_accesses += 1;
                    }
                    self.access(graph, child, receiver, owner, owner != receiver, control)?;
                    ran = true;
                }
            }
        }
        Ok(ran)
    }
    /// Whether the dynamic operation `property`'s key may be `__proto__`
    /// (design Part V, "Possible keys").
    fn may_be_proto(&self, graph: &Graph, property: usize) -> bool {
        graph
            .runtime_keys
            .get(&property)
            .and_then(|&(slot, _, _)| graph.key_values.get(&slot))
            .is_some_and(|values| self.possible.get(values).copied().unwrap_or(0) & KEY_PROTO != 0)
    }
    /// ClassDefinitionEvaluation connects constructor and prototype chains
    /// independently, using only runtime IsConstructor candidates.
    fn inherit(&mut self, graph: &mut Graph, class: Id, base: Id) {
        let prototype = graph.classes[&class].prototype;
        let class_links = graph.prototype_links(class);
        let prototype_links = graph.prototype_links(prototype);
        if graph.constructors.contains(&base) {
            // Keep the extends expression on witness paths from aliases and
            // class declaration roots, not just the selected origin's identity.
            graph.transfer(
                graph.classes[&class].base.expect("derived heritage"),
                class_links,
                None,
                Filter::Origin(base),
            );
            for inherited in graph.read_field(
                base,
                prototype_key(),
                prototype_links,
                StepAt::Node(class),
                Filter::Objects,
            ) {
                self.heritage_prototypes
                    .entry(&mut self.marks, inherited)
                    .push(class);
                for candidate in graph.values[inherited].clone() {
                    self.inherit_prototype(graph, class, candidate);
                }
            }
        } else if graph.is_unknown(base) {
            // An unknown base: lookups through the class reach what it holds.
            let slot = graph.classes[&class].base.expect("derived heritage");
            let reason = graph.reason(base).expect("unknown base");
            graph.transfer(slot, class_links, None, Filter::Reason(reason));
            graph.transfer(slot, prototype_links, None, Filter::Reason(reason));
        } else {
            // Row 31: the heritage value escapes into the class's deferral.
            let unknown = self.heritage_boundary(graph, class);
            let slot = graph.classes[&class].base.expect("derived heritage");
            graph.transfer(
                slot,
                unknown,
                Some(node_step(StepName::Escape, class)),
                Filter::Origin(base),
            );
            graph.edge(unknown, class_links, None);
            graph.edge(unknown, prototype_links, None);
        }
    }
    /// ClassDefinitionEvaluation reads superclass.prototype once per possible
    /// base value. Late stores remain candidates in the flow-insensitive graph.
    /// Null prototype chains are not in this slice; other primitives are invalid.
    fn inherit_prototype(&mut self, graph: &mut Graph, class: Id, candidate: Id) {
        let links = graph.prototype_links(graph.classes[&class].prototype);
        if !graph.accepts(Filter::Objects, candidate) {
            let unknown = self.heritage_boundary(graph, class);
            graph.edge(unknown, links, None);
        }
    }

    /// Row 31: heritage the model does not admit is a deferral at the class,
    /// which its prototype links receive, so only lookups through the class
    /// reach it.
    fn heritage_boundary(&mut self, graph: &mut Graph, class: Id) -> Id {
        *self.heritage_unknowns.entry(class).or_insert_with(|| graph.unknown(
            graph.location(class), "unsupported_semantic_form",
            "heritage requires an admitted constructor and object prototype; null heritage/prototype chains and invalid values are deferred",
        ))
    }
    fn dispatch(
        &mut self,
        graph: &mut Graph,
        call: usize,
        origin: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        // ECMA-262 OptionalExpression: a nullish optional callee short-circuits
        // before EvaluateCall, including when this call is a delete's base.
        if graph
            .optional_evaluations
            .contains(&graph.calls[call].value)
            && graph.nullish_origins.contains(&origin)
        {
            return Ok(());
        }
        let instance = graph.calls[call].instance;
        let super_call = graph.super_calls.contains_key(&call);
        if super_call
            && graph.calls[call]
                .receiver
                .is_none_or(|receiver| graph.values[receiver].is_empty())
        {
            // An unused constructor's replacement return must not initialize
            // another class. No entry exists before a construction arrives.
            return Ok(());
        }
        let construction = instance.is_some() || super_call;
        if construction && !graph.constructors.contains(&origin) {
            // IsConstructor: known nonconstructors throw without entering a
            // body or producing a value, even after an own prototype store.
            if graph.is_unknown(origin) {
                self.enter_unknown(graph, call, origin);
            }
            return Ok(());
        }
        if !construction && graph.classes.contains_key(&origin) {
            // MakeClassConstructor: [[Call]] throws before parameter/body entry.
            return Ok(());
        }
        let Some(&function) = self.functions.get(&origin) else {
            self.enter_unknown(graph, call, origin);
            return Ok(());
        };
        if !graph.dispatched.insert((call, function)) {
            return Ok(());
        }
        // Row 24: a construction of `origin` gives it as `newTarget` to every
        // external `super(…)` its constructor chain reaches.
        if instance.is_some() {
            self.new_calls.entry(origin).or_default().push(call);
            for unknown in self
                .external_supers
                .get(&origin)
                .cloned()
                .unwrap_or_default()
            {
                self.new_target_escape(graph, call, origin, unknown);
            }
        } else if let Some(&derived) = graph.super_calls.get(&call) {
            self.derived_of.entry(origin).or_default().insert(derived);
            for unknown in self
                .external_supers
                .get(&origin)
                .cloned()
                .unwrap_or_default()
            {
                self.external_super(graph, derived, unknown);
            }
        }
        if graph.functions[function].result.is_none()
            && !graph.functions[function].generator
            && let Some(handler) = if self.implicit_supers.contains(&call) {
                // A synthesized super call executes inside the derived
                // constructor, even if several new sites share the call.
                self.functions
                    .get(&graph.super_calls[&call])
                    .map(|&f| graph.functions[f].thrown)
            } else {
                graph.handlers.at(&graph.calls[call].location)?
            }
        {
            // As for normal returns, dispatch connects two existing slots.
            // Calls in the same protected region share this transfer. A
            // distinct step per call would build parallel edges between
            // the same slots and scan them again at each dispatch.
            graph.edge(graph.functions[function].thrown, handler, None);
        }
        self.called.insert(function);
        self.entered.insert(function);
        if let Some(instance) = instance {
            // OrdinaryConstruct: one allocation per expression, independent
            // of the number of possible constructors and runtime executions.
            graph.set_report(instance, Report::Origin);
            graph.allocations.insert(instance, Allocation::Object);
            let links = graph.prototype_links(instance);
            graph.read_field(
                origin,
                prototype_key(),
                links,
                StepAt::Call(call),
                Filter::Objects,
            );
            graph.include(instance, instance);

            if let Some(class) = graph.classes.get_mut(&origin) {
                let value = graph.calls[call].value;
                class.sites.insert(value);
                let results = class.results;
                graph.edge(value, results, None);
            }
        }
        let returns = if graph.functions[function].generator {
            // Row 16: a generator call's value is a generator object whose
            // iteration is deferred, one unknown at the call.
            let unknown = *self.generator_calls.entry(call).or_insert_with(|| {
                graph.unknown(
                    graph.calls[call].location.clone(),
                    "unsupported_semantic_form",
                    "a generator call returns a generator object whose iteration is deferred; its yields are unknown",
                )
            });
            // GeneratorResume (or AsyncGeneratorResume) can deliver a throw
            // when iteration advances. Row 16 represents this at the call.
            graph.edge(
                graph.functions[function].thrown,
                unknown,
                Some(node_step(StepName::Escape, unknown)),
            );
            unknown
        } else {
            graph.functions[function].call_value()
        };
        let at = StepAt::Call(call);
        // Row 21: construction stores the constructed callee in `new.target`
        // and `super(…)` forwards the incoming one; a call stores nothing.
        if let Some(new_target) = graph.functions[function].new_target {
            if instance.is_some() {
                let callee = graph.calls[call].callee;
                self.store_new_target(graph, function, callee, at);
            } else if let Some(incoming) = graph
                .super_calls
                .get(&call)
                .and_then(|derived| self.functions.get(derived))
                .and_then(|&derived| graph.functions[derived].new_target)
            {
                graph.edge(incoming, new_target, Some(step(StepName::NewTarget, at)));
            }
        }
        let derived = construction && graph.classes.get(&origin).is_some_and(|c| c.base.is_some());
        let target = if derived {
            Some(graph.classes[&origin].input)
        } else {
            graph.functions[function].receiver
        };
        if let Some(target) = target {
            self.receiver_targets.entry(call).or_default().push(target);
            if let Some(receiver) = graph.calls[call].receiver {
                // Definitions must exist before queued lookup sees the receiver.
                if construction && !derived {
                    for value in graph.values[receiver].clone() {
                        self.initialize(graph, target, value, control)?;
                    }
                }
                graph.receiver_edge(receiver, target, step(StepName::Receiver, at));
                if graph.values[receiver]
                    .iter()
                    .any(|origin| !graph.receiver_identity(origin))
                {
                    self.deferred_receiver(graph, call);
                }
            } else {
                self.deferred_receiver(graph, call);
            }
        }
        if construction {
            let receiver = if derived {
                graph.classes[&origin].receiver
            } else {
                graph.calls[call].receiver.unwrap()
            };
            // [[Construct]] preserves object identity even when property storage
            // on that object (for example a regexp) is not modeled.
            graph.transfer(
                receiver,
                graph.calls[call].value,
                Some(step(StepName::Receiver, at)),
                Filter::Objects,
            );
            if derived && graph.classes[&origin].implicit {
                let arguments = graph.calls[call].arguments.clone();
                let key = (
                    origin,
                    arguments.iter().map(|a| (a.value, a.spread)).collect(),
                );
                if self.forwarded.insert(key) {
                    let callee = graph.prototype_links(origin);
                    let entry = &graph.classes[&origin];
                    let (input, value) = (entry.input, entry.receiver);
                    let location = graph.located(at);
                    let invoked = graph.node(
                        site("constructed", None, None, location.clone()),
                        Report::Destination,
                    );
                    let next = graph.calls.len();
                    graph.calls.push(Call {
                        callee,
                        instance: None,
                        receiver: Some(input),
                        arguments,
                        value,
                        invoked,
                        location,
                    });
                    graph.super_calls.insert(next, origin);
                    self.implicit_supers.insert(next);
                    self.register_call(graph, next, control)?;
                }
            }
        }
        #[allow(clippy::disallowed_methods, reason = "a target vector")]
        let bound: Vec<_> = graph.calls[call]
            .positions()
            .flat_map(|(argument, position)| {
                graph.functions[function]
                    .targets(position)
                    .into_iter()
                    .map(move |target| (argument, position, target))
            })
            .collect();
        for (argument, position, target) in bound {
            let edge = step(StepName::Argument, at).with_index(position.index());
            graph.edge(argument, target, Some(edge));
        }
        // Row 20: the all-arguments target receives every argument.
        if let Some(all) = graph.functions[function].arguments {
            for (argument, position) in graph.calls[call].positions().collect::<Vec<_>>() {
                let edge = step(StepName::Argument, at).with_index(position.index());
                graph.edge(argument, all, Some(edge));
            }
        }
        graph.transfer(
            returns,
            graph.calls[call].value,
            None,
            if construction {
                Filter::Objects
            } else {
                Filter::All
            },
        );
        graph.transfer(
            graph.calls[call].callee,
            graph.calls[call].invoked,
            None,
            if construction {
                Filter::Constructors
            } else {
                Filter::Callables
            },
        );
        Ok(())
    }
    /// InitializeInstanceElements / DefineField on actual arriving receivers.
    /// Preinstallation at construction entry makes own definitions available
    /// before any read/store dispatch; the worklist also handles external and
    /// late receiver arrivals. Value edges remain live for late initializers.
    /// Every caller (an arrival, a construction's dispatch, solver start)
    /// comes through here, so a receiver with no initialization reads no
    /// table.
    fn initialize(
        &mut self,
        graph: &mut Graph,
        receiver: Id,
        origin: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        if !self.initializations.holds(&self.marks, receiver) {
            return Ok(());
        }
        for index in 0..self.initializations.count(receiver) {
            let index = self.initializations.at(receiver, index);
            self.tick(control)?;
            if !self.initialized.insert((index, origin)) {
                continue;
            }
            let initialization = &graph.initializations[index];
            let installed = Installed {
                value: initialization.value,
                backing: initialization.backing,
                definition: initialization.definition,
                key_operand: initialization.key_operand,
            };
            let at = StepAt::Initialization(index);
            self.initialize_value(graph, origin, installed, at, control)?;
        }
        Ok(())
    }
    /// DefineField and generated backing initialization share actual receiver
    /// admission; neither operation searches for or invokes an inherited setter.
    fn initialize_value(
        &mut self,
        graph: &mut Graph,
        origin: Id,
        installed: Installed,
        at: StepAt<'_>,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let Installed {
            value,
            backing,
            definition,
            key_operand,
        } = installed;
        // The record's key, which a step names without copying it.
        let (keyed, key_step) = match at {
            StepAt::Initialization(index) => (
                graph.initializations[index].key.is_some(),
                StepKey::Initialization(index),
            ),
            StepAt::Property(property) => (
                graph.properties[property].key.is_some(),
                StepKey::Property(property),
            ),
            _ => unreachable!("an initialization or a property operation"),
        };
        // Row 37: a computed field name's evaluated key is one of the
        // receiver's keys.
        if let Some(slot) = key_operand
            && graph.allocations.contains_key(&origin)
        {
            let values = graph.key_value_slot(slot);
            let keys = self.keys_slot(graph, origin);
            graph.edge(values, keys, None);
        }
        if graph.allocations.contains_key(&origin) {
            if let Some(identity) = backing {
                // A private key's definition and a new backing slot look the
                // key up; the step names the record's own.
                if graph.record_key(at).is_some_and(Key::is_private) {
                    let key = graph.record_key(at).cloned();
                    graph.define_auto_key(origin, key.as_ref(), identity, None);
                }
                let slot = match graph.backing_slot(origin, identity) {
                    Some(slot) => slot,
                    None => {
                        let key = graph.record_key(at).cloned();
                        graph.backing_key(origin, identity, key.as_ref())
                    }
                };
                graph.edge(
                    value,
                    slot,
                    Some(if keyed {
                        field_step(StepName::FieldStore, key_step, at)
                    } else {
                        step(StepName::UnknownKeyStore, at)
                    }),
                );
                self.initialized_backing.insert((origin, identity));
                if let Some(properties) = self.pending_backing.remove(&(origin, identity)) {
                    for property in properties {
                        self.tick(control)?;
                        self.auto_access(graph, property, origin, identity);
                    }
                }
            } else {
                // Definitions look the key up.
                let key = graph.record_key(at).cloned();
                graph.define_key(origin, key.as_ref(), value, definition, at);
            }
        } else {
            // Row 29: a store into an external or unmodeled value. The value
            // escapes at the initializer, one unknown per initializer and
            // receiver reason.
            let reason = graph
                .reason(origin)
                .unwrap_or(Reason::UnsupportedSemanticForm);
            let unknown = self.initializer_unknown(graph, at, reason);
            // Row 36: a definition on an unknown receiver may reach a
            // Proxy's defineProperty trap, which receives the key.
            if let Some(slot) = key_operand {
                let values = graph.key_value_slot(slot);
                graph.edge(values, unknown, Some(step(StepName::Escape, at)));
            }
            graph.edge(
                value,
                unknown,
                Some(if keyed {
                    field_step(StepName::FieldStore, key_step, at)
                } else {
                    step(StepName::UnknownKeyStore, at)
                }),
            );
        }
        Ok(())
    }
    /// Row 29's unknown of `reason` at an initializer, one per location and
    /// reason. The table is looked up with the record's own location.
    fn initializer_unknown(&mut self, graph: &mut Graph, at: StepAt<'_>, reason: Reason) -> Id {
        let index = reason as usize;
        if let Some(location) = graph.record_location(at)
            && let Some(Some(unknown)) = self
                .initializer_unknowns
                .get(location)
                .map(|ids| ids[index])
        {
            return unknown;
        }
        let location = graph.located(at);
        // The receiver slot that held the marker: an initialization's, or a
        // computed field's, which initializes as a property operation.
        let receiver = match at {
            StepAt::Initialization(index) => Some(graph.initializations[index].receiver),
            StepAt::Property(property) => Some(graph.properties[property].receiver),
            _ => None,
        };
        let unknown = graph.reason_unknown(
            location.clone(),
            reason,
            "field initialization on an unexamined receiver: the initial value escapes here",
            receiver,
        );
        self.initializer_unknowns.entry(location).or_default()[index] = Some(unknown);
        unknown
    }
    /// The `computed` origin of the read `property`, one per location. The
    /// table is looked up with the operation's own location.
    fn computed_read(&mut self, graph: &mut Graph, property: usize) -> Id {
        if let Some(&computed) = self.computed.get(&graph.properties[property].location) {
            return computed;
        }
        let location = graph.properties[property].location.clone();
        let computed = graph.node(
            site("computed", None, None, location.clone()),
            Report::Origin,
        );
        self.computed.insert(location, computed);
        computed
    }
    /// TypeScript's generated private-field redirectors use only storage
    /// installed by initialization. Accesses wait for actual receiver/backing
    /// arrivals; reserving a slot never establishes an initialized identity.
    fn auto_access(&mut self, graph: &mut Graph, property: usize, receiver: Id, identity: Id) {
        let operation = &graph.properties[property];
        let (keyed, value, access) = (operation.key.is_some(), operation.value, operation.access);
        let at = StepAt::Property(property);
        if self.initialized_backing.contains(&(receiver, identity)) {
            // Linked once per operation, backing receiver and declaration,
            // however many receivers reach a fixed backing receiver.
            if !self.watches.backing(property, receiver, identity) {
                return;
            }
            // Only creating the backing slot needs a key of its own.
            let backing = match graph.backing_slot(receiver, identity) {
                Some(backing) => backing,
                None => {
                    let key = graph.properties[property].key.clone();
                    graph.backing_key(receiver, identity, key.as_ref())
                }
            };
            let key = StepKey::Property(property);
            match access {
                Access::Load => graph.edge(
                    backing,
                    value,
                    Some(if keyed {
                        field_step(StepName::FieldLoad, key, at)
                    } else {
                        step(StepName::UnknownKeyLoad, at)
                    }),
                ),
                Access::Store => graph.edge(
                    value,
                    backing,
                    Some(if keyed {
                        field_step(StepName::FieldStore, key, at)
                    } else {
                        step(StepName::UnknownKeyStore, at)
                    }),
                ),
            }
        } else {
            self.pending_backing
                .entry((receiver, identity))
                .or_default()
                .insert(property);
        }
    }
    /// Classify missing descriptors/backing and special writes only after
    /// both in-project and export-entry propagation settle. A boundary can
    /// expose further calls/receivers, so propagate and classify again until
    /// every unresolved access is reported.
    /// Pending backing and private lookups stay live: initialization exposed
    /// by that propagation still completes them, without treating a reserved
    /// slot as a brand.
    fn finish_descriptors(
        &mut self,
        graph: &mut Graph,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        loop {
            #[cfg(test)]
            {
                self.finish_counts.descriptor_rounds += 1;
                self.finish_counts.descriptor_examined += self.pending_writes.len()
                    + graph.properties.len()
                    + self.pending_private.len()
                    + self
                        .pending_backing
                        .values()
                        .map(BTreeSet::len)
                        .sum::<usize>();
            }
            let mut added = self.complete_walks(graph, control)?;
            for (property, owner) in self.pending_writes.clone() {
                self.tick(control)?;
                let operation = &graph.properties[property];
                let key = operation.key.as_ref().expect("exact property");
                // Data existence is not storage admission: function metadata
                // writes retain their descriptor boundary even after DefineField.
                let admitted = graph.has_own_data(owner, key)
                    && graph.descriptor(owner, key).is_none()
                    && matches!(
                        operation.own_store_member(graph, owner),
                        Member::Field { .. } | Member::Elements | Member::PrototypeSetter
                    );
                if let Member::DeferredWrite(message) = operation.member(graph, owner)
                    && !admitted
                    && self.special_writes.insert((property, message))
                {
                    // A write the model does not admit is a deferral at the
                    // store: the stored value escapes into it.
                    let (location, value) = (operation.location.clone(), operation.value);
                    let unknown =
                        graph.unknown(location.clone(), "unsupported_semantic_form", message);
                    graph.edge(value, unknown, Some(step(StepName::Escape, &location)));
                    added = true;
                }
            }
            for property in 0..graph.properties.len() {
                self.tick(control)?;
                let operation = &graph.properties[property];
                if !operation.key.as_ref().is_some_and(Key::is_private)
                    || !graph.values[operation.receiver].is_empty()
                    || self.empty_private.contains(&property)
                {
                    continue;
                }
                let entered = self.entry_entered(graph, graph.private_entries.get(&property));
                if !entered {
                    continue;
                }
                self.empty_private.insert(property);
                self.private_failure(
                    graph,
                    property,
                    "private receiver is implicit undefined; runtime throwing is not modeled",
                );
                added = true;
            }
            for (property, receiver) in self.pending_private.clone() {
                let operation = &graph.properties[property];
                if graph.defined(receiver, operation.key.as_ref().expect("private key"))
                    || !self.missing_private.insert((property, receiver))
                {
                    continue;
                }
                self.tick(control)?;
                added |= self.private_failure(graph, property, "private receiver lacks the declaring class's initialized private member; runtime throwing is not modeled");
            }
            for ((receiver, identity), properties) in self.pending_backing.clone() {
                for property in properties {
                    self.tick(control)?;
                    if !self.missing_backing.insert((property, receiver, identity)) {
                        continue;
                    }
                    added |= self.private_failure(graph, property, "auto-accessor receiver has no initialized backing storage; brand/storage behavior is outside the bounded model");
                }
            }
            if !added {
                return Ok(());
            }
            self.propagate(graph, control)?;
        }
    }
    /// OrdinaryCallBindThis's staged free/global/boxed cases. Supplying a
    /// receiver is not itself a code-execution effect, and an arrow has no
    /// dynamic destination to supply. One located unknown per call reaches
    /// all its non-arrow entries, including targets discovered later.
    fn deferred_receiver(&mut self, graph: &mut Graph, call: usize) {
        let Some(targets) = self.receiver_targets.get(&call) else {
            return;
        };
        let at = StepAt::Call(call);
        let unknown = *self.receiver_unknowns.entry(call).or_insert_with(|| {
            graph.unknown(
                graph.located(at),
                "unsupported_semantic_form",
                "free-call this or receiver coercion is not modeled",
            )
        });
        for &target in targets {
            graph.edge(unknown, target, Some(step(StepName::Receiver, at)));
        }
    }
    /// ECMA-262 `[[Get]]`/`[[Set]]` on one receiver origin, by its kind
    /// (`Property::member`). A field read also reads the kind's built-in
    /// terminus when it has the key (an own field may not have been written
    /// yet when the read runs); an array's numeric keys load and store its
    /// elements; its `length` read computes a number, and a `length` write
    /// (ArraySetLength) requests shared numeric conversion on the admitted
    /// actual receiver, retaining elements monotonically. An unknown or external
    /// receiver carries its uncertainty, and any other receiver's lookup is not modeled yet: a
    /// read yields that uncertainty locally. A store to either may call a
    /// setter or define the key on a shared object, such as a built-in
    /// prototype that later reads reach, whatever value it stores or whether
    /// one has arrived: it is a located effect at the store, one per store
    /// and receiver reason, and the stored value escapes into the unknown
    /// receiver or that effect. A candidate other than the receiver that
    /// escaped or is unknown sends the receiver out at the operation (R8a);
    /// any such candidate hands the key to a possible trap (row 36).
    fn access(
        &mut self,
        graph: &mut Graph,
        property: usize,
        receiver: Id,
        origin: Id,
        chain: bool,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        // A direct Get or Set on null or undefined contributes no project
        // value (row 9), including when ?. short-circuits. For an inherited
        // candidate only this access's own ?. guards the actual receiver
        // (ECMA-262 OptionalExpression).
        if (origin == receiver
            || graph.properties[property].access == Access::Load
                && graph
                    .optional_evaluations
                    .contains(&graph.properties[property].value))
            && graph.nullish_origins.contains(&receiver)
        {
            return Ok(());
        }
        let state = self.property_states.get(property);
        if state == PropertyState::Pending {
            return Ok(());
        }
        // The iteration protocol runs on the arrays and JSON values an
        // iteration may yield the elements of; `iterate` handles every other
        // operand.
        let iteration = matches!(
            state,
            PropertyState::Protocol | PropertyState::IterationRead
        );
        if iteration
            && !matches!(
                graph.allocations.get(&receiver),
                Some(Allocation::Array | Allocation::Json)
            )
        {
            return Ok(());
        }
        // The key operand and external boundary belong to the operation
        // as written. Watches follow the exact child when one is known.
        let written = state.written(property);
        let property = state.child().unwrap_or(property);
        if !self.watches.first(property, receiver, origin) {
            return Ok(());
        }
        let external = graph.is_unknown(origin) || graph.escaped_externally(origin);
        let reason = graph.reason(origin).unwrap_or(Reason::ExternalCode);
        if let Some(&operation) = graph
            .member_operations
            .get(&property)
            .filter(|operation| !matches!(operation, super::facts::Operation::Access(_)))
        {
            let value = graph.properties[property].value;
            let at = StepAt::Property(property);
            // Row 37: a computed or dynamic key defined on an allocation is
            // one of its keys.
            if graph.allocations.contains_key(&origin)
                && let Some((_, slot)) = self.key_operand(graph, property)
            {
                let values = graph.key_value_slot(slot);
                let keys = self.keys_slot(graph, origin);
                graph.edge(values, keys, None);
            }
            // Row 36: a definition on a possibly unknown receiver may reach
            // a Proxy's defineProperty trap.
            // Adopted assumption 7: a full slot's marker stands for project
            // values, never a Proxy.
            if graph.is_unknown(origin)
                && graph.reason(origin) != Some(Reason::TooManyValues)
                && let Some(operand) = self.key_operand(graph, property)
            {
                self.key_escape(graph, property, operand);
            }
            match operation {
                super::facts::Operation::Define(definition) => {
                    let key = graph.properties[property].key.clone();
                    graph.define_key(origin, key.as_ref(), value, definition, at);
                    // An object literal's own member, or a class method or
                    // accessor, exists before any code reaches its owner.
                    if let Some(key) = key.as_ref()
                        && graph.allocations.contains_key(&origin)
                    {
                        graph.definite(origin, key);
                    }
                }
                super::facts::Operation::Initialize => {
                    let installed = Installed {
                        value,
                        backing: None,
                        definition: Definition::Data,
                        key_operand: None,
                    };
                    self.initialize_value(graph, origin, installed, at, control)?;
                }
                super::facts::Operation::Auto { identity, .. } => {
                    let installed = Installed {
                        value,
                        backing: Some(identity),
                        definition: Definition::Data,
                        key_operand: None,
                    };
                    self.initialize_value(graph, origin, installed, at, control)?;
                }
                super::facts::Operation::Project => {}
                // Row 31: a rejected accessor under a runtime key.
                super::facts::Operation::Deferred => {
                    let key = graph.properties[property].key.clone();
                    let unknown = graph.collision(
                        origin,
                        key.as_ref(),
                        graph.located(at),
                        super::facts::REJECTED_ACCESSOR,
                    );
                    graph.edge(value, unknown, Some(step(StepName::Escape, at)));
                }
                super::facts::Operation::Access(_) => unreachable!(),
            }
            return Ok(());
        }
        if graph.properties[property]
            .key
            .as_ref()
            .is_some_and(Key::is_private)
        {
            return self.private_access(graph, property, receiver, control);
        }
        let at = StepAt::Property(property);
        if external {
            // Row 36 (P17): a lookup that visits an unknown or escaped origin
            // may reach a Proxy trap, which receives the key. It names only
            // the operation (`OwnerRead::KeyEscape`).
            // Adopted assumption 7: a full slot's marker stands for project
            // values, never a Proxy.
            if graph.reason(origin) != Some(Reason::TooManyValues)
                && let Some(operand) = self.key_operand(graph, property)
                && self
                    .watches
                    .owner_part(property, origin, OwnerRead::KeyEscape)
            {
                self.key_escape(graph, property, operand);
            }
            // R8a (P5): through an escaped or unknown candidate other than
            // the receiver, external code may run with the receiver, and a
            // store's value, at one `external_code` unknown; a load yields
            // what the candidate gives, under the candidate's reason. A
            // HasProperty traversal hands a trap only its target and the key
            // (R7), never the original receiver.
            //
            // A chain candidate that is the receiver's own marker may be the
            // receiver's unknown or another of its reason: one marker stands
            // for both, so both branches apply, this one and the receiver's
            // own below (design section 6; ruling `43bb32f2`, point 1).
            let inherited = origin != receiver || chain && graph.reason(origin).is_some();
            if inherited && !graph.memberships.contains_key(&written) {
                // The load or store edge names only the operation and the
                // owner's reason (`OwnerRead::Inherited`); the receiver's
                // own transfer runs for each receiver.
                let owner_part = self
                    .watches
                    .owner_part(property, origin, OwnerRead::Inherited);
                let yielded = self.lookup_unknown(graph, written, reason);
                // Adopted assumption 7: a chain candidate that is a full
                // slot's marker stands for objects that slot turned away,
                // which escaped to its unknown. The receiver and a stored
                // value go there too, and the marker came through the
                // receiver's prototype link.
                let unknown = if reason == Reason::TooManyValues {
                    if graph.allocations.contains_key(&receiver) {
                        let links = graph.prototype_links(receiver);
                        graph.add_relay_operand(yielded, links);
                    }
                    yielded
                } else {
                    self.lookup_unknown(graph, written, Reason::ExternalCode)
                };
                let operation = &graph.properties[property];
                let (slot, value, access) = (operation.receiver, operation.value, operation.access);
                if !graph.is_unknown(receiver) {
                    graph.transfer(
                        slot,
                        unknown,
                        Some(step(StepName::Escape, at)),
                        Filter::Origin(receiver),
                    );
                }
                match access {
                    Access::Load if owner_part => {
                        let witness = if graph.properties[property].key.is_some() {
                            field_step(StepName::FieldLoad, StepKey::Property(property), at)
                        } else {
                            step(StepName::UnknownKeyLoad, at)
                        };
                        graph.edge(yielded, value, Some(witness));
                    }
                    Access::Store if owner_part => {
                        graph.edge(value, unknown, Some(step(StepName::Escape, at)));
                    }
                    Access::Load | Access::Store => {}
                }
            }
        }
        if graph.memberships.contains_key(&written) {
            // HasProperty reads no property: only its traversal, for the
            // key above, follows the prototype links.
            if graph.allocations.contains_key(&origin) {
                self.watches.watch(origin, property, receiver);
                if let Some(links) = graph.prototype_of(origin) {
                    self.prototypes
                        .entry(&mut self.marks, links)
                        .insert((property, receiver));
                    for candidate in &graph.values[links] {
                        self.lookups
                            .push_back((property, receiver, candidate, true));
                    }
                }
            }
            return Ok(());
        }
        if graph.properties[property].access == Access::Load
            && origin == receiver
            && graph.reason(origin) == Some(Reason::ExternalCode)
        {
            let unknown = graph.boundary_at(at, "property read of an external value may enter external code; its value and mutations are unknown");
            graph.exchange(unknown, graph.properties[property].value);
        }
        // Row 25: a JSON value's own reads and stores. A resolution's or the
        // iteration protocol's lookup reads its own field below.
        if graph.allocations.get(&origin) == Some(&Allocation::Json)
            && !iteration
            && !self.probe_reads.contains_key(&property)
        {
            self.json_access(graph, property, receiver, origin);
            return Ok(());
        }
        let operation = &graph.properties[property];
        if operation.access == Access::Load
            && let Some((own, external)) = super::facts::primitive_read(graph, origin, property)
        {
            // Both reads name only the operation and the candidate's kind
            // (`OwnerRead::Primitive`).
            let value = operation.value;
            if self
                .watches
                .owner_part(property, origin, OwnerRead::Primitive)
            {
                if own {
                    let computed = self.computed_read(graph, property);
                    graph.edge(computed, value, None);
                }
                if external {
                    self.builtin(graph, property, BUILTIN_MEMBER);
                }
            }
            return Ok(());
        }
        let protocol = state == PropertyState::Protocol;
        // The possible-key bit of a protocol lookup's name: the iteration
        // protocol's `Symbol.iterator`, or a resolution's `then` or
        // `constructor` (V4c).
        let protocol_key = if protocol {
            Some(KEY_ITERATOR)
        } else {
            self.probe_reads.get(&property).map(|&(_, bit)| bit)
        };
        // Unknown-key descriptors may match any read or write. They remain
        // separate from the unknown data slot and use the actual receiver.
        if graph.allocations.contains_key(&origin) {
            // The allocation's escape or relink runs the lookup again. Its
            // later definitions, data and descriptors do not (V4p-1):
            // arriving field values use edges, and a dynamic load reads the
            // field union.
            self.watches.watch(origin, property, receiver);
            if let Some(descriptor) = graph.unknown_descriptor(origin) {
                self.tick(control)?;
                for (identity, fixed) in descriptor.backing {
                    self.auto_access(graph, property, fixed.unwrap_or(receiver), identity);
                }
                let callee = match graph.properties[property].access {
                    Access::Load => descriptor.getter,
                    Access::Store => descriptor.setter,
                };
                if let Some(callee) = callee {
                    self.accessor_call(graph, property, receiver, callee, control)?;
                }
            }
        }
        // ECMA-262 OrdinaryGet may reach the prototype before an own
        // definition executes. Definitions here are flow-insensitive, so
        // reads retain both branches. OrdinarySet stops at an own
        // definition only when it is guaranteed present (P37): inherited
        // setters must not receive that store.
        let prototype = if graph.properties[property].access == Access::Store
            && graph.properties[property]
                .key
                .as_ref()
                .is_some_and(|key| graph.guaranteed(origin, key))
        {
            None
        } else {
            graph.prototype_of(origin)
        };
        if let Some(links) = prototype {
            self.prototypes
                .entry(&mut self.marks, links)
                .insert((property, receiver));
            for candidate in &graph.values[links] {
                self.lookups
                    .push_back((property, receiver, candidate, true));
            }
        }
        // Rows 14 and 15: the chain may end here at a built-in prototype (no
        // links, or links beside a prototype the receiver may still have) or
        // be empty (`null`); a store at either end creates on the receiver.
        let ends_builtin = prototype.is_none() || self.builtin_prototypes.contains(&origin);
        let ends_empty = prototype.is_some() && self.empty_chains.contains(&origin);
        if graph.properties[property].key.is_none() {
            return self.dynamic_access(graph, property, receiver, origin, chain, control);
        }
        // The standard array iterator's own elements are `iterate`'s; its
        // numeric read here follows the operand's prototype chain only.
        if state == PropertyState::IterationRead && origin == receiver {
            return Ok(());
        }
        let operation = &graph.properties[property];
        let (access, value) = (operation.access, operation.value);
        // A resolution's lookup counts every candidate but the built-in
        // terminus (V4c): `Promise.prototype` is the one built-in with `then`,
        // and its `constructor` is the standard one.
        let member = graph.allocations.contains_key(&origin).then(|| {
            if self.probe_reads.contains_key(&property) {
                Member::Field { terminus: false }
            } else {
                operation.member(graph, origin)
            }
        });
        // A protocol lookup counts an unknown-key store only on an escaped
        // origin, or one that a dynamic store whose possible keys include the
        // looked-up name reached (rows 2, 3 and 8).
        let unknown_keys = if let Some(bit) = protocol_key
            && graph.allocations.contains_key(&origin)
        {
            let keys = self.keys_slot(graph, origin);
            let counted = graph.escaped(origin)
                || self.possible.get(&keys).copied().unwrap_or(0) & bit != 0
                || (self.probe_reads.contains_key(&property)
                    && graph.any_key_literals.contains(&origin));
            // A key that may spell the name later counts the store then
            // (`Solver::keys_arrived`). A module namespace's probe reads
            // only its exports (below).
            if !counted
                && !graph.module_namespaces.contains(&origin)
                && self.key_waiting_set.insert((origin, property))
            {
                self.key_waiting
                    .entry(origin)
                    .or_default()
                    .push((property, bit));
            }
            counted
        } else {
            true
        };
        // Rows 2 and 3 (V4c): an `async_result` is standard only while its
        // lookup of the name reaches nothing before `Promise.prototype`.
        // Presence decides, not arriving values: implicit undefined has no
        // origin, and an own `constructor` holding it already fails
        // PromiseResolve's comparison.
        // `decide` checks it once every value has arrived; a prototype that
        // appears after the decision is seen here, when the new prototype
        // candidate is visited. A definition that appears after the lookup
        // ran is not (V4p-1; adopted assumption 5).
        if let Some(&(resolution, bit)) = self.probe_reads.get(&property)
            && self.decided.contains(&(resolution, receiver))
            && graph.allocations.get(&receiver) == Some(&Allocation::AsyncResult)
        {
            let key = graph.properties[property].key.clone().expect("probe key");
            if origin != receiver || self.nonstandard_promise(graph, origin, &key, bit) {
                self.defer_resolution(graph, resolution, receiver, Reason::UnsupportedSemanticForm);
            }
        }
        // A module namespace object rejects every write (ECMA-262 module
        // namespace exotic objects), so a resolution's lookup finds only an
        // export of the name, whatever external code holding it does (V4d).
        if self.probe_reads.contains_key(&property) && graph.module_namespaces.contains(&origin) {
            let key = graph.properties[property].key.clone().expect("probe key");
            if graph.defined(origin, &key) {
                let field = graph.field(origin, &key);
                graph.transfer(
                    field,
                    value,
                    Some(field_step(
                        StepName::FieldLoad,
                        StepKey::Property(property),
                        at,
                    )),
                    Filter::All,
                );
            }
            return Ok(());
        }
        if let Some(member) = member {
            // Lookups, reads and definitions under the key need their own.
            let key = graph.properties[property]
                .key
                .clone()
                .expect("exact property");
            let descriptor = graph.descriptor(origin, &key);
            let own_data = graph.has_own_data(origin, &key);
            // The owner part, which names only the operation and the owner,
            // runs once per pair until the owner state it reads changes or an
            // escape or relink forgets it (`Watches::owner_part`). Its
            // edges and records would be duplicates for a later receiver.
            // Whatever needs the receiver runs for each one: accessor calls,
            // backing, stores into the receiver and the `__proto__` getter.
            let field_data = access == Access::Load
                && matches!(member, Member::Field { .. })
                && descriptor.is_some()
                && (graph
                    .data_definitions
                    .contains(&(origin, Some(key.clone())))
                    || graph.collided(origin, &key));
            let owner_part = self.watches.owner_part(
                property,
                origin,
                OwnerRead::Exact {
                    member,
                    unknown_keys,
                    descriptor: descriptor.is_some(),
                    field_data,
                    own_data,
                },
            );
            // An ordinary store establishes only a possible own data branch.
            // Transfer it without discarding the other prototype candidates.
            if access == Access::Store && own_data && descriptor.is_none() {
                self.store_data(graph, property, receiver);
            }
            if owner_part
                && access == Access::Load
                && unknown_keys
                && !(graph.allocations[&origin] == Allocation::Array && member == Member::Computed)
                && (!matches!(member, Member::Field { .. }) || descriptor.is_some())
            {
                graph.read_unknown_key(origin, value, at, Filter::All);
            }
            match (member, access) {
                (Member::Field { terminus }, Access::Load) => {
                    if let Some(descriptor) = graph.descriptor(origin, &key) {
                        for (identity, fixed) in descriptor.backing {
                            self.auto_access(graph, property, fixed.unwrap_or(receiver), identity);
                        }
                        if let Some(getter) = descriptor.getter {
                            self.accessor_call(graph, property, receiver, getter, control)?;
                        }
                        // A colliding definition's unknown is in the data
                        // field beside the accessors (row 28).
                        if owner_part
                            && (graph
                                .data_definitions
                                .contains(&(origin, Some(key.clone())))
                                || graph.collided(origin, &key))
                        {
                            let key = StepKey::Property(property);
                            self.read_field(graph, origin, key, value, at, unknown_keys);
                        }
                        // A setter-only read is implicit undefined, no origin.
                    } else if owner_part {
                        #[cfg(test)]
                        if let Key::Text(name) = &key
                            && graph
                                .existing_storage(origin, Some(&key))
                                .is_none_or(|field| graph.values[field].is_empty())
                        {
                            self.watches
                                .counts
                                .early_field_reads
                                .insert((origin, name.to_string()));
                        }
                        let key = StepKey::Property(property);
                        self.read_field(graph, origin, key, value, at, unknown_keys);
                    }
                    if terminus && key.is_text("__proto__") {
                        // Rows 14 and 35: the standard getter reads the
                        // receiver's prototype.
                        self.proto_getter(graph, property, receiver);
                    } else if terminus && owner_part {
                        // A summarized method call's own array receiver
                        // gives its call no terminus (`Solver::summarize`).
                        // One read site has one built-in read, whichever
                        // other kinds reach it.
                        if receiver != origin
                            || !self.summarize(graph, property, receiver, control)?
                        {
                            self.builtin(graph, property, BUILTIN_MEMBER);
                        }
                    }
                }
                (Member::Field { .. }, Access::Store) => {
                    if let Some(descriptor) = graph.descriptor(origin, &key) {
                        for (identity, fixed) in descriptor.backing {
                            self.auto_access(graph, property, fixed.unwrap_or(receiver), identity);
                        }
                        if let Some(setter) = descriptor.setter {
                            self.accessor_call(graph, property, receiver, setter, control)?;
                        }
                        // A getter-only write cannot create a data property,
                        // but a colliding data candidate may be the one
                        // present (row 28): the store writes that field.
                        if graph.collided(origin, &key) {
                            self.store_collided(graph, property, receiver);
                        }
                    } else if (ends_builtin || ends_empty) && !own_data {
                        // OrdinarySetWithOwnDescriptor creates on the actual
                        // receiver, never the visited prototype. Instances
                        // defer to their candidate branches; accessors on each
                        // branch handle (or reject) its store independently.
                        self.store_data(graph, property, receiver);
                    }
                }
                (Member::Elements, Access::Load) => {
                    if owner_part {
                        let elements = graph.elements(origin);
                        graph.edge(elements, value, Some(step(StepName::ElementsLoad, at)));
                    }
                }
                (Member::Elements | Member::ArrayLength, Access::Store) => {
                    self.store_data(graph, property, receiver);
                }
                (Member::Computed, Access::Load) => {
                    if owner_part {
                        let computed = self.computed_read(graph, property);
                        graph.edge(computed, value, None);
                        // A language-created property that a later own
                        // definition replaces (a class's `name` or `length`):
                        // the read takes the field too, which that
                        // definition's value reaches without the read
                        // running again.
                        if graph.properties[property].replaceable(graph, origin) {
                            let key = StepKey::Property(property);
                            self.read_field(graph, origin, key, value, at, unknown_keys);
                        }
                    }
                }
                (Member::PrototypeSetter, Access::Store) => {
                    if ends_builtin {
                        self.proto_setter(graph, property, receiver);
                    }
                    // Without Object.prototype there is no setter: the
                    // store defines an own `__proto__` data property.
                    if ends_empty {
                        self.store_data(graph, property, receiver);
                    }
                }
                (Member::DeferredWrite(_), Access::Store) => {
                    if owner_part && !own_data {
                        self.pending_writes.insert((property, origin));
                    }
                }
                (Member::DefinedOrComputed | Member::DefinedOrDeferred(_), _)
                | (Member::Computed, Access::Store)
                | (Member::DeferredWrite(_) | Member::ArrayLength, Access::Load)
                | (Member::PrototypeSetter, Access::Load) => {
                    unreachable!("property classification disagrees with its access")
                }
            }
            // `runtimesyntax.go` `transformEnumMember`: a numeric key of an
            // enum object may hold a reverse mapping, a member's name.
            if owner_part
                && access == Access::Load
                && graph.allocations[&origin] == Allocation::Enum
                && !self.probe_reads.contains_key(&property)
                && matches!(&key, Key::Text(name) if crate::numbers::is_numeric_literal_name(name))
            {
                let computed = self.computed_read(graph, property);
                graph.edge(computed, value, None);
            }
        } else if origin == receiver {
            // An unknown receiver's own reason. A candidate other than the
            // receiver was handled above (R8a).
            let receiver_reason = graph.reason(origin);
            match (access, receiver_reason) {
                (Access::Load, Some(_)) => Self::unknown_read(
                    graph,
                    property,
                    origin,
                    field_step(StepName::FieldLoad, StepKey::Property(property), at),
                ),
                (Access::Load, None) => {
                    let unknown = *self.deferred.entry(property).or_insert_with(|| {
                        graph.unknown(
                            graph.located(at),
                            "unsupported_semantic_form",
                            "property read of a value without modeled own storage; its built-in lookup is not modeled yet",
                        )
                    });
                    graph.edge(unknown, value, None);
                }
                (Access::Store, _) => self.unknown_store(graph, property, origin),
            }
        } else if !graph.is_unknown(origin) {
            // A primitive or other unmodeled candidate on the chain: its
            // lookup is not modeled.
            match access {
                Access::Load => {
                    let unknown = *self.deferred.entry(property).or_insert_with(|| {
                        graph.unknown(
                            graph.located(at),
                            "unsupported_semantic_form",
                            "property read of a value without modeled own storage; its built-in lookup is not modeled yet",
                        )
                    });
                    graph.edge(unknown, value, None);
                }
                Access::Store => self.unknown_store(graph, property, origin),
            }
        }
        Ok(())
    }
    /// Row 25: a property read or store on a JSON value (`json_module`),
    /// which stands for every value of its file. A read under any key yields
    /// the value itself, its field under an exact key and its unknown-key
    /// field, and, under a key of a built-in prototype it may reach
    /// (`facts::json_terminus`) or any dynamic key, that built-in. A store
    /// reaches the unknown-key field, and under an exact key its field too,
    /// which a resolution's `then` lookup and the iteration protocol read.
    /// On another receiver whose chain reaches the value, a store creates the
    /// receiver's own data, as JSON values have no accessors.
    ///
    /// The value's prototype is the ordinary rows' (Part V property-write
    /// and lookup rows): a store under `__proto__`, or under a dynamic key
    /// that may spell it, also runs the standard setter, which links the
    /// stored object as its prototype (an own `"__proto__"` key of the file
    /// would take the store instead, so both are kept), on the actual
    /// receiver, whose chain the value may only be part of. The lookup is
    /// watched and visits the linked prototypes, as `access` does for any
    /// allocation, so their fields, getters and setters, and a later link,
    /// are seen; a `__proto__` read takes the standard getter.
    fn json_access(&mut self, graph: &mut Graph, property: usize, receiver: Id, origin: Id) {
        let (slot, key, value, access) = (
            graph.properties[property].receiver,
            graph.properties[property].key.clone(),
            graph.properties[property].value,
            graph.properties[property].access,
        );
        let at = StepAt::Property(property);
        self.watches.watch(origin, property, receiver);
        let proto = match key.as_ref() {
            Some(key) => key.is_text("__proto__"),
            None => self.may_be_proto(graph, property),
        };
        if let Some(links) = graph.prototype_of(origin) {
            self.prototypes
                .entry(&mut self.marks, links)
                .insert((property, receiver));
            for candidate in &graph.values[links] {
                self.lookups
                    .push_back((property, receiver, candidate, true));
            }
        }
        // The standard accessor runs on the actual receiver, also when the
        // value is only on its chain (`{ __proto__: data }`).
        if proto {
            match access {
                Access::Load => self.proto_getter(graph, property, receiver),
                Access::Store => self.proto_setter(graph, property, receiver),
            }
        }
        match access {
            Access::Load => {
                let witness = if key.is_some() {
                    field_step(StepName::FieldLoad, StepKey::Property(property), at)
                } else {
                    step(StepName::UnknownKeyLoad, at)
                };
                // The value itself: through the value's own read, selected
                // from its receiver slot; through any other receiver whose
                // chain reaches it, one edge from the value, which names only
                // the operation and the value (`OwnerRead::JsonInherited`).
                if receiver == origin {
                    graph.transfer(slot, value, Some(witness), Filter::Origin(origin));
                } else if self
                    .watches
                    .owner_part(property, origin, OwnerRead::JsonInherited)
                {
                    graph.edge(origin, value, Some(witness));
                }
                // Its field or unknown-key field and the built-in member are
                // the same for the value's own read and every other
                // receiver's (`OwnerRead::Json`).
                if self.watches.owner_part(property, origin, OwnerRead::Json) {
                    match key.as_ref() {
                        Some(key) => {
                            graph.read_field(origin, key, value, at, Filter::All);
                        }
                        None => {
                            graph.read_unknown_key(origin, value, at, Filter::All);
                        }
                    }
                    if key.as_ref().is_none_or(super::facts::json_terminus) {
                        self.builtin(graph, property, BUILTIN_MEMBER);
                    }
                }
            }
            Access::Store if receiver != origin => match key {
                Some(_) => self.store_data(graph, property, receiver),
                None if graph.allocations.contains_key(&receiver) => {
                    self.own_key(graph, property, receiver);
                    let stored = graph.unknown_key(receiver);
                    graph.edge(value, stored, Some(step(StepName::UnknownKeyStore, at)));
                }
                None => self.unknown_store(graph, property, receiver),
            },
            Access::Store => {
                if key.is_none() {
                    self.own_key(graph, property, origin);
                }
                let stored = graph.unknown_key(origin);
                graph.edge(value, stored, Some(step(StepName::UnknownKeyStore, at)));
                if let Some(key) = key.as_ref() {
                    let field = graph.store_field(origin, key);
                    graph.edge(
                        value,
                        field,
                        Some(field_step(StepName::FieldStore, key, at)),
                    );
                }
            }
        }
    }
    /// A data field read: the field, and unless the iteration protocol
    /// excludes it, the unknown-key field (`Graph::read_field`).
    fn read_field<'k>(
        &mut self,
        graph: &mut Graph,
        origin: Id,
        key: impl Into<StepKey<'k>>,
        value: Id,
        at: StepAt<'_>,
        unknown_keys: bool,
    ) {
        // The key's handle, made once: the operation's own key is its
        // record's (`Graph::key_id`).
        let key = graph.key_id(key.into());
        if unknown_keys {
            graph.read_field(origin, key, value, at, Filter::All);
        } else {
            let field = graph.field(origin, key);
            graph.transfer(
                field,
                value,
                Some(field_step(StepName::FieldLoad, key, at)),
                Filter::All,
            );
        }
    }
    /// The standard `Object.prototype.__proto__` getter (Annex B, rows 14
    /// and 35) on `receiver`: its prototype links, or for an allocation whose
    /// prototype is a built-in, an external value at the read.
    fn proto_getter(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        let operation = &graph.properties[property];
        let value = operation.value;
        let at = StepAt::Property(property);
        let links = graph.prototype_of(receiver);
        if let Some(links) = links {
            graph.transfer(
                links,
                value,
                Some(field_step(StepName::FieldLoad, proto_key(), at)),
                Filter::All,
            );
        }
        self.read_null_prototypes(graph, property, receiver);
        match links {
            Some(_) if !self.builtin_prototypes.contains(&receiver) => {}
            _ => {
                self.builtin(graph, property, BUILTIN_MEMBER);
            }
        }
    }
    /// The standard `Object.prototype.__proto__` setter (Annex B, row 14,
    /// P15) on `receiver`: its prototype links receive the stored object
    /// values; `null` adds the empty chain and other primitives change
    /// nothing, and no project-visible code runs. Lookups that visited the
    /// receiver before it had links run again. On an external or unmodeled
    /// receiver the store escapes its value there (row 13).
    fn proto_setter(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        if !graph.allocations.contains_key(&receiver) {
            self.unknown_store(graph, property, receiver);
            return;
        }
        let operation = &graph.properties[property];
        let value = operation.value;
        let at = StepAt::Property(property);
        let linked = graph.prototype_of(receiver).is_some();
        if !linked {
            // Its prototype was a built-in until this store ran, and the
            // analysis is flow-insensitive: the getter still yields that.
            self.builtin_prototypes.insert(receiver);
        }
        let links = graph.prototype_links(receiver);
        graph.transfer(
            value,
            links,
            Some(field_step(StepName::FieldStore, proto_key(), at)),
            Filter::Objects,
        );
        if !linked {
            self.relink(receiver);
        }
        self.watch_prototype(graph, value, receiver, false);
    }
    /// ECMA-262 PrivateGet/PrivateSet: only the actual receiver's installed
    /// private element participates. No prototype or arbitrary public storage
    /// is consulted. A lookup that finds no definition waits for a late
    /// initialization (`Solver::private_waiting`); the receiver's escape runs
    /// it again.
    fn private_access(
        &mut self,
        graph: &mut Graph,
        property: usize,
        receiver: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let (access, value) = (
            graph.properties[property].access,
            graph.properties[property].value,
        );
        let at = StepAt::Property(property);
        if graph.is_unknown(receiver) {
            // What external code holds in its private state arrived through
            // the receiver slot, under the receiver's reason.
            match access {
                Access::Load => Self::unknown_read(
                    graph,
                    property,
                    receiver,
                    field_step(StepName::FieldLoad, StepKey::Property(property), at),
                ),
                Access::Store => self.unknown_store(graph, property, receiver),
            }
            return Ok(());
        }
        // The receiver's escape runs the lookup again (V4p-1 keeps escape
        // replays). Definitions and descriptors look the key up.
        self.watches.watch(receiver, property, receiver);
        let key = &graph.properties[property].key.clone().expect("private key");
        if !graph.defined(receiver, key) {
            // The lookup waits for the receiver's definition of the name
            // (`Graph::next_private_definition`), which a construction
            // whose receiver is another object, such as a base constructor's
            // replacement, may make after the lookup ran.
            if self.pending_private.insert((property, receiver)) {
                self.private_waiting
                    .entry((receiver, key.clone()))
                    .or_default()
                    .push(property);
            }
            return Ok(());
        }
        if let Some(descriptor) = graph.descriptor(receiver, key) {
            for &(identity, fixed) in &descriptor.backing {
                self.auto_access(graph, property, fixed.unwrap_or(receiver), identity);
            }
            let callee = match access {
                Access::Load => descriptor.getter,
                Access::Store => descriptor.setter,
            };
            if let Some(callee) = callee {
                self.accessor_call(graph, property, receiver, callee, control)?;
            } else if descriptor.backing.is_empty() {
                // PrivateGet/PrivateSet throw for an absent accessor half;
                // declaration projection is a separate, side-effect-free read.
                let message = match access {
                    Access::Load => {
                        "private accessor has no getter; runtime throwing is not modeled"
                    }
                    Access::Store => {
                        "private accessor has no setter; runtime throwing is not modeled"
                    }
                };
                self.private_failure(graph, property, message);
            }
        } else if access == Access::Load {
            graph.read_field(receiver, key, value, at, Filter::All);
        } else if graph.private_methods.contains(key) {
            self.private_failure(
                graph,
                property,
                "private method is not writable; runtime throwing is not modeled",
            );
        } else {
            self.store_data(graph, property, receiver);
        }
        Ok(())
    }
    /// Row 28: a store onto a key whose definitions collided writes the
    /// receiver's data field, which is exchanged with the collision's
    /// unknown, beside whatever accessor candidate it also calls.
    fn store_collided(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        if !graph.allocations.contains_key(&receiver) {
            return;
        }
        let operation = &graph.properties[property];
        let (key, value) = (
            operation.key.clone().expect("exact property"),
            operation.value,
        );
        let at = StepAt::Property(property);
        self.own_key(graph, property, receiver);
        let field = graph.store_field(receiver, &key);
        graph.edge(
            value,
            field,
            Some(field_step(StepName::FieldStore, &key, at)),
        );
    }
    /// Rows 14 and 15: watch the values stored as `owner`'s prototype, by
    /// `{ __proto__: v }` (`literal`) or the standard setter.
    fn watch_prototype(&mut self, graph: &mut Graph, slot: Id, owner: Id, literal: bool) {
        if !self.prototype_watched.insert((slot, owner)) {
            return;
        }
        self.count_prototype_work();
        // The slot's kinds of value and its `null` values are found once per
        // slot; each owner then takes them in constant work.
        if !self.prototype_values.contains(slot) {
            let location = graph.location(slot);
            let nulls = graph.node(
                site("prototype_link", Some("null"), None, location),
                Report::Internal,
            );
            self.slot_nulls.insert(slot, nulls);
            // One edge selects every `null` literal the slot holds, now or
            // later, never one edge per origin.
            graph.transfer(
                slot,
                nulls,
                Some(field_step(
                    StepName::FieldStore,
                    proto_key(),
                    StepAt::Node(slot),
                )),
                Filter::Nulls,
            );
            self.prototype_values
                .insert(&mut self.marks, slot, Vec::new());
            for value in graph.values[slot].clone() {
                self.count_prototype_work();
                self.prototype_value(graph, slot, value);
            }
        }
        self.prototype_values
            .entry(&mut self.marks, slot)
            .push((owner, literal));
        let kinds = self.slot_kinds.get(&slot).copied().unwrap_or(0);
        self.prototype_kinds(owner, literal, kinds);
        // `null` is a primitive, which prototype links never hold: the
        // standard getter yields it from `owner`'s null-prototype slot.
        let owner_nulls = self.null_prototypes(graph, owner);
        let nulls = self.slot_nulls[&slot];
        graph.edge(nulls, owner_nulls, None);
    }
    /// The slot of the `null` values stored as `owner`'s prototype, created
    /// on first use; getter reads of `owner` made before it read it too.
    fn null_prototypes(&mut self, graph: &mut Graph, owner: Id) -> Id {
        if let Some(&slot) = self.null_slots.get(&owner) {
            return slot;
        }
        let slot = graph.null_prototype(owner);
        self.null_slots.insert(owner, slot);
        for property in self
            .prototype_reads
            .get(&owner)
            .cloned()
            .unwrap_or_default()
        {
            self.count_prototype_work();
            let operation = &graph.properties[property];
            let value = operation.value;
            let at = StepAt::Property(property);
            graph.edge(
                slot,
                value,
                Some(field_step(StepName::FieldLoad, proto_key(), at)),
            );
        }
        slot
    }
    /// The standard getter on `receiver` also yields the `null` its
    /// prototype may have been set to. Each read registers once.
    fn read_null_prototypes(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        if !self.prototype_read_set.insert((receiver, property)) {
            return;
        }
        self.count_prototype_work();
        self.prototype_reads
            .entry(receiver)
            .or_default()
            .push(property);
        if let Some(&slot) = self.null_slots.get(&receiver) {
            let operation = &graph.properties[property];
            let value = operation.value;
            let at = StepAt::Property(property);
            graph.edge(
                slot,
                value,
                Some(field_step(StepName::FieldLoad, proto_key(), at)),
            );
        }
    }
    /// A value arriving at a watched prototype value slot; its `null`
    /// literals reach the slot's null view over one `Filter::Nulls` edge,
    /// which feeds every owner's null slot. A kind the slot did not hold
    /// before (`null`, possibly through an unknown; another primitive)
    /// reaches its owners once.
    fn prototype_value(&mut self, graph: &mut Graph, slot: Id, value: Id) {
        let unknown = graph.is_unknown(value);
        let null_literal = graph.accepts(Filter::Nulls, value);
        let mut kinds = 0;
        if unknown || null_literal {
            kinds |= PROTOTYPE_NULL;
        }
        if unknown || !null_literal && !graph.accepts(Filter::Objects, value) {
            kinds |= PROTOTYPE_OTHER;
        }
        let known = self.slot_kinds.entry(slot).or_default();
        let new = kinds & !*known;
        if new == 0 {
            return;
        }
        *known |= new;
        for index in 0..self.prototype_values.count(slot) {
            let (owner, literal) = self.prototype_values.at(slot, index);
            self.count_prototype_work();
            self.prototype_kinds(owner, literal, new);
        }
    }
    /// `null` leaves `owner`'s chain empty; any other primitive changes
    /// nothing, so a literal keeps Object.prototype; an unknown may be either,
    /// or an object (a candidate through the links). Lookups that visited
    /// `owner` run again.
    fn prototype_kinds(&mut self, owner: Id, literal: bool, kinds: u8) {
        let mut changed = kinds & PROTOTYPE_NULL != 0 && self.empty_chains.insert(owner);
        changed |= literal && kinds & PROTOTYPE_OTHER != 0 && self.builtin_prototypes.insert(owner);
        if changed {
            self.relink(owner);
        }
    }
    /// Test-visible work of the prototype-value bookkeeping, which the
    /// worklist does not count.
    fn count_prototype_work(&mut self) {
        #[cfg(test)]
        {
            self.prototype_work += 1;
        }
    }
    /// Run again every lookup that visited `owner`: its chain changed.
    fn relink(&mut self, owner: Id) {
        for (property, receiver) in self.watches.relinked(owner) {
            self.lookups
                .push_back((property, receiver, owner, owner != receiver));
        }
    }
    /// Row 30: a private operation that throws is a deferral at the
    /// operation, once per operation and message. A load's value takes it;
    /// a stored value escapes into it.
    fn private_failure(
        &mut self,
        graph: &mut Graph,
        property: usize,
        message: &'static str,
    ) -> bool {
        if !self.special_writes.insert((property, message)) {
            return false;
        }
        let operation = &graph.properties[property];
        let (location, access, value) = (
            operation.location.clone(),
            operation.access,
            operation.value,
        );
        let unknown = graph.unknown(location, "unsupported_semantic_form", message);
        match access {
            Access::Load => graph.edge(unknown, value, None),
            Access::Store => graph.edge(value, unknown, None),
        }
        true
    }
    /// [[Set]] on an unknown or unmodeled receiver, for direct stores and for
    /// super stores whose lexical lookup is known but whose actual receiver
    /// is not (row 13, R13): the stored value escapes at the store, to one
    /// unknown per store and receiver reason, and the store relates to no
    /// other read. A store into a built-in object is excluded by
    /// `unmodified_builtins`; a project object that escaped and came back has
    /// its storage exchanged at its own escape sites.
    fn unknown_store(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        let operation = &graph.properties[property];
        let (value, keyed) = (operation.value, operation.key.is_some());
        let at = StepAt::Property(property);
        let receiver_reason = graph.reason(receiver);
        // Row 36: OrdinarySet defines the property on the actual receiver,
        // whichever origin the lookup started from (a super store starts at
        // the home object's prototype), and a Proxy receiver's
        // defineProperty trap receives the key.
        // A full slot's marker stands for project values, never a Proxy
        // (adopted assumption 7).
        if receiver_reason.is_some_and(|reason| reason != Reason::TooManyValues)
            && let Some(operand) = self.key_operand(graph, property)
        {
            self.key_escape(graph, property, operand);
        }
        let reason = receiver_reason.unwrap_or(Reason::UnsupportedSemanticForm);
        let unknown = *self.stores.entry((property, reason)).or_insert_with(|| {
            let message = "property write to an unknown value or one without modeled own storage: the stored value escapes here";
            match reason {
                Reason::ExternalCode => graph.boundary_at(at, message),
                _ => graph.reason_unknown(
                    graph.located(at),
                    reason,
                    message,
                    Some(graph.properties[property].receiver),
                ),
            }
        });
        let witness = Some(if keyed {
            field_step(StepName::FieldStore, StepKey::Property(property), at)
        } else {
            step(StepName::UnknownKeyStore, at)
        });
        graph.edge(value, unknown, witness);
    }
    /// The operation as written and its key operand slot, for a computed or
    /// dynamic key, an `in` test or an element access; `None` for a dot name.
    fn key_operand(&self, graph: &Graph, property: usize) -> Option<(usize, Id)> {
        let written = self.property_states.get(property).written(property);
        let slot = match self.property_states.get(written) {
            PropertyState::Operand(slot) => slot,
            PropertyState::Pending | PropertyState::Resolved { .. } | PropertyState::Wide => {
                graph.runtime_keys[&written].0
            }
            PropertyState::Ordinary
            | PropertyState::Protocol
            | PropertyState::IterationRead
            | PropertyState::Child { .. } => return None,
        };
        Some((written, slot))
    }
    /// Row 36: the operation's evaluated key, with its conversion hooks'
    /// returns, escapes at the operation as written, whose external
    /// boundary a Proxy trap reached there shares.
    fn key_escape(&mut self, graph: &mut Graph, property: usize, (written, slot): (usize, Id)) {
        let values = graph.key_value_slot(slot);
        let unknown = self.lookup_unknown(graph, written, Reason::ExternalCode);
        graph.edge(
            values,
            unknown,
            Some(step(StepName::Escape, StepAt::Property(property))),
        );
    }
    /// Row 37: a store that creates or writes a data property on the actual
    /// receiver (OrdinarySetWithOwnDescriptor), whichever origin its lookup
    /// started from, makes its evaluated key one of the receiver's keys.
    fn own_key(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        if let Some((_, slot)) = self.key_operand(graph, property) {
            let values = graph.key_value_slot(slot);
            let keys = self.keys_slot(graph, receiver);
            graph.edge(values, keys, None);
        }
    }
    /// Store into the actual receiver's own storage after a data branch of
    /// chain lookup, without repeating lookup on the receiver's prototype.
    fn store_data(&mut self, graph: &mut Graph, property: usize, receiver: Id) {
        if !graph.allocations.contains_key(&receiver) {
            self.unknown_store(graph, property, receiver);
            return;
        }
        let operation = &graph.properties[property];
        let (key, value) = (
            operation.key.clone().expect("exact property"),
            operation.value,
        );
        let at = StepAt::Property(property);
        // OrdinarySetWithOwnDescriptor refuses a data write when the actual
        // receiver already owns an accessor. Inherited setter calls were
        // handled by access; this branch never invokes the receiver's setter.
        if graph.descriptor(receiver, &key).is_some() {
            return;
        }
        match operation.own_store_member(graph, receiver) {
            Member::Elements => {
                self.own_key(graph, property, receiver);
                let elements = graph.elements(receiver);
                graph.edge(value, elements, Some(step(StepName::ElementsStore, at)));
            }
            Member::Field { .. } | Member::PrototypeSetter => {
                self.own_key(graph, property, receiver);
                // A data descriptor found on the chain shadows the built-in
                // __proto__ setter. OrdinarySet creates on the real receiver.
                let field = graph.store_field(receiver, &key);
                graph.edge(
                    value,
                    field,
                    Some(field_step(StepName::FieldStore, &key, at)),
                );
            }
            Member::ArrayLength => {
                // ArraySetLength performs ToUint32 then ToNumber. Both may
                // invoke the same hooks; the shared may-call abstraction does
                // not count repetitions or model early stopping/order. Neither
                // the RHS nor hook results become the computed length value.
                // It may remove elements, which a pattern default reads
                // (`Graph::defines_index`).
                graph.resized.insert(receiver);
                graph.convert(value, None, graph.located(at), None);
            }
            Member::DeferredWrite(_) => {
                self.pending_writes.insert((property, receiver));
            }
            Member::Computed | Member::DefinedOrComputed | Member::DefinedOrDeferred(_) => {
                unreachable!("a computed read is not a store")
            }
        }
    }
    /// OrdinaryGet/OrdinarySetWithOwnDescriptor calls the accessor with the
    /// original receiver, independently of descriptor owner. Distinct candidate
    /// callables each register once; later callable arrivals use shared dispatch.
    /// Setter results stay private; assignment keeps its RHS edge.
    fn accessor_call(
        &mut self,
        graph: &mut Graph,
        property: usize,
        receiver: Id,
        callee: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        if !self.implicit.insert((property, receiver, callee)) {
            return Ok(());
        }
        #[cfg(test)]
        if !self.watches.counts.arrived.contains(&callee) {
            let site = graph.site(callee);
            let owner = site.owner.expect("an accessor slot's owner");
            self.watches.counts.early_accessors.insert((
                site.kind,
                site.key.unwrap_or_default(),
                owner.kind,
                owner.location.start.line,
                graph.site(receiver).location.start.line,
            ));
        }
        let operation = &graph.properties[property];
        let (access, value, source) = (operation.access, operation.value, operation.receiver);
        let location = operation.location.clone();
        let receiver_slot = graph.node(
            site("expression", None, None, location.clone()),
            Report::Internal,
        );
        // Keep a path from the authored receiver while selecting only the
        // identity whose chain supplied this accessor. A direct origin edge
        // would lose sinks from bindings; the full slot would mix receivers.
        let filter = graph.origin_filter(receiver);
        graph.transfer(source, receiver_slot, None, filter);
        let result = graph.node(
            site("expression", None, None, location.clone()),
            Report::Internal,
        );
        let invoked = graph.node(
            site("invoked", None, None, location.clone()),
            Report::Destination,
        );
        let mut arguments = Vec::new();
        match access {
            Access::Load => graph.edge(result, value, Some(step(StepName::Getter, &location))),
            Access::Store => {
                let argument = graph.node(
                    site("expression", None, None, location.clone()),
                    Report::Internal,
                );
                graph.edge(value, argument, Some(step(StepName::Setter, &location)));
                arguments.push(Argument {
                    value: argument,
                    spread: false,
                });
            }
        }
        let call = graph.calls.len();
        graph.calls.push(Call {
            callee,
            instance: None,
            receiver: Some(receiver_slot),
            arguments,
            value: result,
            invoked,
            location,
        });
        self.register_call(graph, call, control)?;
        Ok(())
    }
    /// A defaulted array pattern skips the undefined input its default
    /// replaces. Map and Set constructors skip both null and undefined.
    /// Other inputs enter the shared iteration rule.
    fn iterates(graph: &Graph, iteration: usize, origin: Id) -> bool {
        let input = &graph.iterations[iteration];
        !(input.defaulted && graph.is_undefined(origin)
            || input.optional_iterable && graph.nullish_origins.contains(&origin))
    }
    /// ECMA-262 GetIterator and IteratorStepValue for one operand origin.
    /// Arrays and project Sets yield their elements. A project Map yields an
    /// entry pair, and a Map iterator yields keys, values or entry pairs.
    /// A JSON value yields itself and its unknown-key field. A spread edge
    /// at the iteration carries each yield, including later stores.
    /// An unmodeled iterable contributes a located unknown beside any
    /// modeled yields from other origins in the same operand.
    fn iterate(&mut self, graph: &mut Graph, iteration: usize, origin: Id) {
        if !Self::iterates(graph, iteration, origin) {
            return;
        }
        let yielded = graph.iterations[iteration].yielded;
        let at = StepAt::Iteration(iteration);
        // Row 25 and the iteration row: a JSON value yields itself and its
        // unknown-key field, which every store into it reaches (P39).
        if graph.allocations.get(&origin) == Some(&Allocation::Json) {
            let operand = graph.iterations[iteration].operand;
            graph.transfer(
                operand,
                yielded,
                Some(step(StepName::Spread, at)),
                Filter::Origin(origin),
            );
            let stored = graph.unknown_key(origin);
            graph.edge(stored, yielded, Some(step(StepName::Spread, at)));
            return;
        }
        let source = match graph.allocations.get(&origin) {
            Some(Allocation::Map) => {
                let pair = *self
                    .builtin_methods
                    .pairs
                    .entry(iteration)
                    .or_insert_with(|| graph.entry_pair(at));
                let elements = graph.elements(pair);
                graph.fill_entry(origin, elements, at);
                pair
            }
            Some(Allocation::Set | Allocation::MapIterator) => graph.collection_values(origin),
            Some(Allocation::Array) => graph.elements(origin),
            _ => {
                let reason = graph
                    .reason(origin)
                    .unwrap_or(Reason::UnsupportedSemanticForm)
                    .as_str()
                    .to_owned();
                // Row 8: outside the array, JSON, Map, Set and Map iterator
                // cases above, the operand escapes at the iteration and its
                // yields receive the unknown for this site and reason.
                if let Some(&unknown) = self.iterated.get(&(iteration, reason.clone())) {
                    unknown
                } else {
                    let operand = graph.iterations[iteration].operand;
                    let unknown = graph.reason_unknown(
                    graph.located(at),
                    Reason::of(&reason),
                    "iteration of a value other than an array literal or rest array is not modeled; its iterator may run code, so the values it yields are unknown",
                    Some(operand),
                );
                    self.iterated.insert((iteration, reason), unknown);
                    graph.edge(operand, unknown, Some(step(StepName::Escape, at)));
                    unknown
                }
            }
        };
        graph.edge(source, yielded, Some(step(StepName::Spread, at)));
    }
    /// ECMA-262 `CopyDataProperties` of the value `origin` that copy `copy`'s
    /// source may hold, into its target (rows 4 and 6, V4e): every own
    /// property, other than the excluded keys, becomes own data of the target
    /// under its key (`copy_key`), so an own `"__proto__"` key is a field
    /// (P42). An array's elements and any value's unknown-key field, whose
    /// keys are not exact, reach the target's unknown-key field, and the
    /// value's keys slot the target's (row 37), so a key a dynamic store may
    /// have spelled stays possible. Own properties the value gains later are
    /// copied at their public change. An unknown value's properties are what
    /// external code holds: its unknown reaches the target's unknown-key
    /// field and keys slot. A JSON value's properties, under any string key
    /// (row 38), are itself and its unknown-key field (row 25, P39), beside
    /// the fields stores give it. A string primitive copies its
    /// characters (`computed`); another primitive copies nothing.
    fn copy(
        &mut self,
        graph: &mut Graph,
        copy: usize,
        origin: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        if !self.copy_registered.insert((copy, origin)) {
            return Ok(());
        }
        self.tick(control)?;
        let (source, target, at, name) = {
            let copy = &graph.copies[copy];
            (copy.source, copy.target, copy.at, copy.step)
        };
        let at = StepAt::Node(at);
        let unknown_key = graph.unknown_key(target);
        if graph.is_unknown(origin) {
            let filter = Candidate::of(graph, origin).filter();
            graph.transfer(source, unknown_key, Some(step(name, at)), filter);
            let keys = self.keys_slot(graph, target);
            graph.transfer(source, keys, None, filter);
            return Ok(());
        }
        let Some(&allocation) = graph.allocations.get(&origin) else {
            let characters = graph.kind(origin) == "computed"
                || matches!(
                    graph.primitive_kinds.get(&origin),
                    Some(super::facts::Primitive::String(length)) if *length > 0
                );
            if characters {
                let computed = self.copy_computed(graph, copy);
                graph.edge(computed, unknown_key, Some(step(name, at)));
            }
            return Ok(());
        };
        if allocation == Allocation::Json {
            // A read of the value under any key yields the value itself, so
            // the copy may hold it under any key: a string key of any
            // spelling (row 38), `then` and `constructor` included, which
            // the resolution lookups count. The value's own fields (stores
            // into it), unknown-key field and keys follow below, as for any
            // allocation.
            graph.transfer(
                source,
                unknown_key,
                Some(step(name, at)),
                Filter::Origin(origin),
            );
            let keys = self.keys_slot(graph, target);
            graph.transfer(source, keys, None, Filter::Origin(origin));
        }
        if allocation == Allocation::Array {
            let elements = graph.elements(origin);
            graph.edge(elements, unknown_key, Some(step(name, at)));
        }
        if allocation == Allocation::Enum {
            // `transformEnumMember`'s reverse mappings, under numeric keys.
            let computed = self.copy_computed(graph, copy);
            graph.edge(computed, unknown_key, Some(step(name, at)));
        }
        let stored = graph.unknown_key(origin);
        graph.edge(stored, unknown_key, Some(step(name, at)));
        let (from, to) = (self.keys_slot(graph, origin), self.keys_slot(graph, target));
        graph.edge(from, to, None);
        self.copy_owners.entry(origin).or_default().push(copy);
        for key in graph.public_keys(origin) {
            self.copy_key(graph, copy, origin, key, control)?;
        }
        self.copy_unknown_descriptor(graph, copy, origin, control)
    }
    /// The `computed` origin a copy's string characters or enum reverse
    /// mappings are, one per copy.
    fn copy_computed(&mut self, graph: &mut Graph, copy: usize) -> Id {
        *self.copy_computed.entry(copy).or_insert_with(|| {
            let location = graph.location(graph.copies[copy].at);
            graph.node(site("computed", None, None, location), Report::Origin)
        })
    }
    /// One own property `key` of `origin` copied into copy `copy`'s target
    /// (`CopyDataProperties` step 4.c: `Get(from, key)` of an own key, then
    /// `CreateDataPropertyOrThrow(target, key, value)`). The read is own:
    /// its data, and a getter called with `origin` as receiver; it never
    /// visits the prototype chain, which holds no own property. A public
    /// change of the key calls it again, which copies an own property the
    /// origin gained later; no lookup runs again (V4p-1).
    fn copy_key(
        &mut self,
        graph: &mut Graph,
        copy: usize,
        origin: Id,
        key: Key,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        // A slot that a read reserved is no own property (V4p-1).
        if key.is_private()
            || graph.copies[copy].excluded.contains(&key)
            || !graph.own_property(origin, &key)
        {
            return Ok(());
        }
        #[cfg(test)]
        if self
            .watches
            .counts
            .copied
            .insert((copy, origin, key.clone()))
            && self.watches.counts.in_public_change
            && let Key::Text(name) = &key
        {
            let line = graph.site(origin).location.start.line;
            let at = graph.location(graph.copies[copy].at).start.line;
            self.watches
                .counts
                .late_copied
                .insert((at, name.to_string(), line));
        }
        self.tick(control)?;
        let (source, target, name) = {
            let copy = &graph.copies[copy];
            (copy.source, copy.target, copy.step)
        };
        let property = match self.copy_reads.get(&(copy, key.clone())) {
            Some(&property) => property,
            None => {
                let location = graph.location(graph.copies[copy].at);
                let value = graph.node(
                    site("expression", None, None, location.clone()),
                    Report::Internal,
                );
                let field = Member::Field { terminus: false };
                let property = graph.properties.len();
                graph.properties.push(super::graph::Property {
                    receiver: source,
                    key: Some(key.clone()),
                    value,
                    access: Access::Load,
                    location,
                    object: field,
                    array: field,
                    function: field,
                    class: field,
                });
                graph.define_key(
                    target,
                    Some(&key),
                    value,
                    Definition::Data,
                    StepAt::Property(property),
                );
                self.copy_reads.insert((copy, key.clone()), property);
                property
            }
        };
        let at = StepAt::Property(property);
        let value = graph.properties[property].value;
        let witness = field_step(name, StepKey::Property(property), at);
        match graph.descriptor(origin, &key) {
            Some(descriptor) => {
                for (identity, fixed) in descriptor.backing {
                    self.auto_access(graph, property, fixed.unwrap_or(origin), identity);
                }
                if let Some(getter) = descriptor.getter {
                    self.accessor_call(graph, property, origin, getter, control)?;
                }
                // A colliding data candidate beside the accessors (row 28).
                if graph.has_own_data(origin, &key) || graph.collided(origin, &key) {
                    let field = graph.field(origin, StepKey::Property(property));
                    graph.edge(field, value, Some(witness));
                }
            }
            None => {
                // The copy's read holds the key (`copy_reads`).
                let field = graph.field(origin, StepKey::Property(property));
                graph.edge(field, value, Some(witness));
            }
        }
        Ok(())
    }
    /// A getter under an unknown key on `origin` (an accessor with a dynamic
    /// name) may be any own property: copy `copy` calls it with `origin` as
    /// receiver, and its result reaches the target's unknown-key field.
    fn copy_unknown_descriptor(
        &mut self,
        graph: &mut Graph,
        copy: usize,
        origin: Id,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let Some(descriptor) = graph.unknown_descriptor(origin) else {
            return Ok(());
        };
        let property = match self.copy_unknown_reads.get(&copy) {
            Some(&property) => property,
            None => {
                let (source, target, name) = {
                    let copy = &graph.copies[copy];
                    (copy.source, copy.target, copy.step)
                };
                let location = graph.location(graph.copies[copy].at);
                let value = graph.node(
                    site("expression", None, None, location.clone()),
                    Report::Internal,
                );
                let field = Member::Field { terminus: false };
                let property = graph.properties.len();
                graph.properties.push(super::graph::Property {
                    receiver: source,
                    key: None,
                    value,
                    access: Access::Load,
                    location,
                    object: field,
                    array: field,
                    function: field,
                    class: field,
                });
                let unknown_key = graph.unknown_key(target);
                graph.edge(
                    value,
                    unknown_key,
                    Some(step(name, StepAt::Property(property))),
                );
                self.copy_unknown_reads.insert(copy, property);
                property
            }
        };
        for (identity, fixed) in descriptor.backing {
            self.auto_access(graph, property, fixed.unwrap_or(origin), identity);
        }
        if let Some(getter) = descriptor.getter {
            self.accessor_call(graph, property, origin, getter, control)?;
        }
        Ok(())
    }
    /// Pattern defaults (row 4, V4e; ECMA-262 `KeyedBindingInitialization`):
    /// a default reaches its element only where the element's read may give
    /// `undefined`. Each receiver origin is decided as it arrives, and an
    /// unknown arriving at the read applies it (`decide_default`); this pass
    /// decides the defaults not yet applied again, once every value has
    /// arrived, for what changes later (a store, a `delete`, an escape or a
    /// descriptor). Every condition only becomes true as facts grow, so the
    /// result is a fixpoint. True if one applied.
    fn finish_defaults(
        &mut self,
        graph: &mut Graph,
        control: &Control,
    ) -> Result<bool, AnalysisError> {
        let mut applied = false;
        for index in 0..graph.pattern_defaults.len() {
            if self.applied_defaults.contains(&index) {
                continue;
            }
            self.tick(control)?;
            applied |= self.decide_default(graph, index, None);
        }
        Ok(applied)
    }
    /// Apply the default `index` if its read may give `undefined`
    /// (`may_be_undefined`): for the arriving receiver `origin`, or, with
    /// None, for every receiver. True if it applied now.
    fn decide_default(&mut self, graph: &mut Graph, index: usize, origin: Option<Id>) -> bool {
        if self.applied_defaults.contains(&index) {
            return false;
        }
        let PatternDefault {
            read,
            default,
            value,
            element,
        } = graph.pattern_defaults[index];
        let undefined = match element {
            Some((iteration, position)) => {
                self.may_yield_undefined(graph, iteration, position, origin)
            }
            None => self.may_be_undefined(graph, read, origin),
        };
        if !undefined {
            return false;
        }
        self.applied_defaults.insert(index);
        graph.edge(
            default,
            value,
            Some(step(StepName::Select, StepAt::Node(value))),
        );
        true
    }
    /// Whether the pattern read whose value is `read` may give `undefined`
    /// (`[[Get]]` of a missing property, or of one holding `undefined`) on
    /// the receiver `origin`, or on any receiver with None. Implicit
    /// `undefined` has no origin, so only the absence of every way to it
    /// makes the answer false: the receiver is an allocation on which the
    /// key's own data definition is guaranteed present (no getter, no
    /// collision, no `delete`, never escaped: `Graph::guaranteed`), every
    /// value stored under the key is an object or a literal the program
    /// writes there directly, and no value is stored under an unknown key.
    /// A computed or dynamic key, an unknown or a primitive receiver, and an
    /// unknown read value may give `undefined`. An empty receiver throws and
    /// binds nothing.
    fn may_be_undefined(&self, graph: &Graph, read: Id, origin: Option<Id>) -> bool {
        let Some(&property) = self.default_reads.get(&read) else {
            return true;
        };
        let operation = &graph.properties[property];
        let Some(key) = operation.key.as_ref() else {
            return true;
        };
        if graph.runtime_keys.contains_key(&property)
            || graph.values[read]
                .iter()
                .any(|value| graph.is_unknown(value))
        {
            return true;
        }
        let defined = |value: Id| graph.never_undefined(value);
        let undefined = |origin: Id| {
            graph.is_unknown(origin)
                || !graph.allocations.contains_key(&origin)
                || !graph.guaranteed(origin, key)
                || graph.descriptor(origin, key).is_some()
                || graph.collided(origin, key)
                || graph
                    .existing_storage(origin, None)
                    .is_some_and(|slot| !graph.edges.incoming(slot).is_empty())
                || graph
                    .existing_storage(origin, Some(key))
                    .is_none_or(|slot| {
                        graph
                            .edges
                            .incoming(slot)
                            .iter(&graph.edges)
                            .any(|edge| !defined(graph.edges[edge].from()))
                    })
        };
        match origin {
            Some(origin) => undefined(origin),
            None => graph.values[operation.receiver].iter().any(undefined),
        }
    }
    /// Whether the array pattern element at `position` of the pattern whose
    /// iteration is `iteration` may take `undefined` (ECMA-262
    /// `IteratorBindingInitialization`: the iterator is done, or its value is
    /// `undefined`) when iterating `origin`, or any value of the operand with
    /// None. As `may_be_undefined` for an object pattern, only the absence
    /// of every way to it makes the answer false: the iteration runs only
    /// the standard array iterator (no deferral, `defer_iteration`), and the
    /// value is an array literal that always defines the position
    /// (`Graph::defines_index`), writing it from a value that is never
    /// `undefined` (`Graph::never_undefined`), every other value stored into
    /// its elements the literal's own (a later element or spread, which
    /// writes a later position: its edges come first, in the order of
    /// `ArrayLiteral::sources`) or never `undefined`, and nothing stored
    /// under an unknown key. An unknown a later element or spread yields
    /// cannot reach the position. Each edge inspected counts once in
    /// `default_work`, so a decision is linear in the literal's edges.
    fn may_yield_undefined(
        &mut self,
        graph: &Graph,
        iteration: usize,
        position: usize,
        origin: Option<Id>,
    ) -> bool {
        if self.iterations_deferred.contains(&iteration) {
            return true;
        }
        let mut work = 0;
        let mut undefined = |origin: Id| {
            if !Self::iterates(graph, iteration, origin) {
                return false;
            }
            let Some(literal) = graph.array_literals.get(&origin) else {
                return true;
            };
            if graph.is_unknown(origin)
                || graph.allocations.get(&origin) != Some(&Allocation::Array)
                || !graph.defines_index(origin, position)
                || !graph.never_undefined(literal.sources[position])
                || graph
                    .existing_storage(origin, None)
                    .is_some_and(|slot| !graph.edges.incoming(slot).is_empty())
            {
                return true;
            }
            let Some(slot) = graph.existing_elements(origin) else {
                return true;
            };
            let mut edges = graph.edges.incoming(slot).iter(&graph.edges).enumerate();
            edges.any(|(index, edge)| {
                work += 1;
                let from = graph.edges[edge].from();
                literal.sources.get(index) != Some(&from) && !graph.never_undefined(from)
            })
        };
        let result = match origin {
            Some(origin) => undefined(origin),
            None => graph.values[graph.iterations[iteration].operand]
                .iter()
                .any(&mut undefined),
        };
        self.default_work += work;
        result
    }
    /// Whether the `async_result` `owner`'s own lookup of `key` may stop
    /// before `Promise.prototype`: a definition, data or descriptor of the
    /// name (also one holding only implicit undefined), an unknown
    /// descriptor, a dynamic store whose possible keys include the name
    /// (`bit`), or a prototype that a `__proto__` store replaced with an
    /// object or `null` (the new chain has `Object.prototype`'s
    /// `constructor`, or none). A prototype link that appears later runs the
    /// lookup again; a definition or key that appears later does not (V4p-1;
    /// adopted assumptions 3 and 5).
    fn nonstandard_promise(&mut self, graph: &mut Graph, owner: Id, key: &Key, bit: u8) -> bool {
        // A `__proto__` store changes the prototype only to an object or to
        // `null`; another primitive leaves the links empty and changes nothing
        // (Part V property-write row).
        let replaced = graph
            .prototype_of(owner)
            .is_some_and(|links| !graph.values[links].is_empty())
            || self.empty_chains.contains(&owner);
        if replaced
            || graph.defined(owner, key)
            || graph.has_own_data(owner, key)
            || graph.descriptor(owner, key).is_some()
            || graph.collided(owner, key)
            || graph.unknown_descriptor(owner).is_some()
        {
            return true;
        }
        let keys = self.keys_slot(graph, owner);
        self.possible.get(&keys).copied().unwrap_or(0) & bit != 0
    }
    /// The Part V resolution row (V4c): `origin` arrives at the operand of
    /// `resolution`. An unknown makes the site a deferral. A primitive has no
    /// `then` (`unmodified_builtins`: only `Promise.prototype` has one) and
    /// resolves to itself. Any other object gets watched full reads, getters
    /// invoked, of the names its resolution consults: `then`, except for an
    /// `async_result` under PromiseResolve, and an `async_result`'s
    /// `constructor`. A candidate either finds is a deferral
    /// (`defer_resolution`); otherwise the pair is decided once the solver is
    /// otherwise idle (`decide`).
    fn resolve(
        &mut self,
        graph: &mut Graph,
        resolution: usize,
        origin: Id,
    ) -> Result<(), AnalysisError> {
        if !self.resolved.insert((resolution, origin)) {
            return Ok(());
        }
        if let Some(reason) = graph.reason(origin) {
            self.defer_resolution(graph, resolution, origin, reason);
            return Ok(());
        }
        let Some(&kind) = graph.allocations.get(&origin) else {
            self.contribute(graph, resolution, origin);
            return Ok(());
        };
        let promise = kind == Allocation::AsyncResult;
        // ECMA-262 Await and async return adoption can observe the original
        // promise's rejection even when external code may have changed its
        // constructor or then. Keep that possibility alongside the deferral.
        if promise && let Some(&(_, Some(thrown))) = graph.resolution_slots.get(&origin) {
            let target = match graph.resolutions[resolution].resolve {
                Resolve::Await => graph
                    .handlers
                    .at(&graph.resolutions[resolution].location)?
                    .map(|handler| (handler, StepName::Await)),
                Resolve::Return(adopter) => Some((adopter, StepName::Return)),
                Resolve::Import => None,
            };
            if let Some((handler, name)) = target {
                graph.edge(
                    thrown,
                    handler,
                    Some(step(name, StepAt::Resolution(resolution))),
                );
            }
        }
        let mut names = Vec::with_capacity(2);
        // PromiseResolve takes a standard promise's own resolution and never
        // reads its `then` (P19); thenable resolution always does.
        if !promise || graph.resolutions[resolution].resolve != Resolve::Await {
            names.push((Key::from("then"), KEY_THEN));
        }
        // An `async_result` is standard only if its `constructor` is the
        // built-in: PromiseResolve compares it, and the built-in `then` reads
        // it and its `Symbol.species` (P31).
        if promise {
            names.push((constructor_key().clone(), KEY_CONSTRUCTOR));
        }
        // The operand slot is each probe's receiver, so search follows the
        // operand into a getter's `this` and into R8a's escape. The probe is
        // not registered under the shared slot: it looks up `origin` only. An
        // escape or relink of `origin` runs it again; a key that may spell its
        // name later completes it (`Solver::keys_arrived`).
        let (operand, location) = (
            graph.resolutions[resolution].operand,
            graph.resolutions[resolution].location.clone(),
        );
        let field = Member::Field { terminus: false };
        for (key, bit) in names {
            let found = graph.node(
                site("expression", None, None, location.clone()),
                Report::Internal,
            );
            let property = graph.properties.len();
            graph.properties.push(super::graph::Property {
                receiver: operand,
                key: Some(key),
                value: found,
                access: Access::Load,
                location: location.clone(),
                object: field,
                array: field,
                function: field,
                class: field,
            });
            self.probe_reads.insert(property, (resolution, bit));
            if promise {
                self.owner_probes.entry(origin).or_default().push(property);
            }
            self.probes
                .insert(&mut self.marks, found, (resolution, origin));
            self.lookups.push_back((property, origin, origin, false));
        }
        self.undecided.push((resolution, origin));
        Ok(())
    }
    /// A probed pair whose lookups found nothing but the built-ins resolves:
    /// a standard `async_result` to its resolution slot, any other value to
    /// itself. A candidate that arrives later still makes the site a
    /// deferral, beside this contribution.
    /// An `async_result` with a definition of a consulted name, even one
    /// whose value is implicit undefined, or with a prototype link, is a
    /// deferral without arriving values (`nonstandard_promise`).
    fn decide(&mut self, graph: &mut Graph, resolution: usize, origin: Id) {
        self.decided.insert((resolution, origin));
        if self.deferred_pairs.contains(&(resolution, origin)) {
            return;
        }
        if graph.resolution_slots.contains_key(&origin) {
            let mut names = vec![(constructor_key().clone(), KEY_CONSTRUCTOR)];
            if graph.resolutions[resolution].resolve != Resolve::Await {
                names.push((Key::from("then"), KEY_THEN));
            }
            for (key, bit) in names {
                if self.nonstandard_promise(graph, origin, &key, bit) {
                    self.defer_resolution(
                        graph,
                        resolution,
                        origin,
                        Reason::UnsupportedSemanticForm,
                    );
                    return;
                }
            }
        }
        self.contribute(graph, resolution, origin);
    }
    fn contribute(&mut self, graph: &mut Graph, resolution: usize, origin: Id) {
        let (operand, value, resolve) = (
            graph.resolutions[resolution].operand,
            graph.resolutions[resolution].value,
            graph.resolutions[resolution].resolve,
        );
        let name = match resolve {
            Resolve::Await => StepName::Await,
            Resolve::Return(_) => StepName::Return,
            Resolve::Import => StepName::Import,
        };
        let at = StepAt::Resolution(resolution);
        if let Some(&(slot, _)) = graph.resolution_slots.get(&origin) {
            graph.edge(slot, value, Some(step(name, at)));
        } else {
            graph.transfer(operand, value, Some(step(name, at)), Filter::Origin(origin));
        }
    }
    /// `origin` makes `resolution` a deferral at its site: it escapes there,
    /// and the resolved value receives the site's unknown of `reason`.
    fn defer_resolution(
        &mut self,
        graph: &mut Graph,
        resolution: usize,
        origin: Id,
        reason: Reason,
    ) {
        let unknown = self.resolution_unknown(graph, resolution, reason);
        if self.deferred_pairs.insert((resolution, origin)) {
            // An unknown operand value is selected by its reason, never its
            // identity; its pairs share one edge.
            let filter = match graph.reason(origin) {
                Some(reason) => Filter::Reason(reason),
                None => Filter::Origin(origin),
            };
            let operand = graph.resolutions[resolution].operand;
            graph.transfer(
                operand,
                unknown,
                Some(step(StepName::Escape, StepAt::Resolution(resolution))),
                filter,
            );
        }
    }
    /// One deferral unknown per resolution site and reason, which the
    /// resolved value receives.
    fn resolution_unknown(&mut self, graph: &mut Graph, resolution: usize, reason: Reason) -> Id {
        if let Some(&unknown) = self.deferred_resolutions.get(&(resolution, reason)) {
            return unknown;
        }
        let message = match graph.resolutions[resolution].resolve {
            Resolve::Await => {
                "await may run code here: the awaited value may be a thenable, or a promise whose constructor may not be the built-in, which this analysis does not run; the value escapes here and its resolution is unknown"
            }
            Resolve::Return(_) => {
                "an async return may run code here: the returned value may be a thenable, or a promise whose then or constructor may not be the built-in, which this analysis does not run; the value escapes here and its resolution is unknown"
            }
            Resolve::Import => {
                "a dynamic import resolves the module's namespace through its then export, which may run code here that this analysis does not run; the namespace escapes here and the import's resolution is unknown"
            }
        };
        let location = graph.resolutions[resolution].location.clone();
        let operand = graph.resolutions[resolution].operand;
        let unknown = graph.reason_unknown(location, reason, message, Some(operand));
        self.deferred_resolutions
            .insert((resolution, reason), unknown);
        let value = graph.resolutions[resolution].value;
        graph.edge(unknown, value, None);
        unknown
    }
    /// ECMA-262 EvaluateCall: opaque synchronous code can supply the result,
    /// retain arguments/actual receiver, and mutate shared external state.
    /// An external construction (row 24) has the same bounded domain, and
    /// a `super(…)` to an external base also hands out the derived class as
    /// `newTarget`, so its prototype's methods are entered by external code.
    /// `call`'s callee may be `origin`, which is no examined function. A
    /// `too_many_values` marker stands for the functions a full slot turned
    /// away, which were entered where they were turned away
    /// (`Solver::reach`): the call relays to that slot's unknown
    /// (`enter_relay`). Anything else is a call of external code.
    fn enter_unknown(&mut self, graph: &mut Graph, call: usize, origin: Id) {
        if graph.reason(origin) == Some(Reason::TooManyValues)
            && !graph.super_calls.contains_key(&call)
        {
            self.enter_relay(graph, call);
        } else {
            self.enter_external(graph, call);
        }
    }
    /// Adopted assumption 7: a call whose callee holds a full slot's
    /// marker. Its value takes, and its arguments and receiver escape to,
    /// one relay at the call, which a search reports as the full slots
    /// whose marker reached the callee (`Graph::reason_unknown`).
    fn enter_relay(&mut self, graph: &mut Graph, call: usize) {
        if self.relay_calls.contains_key(&call) {
            return;
        }
        let at = StepAt::Call(call);
        let callee = graph.calls[call].callee;
        let unknown = graph.reason_unknown(
            graph.located(at),
            Reason::TooManyValues,
            "the callee may be a function too many values reach to track; the call's arguments and receiver escape here and its value is unknown",
            Some(callee),
        );
        self.relay_calls.insert(call, unknown);
        let value = graph.calls[call].value;
        graph.edge(unknown, value, Some(node_step(StepName::Escape, unknown)));
        for argument in graph.calls[call].arguments.clone() {
            graph.edge(
                argument.value,
                unknown,
                Some(node_step(StepName::Escape, unknown)),
            );
        }
        if let Some(receiver) = graph.calls[call].receiver {
            graph.edge(
                receiver,
                unknown,
                Some(node_step(StepName::Escape, unknown)),
            );
        }
    }
    fn enter_external(&mut self, graph: &mut Graph, call: usize) {
        if self.external.contains_key(&call) {
            return;
        }
        // Row 24: an implicit constructor's `super(…)` is the class
        // declaration's. One call per argument list forwards constructions,
        // and all share the declaration's one unknown (canonical by location).
        let at = match graph.super_calls.get(&call) {
            Some(&class) if self.implicit_supers.contains(&call) => StepAt::Node(class),
            _ => StepAt::Call(call),
        };
        let unknown = graph.boundary_at(at, "call may enter external or deferred runtime code; values, writes and callback effects are unknown");
        self.external.insert(call, unknown);
        // ECMA-262 Error(message, options) constructs with NewTarget.
        // A derived instance retains its project fields after super().
        if let Some(class) = graph.super_calls.get(&call)
            && graph.classes[class].error_base
            && let Some(receiver) = graph.calls[call].receiver
        {
            graph.receiver_edge(
                receiver,
                graph.calls[call].value,
                step(StepName::Receiver, StepAt::Call(call)),
            );
        }
        if let Some(&class) = graph.super_calls.get(&call) {
            self.external_super(graph, class, unknown);
        }
        // The call's value is an entry only: a slot holding it is no exit.
        let value = graph.calls[call].value;
        graph.edge(unknown, value, Some(node_step(StepName::Escape, unknown)));
        let arguments = graph.calls[call].arguments.clone();
        for argument in arguments {
            graph.edge(
                argument.value,
                unknown,
                Some(node_step(StepName::Escape, unknown)),
            );
        }
        if let Some(receiver) = graph.calls[call].receiver {
            graph.edge(
                receiver,
                unknown,
                Some(node_step(StepName::Escape, unknown)),
            );
        }
    }
    /// Row 24: `class`'s constructor chain reaches the external `super(…)`
    /// whose unknown is `unknown`, so `class`, and each class deriving from
    /// it, is `newTarget` there: it escapes, and so does every construction
    /// callee that may hold it, so that its selections' `--sinks` report it.
    fn external_super(&mut self, graph: &mut Graph, class: Id, unknown: Id) {
        if !self
            .external_supers
            .entry(class)
            .or_default()
            .insert(unknown)
        {
            return;
        }
        graph.edge(class, unknown, Some(node_step(StepName::Escape, unknown)));
        for call in self.new_calls.get(&class).cloned().unwrap_or_default() {
            self.new_target_escape(graph, call, class, unknown);
        }
        for derived in self.derived_of.get(&class).cloned().unwrap_or_default() {
            self.external_super(graph, derived, unknown);
        }
    }
    /// The callee of construction `call` sends `class` out at `unknown`.
    fn new_target_escape(&mut self, graph: &mut Graph, call: usize, class: Id, unknown: Id) {
        let callee = graph.calls[call].callee;
        graph.transfer(
            callee,
            unknown,
            Some(node_step(StepName::Escape, unknown)),
            Filter::Origin(class),
        );
    }
    /// Escape closes over callable entry and owned storage independently,
    /// through chained hubs (uncertainty design, section 6). An origin
    /// arriving at an exit unknown is linked to it directly; one arriving at
    /// an escaped origin's outbound hub is linked to that holder once.
    /// Graph links storage created later; new values replay through the
    /// worklist.
    fn cross(&mut self, graph: &mut Graph, edge: usize, origin: Id) {
        let (from, to) = (graph.edges[edge].from(), graph.edges[edge].to());
        if graph.thrown_exit == Some(to) {
            // The incoming edge witnesses escape even for a primitive or
            // unknown. Only storage and callable entry need further links.
            if self.thrown_escapes.insert(origin)
                && (graph.allocations.contains_key(&origin) || self.functions.contains_key(&origin))
            {
                let unknown = graph.unknown(
                    graph.location(origin),
                    "external_code",
                    "this value can leave examined code through a thrown slot",
                );
                self.reach(graph, to, unknown, origin);
            }
        } else {
            self.reach(graph, from, to, origin);
        }
    }
    /// `origin` reaches the terminal `to` from `from`: across an edge
    /// (`cross`), or turned away by the full slot `from` whose unknown `to`
    /// is (`Graph::admits`).
    fn reach(&mut self, graph: &mut Graph, from: Id, to: Id, origin: Id) {
        // Pseudo-origins carry uncertainty, never an examined callable or
        // allocation to enter/escape. They remain terminal in Graph::include.
        if graph.is_unknown(origin) {
            return;
        }
        // Row 21: external code may construct an escaped constructor, which
        // then is its own `new.target`.
        if let Some(&function) = self.functions.get(&origin) {
            self.store_new_target(graph, function, from, StepAt::Node(to));
        }
        if let Some(holder) = graph.outbound_owner(to) {
            self.escape_held(graph, holder, origin);
        } else if graph.is_unknown(to) {
            self.escape_direct(graph, to, origin);
        }
    }
    fn escape_direct(&mut self, graph: &mut Graph, unknown: Id, origin: Id) {
        if let Some(&function) = self.functions.get(&origin) {
            // A function entered at an external exit makes it a boundary.
            self.register(graph, unknown);
            self.link_direct(graph, origin, unknown);
            self.enter_hub(graph, function);
        }
        if graph.allocations.contains_key(&origin) {
            // R15: an object reaching any unknown escapes by the ordinary
            // rule, its storage exchanged with that unknown.
            self.link_direct(graph, origin, unknown);
            graph.escape_storage(origin);
        }
    }
    /// Link `origin` to the exit `unknown` directly. Whatever already reached
    /// the origin's outbound hub through holders reaches the exit too.
    fn link_direct(&mut self, graph: &mut Graph, origin: Id, unknown: Id) {
        graph.escape_direct(origin, unknown);
        let (_, outbound) = graph.hub(origin);
        if self.held.contains(&outbound) {
            self.register(graph, unknown);
        }
    }
    /// Register an external exit as a boundary, as entering a function there
    /// does: later boundaries at its location are this unknown.
    fn register(&mut self, graph: &mut Graph, unknown: Id) {
        if !graph.is_boundary(unknown) {
            graph.register_boundary(unknown);
        }
    }
    /// `origin` arrived in storage, a return or a capture of the escaped
    /// holder, so it reaches every exit of the holder's chain, and its
    /// storage is linked.
    fn escape_held(&mut self, graph: &mut Graph, holder: HubKey, origin: Id) {
        let function = self.functions.get(&origin).copied();
        let allocation = graph.allocations.contains_key(&origin);
        if function.is_none() && !allocation {
            return;
        }
        graph.escape_held(holder, origin);
        if let Some(function) = function {
            self.enter_hub(graph, function);
        }
        if allocation {
            graph.escape_storage(origin);
        }
        let (_, outbound) = graph.hub(origin);
        if function.is_some() || self.held.contains(&outbound) {
            let (_, holder_outbound) = graph.hub(holder);
            self.hold(graph, holder_outbound);
        }
    }
    /// Mark an outbound hub, and every hub it reaches, as reached by a
    /// function through holders, and register each exit it reaches as a
    /// boundary. Each hub is marked once.
    fn hold(&mut self, graph: &mut Graph, outbound: Id) {
        let mut pending = vec![outbound];
        while let Some(hub) = pending.pop() {
            if !self.held.insert(hub) {
                continue;
            }
            let mut edges = graph.edges.outgoing(hub);
            while let Some(edge) = edges.advance(&graph.edges) {
                let to = graph.edges[edge].to();
                if graph.outbound_owner(to).is_some() {
                    pending.push(to);
                } else if graph.is_unknown(to) {
                    self.register(graph, to);
                }
            }
        }
    }
    /// An escaped function is entered once, through its own hubs:
    /// its parameters, receiver and class results receive the inbound hub,
    /// and its return and class results feed the outbound hub. Its captured
    /// bindings are reached through its body's edges only (R9).
    fn enter_hub(&mut self, graph: &mut Graph, function: usize) {
        if !self.hub_entered.insert(function) {
            return;
        }
        self.entered.insert(function);
        let key = graph.functions[function].origin;
        let targets = graph.functions[function].external_targets();
        // An async function's caller receives its `async_result` (V4c).
        let returns = graph.functions[function].call_value();
        if let Some(class) = graph.classes.get(&key) {
            let results = class.results;
            graph.enter_hub(key, results);
            graph.leave_hub(key, results);
        }
        for (target, _) in targets {
            graph.enter_hub(key, target);
        }
        graph.leave_hub(key, returns);
        graph.escape_thrown(
            graph.functions[function].thrown,
            super::graph::ThrownExit::EscapedFunction,
        );
        // Row 21: external code may construct an escaped constructor.
        // The function itself arrives from each slot it escapes through
        // (`Solver::cross`).
        if let Some(new_target) = graph.functions[function].new_target
            && graph.constructors.contains(&key)
        {
            graph.enter_hub(key, new_target);
        }
    }
    /// Uncalled exports enter every runtime parameter and the non-arrow
    /// receiver through Function's single entry contract. Captured bindings
    /// are reached through the body's edges only (R9).
    fn external_entry(
        &mut self,
        graph: &mut Graph,
        unknown: Id,
        function: usize,
        argument_step: StepName,
        holders: &[Id],
    ) {
        self.entered.insert(function);
        graph.register_boundary(unknown);
        let targets = graph.functions[function].external_targets();
        let returns = graph.functions[function].call_value();
        if let Some(class) = graph.classes.get(&graph.functions[function].origin) {
            let results = class.results;
            graph.edge(unknown, results, None);
            graph.edge(results, unknown, None);
        }
        for (target, kind) in targets {
            let name = if kind == StepName::Argument {
                argument_step
            } else {
                kind
            };
            graph.edge(unknown, target, Some(node_step(name, unknown)));
        }
        graph.edge(returns, unknown, Some(node_step(StepName::Escape, unknown)));
        graph.escape_thrown(
            graph.functions[function].thrown,
            super::graph::ThrownExit::ExternalEntry(unknown),
        );
        // Row 21: an uncalled export may be constructed outside.
        let origin = graph.functions[function].origin;
        if let Some(new_target) = graph.functions[function].new_target
            && graph.constructors.contains(&origin)
        {
            for &holder in holders {
                self.store_new_target(graph, function, holder, StepAt::Node(unknown));
            }
            graph.edge(
                unknown,
                new_target,
                Some(node_step(StepName::NewTarget, unknown)),
            );
        }
    }
    /// Row 21: a construction of `function`'s origin, in the project or
    /// outside it, gives that origin as `new.target`: one edge per function.
    /// Row 21: a construction of `function`'s origin, in the project or
    /// outside it, whose callee or escape or export holder is `from`. The
    /// solver stores the origin once, from its own origin node; `from` gets a
    /// search-only edge so that `--sinks` from it reaches the slot. Work is
    /// one entry per (holder, function) pair, never a per-origin transfer on
    /// a shared slot.
    fn store_new_target(&mut self, graph: &mut Graph, function: usize, from: Id, at: StepAt<'_>) {
        let origin = graph.functions[function].origin;
        let Some(new_target) = graph.functions[function].new_target else {
            return;
        };
        if !graph.constructors.contains(&origin) {
            return;
        }
        if self.new_target_origins.insert(function) {
            graph.transfer(
                origin,
                new_target,
                Some(step(StepName::NewTarget, at)),
                Filter::Origin(origin),
            );
        }
        if self.new_targets.insert((from, function)) {
            let witness = graph.step_id(step(StepName::NewTarget, at));
            graph
                .report_edges
                .entry(from)
                .or_default()
                .push((origin, new_target, witness));
        }
    }
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, reason = "test assertions build no answer")]
mod tests {
    use super::super::graph::{Property, VALUE_LIMIT};
    use super::super::value_set::ValueSet;
    use super::*;
    use crate::references::Location;
    use crate::resources::Limits;
    use crate::source::SourcePosition;

    pub(super) fn at(line: usize) -> Location {
        let position = SourcePosition { line, column: 1 };
        Location {
            file: "app.ts".into(),
            start: position,
            end: position,
        }
    }

    /// One slot receives `n` origins, which arrive in descending order, the
    /// sorted vector's worst case. The steps its set takes per arrival stay
    /// bounded (`value_set`): a set that moved every held value for each new
    /// one would quadruple the count at each doubling. Since V7b the slot
    /// keeps the first `VALUE_LIMIT` arrivals, the highest ids, and its
    /// unknown's marker; the rest are turned away (`Graph::admits`).
    #[test]
    fn one_slot_receiving_many_values_takes_linear_steps() {
        let sizes = [2048, 4096, 8192];
        let counts: Vec<usize> = sizes
            .iter()
            .map(|&size| {
                let mut graph = Graph::default();
                let slot = graph.node(site("expression", None, None, at(1)), Report::Internal);
                let origins: Vec<Id> = (0..size)
                    .map(|index| {
                        graph.node(site("literal", None, None, at(index + 2)), Report::Origin)
                    })
                    .collect();
                let before = super::super::value_set::steps();
                for &origin in origins.iter().rev() {
                    graph.include(origin, origin);
                    graph.edge(origin, slot, None);
                }
                solve(
                    &mut graph,
                    &Control::new(Limits::default(), None),
                    &mut None,
                )
                .unwrap();
                let taken = super::super::value_set::steps() - before;
                let kept: Vec<_> = graph.values[slot]
                    .iter()
                    .filter(|&value| !graph.is_marker(value))
                    .collect();
                assert_eq!(kept, origins[size - VALUE_LIMIT..]);
                assert_eq!(graph.values[slot].len(), VALUE_LIMIT + 1);
                assert!(graph.full(slot).is_some());
                taken
            })
            .collect();
        assert_linear("one slot's value steps", &sizes, &counts);
    }

    #[test]
    fn a_store_has_one_unknown_per_receiver_reason_however_many_receivers_arrive() {
        // The search dedups unknowns by site and reason, so only the graph
        // shows how many unknowns the solver made. V4b (row 13): they are
        // located at the store.
        let mut graph = Graph::default();
        let receiver = graph.node(site("expression", None, None, at(1)), Report::Internal);
        for reason in [
            "external_code",
            "external_code",
            "unsupported_semantic_form",
        ] {
            let unknown = graph.unknown(at(1), reason, "receiver");
            graph.edge(unknown, receiver, None);
        }
        // Deferred receivers share the unknown deferred receiver's key.
        for kind in ["computed", "literal"] {
            let deferred = graph.node(site(kind, None, None, at(1)), Report::Origin);
            graph.edge(deferred, receiver, None);
        }
        let value = graph.node(site("expression", None, None, at(2)), Report::Internal);
        graph.properties.push(Property {
            receiver,
            key: Some("x".into()),
            value,
            access: Access::Store,
            location: at(2),
            object: Member::Field { terminus: false },
            array: Member::Field { terminus: false },
            function: Member::Field { terminus: false },
            class: Member::Field { terminus: false },
        });
        solve(
            &mut graph,
            &Control::new(Limits::default(), None),
            &mut None,
        )
        .unwrap();
        let mut stores: Vec<_> = (0..graph.nodes.len())
            .filter_map(|node| graph.node_unknown(node))
            .filter(|unknown| unknown.location.start.line == 2)
            .map(|unknown| unknown.reason.clone())
            .collect();
        stores.sort();
        assert_eq!(stores, ["external_code", "unsupported_semantic_form"]);
    }

    /// Solve one generated noLib file and return its counted watch work. No
    /// generated input calls external code, so boundary work stays out of
    /// these counts.
    fn counted(name: &str, size: usize, main: &str) -> watches::Counts {
        solved(name, size, main, true).0.watches.counts
    }

    /// Solve one generated noLib file; return the solver and a fingerprint
    /// of the solved graph. With `boundary_free`, solving makes no boundary.
    fn solved(name: &str, size: usize, main: &str, boundary_free: bool) -> (Solver, String) {
        // A module: a script's global bindings are shared with external
        // scripts (R4), which these inputs do not exercise.
        let main = format!("export {{}};\n{main}");
        generated(name, size, &main, |solver, graph| {
            assert!(
                !boundary_free || graph.boundaries.is_empty(),
                "{name}: solving made a boundary"
            );
            (solver, fingerprint(graph))
        })
    }

    /// Collect facts for one generated noLib project whose only file is
    /// `main`, solve them, and pass `inspect` the solver and the solved graph.
    fn generated<R: Send>(
        name: &str,
        size: usize,
        main: &str,
        inspect: impl FnOnce(Solver, &Graph) -> R + Send,
    ) -> R {
        generated_files(
            name,
            size,
            r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#,
            &[("main.ts", main)],
            inspect,
        )
    }
    /// The same for a project of `files` under `config`.
    /// The program whose producers `producer_bytes` runs again: an exact
    /// read and store under two receivers, `__proto__` stores and reads,
    /// class heritage, construction, a dynamic read, an auto-accessor, and a
    /// store, a read, a private read and a field initialization on external
    /// values, all under the key `KEY`.
    const PRODUCERS: &str = r#"
function clear(o: any) { o.__proto__ = null; return o.__proto__; }
clear({}); clear({});
const a = { x: 1 }; const b = { x: 2 }; let o = a; o = b;
const r = o.x;
o.x = 3;
class B {}
class D extends B {}
const d = new D();
declare const k: string;
const dynamic = o[k];
class A { accessor y = 1; }
const i = new A();
const w = i.y;
declare const e1: any;
declare const e2: any;
let ext = e1;
ext = e2;
ext.KEY = 1;
const got = ext.KEY;
class P { #KEY = 1; static read(p: any) { return p.#KEY; } }
P.read(e1);
class Q { KEY = 2; }
const q = new Q();
"#;

    /// Run each step producer once to make its steps exist, then again,
    /// measuring the bytes the second run allocates. A producer that copied a
    /// location or a key to describe a step would allocate the file's name
    /// or the key's text again.
    fn producer_bytes(file: &str, key: &str) -> Vec<(&'static str, usize)> {
        let program = PRODUCERS.replace("KEY", key);
        let config = format!(
            r#"{{"compilerOptions":{{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}},"files":["{file}"]}}"#
        );
        generated_files_mut(
            "producer-bytes",
            file.len(),
            &config,
            &[(file, &program)],
            |mut solver, graph| {
                // A producer's second run skips nothing its first run did.
                solver.watches.every_owner_part = true;
                let control = Control::new(Limits::default(), None);
                let operation = |graph: &Graph, key: &str, access: Access| {
                    (0..graph.properties.len())
                        .find(|&p| {
                            graph.properties[p].access == access
                                && graph.properties[p]
                                    .key
                                    .as_ref()
                                    .is_some_and(|k| k.is_text(key))
                        })
                        .unwrap_or_else(|| panic!("an operation on {key}"))
                };
                let dynamic = (0..graph.properties.len())
                    .find(|&p| graph.runtime_keys.contains_key(&p))
                    .expect("a dynamic read");
                let allocation = |graph: &Graph, property: usize| {
                    graph.values[graph.properties[property].receiver]
                        .iter()
                        .filter(|origin| graph.allocations.contains_key(origin))
                        .max()
                        .expect("an allocated receiver")
                };
                let read = operation(graph, "x", Access::Load);
                let store = operation(graph, "x", Access::Store);
                let set_proto = operation(graph, "__proto__", Access::Store);
                let get_proto = operation(graph, "__proto__", Access::Load);
                let auto = operation(graph, "y", Access::Load);
                let value = graph.properties[read].value;
                let reader = allocation(graph, read);
                let holder = allocation(graph, store);
                let cleared = allocation(graph, set_proto);
                let instance = allocation(graph, auto);
                let identity = graph
                    .allocations
                    .keys()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .find_map(|owner| {
                        graph
                            .descriptor(owner, &Key::from("y"))
                            .and_then(|d| d.backing.first().map(|&(identity, _)| identity))
                    })
                    .expect("the auto-accessor's backing");
                let derived = graph
                    .classes
                    .keys()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .find(|class| graph.classes[class].base.is_some())
                    .expect("a derived class");
                let base = graph.values[graph.classes[&derived].base.unwrap()]
                    .iter()
                    .next()
                    .expect("its base");
                let call = (0..graph.calls.len())
                    .find(|&call| graph.calls[call].instance.is_some())
                    .expect("a construction");
                let (callee, links) = (graph.calls[call].callee, graph.calls[call].value);
                // The operations on external values, by the key under test.
                let external = |graph: &Graph, access: Access| {
                    (0..graph.properties.len())
                        .find(|&p| {
                            graph.properties[p].access == access
                                && !graph.member_operations.contains_key(&p)
                                && graph.properties[p]
                                    .key
                                    .as_ref()
                                    .is_some_and(|k| k.is_text(key))
                        })
                        .expect("an operation on an external value")
                };
                // The marker an external receiver slot holds for its unknowns.
                let unknown_of = |graph: &Graph, property: usize| {
                    graph.values[graph.properties[property].receiver]
                        .iter()
                        .filter(|&origin| graph.node_unknown(origin).is_some())
                        .max()
                        .expect("an external receiver")
                };
                let (ext_store, ext_read) = (
                    external(graph, Access::Store),
                    external(graph, Access::Load),
                );
                let private_name = format!("#{key}");
                let private_read = (0..graph.properties.len())
                    .find(|&p| {
                        graph.properties[p].access == Access::Load
                            && matches!(&graph.properties[p].key,
                                Some(Key::Private { name, .. }) if *name == private_name)
                    })
                    .expect("a private read");
                let outside = unknown_of(graph, ext_store);
                let reader_outside = unknown_of(graph, ext_read);
                let private_outside = unknown_of(graph, private_read);
                let field = (0..graph.initializations.len())
                    .find(|&i| {
                        graph.initializations[i]
                            .key
                            .as_ref()
                            .is_some_and(|k| k.is_text(key))
                    })
                    .expect("a field initialization");
                type Run = Box<dyn Fn(&mut Solver, &mut Graph, &Control)>;
                let runs: Vec<(&'static str, Run)> = vec![
                    (
                        "Solver::read_field",
                        Box::new(move |s, g, _| {
                            s.read_field(
                                g,
                                reader,
                                &Key::from("x"),
                                value,
                                StepAt::Property(read),
                                true,
                            )
                        }),
                    ),
                    (
                        "Graph::read_field",
                        Box::new(move |_, g, _| {
                            g.read_field(
                                reader,
                                &Key::from("x"),
                                value,
                                StepAt::Property(read),
                                Filter::All,
                            );
                        }),
                    ),
                    (
                        "Graph::read_field at a call",
                        Box::new(move |_, g, _| {
                            g.read_field(
                                callee,
                                prototype_key(),
                                links,
                                StepAt::Call(call),
                                Filter::Objects,
                            );
                        }),
                    ),
                    (
                        "Graph::read_unknown_key",
                        Box::new(move |_, g, _| {
                            g.read_unknown_key(reader, value, StepAt::Property(read), Filter::All);
                        }),
                    ),
                    (
                        "store_data",
                        Box::new(move |s, g, _| s.store_data(g, store, holder)),
                    ),
                    (
                        "store_collided",
                        Box::new(move |s, g, _| s.store_collided(g, store, holder)),
                    ),
                    (
                        "proto_setter",
                        Box::new(move |s, g, _| s.proto_setter(g, set_proto, cleared)),
                    ),
                    (
                        "proto_getter",
                        Box::new(move |s, g, _| s.proto_getter(g, get_proto, cleared)),
                    ),
                    (
                        "read_null_prototypes",
                        Box::new(move |s, g, _| s.read_null_prototypes(g, get_proto, cleared)),
                    ),
                    (
                        "null_prototypes",
                        Box::new(move |s, g, _| {
                            s.null_slots.remove(&cleared);
                            s.null_prototypes(g, cleared);
                        }),
                    ),
                    (
                        "inherit",
                        Box::new(move |s, g, _| s.inherit(g, derived, base)),
                    ),
                    (
                        "dynamic_access",
                        Box::new(move |s, g, c| {
                            let receiver = allocation(g, dynamic);
                            s.dynamic_access(g, dynamic, receiver, receiver, false, c)
                                .unwrap()
                        }),
                    ),
                    (
                        "auto_access",
                        Box::new(move |s, g, _| s.auto_access(g, auto, instance, identity)),
                    ),
                    (
                        "unknown_store",
                        Box::new(move |s, g, _| s.unknown_store(g, ext_store, outside)),
                    ),
                    (
                        "access on an external receiver",
                        Box::new(move |s, g, c| {
                            s.watches.unsee(ext_read, reader_outside, reader_outside);
                            s.access(g, ext_read, reader_outside, reader_outside, false, c)
                                .unwrap()
                        }),
                    ),
                    (
                        "private_access on an external receiver",
                        Box::new(move |s, g, c| {
                            s.private_access(g, private_read, private_outside, c)
                                .unwrap()
                        }),
                    ),
                    (
                        "auto_access before its backing",
                        Box::new(move |s, g, _| s.auto_access(g, auto, outside, identity)),
                    ),
                    (
                        "initialize_value on an external receiver",
                        Box::new(move |s, g, c| {
                            let record = &g.initializations[field];
                            let installed = Installed {
                                value: record.value,
                                backing: record.backing,
                                definition: record.definition,
                                key_operand: record.key_operand,
                            };
                            let at = StepAt::Initialization(field);
                            s.initialize_value(g, outside, installed, at, c).unwrap()
                        }),
                    ),
                ];
                runs.into_iter()
                    .map(|(label, run)| {
                        run(&mut solver, graph, &control);
                        let ((), bytes) = crate::test_allocations::counted_bytes(|| {
                            run(&mut solver, graph, &control)
                        });
                        (label, bytes)
                    })
                    .collect()
            },
        )
    }

    #[test]
    fn producers_run_again_copy_no_location_or_key_to_describe_an_existing_step() {
        // The same program three times: with short names, under a file name
        // over 300 characters long (five directories), and with a key over
        // 300 characters long. The second run of each producer allocates the
        // same bytes in all three.
        let short = producer_bytes("m.ts", "member");
        let long_file = producer_bytes(
            &format!("{0}/{0}/{0}/{0}/{0}/m.ts", "n".repeat(60)),
            "member",
        );
        let long_key = producer_bytes("m.ts", &format!("m{}", "e".repeat(300)));
        assert_eq!(short.len(), 18);
        assert_eq!(short, long_file);
        assert_eq!(short, long_key);
    }

    fn generated_files<R: Send>(
        name: &str,
        size: usize,
        config: &str,
        files: &[(&str, &str)],
        inspect: impl FnOnce(Solver, &Graph) -> R + Send,
    ) -> R {
        generated_files_mut(name, size, config, files, |solver, graph| {
            inspect(solver, graph)
        })
    }
    /// `generated_files`, for an inspection that runs producers again.
    fn generated_files_mut<R: Send>(
        name: &str,
        size: usize,
        config: &str,
        files: &[(&str, &str)],
        inspect: impl FnOnce(Solver, &mut Graph) -> R + Send,
    ) -> R {
        generated_files_with(name, size, config, files, false, inspect)
    }
    /// The same; with `every_owner_part`, the solver runs every owner part
    /// it would skip (`Watches::every_owner_part`).
    fn generated_files_with<R: Send>(
        name: &str,
        size: usize,
        config: &str,
        files: &[(&str, &str)],
        every_owner_part: bool,
        inspect: impl FnOnce(Solver, &mut Graph) -> R + Send,
    ) -> R {
        generated_files_scheduled(name, size, config, files, every_owner_part, false, inspect)
    }
    /// `generated` with every arrival at an accessor slot delayed until no
    /// other arrival is pending (`Solver::delayed`), so that lookups through
    /// prototypes and inheritance links run before the accessors' arrivals.
    fn generated_delayed<R: Send>(
        name: &str,
        size: usize,
        main: &str,
        inspect: impl FnOnce(Solver, &mut Graph) -> R + Send,
    ) -> R {
        generated_files_scheduled(
            name,
            size,
            r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#,
            &[("main.ts", main)],
            false,
            true,
            inspect,
        )
    }
    /// The same, with either test schedule.
    fn generated_files_scheduled<R: Send>(
        name: &str,
        size: usize,
        config: &str,
        files: &[(&str, &str)],
        every_owner_part: bool,
        delay_accessors: bool,
        inspect: impl FnOnce(Solver, &mut Graph) -> R + Send,
    ) -> R {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        // The clock alone can repeat across threads, so a counter keeps two
        // concurrent tests of one name and size apart.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let directory = std::env::temp_dir().join(format!(
            "tsparse-solver-{name}-{size}-{}-{nonce}-{serial}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("tsconfig.json"), config).unwrap();
        for (file, text) in files {
            let path = directory.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let project = crate::project::Project::load(&directory.join("tsconfig.json")).unwrap();
        let result = crate::project::semantic::worker(&project, None, |parser, control| {
            let file = project
                .sources
                .ids()
                .find(|&file| project.bindings.reference_file_is_searched(file))
                .unwrap();
            let mut source = crate::project::semantic::Source::new(
                crate::project::semantic::CheckerInputs::from_project(&project, Some(&control)),
                parser,
            );
            let mut facts = super::super::facts::Facts::collect(
                &project,
                &mut source,
                &control,
                (file, crate::Span { start: 0, end: 0 }),
                false,
            )?;
            let mut solver = Solver::new(&mut facts.graph, &control)?;
            solver.watches.every_owner_part = every_owner_part;
            if delay_accessors {
                let graph = &facts.graph;
                solver.delayed = Some(
                    (0..graph.nodes.len())
                        .filter(|&node| {
                            matches!(graph.site(node).kind.as_str(), "getter" | "setter")
                        })
                        .collect(),
                );
            }
            run(&mut solver, &mut facts.graph, &control)?;
            assert_markers(&facts.graph);
            Ok(inspect(solver, &mut facts.graph))
        })
        .unwrap();
        std::fs::remove_dir_all(&directory).unwrap();
        result
    }

    /// Owner ruling 4: runtime syntax that reaches the walker with no row
    /// fails the request with `Internal`, naming its kind and location,
    /// never a generic deferral. No source the inventory knows reaches it, so
    /// the facts' test-only registry routes one kind of one project there.
    #[test]
    fn syntax_without_a_row_fails_the_request_with_internal() {
        use crate::analysis::AnalysisError;
        use crate::syntax_kind::SyntaxKind as K;
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "tsparse-solver-no-row-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(
            directory.join("tsconfig.json"),
            r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#,
        )
        .unwrap();
        std::fs::write(
            directory.join("main.ts"),
            "export {};\nconst payload = { p: 1 };\nconst wrapped = (payload);\n",
        )
        .unwrap();
        let project = crate::project::Project::load(&directory.join("tsconfig.json")).unwrap();
        let request = |name: &str| crate::value_flow::ValueFlowRequest {
            query: crate::types::TypeQuery::Name {
                name: name.into(),
                file: None,
            },
            direction: crate::value_flow::Direction::Sources,
            returns: false,
        };
        // Unforced, the program answers.
        assert!(project.value_flow(request("wrapped")).is_ok());
        super::super::facts::FORCED_NO_ROW
            .lock()
            .unwrap()
            .push((project.config.clone(), K::ParenthesizedExpression));
        let failure = project.value_flow(request("wrapped"));
        super::super::facts::FORCED_NO_ROW
            .lock()
            .unwrap()
            .retain(|(config, _)| *config != project.config);
        std::fs::remove_dir_all(&directory).unwrap();
        let Err(AnalysisError::Semantic(error)) = failure else {
            panic!("expected an Internal failure, got {failure:?}");
        };
        assert_eq!(
            error.kind,
            crate::analysis::SemanticErrorKind::Internal,
            "{error:?}"
        );
        assert_eq!(
            error.message,
            "runtime syntax ParenthesizedExpression at main.ts:3:17 has no value-flow row; every runtime form needs one"
        );
    }

    /// Counted solver work of one generated input that calls external code:
    /// edges made by escape linking, value inclusions, total edges, worklist steps and lookups
    /// scheduled again by watches.
    fn escape_work(name: &str, size: usize, main: &str) -> EscapeWork {
        escape_work_files(
            name,
            size,
            r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#,
            &[("main.ts", main)],
        )
    }
    /// The same for a project of `files` under `config`.
    fn escape_work_files(
        name: &str,
        size: usize,
        config: &str,
        files: &[(&str, &str)],
    ) -> EscapeWork {
        generated_files(name, size, config, files, |solver, graph| {
            assert!(!graph.boundaries.is_empty(), "{name}: no external code");
            EscapeWork {
                links: graph.escape_counts.links,
                inclusions: graph.values.iter().map(ValueSet::len).sum(),
                edges: graph.edges.len(),
                steps: solver.work,
                replayed: solver.watches.counts.replayed,
            }
        })
    }
    struct EscapeWork {
        links: usize,
        inclusions: usize,
        edges: usize,
        steps: usize,
        replayed: usize,
    }

    /// Assert linear growth of escape links, value inclusions, total edges,
    /// worklist steps and watch replays (design section 6).
    fn assert_linear_escape(name: &str, input: impl Fn(usize) -> String) {
        assert_linear_escape_work(name, input, true);
    }
    /// The same; with `steps` false, worklist steps are printed only.
    fn assert_linear_escape_work(name: &str, input: impl Fn(usize) -> String, steps: bool) {
        let counts: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| escape_work(name, size, &input(size)))
            .collect();
        assert_linear_counts(name, &counts, steps);
    }
    /// Linear growth of each count across `SIZES`, printed first.
    fn assert_linear_counts(name: &str, counts: &[EscapeWork], steps: bool) {
        for (size, count) in scaling_sizes().iter().zip(counts) {
            eprintln!(
                "{name} at {size}: escape links {}, value inclusions {}, total edges {}, \
                 worklist steps {}, watch replays {}",
                count.links, count.inclusions, count.edges, count.steps, count.replayed
            );
        }
        let measure = |label: &str, of: fn(&EscapeWork) -> usize, required: bool| {
            let values: Vec<_> = counts.iter().map(of).collect();
            if required || values[0] > 0 {
                assert_linear(&format!("{name} {label}"), &scaling_sizes(), &values);
            } else {
                assert!(values.iter().all(|&v| v == 0), "{name} {label}: {values:?}");
            }
        };
        measure("escape links", |count| count.links, false);
        measure("value inclusions", |count| count.inclusions, true);
        measure("total edges", |count| count.edges, true);
        if steps {
            measure("worklist steps", |count| count.steps, true);
        }
        measure("watch replays", |count| count.replayed, false);
    }

    /// Every node in creation order with its site, report and unknown; every
    /// edge in creation order; every value set; the boundaries in
    /// admission order. Equal fingerprints mean the same work in the same
    /// order created the same graph.
    fn fingerprint(graph: &Graph) -> String {
        use std::fmt::Write;
        let mut text = String::new();
        for node in 0..graph.nodes.len() {
            writeln!(
                text,
                "node {node} {:?} {:?} {:?}",
                graph.site(node),
                graph.nodes[node].report,
                graph.node_unknown(node)
            )
            .unwrap();
        }
        for edge in &graph.edges {
            writeln!(
                text,
                "edge {} {} {:?} {:?}",
                edge.from(),
                edge.to(),
                edge.step().map(|step| graph.public_step(step)),
                edge.filter()
            )
            .unwrap();
        }
        for (slot, values) in graph.values.iter().enumerate() {
            writeln!(text, "values {slot} {values:?}").unwrap();
        }
        writeln!(text, "boundaries {:?}", graph.boundaries).unwrap();
        text
    }

    /// Each doubling of the input may multiply counted work by at most 2.25:
    /// linear work doubles it, quadratic work quadruples it.
    fn assert_linear(name: &str, sizes: &[usize], counts: &[usize]) {
        eprintln!("{name}: sizes {sizes:?}, counts {counts:?}");
        assert!(
            counts[0] > 0,
            "{name}: the generated input does not exercise the work"
        );
        for step in 1..sizes.len() {
            assert_eq!(sizes[step], 2 * sizes[step - 1]);
            assert!(
                counts[step] * 4 <= counts[step - 1] * 9,
                "{name}: work grew faster than linearly: sizes {sizes:?}, counts {counts:?}"
            );
        }
    }

    /// The sizes of the generated scaling inputs, for the test's thread.
    const SIZES: [usize; 3] = [64, 128, 256];
    /// Sizes for a shape that funnels its inputs into one slot: at 256 that
    /// slot would hold more than `VALUE_LIMIT` values and fill (adopted
    /// assumption 7, V7b), which is not what the shape measures. Such a
    /// test calls `below_limit` first. The guard holds for the test's own
    /// thread; a closure the solver's worker runs reads sizes taken before
    /// it.
    const BELOW_LIMIT: [usize; 3] = [32, 64, 128];
    /// The same for a shape whose read takes both its receivers and its
    /// fields, about twice the size.
    const BELOW_HALF_LIMIT: [usize; 3] = [16, 32, 64];
    thread_local! {
        static CURRENT_SIZES: std::cell::Cell<[usize; 3]> = const { std::cell::Cell::new(SIZES) };
    }
    fn scaling_sizes() -> [usize; 3] {
        CURRENT_SIZES.with(std::cell::Cell::get)
    }
    /// `BELOW_LIMIT` for the test's thread until the guard drops.
    #[must_use]
    fn below_limit() -> BelowLimit {
        CURRENT_SIZES.with(|sizes| sizes.set(BELOW_LIMIT));
        BelowLimit
    }
    /// `BELOW_HALF_LIMIT` for the test's thread until the guard drops.
    #[must_use]
    fn below_half_limit() -> BelowLimit {
        CURRENT_SIZES.with(|sizes| sizes.set(BELOW_HALF_LIMIT));
        BelowLimit
    }
    struct BelowLimit;
    impl Drop for BelowLimit {
        fn drop(&mut self) {
            CURRENT_SIZES.with(|sizes| sizes.set(SIZES));
        }
    }

    /// Adopted assumption 7 (V7b): sizes above the value-set limit, so one
    /// slot fills in each generated input.
    const ABOVE: [usize; 3] = [512, 1024, 2048];
    /// What `size` distinct objects in one array literal cost, whose
    /// element is read through a chain of eight copies.
    struct LimitWork {
        /// Values held by the full slot and every slot its edges reach.
        held: usize,
        full: usize,
        /// Arrivals the worklist processed, and values offered, at the slots
        /// beyond the full one: what replaying a turned-away value onward
        /// would add to.
        beyond_arrivals: usize,
        beyond_offered: usize,
        /// Values offered to the full slot itself, each arriving once.
        offered_at_full: usize,
        steps: usize,
        edges: usize,
    }
    fn value_limit_work(size: usize) -> LimitWork {
        let mut main = String::from("const all = [\n");
        for index in 0..size {
            main.push_str(&format!("  {{ n: {index} }},\n"));
        }
        main.push_str("];\nconst c0 = all[0];\n");
        for copy in 1..8 {
            main.push_str(&format!("const c{copy} = c{};\n", copy - 1));
        }
        generated("value-limit", size, &main, |solver, graph| {
            let full: Vec<_> = (0..graph.nodes.len())
                .filter(|&slot| graph.full(slot).is_some())
                .collect();
            let mut reached: BTreeSet<Id> = full.iter().copied().collect();
            let mut pending = full.clone();
            while let Some(slot) = pending.pop() {
                for edge in graph.edges.outgoing(slot).iter(&graph.edges) {
                    let to = graph.edges[edge].to();
                    if reached.insert(to) {
                        pending.push(to);
                    }
                }
            }
            let beyond: Vec<_> = reached.iter().filter(|slot| !full.contains(slot)).collect();
            let count = |table: &FastMap<Id, usize>, slots: &[&Id]| -> usize {
                slots
                    .iter()
                    .map(|slot| table.get(slot).copied().unwrap_or(0))
                    .sum()
            };
            let full_slots: Vec<_> = full.iter().collect();
            LimitWork {
                held: reached.iter().map(|&slot| graph.values[slot].len()).sum(),
                full: full.len(),
                beyond_arrivals: count(&solver.arrivals, &beyond),
                beyond_offered: count(&graph.offered, &beyond),
                offered_at_full: count(&graph.offered, &full_slots),
                steps: solver.work,
                edges: graph.edges.len(),
            }
        })
    }
    /// Once a slot is full, the work beyond it does not grow with the
    /// values that arrive: what it and every slot its edges reach hold, the
    /// arrivals processed beyond it and the values offered there are the
    /// same at every size, so no value turned away is replayed onward. Each
    /// turned-away value still costs its own arrival at the slot and its
    /// escape, so the values offered to the full slot, worklist steps and
    /// edges grow linearly.
    #[test]
    fn a_full_slot_passes_on_no_more_values_as_more_arrive() {
        let counts: Vec<_> = ABOVE.iter().map(|&size| value_limit_work(size)).collect();
        for (size, count) in ABOVE.iter().zip(&counts) {
            eprintln!(
                "value limit at {size}: values held from the full slot on {}, full slots {}, \
                 arrivals beyond it {}, values offered beyond it {}, values offered to it {}, \
                 worklist steps {}, edges {}",
                count.held,
                count.full,
                count.beyond_arrivals,
                count.beyond_offered,
                count.offered_at_full,
                count.steps,
                count.edges
            );
        }
        let same = |label: &str, of: fn(&LimitWork) -> usize| {
            let values: Vec<_> = counts.iter().map(of).collect();
            assert!(
                values[0] > 0 && values.iter().all(|&value| value == values[0]),
                "{label} grew: {values:?}"
            );
        };
        same("values held from the full slot on", |c| c.held);
        same("arrivals beyond the full slot", |c| c.beyond_arrivals);
        same("values offered beyond the full slot", |c| c.beyond_offered);
        let full: Vec<_> = counts.iter().map(|count| count.full).collect();
        assert_eq!(full, [1; 3], "full slots");
        let linear = |label: &str, of: fn(&LimitWork) -> usize| {
            let values: Vec<_> = counts.iter().map(of).collect();
            assert_linear(label, &ABOVE, &values);
        };
        linear("values offered to the full slot", |c| c.offered_at_full);
        linear("value limit worklist steps", |c| c.steps);
        linear("value limit edges", |c| c.edges);
    }
    /// The second V7b review's shape: `size` callbacks, each stored into one
    /// registry field and each building a class instance, dispatched through
    /// the field and unwrapped. The field and the method receivers fill, and
    /// the callee read and the `unwrap` reads meet their markers, so the
    /// searches cross full slots and relays. Counted search work (each node
    /// taken and each edge examined, `search_counted`) of `--sources` of
    /// `u0` and `--sinks` of `p0` grows linearly, and both answers name a
    /// full slot. Candidate 2 of V7b expanded relays inside relays, which at
    /// 256 callbacks did not finish in 60 s.
    #[test]
    fn searches_through_full_slots_and_relays_take_linear_work() {
        let counts: Vec<_> = ABOVE
            .iter()
            .map(|&size| {
                let mut main = String::from(
                    "export {};\nclass Result { value: object; constructor(value: object) { this.value = value; } unwrap(): object { return this.value; } }\n\
const registry: { handler: (event: object) => Result } = { handler: (ev) => new Result(ev) };\n\
function dispatch(event: object): Result { const handler = registry.handler; const result = handler(event); return result; }\n",
                );
                for index in 0..size {
                    main.push_str(&format!(
                        "const p{index} = {{ p: {index} }};\nregistry.handler = (ev{index}: object) => {{ return new Result(ev{index}); }};\nconst r{index} = dispatch(p{index});\nconst u{index} = r{index}.unwrap();\n"
                    ));
                }
                generated("value-limit-search", size, &main, |_, graph| {
                    let search = |name: &str, direction| {
                        let root = (0..graph.nodes.len())
                            .find(|&node| {
                                let site = graph.site(node);
                                site.kind == "variable" && site.name.as_deref() == Some(name)
                            })
                            .unwrap_or_else(|| panic!("binding slot {name}"));
                        let mut work = 0;
                        let (_, unknowns) = super::super::search::search_counted(
                            graph,
                            root,
                            direction,
                            &Control::new(Limits::default(), None),
                            &mut work,
                        )
                        .unwrap();
                        assert!(
                            unknowns.iter().any(|unknown| unknown.reason == "too_many_values"),
                            "{name}: {unknowns:?}"
                        );
                        work
                    };
                    (
                        search("u0", crate::value_flow::Direction::Sources),
                        search("p0", crate::value_flow::Direction::Sinks),
                    )
                })
            })
            .collect();
        for (size, count) in ABOVE.iter().zip(&counts) {
            eprintln!(
                "searches at {size}: --sources of u0 {}, --sinks of p0 {}",
                count.0, count.1
            );
        }
        let sources: Vec<_> = counts.iter().map(|count| count.0).collect();
        assert_linear("value limit --sources search work", &ABOVE, &sources);
        let sinks: Vec<_> = counts.iter().map(|count| count.1).collect();
        assert_linear("value limit --sinks search work", &ABOVE, &sinks);
    }
    /// The fourth V7b review's shape (owner ruling 1, point 1): `depth`
    /// stages, each a direct assignment and a path through a full identity
    /// helper that turned away a different one of the root's 256 values,
    /// rejoining at a binding. There are 257 objects: the root keeps the
    /// first 256, each helper every object but its stage's, and every join
    /// the root's 256, turning the last away. So the two paths into a join
    /// carry different sets of the root's values still alive. A
    /// search keyed by the exact set visits each join once per set, 2^depth
    /// times; one that keeps the union of what arrived visits it once per
    /// growth. Counted search work of `--sinks` of the root and `--sources`
    /// of the last join grows no faster than linearly in depth.
    #[test]
    fn searches_through_branching_full_slots_take_linear_work_in_depth() {
        const DEPTHS: [usize; 3] = [4, 8, 16];
        let counts: Vec<_> = DEPTHS
            .iter()
            .map(|&depth| {
                let mut main = String::from("export {};\n");
                for value in 0..257 {
                    main.push_str(&format!("const v{value} = {{ v: {value} }};\n"));
                }
                for stage in 0..depth {
                    // Ten copies inside the helper: what it returns reaches the
                    // join after the direct assignment's values, so the join
                    // keeps the root's values (the worklist is first in, first
                    // out).
                    main.push_str(&format!(
                        "function f{stage}(x: object): object {{ const c0 = x; const c1 = c0; const c2 = c1; const c3 = c2; const c4 = c3; const c5 = c4; const c6 = c5; const c7 = c6; const c8 = c7; const c9 = c8; return c9; }}\n"
                    ));
                    for value in (0..257).filter(|&value| value != stage) {
                        main.push_str(&format!("f{stage}(v{value});\n"));
                    }
                }
                main.push_str("let b0: object = v0;\n");
                for value in 1..257 {
                    main.push_str(&format!("b0 = v{value};\n"));
                }
                for stage in 0..depth {
                    main.push_str(&format!(
                        "let b{next}: object = b{stage};\nb{next} = f{stage}(b{stage});\n",
                        next = stage + 1
                    ));
                }
                main.push_str(&format!("const last = b{depth};\n"));
                generated("value-limit-branching", depth, &main, |_, graph| {
                    let search = |name: &str, direction| {
                        let root = (0..graph.nodes.len())
                            .find(|&node| {
                                let site = graph.site(node);
                                site.kind == "variable" && site.name.as_deref() == Some(name)
                            })
                            .unwrap_or_else(|| panic!("binding slot {name}"));
                        let mut work = 0;
                        let (_, unknowns) = super::super::search::search_counted(
                            graph,
                            root,
                            direction,
                            &Control::new(Limits::default(), None),
                            &mut work,
                        )
                        .unwrap();
                        assert!(
                            unknowns.iter().any(|unknown| unknown.reason == "too_many_values"),
                            "{name}: {unknowns:?}"
                        );
                        work
                    };
                    (
                        search("b0", crate::value_flow::Direction::Sinks),
                        search("last", crate::value_flow::Direction::Sources),
                    )
                })
            })
            .collect();
        for (depth, count) in DEPTHS.iter().zip(&counts) {
            eprintln!(
                "branching at depth {depth}: --sinks of b0 {}, --sources of last {}",
                count.0, count.1
            );
        }
        let sinks: Vec<_> = counts.iter().map(|count| count.0).collect();
        assert_linear("value limit branching --sinks search work", &DEPTHS, &sinks);
        let sources: Vec<_> = counts.iter().map(|count| count.1).collect();
        assert_linear(
            "value limit branching --sources search work",
            &DEPTHS,
            &sources,
        );
    }
    /// The fifth V7b review's shape: an object `shared` whose `tag` getter
    /// saves `this` into `seen`, passed to `helpers` identity readers. Each
    /// reader's parameter is full, keeping `shared` and 255 objects of its
    /// own. Only `shared` can reach `seen`, so `--sources` of `seen` carries
    /// only that value: its alive sets hold exactly one value at every size
    /// (they held 1 + 255k at the shared binding, and quadratically many in
    /// all, on candidate 5), and its search work grows linearly.
    #[test]
    fn a_one_value_search_through_full_slots_carries_only_the_roots_values() {
        const HELPERS: [usize; 3] = [2, 4, 8];
        let counts: Vec<_> = HELPERS
            .iter()
            .map(|&helpers| {
                let mut main = String::from(
                    "export {};\nlet seen: object = {};\nconst shared = { get tag(): object { seen = this; return {}; } };\n",
                );
                for helper in 0..helpers {
                    main.push_str(&format!(
                        "function read{helper}(p: {{ tag: object }}): object {{ return p.tag; }}\nread{helper}(shared);\n"
                    ));
                    // Through bindings, so that the objects arrive in source
                    // order, `shared` first.
                    for value in 0..256 {
                        main.push_str(&format!(
                            "const o{helper}x{value} = {{ tag: {{ h: {helper}, v: {value} }} }};\nread{helper}(o{helper}x{value});\n"
                        ));
                    }
                }
                generated("value-limit-one-value", helpers, &main, |_, graph| {
                    let root = (0..graph.nodes.len())
                        .find(|&node| {
                            let site = graph.site(node);
                            site.kind == "variable" && site.name.as_deref() == Some("seen")
                        })
                        .expect("binding slot seen");
                    let before = super::super::search::alive_interned();
                    let mut work = 0;
                    let (_, unknowns) = super::super::search::search_counted(
                        graph,
                        root,
                        crate::value_flow::Direction::Sources,
                        &Control::new(Limits::default(), None),
                        &mut work,
                    )
                    .unwrap();
                    assert_eq!(
                        unknowns
                            .iter()
                            .filter(|unknown| unknown.reason == "too_many_values")
                            .count(),
                        helpers,
                        "{unknowns:?}"
                    );
                    (super::super::search::alive_interned() - before, work)
                })
            })
            .collect();
        for (helpers, count) in HELPERS.iter().zip(&counts) {
            eprintln!(
                "one value through {helpers} full readers: alive values interned {}, search work {}",
                count.0, count.1
            );
        }
        // The one value the root holds, at every size: a set that also kept
        // one unrelated value per reader would still grow only linearly.
        let interned: Vec<_> = counts.iter().map(|count| count.0).collect();
        assert_eq!(
            interned, [1; 3],
            "value limit one-value alive values interned"
        );
        let work: Vec<_> = counts.iter().map(|count| count.1).collect();
        assert_linear("value limit one-value search work", &HELPERS, &work);
    }
    /// The third V7a review's shape: a variable assigned `size` distinct
    /// objects, read through a chain of eight copies. Each assignment's
    /// target reads the variable, so before the limit the work was
    /// quadratic; with it, every slot holds at most the limit's values and
    /// the work is linear.
    #[test]
    fn a_variable_assigned_more_values_than_the_limit_costs_linear_work() {
        let counts: Vec<_> = ABOVE
            .iter()
            .map(|&size| {
                let mut main = String::from("let big: any = {};\n");
                for index in 0..size {
                    main.push_str(&format!("big = {{ n: {index} }};\n"));
                }
                main.push_str("const c0 = big;\n");
                for copy in 1..8 {
                    main.push_str(&format!("const c{copy} = c{};\n", copy - 1));
                }
                generated("value-limit-assigned", size, &main, |solver, graph| {
                    let held: usize = graph.values.iter().map(ValueSet::len).sum();
                    let full = (0..graph.nodes.len())
                        .filter(|&slot| graph.full(slot).is_some())
                        .count();
                    (held, full, solver.work)
                })
            })
            .collect();
        for (size, count) in ABOVE.iter().zip(&counts) {
            eprintln!(
                "assigned at {size}: values held {}, full slots {}, worklist steps {}",
                count.0, count.1, count.2
            );
        }
        let full: Vec<_> = counts.iter().map(|count| count.1).collect();
        assert_eq!(full, [1; 3], "full slots");
        let held: Vec<_> = counts.iter().map(|count| count.0).collect();
        assert_linear("assigned values held", &ABOVE, &held);
        let steps: Vec<_> = counts.iter().map(|count| count.2).collect();
        assert_linear("assigned worklist steps", &ABOVE, &steps);
    }

    /// The lookups `counts` ran grow linearly, and no public change queued
    /// one (V4p-1).
    fn assert_public_changes_run_no_lookup(name: &str, counts: &[watches::Counts]) {
        let run: Vec<_> = counts.iter().map(|c| c.lookups_run).collect();
        assert_linear(&format!("{name}: lookups run"), &scaling_sizes(), &run);
        let queued: Vec<_> = counts.iter().map(|c| c.public_change_lookups).collect();
        assert_eq!(queued, [0; 3], "{name}: lookups queued by a public change");
    }

    #[test]
    fn an_unknown_key_change_runs_no_lookup_again_in_linear_work() {
        // Every object has an exact read and gains unknown-key storage, a
        // public change without a key, which runs neither read again. A
        // dynamic store would reach the `__proto__` setter, an effect; a
        // dynamic read creates the storage.
        let input = |size| {
            let mut main = String::from("let key = \"a\";\nkey = \"b\";\n");
            for index in 0..size {
                main.push_str(&format!(
                    "const o{index}: any = {{x: {index}}};\nconst r{index} = o{index}.x;\nconst d{index} = o{index}[key];\n"
                ));
            }
            main
        };
        let counts: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| counted("unknown-key", size, &input(size)))
            .collect();
        assert_public_changes_run_no_lookup("unknown-key change", &counts);
    }

    #[test]
    fn a_new_field_runs_no_lookup_again_in_linear_work() {
        // One object gains many fields, each a public change; each field
        // has a store and a read, which no change runs again.
        let input = |size| {
            let mut main = String::from("const o: any = {};\n");
            for index in 0..size {
                main.push_str(&format!("o.f{index} = {index};\n"));
            }
            for index in 0..size {
                main.push_str(&format!("const r{index} = o.f{index};\n"));
            }
            main
        };
        let counts: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| counted("fields", size, &input(size)))
            .collect();
        assert_public_changes_run_no_lookup("keyed public change", &counts);
    }

    #[test]
    fn resolving_a_runtime_key_forgets_its_lookups_in_linear_work() {
        // Each element access's key arrives during propagation, after other
        // lookups have run, and resolves to one literal.
        let input = |size| {
            let mut main = String::from("const o: any = {};\n");
            for index in 0..size {
                main.push_str(&format!(
                    "function k{index}() {{ return \"a{index}\"; }}\nconst v{index} = o[k{index}()];\n"
                ));
            }
            main
        };
        let counts: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| counted("runtime-keys", size, &input(size)).forget_examined)
            .collect();
        assert_linear("runtime key resolution", &scaling_sizes(), &counts);
    }

    #[test]
    fn finishing_pending_writes_private_reads_backing_and_references_is_linear_work() {
        // Per index: a widened-key store on a class (three deferred special
        // writes: `length`, `name`, `prototype`) and a `name` store, a private
        // read on an object without the member, a private read on an
        // undefined receiver, an auto-accessor read on a prototype without
        // backing, and a `delete` on an external receiver. Each makes its
        // located unknown only in the finishing passes (V4b: none is an
        // effect).
        let input = |size| {
            let mut main =
                String::from("declare const ext: any;\nlet kw = \"name\";\nkw = \"length\";\n");
            for index in 0..size {
                main.push_str(&format!(
                    "class C{index} {{}}\n(C{index} as any)[kw] = {index};\n(C{index} as any).name = \"c{index}\";\n\
                     class P{index} {{ #x = {index}; static read(o: any) {{ return o.#x; }} }}\nP{index}.read({{}});\n\
                     class Q{index} {{ #x = {index}; static read(o?: any) {{ return o.#x; }} }}\nQ{index}.read();\n\
                     class B{index} {{ accessor a = {index}; }}\nconst b{index} = (B{index}.prototype as any).a;\n\
                     const k{index} = 'k{index}';\ndelete ext[k{index}];\n"
                ));
            }
            main
        };
        let expected = [
            "writes to function name/length or legacy caller/arguments have special descriptor semantics; their effects are deferred",
            "a class prototype property is non-writable; stores are deferred",
            "private receiver lacks the declaring class's initialized private member; runtime throwing is not modeled",
            "private receiver is implicit undefined; runtime throwing is not modeled",
            "auto-accessor receiver has no initialized backing storage; brand/storage behavior is outside the bounded model",
            "delete may reach an external Proxy deleteProperty trap, which receives the key",
        ];
        let (mut rounds, mut descriptors, mut references, mut work) =
            (vec![], vec![], vec![], vec![]);
        for size in scaling_sizes() {
            let main = format!("export {{}};\n{}", input(size));
            let (solver, unknowns) = generated("finishing", size, &main, |solver, graph| {
                let unknowns: Vec<_> = (0..graph.nodes.len())
                    .filter_map(|node| graph.node_unknown(node))
                    .map(|unknown| unknown.message.clone())
                    .collect();
                (solver, unknowns)
            });
            for message in expected {
                let made = unknowns
                    .iter()
                    .filter(|unknown| *unknown == message)
                    .count();
                assert!(
                    made >= size,
                    "{size}: {made} unknowns {message:?}: {unknowns:?}"
                );
            }
            let counts = solver.finish_counts;
            rounds.push(counts.descriptor_rounds);
            descriptors.push(counts.descriptor_examined);
            references.push(counts.reference_examined);
            work.push(solver.work);
        }
        eprintln!(
            "finishing: sizes {:?}, rounds {rounds:?}, solver work {work:?}",
            scaling_sizes()
        );
        assert!(
            rounds.iter().all(|&count| count == rounds[0]),
            "finish_descriptors passes grew with the input: {rounds:?}"
        );
        assert_linear(
            "finish_descriptors examined",
            &scaling_sizes(),
            &descriptors,
        );
        assert_linear("finish_references examined", &scaling_sizes(), &references);
    }

    #[test]
    fn derived_classes_of_one_base_inherit_in_linear_work() {
        // `heritage` holds every derived class of the base slot.
        let input = |size| {
            let mut main = String::from("class Base { static s = {}; }\n");
            for index in 0..size {
                main.push_str(&format!(
                    "class D{index} extends Base {{}}\nconst d{index} = D{index}.s;\n"
                ));
            }
            main
        };
        let work: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                let (solver, _) = solved("heritage", size, &input(size), true);
                assert_eq!(solver.heritage.values().map(Vec::len).sum::<usize>(), size);
                solver.work
            })
            .collect();
        assert_linear("derived class heritage", &scaling_sizes(), &work);
    }

    /// L1 (design section 6): `size` calls of a declared external function
    /// and `size` reads `o.a` of an object literal never passed anywhere,
    /// with no deferred form. Joining every boundary to every read (R8) or
    /// replaying retained values at every boundary (R5) is quadratic.
    fn unrelated_calls_and_reads(size: usize) -> String {
        let mut main = String::from(
            "declare function ext(x: unknown): unknown;\nexport const o = { a: 1, b: 2 };\nexport const root = o;\n",
        );
        for index in 0..size {
            main.push_str(&format!("ext({index});\n"));
        }
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        main
    }

    #[test]
    fn external_calls_beside_unrelated_reads_are_linear_work() {
        assert_linear_escape("unrelated calls and reads", unrelated_calls_and_reads);
    }

    /// L1 with the families V4b-1 moves (design section 6): `size` sites of
    /// each solver-side family that used to start the effect envelope (V4b
    /// deleted it), a
    /// nullish read, an uninitialized key, a `delete` on an external
    /// receiver, a store on a primitive, a `__proto__` store, an external
    /// construction and one deriving from an external base, invalid
    /// heritage, a colliding definition, a private read without the brand,
    /// a `__proto__` literal and a store through an escaped callback's
    /// parameter (the marker receivers whose store hubs were removed),
    /// beside `size` unrelated reads `o.a`.
    fn moved_families_beside_unrelated_reads(size: usize) -> String {
        let mut main = String::from(
            "declare const ext: any;\ndeclare class Ext { constructor(a?: unknown); }\nexport const o = { a: 1, b: 2 };\nconst s = 'text';\nclass P { #x = 1; static read(v: any) { return v.#x; } }\n",
        );
        for index in 0..size {
            main.push_str(&format!(
                "const n{index} = null as any; export const r{index} = n{index}.x;\n\
                 let k{index}!: string; export const u{index} = (o as any)[k{index}];\n\
                 const key{index} = 'k{index}'; delete ext[key{index}];\n\
                 (s as any).f{index} = {{ i: {index} }};\n\
                 const p{index} = {{ t: {index} }}; const h{index}: any = {{}}; h{index}.__proto__ = p{index};\n\
                 export const e{index} = new Ext({{ i: {index} }});\n\
                 class D{index} extends Ext {{ f = {{ d: {index} }}; }} export const d{index} = new D{index}();\n\
                 class H{index} extends null {{}}\n\
                 const c{index} = 'c'; export const dup{index} = {{ [c{index}]: 1, get [c{index}]() {{ return 2; }} }};\n\
                 export const pr{index} = P.read({{}});\n\
                 export const lit{index}: any = {{ __proto__: {{ l: {index} }} }};\n\
                 ext.on((param{index}: any) => {{ param{index}.slot = {{ m: {index} }}; }});\n"
            ));
        }
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        main
    }

    #[test]
    fn moved_families_beside_unrelated_reads_are_linear_work_and_leave_reads_complete() {
        assert_linear_escape("moved families", moved_families_beside_unrelated_reads);
        // The stated answer at one size: an unrelated read is the literal,
        // complete.
        let main = moved_families_beside_unrelated_reads(scaling_sizes()[0]);
        generated(
            "moved-families-answer",
            scaling_sizes()[0],
            &main,
            |_, graph| {
                let root = (0..graph.nodes.len())
                    .find(|&node| {
                        let site = graph.site(node);
                        site.kind == "variable" && site.name.as_deref() == Some("v0")
                    })
                    .expect("binding slot");
                let (results, unknowns) = super::super::search::search(
                    graph,
                    root,
                    crate::value_flow::Direction::Sources,
                    &Control::new(Limits::default(), None),
                )
                .unwrap();
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1);
                assert_eq!(results[0].site.kind, "literal");
            },
        );
    }

    /// L1 with the facts-side families V4b-2 moves (design section 6):
    /// `size` sites each of `await` and an async call, a declaration,
    /// parameter and assignment pattern, an array and an object spread, a
    /// `for … of` and a `for … in`, the spread of a value other than an
    /// array, `throw` and `catch`, `using`, a read of `undefined`, a
    /// generator call and its `yield`, `arguments`, `new.target`,
    /// `import.meta`, an unrepresentable name and a rejected rest parameter,
    /// beside `size` unrelated reads `o.a`.
    fn facts_families_beside_unrelated_reads(size: usize) -> String {
        let mut main = String::from("export const o = { a: 1, b: 2 };\n");
        for index in 0..size {
            main.push_str(&format!(
                "async function af{index}(x: any) {{ const w = await x; return w; }} af{index}({{ a: {index} }});\n\
                 const {{ pa{index} }} = {{ pa{index}: {{ p: {index} }} }} as any;\n\
                 function pp{index}({{ q }}: any) {{ return q; }} pp{index}({{ q: {index} }});\n\
                 let t{index}: any; ({{ t: t{index} }} = {{ t: {{ t: {index} }} }} as any);\n\
                 const sp{index} = [...[{{ s: {index} }}]]; const os{index} = {{ ...{{ k: {index} }} }};\n\
                 for (const it of [{{ f: {index} }}]) {{}} for (const key in {{ z: {index} }}) {{}}\n\
                 function col{index}(...vs: any[]) {{ return vs; }} col{index}(...({{ m: {index} }} as any));\n\
                 try {{ throw {{ e: {index} }}; }} catch (error) {{ const caught = error; }}\n\
                 {{ using res{index} = {{ r: {index} }} as any; }}\n\
                 const un{index} = undefined;\n\
                 function* gen{index}(g: any) {{ const y = yield g; return y; }} gen{index}({{ g: {index} }});\n\
                 function args{index}() {{ return arguments; }} args{index}({{ u: {index} }});\n\
                 function Nt{index}(this: any) {{ this.t = new.target; }} new (Nt{index} as any)();\n\
                 const meta{index} = import.meta;\n\
                 const uo{index}: any = {{}}; uo{index}[\"\\uD800\"] = {{ n: {index} }};\n\
                 function bad{index}(...r: any[], last: any) {{ return r; }} bad{index}({{ b: {index} }}, 2);\n"
            ));
        }
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        main
    }

    #[test]
    fn facts_families_beside_unrelated_reads_are_linear_work_and_leave_reads_complete() {
        assert_linear_escape("facts families", facts_families_beside_unrelated_reads);
        let main = facts_families_beside_unrelated_reads(scaling_sizes()[0]);
        generated(
            "facts-families-answer",
            scaling_sizes()[0],
            &main,
            |_, graph| {
                let root = (0..graph.nodes.len())
                    .find(|&node| {
                        let site = graph.site(node);
                        site.kind == "variable" && site.name.as_deref() == Some("v0")
                    })
                    .expect("binding slot");
                let (results, unknowns) = super::super::search::search(
                    graph,
                    root,
                    crate::value_flow::Direction::Sources,
                    &Control::new(Limits::default(), None),
                )
                .unwrap();
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1);
                assert_eq!(results[0].site.kind, "literal");
            },
        );
    }

    /// L5, the deferred constructs V4b-2 moves (design section 6): `size`
    /// generator and async calls, each with its own argument, beside `size`
    /// unrelated reads. JSX and decorated classes stay for later candidates.
    fn deferred_calls_beside_unrelated_reads(size: usize) -> String {
        let mut main =
            String::from("export const o = { a: 1, b: 2 };\nconst outside = undefined;\n");
        for index in 0..size {
            main.push_str(&format!(
                "function* g{index}(x: any) {{ yield x; }} export const gv{index} = g{index}({{ g: {index} }});\n\
                 async function a{index}(x: any) {{ return x; }} export const av{index} = a{index}({{ a: {index} }});\n"
            ));
        }
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        main
    }

    /// Search `v0`'s sources in a generated input; assert it is the literal,
    /// `complete`.
    fn assert_unrelated_read_complete(name: &str, main: &str) {
        generated(name, scaling_sizes()[0], main, |_, graph| {
            let root = (0..graph.nodes.len())
                .find(|&node| {
                    let site = graph.site(node);
                    site.kind == "variable" && site.name.as_deref() == Some("v0")
                })
                .expect("binding slot");
            let (results, unknowns) = super::super::search::search(
                graph,
                root,
                crate::value_flow::Direction::Sources,
                &Control::new(Limits::default(), None),
            )
            .unwrap();
            assert!(unknowns.is_empty(), "{unknowns:?}");
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].site.kind, "literal");
        });
    }

    /// L13 and L5's JSX elements (design section 6): `size` elements under
    /// an in-universe classic factory (`@jsxRuntime classic`, `@jsx h`) and
    /// `size` under an external automatic runtime, each with two attributes
    /// and two children, beside `size` unrelated reads. Each element adds
    /// one call, one props origin with one edge per attribute, and one edge
    /// per child.
    fn jsx_elements_beside_unrelated_reads(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export const o = { a: 1, b: 2 };\n");
        let mut classic = String::from(
            "/**\n * @jsxRuntime classic\n * @jsx h\n */\nimport { h } from \"./h\";\nconst Panel = (p: unknown) => null;\n",
        );
        let mut automatic = String::from("const Panel = (p: unknown) => null;\n");
        for index in 0..size {
            for text in [&mut classic, &mut automatic] {
                text.push_str(&format!(
                    "export const e{index} = <Panel a={{{{ a: {index} }}}} b=\"s\">{{{{ c: {index} }}}}<span /></Panel>;\n"
                ));
            }
        }
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true,"jsx":"react-jsx","jsxImportSource":"ext"},"files":["main.ts","classic.tsx","automatic.tsx","h.ts"]}"#.to_string(),
            ),
            ("main.ts", main),
            ("classic.tsx", classic),
            ("automatic.tsx", automatic),
            (
                "h.ts",
                "export function h(type: unknown, props: unknown, ...children: unknown[]) { const seen = props; return children; }\n".to_string(),
            ),
            (
                "node_modules/ext/jsx-runtime.d.ts",
                "export declare function jsx(type: unknown, props: unknown, key?: unknown): unknown;\nexport declare function jsxs(type: unknown, props: unknown, key?: unknown): unknown;\n".to_string(),
            ),
        ]
    }

    #[test]
    fn jsx_elements_beside_unrelated_reads_are_linear_work_and_leave_reads_complete() {
        let _sizes = below_limit();
        let run =
            |name: &str, size: usize, inspect: &(dyn Fn(Solver, &Graph) -> EscapeWork + Sync)| {
                let files = jsx_elements_beside_unrelated_reads(size);
                let (config, files) = files.split_first().unwrap();
                let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
                generated_files(name, size, &config.1, &files, |solver, graph| {
                    inspect(solver, graph)
                })
            };
        let counts: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                run("jsx elements", size, &|solver, graph| {
                    assert!(!graph.boundaries.is_empty(), "no external code");
                    EscapeWork {
                        links: graph.escape_counts.links,
                        inclusions: graph.values.iter().map(ValueSet::len).sum(),
                        edges: graph.edges.len(),
                        steps: solver.work,
                        replayed: solver.watches.counts.replayed,
                    }
                })
            })
            .collect();
        assert_linear_counts("jsx elements", &counts, true);
        // The stated answer at one size: `v0` is the literal, `complete`, and
        // the classic factory's props parameter reports each classic
        // element's props origin, `complete`.
        // The worker thread that inspects the graph has its own sizes.
        let first = scaling_sizes()[0];
        run("jsx-elements-answer", first, &|_, graph| {
            let search = |name: &str| {
                let root = (0..graph.nodes.len())
                    .find(|&node| {
                        let site = graph.site(node);
                        site.kind == "variable" && site.name.as_deref() == Some(name)
                    })
                    .expect("binding slot");
                super::super::search::search(
                    graph,
                    root,
                    crate::value_flow::Direction::Sources,
                    &Control::new(Limits::default(), None),
                )
                .unwrap()
            };
            let (results, unknowns) = search("v0");
            assert!(unknowns.is_empty(), "{unknowns:?}");
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].site.kind, "literal");
            // Each `<Panel …>`'s props object, and each `<span />`'s `null`.
            let (results, unknowns) = search("seen");
            assert!(unknowns.is_empty(), "{unknowns:?}");
            let kinds = |kind: &str| {
                results
                    .iter()
                    .filter(|result| result.site.kind == kind)
                    .count()
            };
            assert_eq!(kinds("object_literal"), first);
            assert_eq!(kinds("literal"), first);
            assert_eq!(results.len(), 2 * first);
            EscapeWork {
                links: 0,
                inclusions: 0,
                edges: 0,
                steps: 0,
                replayed: 0,
            }
        });
    }

    #[test]
    fn generator_and_async_calls_beside_unrelated_reads_are_linear_work() {
        assert_linear_escape("deferred calls", deferred_calls_beside_unrelated_reads);
        // L5's stated answer at one size: the unrelated reads are complete.
        assert_unrelated_read_complete(
            "deferred-calls-answer",
            &deferred_calls_beside_unrelated_reads(scaling_sizes()[0]),
        );
    }

    fn exception_shape(
        name: &str,
        build: impl Fn(usize) -> String,
        expected: impl Fn(usize) -> usize,
    ) {
        let sizes = [16, 32, 64];
        let mut steps = Vec::new();
        let mut inclusions = Vec::new();
        let mut edges = Vec::new();
        for size in sizes {
            let wanted = expected(size);
            generated(name, size, &build(size), |solver, graph| {
                let root = (0..graph.nodes.len())
                    .find(|&node| {
                        graph.kind(node) == "variable"
                            && graph.site(node).name.as_deref() == Some("observed")
                    })
                    .unwrap();
                let (origins, _) = super::super::search::search(
                    graph,
                    root,
                    crate::value_flow::Direction::Sources,
                    &Control::new(Limits::default(), None),
                )
                .unwrap();
                assert_eq!(origins.len(), wanted, "{name} size {size}");
                assert!(origins.iter().all(|r| r.site.kind == "object_literal"));
                steps.push(solver.work);
                inclusions.push(graph.values.iter().map(ValueSet::len).sum());
                edges.push(graph.edges.len());
            });
        }
        for counts in [steps, inclusions, edges] {
            assert_linear(name, &sizes, &counts);
        }
    }

    fn exception_chain(size: usize) -> String {
        let mut code = String::from("export {}; function f0() { throw {}; }\n");
        for i in 1..size {
            code.push_str(&format!("function f{i}() {{ f{}(); }}\n", i - 1));
        }
        code.push_str(&format!(
            "try {{ f{}(); }} catch (e) {{ const observed = e; }}",
            size - 1
        ));
        code
    }

    #[test]
    fn exception_chain_is_linear() {
        exception_shape("exception-chain", exception_chain, |_| 1);
    }
    #[test]
    fn thrown_objects_crossing_async_exits_store_additive_edges_and_escape_records() {
        let sizes = [16, 32, 64];
        let measure = |objects, exits| {
            let mut program =
                String::from("class Failure {}\nasync function f0(which: number) {\n");
            for i in 0..objects {
                program.push_str(&format!("if (which === {i}) throw new Failure();\n"));
            }
            program.push_str("}\n");
            for i in 1..=exits {
                program.push_str(&format!(
                    "async function f{i}(which: number) {{ await f{}(which); }}\n",
                    i - 1
                ));
            }
            for i in 0..exits {
                program.push_str(&format!(
                    "export async function entry{i}() {{ await f{exits}({i}); }}\n"
                ));
            }
            program.push_str(&format!("void f{exits}(0);"));
            generated(
                "thrown-exits",
                objects + exits,
                &program,
                |solver, graph| {
                    let counts = graph.storage_counts();
                    let collections = &counts["collections"];
                    let pairs = collections["direct_escapes"].as_u64().unwrap()
                        + collections["held_escapes"].as_u64().unwrap();
                    [
                        graph.edges.len(),
                        pairs as usize
                            + graph.thrown_sites.len()
                            + solver.thrown_escapes.len()
                            + solver.new_targets.len(),
                    ]
                },
            )
        };
        let counts = sizes.map(|objects| {
            let row = sizes.map(|exits| measure(objects, exits));
            eprintln!("{objects} objects, {sizes:?} chain lengths: {row:?}");
            row
        });
        // Fit the separate cost of 16 more objects or exits at the smallest
        // size. The same two increments must explain the whole grid.
        for (metric, &base) in counts[0][0].iter().enumerate() {
            let per_16_objects = counts[1][0][metric] - base;
            let per_16_exits = counts[0][1][metric] - base;
            for (i, &objects) in sizes.iter().enumerate() {
                for (j, &exits) in sizes.iter().enumerate() {
                    let expected = base
                        + (objects - 16) / 16 * per_16_objects
                        + (exits - 16) / 16 * per_16_exits;
                    assert_eq!(
                        counts[i][j][metric], expected,
                        "{objects} objects, {exits} exits"
                    );
                }
            }
        }
    }

    fn throwing_callees(size: usize) -> String {
        let mut code = String::from("export {};\n");
        for i in 0..size {
            code.push_str(&format!("function f{i}() {{ throw {{}}; }}\n"));
        }
        code.push_str("try {");
        for i in 0..size {
            code.push_str(&format!("f{i}();"));
        }
        code.push_str("} catch (e) { const observed = e; }");
        code
    }

    #[test]
    fn many_throwing_callees_are_linear() {
        exception_shape("throwing-callees", throwing_callees, |size| size);
    }
    fn catching_callers(size: usize) -> String {
        let mut code = String::from("export {}; function fail() { throw {}; }\n");
        for i in 0..size {
            code.push_str(&format!(
                "function f{i}() {{ try {{ fail(); }} catch (e) {{ const {} = e; }} }} f{i}();\n",
                if i == 0 {
                    "observed".into()
                } else {
                    format!("caught{i}")
                }
            ));
        }
        code
    }

    #[test]
    fn many_catching_callers_are_linear() {
        exception_shape("catching-callers", catching_callers, |_| 1);
    }

    /// V4c (rows 2 and 3): a chain of `size` async functions, each awaiting
    /// the next, beside one external call. Each `await` is PromiseResolve of
    /// the next function's standard promise and each `return` thenable
    /// resolution of the leaf object, which has no `then`.
    fn async_chain(size: usize) -> String {
        let mut main = String::from(
            "export {};\ndeclare function ext(x: unknown): void;\next(0);\nasync function a0() { return { leaf: 1 }; }\n",
        );
        for index in 1..size {
            main.push_str(&format!(
                "async function a{index}() {{ return await a{}(); }}\n",
                index - 1
            ));
        }
        main.push_str(&format!(
            "async function top() {{ const v0 = await a{}(); return v0; }}\ntop();\n",
            size - 1
        ));
        main
    }

    #[test]
    fn a_chain_of_async_functions_each_awaiting_the_next_is_linear_work() {
        assert_linear_escape("async chain", async_chain);
        // The stated answer at one size: the top of the chain resolves to the
        // leaf literal, `complete`.
        generated(
            "async-chain-answer",
            scaling_sizes()[0],
            &async_chain(scaling_sizes()[0]),
            |_, graph| {
                let root = (0..graph.nodes.len())
                    .find(|&node| {
                        let site = graph.site(node);
                        site.kind == "variable" && site.name.as_deref() == Some("v0")
                    })
                    .expect("binding slot");
                let (results, unknowns) = super::super::search::search(
                    graph,
                    root,
                    crate::value_flow::Direction::Sources,
                    &Control::new(Limits::default(), None),
                )
                .unwrap();
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1);
                assert_eq!(results[0].site.kind, "object_literal");
            },
        );
    }

    /// Row 16: one generator with `size` returns of distinct objects, beside
    /// `size` unrelated reads. Each returned object escapes at its own
    /// `return`, never at the others.
    fn generator_returns_beside_unrelated_reads(size: usize) -> String {
        let mut main = String::from(
            "declare function ext(x: unknown): void;\next(0);\nexport const o = { a: 1, b: 2 };\nfunction* g(c: number) {\n",
        );
        for index in 0..size {
            main.push_str(&format!("  if (c === {index}) return {{ r: {index} }};\n"));
        }
        main.push_str("}\ng(0);\n");
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        main
    }

    #[test]
    fn many_returns_of_one_generator_are_linear_work() {
        assert_linear_escape(
            "generator returns",
            generator_returns_beside_unrelated_reads,
        );
        assert_unrelated_read_complete(
            "generator-returns-answer",
            &generator_returns_beside_unrelated_reads(scaling_sizes()[0]),
        );
    }

    /// Row 21: `size` classes constructed through one `new K()` site and
    /// escaping through one external call, in a program that reads
    /// `new.target`, beside `size` unrelated reads.
    fn shared_constructions_beside_a_new_target_read(size: usize) -> String {
        let mut main = String::from(
            "declare function ext(x: unknown): void;\nexport const o = { a: 1, b: 2 };\nfunction Probe(this: any) { this.t = new.target; }\nnew (Probe as any)();\nfunction make(K: any) { return new K(); }\nfunction reg(K: any) { ext(K); }\n",
        );
        for index in 0..size {
            main.push_str(&format!(
                "class C{index} {{ f = {{ c: {index} }}; }}\nmake(C{index});\nreg(C{index});\n"
            ));
        }
        for index in 0..size {
            main.push_str(&format!("export const v{index} = o.a;\n"));
        }
        main
    }

    #[test]
    fn shared_constructions_beside_a_new_target_read_are_linear_work() {
        assert_linear_escape(
            "shared constructions",
            shared_constructions_beside_a_new_target_read,
        );
        // A per-origin transfer on the shared callee or escape slot would
        // examine each of its edges for each arriving class.
        let examined: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                let input = shared_constructions_beside_a_new_target_read(size);
                generated("shared-constructions", size, &input, |solver, _| {
                    solver.edges_examined
                })
            })
            .collect();
        assert_linear(
            "shared constructions edges examined",
            &scaling_sizes(),
            &examined,
        );
        assert_unrelated_read_complete(
            "shared-constructions-answer",
            &shared_constructions_beside_a_new_target_read(scaling_sizes()[0]),
        );
    }

    #[test]
    fn constructions_of_one_class_with_an_external_base_are_linear_work() {
        // Row 24: `size` constructions of one implicit-constructor class whose
        // base is external, each with its own argument. Every construction's
        // implicit `super(…)` shares the class declaration's one unknown, so
        // neither the shared receiver nor the callees join an unknown per
        // construction.
        assert_linear_escape("constructions through an external base", |size| {
            let mut main = String::from(
                "declare class Ext { constructor(a?: unknown); }\nclass Handler extends Ext {}\nexport const o = { a: 1 };\n",
            );
            for index in 0..size {
                main.push_str(&format!(
                    "const a{index} = {{ i: {index} }};\nexport const h{index} = new Handler(a{index});\n"
                ));
            }
            main.push_str("export const unrelated = o.a;\n");
            main
        });
    }

    #[test]
    fn null_prototype_stores_and_reads_are_linear_work() {
        // Rows 14 and 15: `size` receivers given a `null` prototype by one
        // setter store, `size` getter reads of one object whose prototype is
        // `null`, `size` dynamic reads whose key may be `__proto__`, and `size`
        // distinct `null` origins stored into one prototype slot. Each
        // registration and each read costs constant bookkeeping work, which
        // the worklist does not count, so it is counted here, with the
        // graph's edges, inclusions and worklist steps.
        let input = |size: usize| {
            let mut main = String::from(
                "export {};\ndeclare const k: string;\nfunction clear(o: any) { o.__proto__ = null; }\nconst table: any = { __proto__: null };\nconst box: any = {};\nfunction setPrototype(value: any) { box.__proto__ = value; }\n",
            );
            for index in 0..size {
                main.push_str(&format!(
                    "clear({{ c: {index} }});\nexport const p{index} = table.__proto__;\nexport const d{index} = table[k];\nsetPrototype(null);\n"
                ));
            }
            main.push_str("export const unrelated = 1;\n");
            main
        };
        let counts: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                generated("null-prototypes", size, &input(size), |solver, graph| {
                    [
                        solver.prototype_work,
                        graph.edges.len(),
                        graph.values.iter().map(ValueSet::len).sum(),
                        solver.work,
                        graph.escape_counts.transfer_examined,
                        solver.edges_examined,
                    ]
                })
            })
            .collect();
        for (index, label) in [
            "prototype bookkeeping",
            "total edges",
            "value inclusions",
            "worklist steps",
            "transfer edges and values examined",
            "propagation edges examined",
        ]
        .iter()
        .enumerate()
        {
            let values: Vec<_> = counts.iter().map(|count| count[index]).collect();
            assert_linear(
                &format!("null prototypes {label}"),
                &scaling_sizes(),
                &values,
            );
        }
    }

    fn escaping_object_fields(size: usize) -> String {
        // L2: one object with `size` fields escapes at `size` calls, and
        // each field is read once in the project.
        let mut main = external_functions(size);
        main.push_str("const o = {\n");
        for index in 0..size {
            main.push_str(&format!("  f{index}: {index},\n"));
        }
        main.push_str("};\n");
        for index in 0..size {
            main.push_str(&format!("x{index}(o);\nconst r{index} = o.f{index};\n"));
        }
        main
    }

    #[test]
    fn one_object_escaping_at_many_calls_with_many_field_reads_is_linear_work() {
        assert_linear_escape("escaping object fields", escaping_object_fields);
    }

    fn retained_callbacks(size: usize) -> String {
        // L3: `size` callbacks, each retained at its own external call, then
        // `size` later external calls. Replaying each retained callback at
        // every later call is quadratic (R5).
        let mut main = external_functions(2 * size);
        for index in 0..size {
            main.push_str(&format!("x{index}((p{index}: unknown) => p{index});\n"));
        }
        for index in size..2 * size {
            main.push_str(&format!("x{index}(0);\n"));
        }
        main
    }

    #[test]
    fn callbacks_retained_at_their_own_calls_beside_later_calls_are_linear_work() {
        assert_linear_escape("retained callbacks", retained_callbacks);
    }

    fn shared_script_bindings(size: usize) -> String {
        // L4: a script with `size` global bindings and `size` external
        // calls. Exchanging every binding with every call is quadratic (R4).
        let mut main = String::from("declare function ext(x: unknown): void;\n");
        for index in 0..size {
            main.push_str(&format!("var g{index} = {{ v: {index} }};\n"));
        }
        for index in 0..size {
            main.push_str(&format!("ext({index});\nvar r{index} = g{index};\n"));
        }
        main
    }

    #[test]
    fn script_global_bindings_beside_many_external_calls_are_linear_work() {
        assert_linear_escape("script globals", shared_script_bindings);
    }

    fn array_iterations(size: usize) -> String {
        // L7: `size` array iterations (argument spreads) and `size` external
        // calls. Joining every call to every iteration is quadratic (R6).
        let mut main = external_functions(size);
        main.push_str("function take(...xs: unknown[]) { return xs; }\n");
        for index in 0..size {
            main.push_str(&format!(
                "const a{index} = [{{ e: {index} }}];\nconst t{index} = take(...a{index});\nx{index}(0);\n"
            ));
        }
        main
    }

    #[test]
    fn array_iterations_beside_many_external_calls_are_linear_work() {
        assert_linear_escape("iterations", array_iterations);
    }

    fn escaped_prototype_reads(size: usize) -> String {
        // L8: `size` reads on `size` fresh instances of a class whose
        // prototype escaped once. Each read sends its receiver out once
        // (R8a), and each receiver links to the prototype's hubs once.
        let mut main = String::from(
            "export {};\ndeclare function inspect(v: unknown): void;\nclass Shape { area() { return 1; } }\ninspect(Shape.prototype);\n",
        );
        for index in 0..size {
            main.push_str(&format!(
                "const i{index} = new Shape();\nconst r{index} = i{index}.area;\n"
            ));
        }
        main
    }

    #[test]
    fn reads_on_fresh_instances_of_an_escaped_prototype_are_linear_work() {
        assert_linear_escape("escaped prototype reads", escaped_prototype_reads);
    }

    /// Counted work of a boundary-free input whose receivers share one
    /// prototype: owner parts run, the most runs of one `(operation, owner)`
    /// owner part, and `Graph::link` calls, duplicates included.
    struct SharedOwnerWork {
        owner_parts: usize,
        owner_part_most: usize,
        links: usize,
        replayed: usize,
    }
    fn shared_owner_work(name: &str, size: usize, main: &str) -> SharedOwnerWork {
        let main = format!("export {{}};\n{main}");
        generated(name, size, &main, |solver, graph| {
            assert!(
                graph.boundaries.is_empty(),
                "{name}: solving made a boundary"
            );
            SharedOwnerWork {
                owner_parts: solver.watches.counts.owner_parts,
                owner_part_most: most_owner_part_runs(&solver, graph, Allocation::ClassPrototype),
                links: graph.escape_counts.link_calls,
                replayed: solver.watches.counts.replayed,
            }
        })
    }
    /// `receivers` instances `i0`, `i1`, … of one class whose prototype has
    /// `fields` methods `m0`, `m1`, …, and a getter `g` that returns its
    /// receiver; `o` holds every instance. `key` is `"m0"` or `"m1"`, a
    /// dynamic key. In an async function, `x` receives `o`'s instances
    /// through one `await`, and `access` follows. A resolution is decided only after public changes are
    /// processed, so the instances reach the prototype after its
    /// definitions. Before V4p-1 a definition processed later replayed every
    /// lookup already watching every name of the prototype, once per
    /// receiver; now no public change runs a lookup again.
    fn shared_prototype(receivers: usize, fields: usize, access: &str) -> String {
        let mut main = String::from("let key = \"m0\";\nkey = \"m1\";\nclass Shape {\n");
        main.push_str("  get g(): any { return this; }\n");
        for field in 0..fields {
            main.push_str(&format!("  m{field}() {{ return {field}; }}\n"));
        }
        main.push_str("}\nlet o: any = {};\n");
        for receiver in 0..receivers {
            main.push_str(&format!(
                "const i{receiver} = new Shape();\no = i{receiver};\n"
            ));
        }
        main.push_str("async function pass(v: any) { return v; }\nasync function late() {\n  const x = await pass(o);\n");
        main.push_str(access);
        main.push_str("}\nlate();\n");
        main
    }
    /// The most runs of one owner part on an `owner` allocation.
    fn most_owner_part_runs(solver: &Solver, graph: &Graph, owner: Allocation) -> usize {
        solver
            .watches
            .owner_part_runs
            .iter()
            .filter(|((_, origin), _)| graph.allocations.get(origin) == Some(&owner))
            .map(|(_, &runs)| runs)
            .max()
            .unwrap_or(0)
    }
    /// The shared-prototype shape: counted owner parts and `Graph::link`
    /// calls linear in receivers plus fields as both grow together, so not
    /// in their product; and owner part runs per `(operation, owner)` that do
    /// not grow with the receivers at a fixed number of fields.
    fn assert_owner_part_once(name: &str, access: &str) {
        let together: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| shared_owner_work(name, size, &shared_prototype(size, size, access)))
            .collect();
        for (size, work) in scaling_sizes().iter().zip(&together) {
            // Watch replays (escapes and relinks only since V4p-1) are
            // printed only.
            eprintln!(
                "{name} at {size} receivers and fields: owner parts {}, most runs of one \
                 prototype owner part {}, link calls {}, watch replays {}",
                work.owner_parts, work.owner_part_most, work.links, work.replayed
            );
        }
        let values =
            |of: fn(&SharedOwnerWork) -> usize| together.iter().map(of).collect::<Vec<_>>();
        assert_linear(
            &format!("{name} owner parts"),
            &scaling_sizes(),
            &values(|w| w.owner_parts),
        );
        assert_linear(
            &format!("{name} link calls"),
            &scaling_sizes(),
            &values(|w| w.links),
        );
        let most: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                shared_owner_work(
                    name,
                    size,
                    &shared_prototype(size, scaling_sizes()[0], access),
                )
                .owner_part_most
            })
            .collect();
        assert!(
            most.windows(2).all(|pair| pair[0] == pair[1]),
            "{name}: runs of one owner part grew with the receivers: {most:?}"
        );
    }
    /// Sources of the binding `name` in the shared-prototype shape at the
    /// first size, each as its site kind and name.
    fn shared_sources(access: &str, name: &str) -> (Vec<(String, Option<String>)>, Vec<String>) {
        let main = format!("export {{}};\n{}", shared_prototype(4, 4, access));
        generated("shared sources", 4, &main, |_, graph| {
            let (results, unknowns) =
                search_binding(graph, name, crate::value_flow::Direction::Sources);
            let mut sites: Vec<_> = results
                .into_iter()
                .map(|result| (result.site.kind, result.site.name))
                .collect();
            sites.sort();
            let mut reasons: Vec<_> = unknowns.into_iter().map(|u| u.reason).collect();
            reasons.sort();
            (sites, reasons)
        })
    }
    fn sites(kinds: &[(&str, usize)]) -> Vec<(String, Option<String>)> {
        let mut sites: Vec<_> = kinds
            .iter()
            .flat_map(|&(kind, count)| std::iter::repeat_n((kind.to_string(), None), count))
            .collect();
        sites.sort();
        sites
    }

    /// The counted work of a generated project of `files` under `config`,
    /// which solving must leave without a boundary.
    fn files_owner_work(
        name: &str,
        size: usize,
        config: &str,
        files: &[(&str, String)],
        owner: Allocation,
    ) -> SharedOwnerWork {
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files(name, size, config, &files, |solver, graph| {
            assert!(
                graph.boundaries.is_empty(),
                "{name}: solving made a boundary"
            );
            SharedOwnerWork {
                owner_parts: solver.watches.counts.owner_parts,
                owner_part_most: most_owner_part_runs(&solver, graph, owner),
                links: graph.escape_counts.link_calls,
                replayed: solver.watches.counts.replayed,
            }
        })
    }
    /// Counted owner parts and link calls of `input(receivers, fields)`
    /// linear as receivers and fields double together, and the most runs of
    /// one owner part on an `owner` allocation the same for every number of
    /// receivers at a fixed number of fields.
    fn assert_files_linear(
        name: &str,
        config: &str,
        owner: Allocation,
        input: impl Fn(usize, usize) -> Vec<(&'static str, String)>,
    ) {
        let work: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| files_owner_work(name, size, config, &input(size, size), owner))
            .collect();
        for (size, work) in scaling_sizes().iter().zip(&work) {
            eprintln!(
                "{name} at {size} receivers and fields: owner parts {}, link calls {}, \
                 watch replays {}",
                work.owner_parts, work.links, work.replayed
            );
        }
        let values = |of: fn(&SharedOwnerWork) -> usize| work.iter().map(of).collect::<Vec<_>>();
        assert_linear(
            &format!("{name} owner parts"),
            &scaling_sizes(),
            &values(|w| w.owner_parts),
        );
        assert_linear(
            &format!("{name} link calls"),
            &scaling_sizes(),
            &values(|w| w.links),
        );
        let most: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                files_owner_work(name, size, config, &input(size, scaling_sizes()[0]), owner)
                    .owner_part_most
            })
            .collect();
        assert!(
            most[0] > 0 && most.windows(2).all(|pair| pair[0] == pair[1]),
            "{name}: runs of one owner part grew with the receivers: {most:?}"
        );
    }
    /// Sources of the binding `name` in a generated project, each as its
    /// site kind, and the reasons of its unknowns, both sorted.
    fn files_sources(
        config: &str,
        files: &[(&str, String)],
        name: &str,
    ) -> (Vec<String>, Vec<String>) {
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files("files sources", 4, config, &files, |_, graph| {
            let (results, unknowns) =
                search_binding(graph, name, crate::value_flow::Direction::Sources);
            let mut kinds: Vec<_> = results.into_iter().map(|r| r.site.kind).collect();
            kinds.sort();
            let mut reasons: Vec<_> = unknowns.into_iter().map(|u| u.reason).collect();
            reasons.sort();
            (kinds, reasons)
        })
    }

    #[test]
    fn a_direct_and_an_inherited_read_of_a_json_value_share_its_reads() {
        // One read operation visits the JSON value as its own receiver and
        // through one object whose prototype it is. Only the identity edge
        // differs: the field, unknown-key and built-in reads run once, so
        // skipping finds work to skip, and the graph is the one running every
        // owner part gives.
        let main = "import data from \"./data.json\";\nfunction read(x: any) { return x.toString; }\nconst direct = read(data);\nconst inherited = read({ __proto__: data });\nlet key = \"a\";\nkey = \"b\";\nfunction any(x: any) { return x[key]; }\nconst anyDirect = any(data);\nconst anyInherited = any({ __proto__: data });\nexport {};\n";
        let files = [("main.ts", main), ("data.json", "{ \"a\": 1, \"b\": 2 }\n")];
        let solve = |every| {
            generated_files_with(
                "json direct",
                0,
                JSON_PROTOTYPE,
                &files,
                every,
                |solver, graph| {
                    let answers: Vec<_> = ["direct", "inherited", "anyDirect", "anyInherited"]
                        .iter()
                        .map(|name| {
                            let (results, unknowns) =
                                search_binding(graph, name, crate::value_flow::Direction::Sources);
                            let kinds: Vec<_> = results.into_iter().map(|r| r.site.kind).collect();
                            let reasons: Vec<_> = unknowns.into_iter().map(|u| u.reason).collect();
                            (kinds, reasons)
                        })
                        .collect();
                    (
                        solver.watches.counts.owner_parts,
                        graph.escape_counts.link_calls,
                        fingerprint(graph),
                        answers,
                    )
                },
            )
        };
        let (parts, links, skipped, answers) = solve(false);
        let (every_parts, every_links, all, _) = solve(true);
        eprintln!("owner parts {parts} of {every_parts}, link calls {links} of {every_links}");
        assert!(parts < every_parts && links < every_links);
        assert!(skipped == all, "skipping changed the graph");
        // Row 25: each read yields the value and the built-in member.
        for (kinds, reasons) in answers {
            assert_eq!(kinds, ["json_module"]);
            assert_eq!(reasons, ["external_code"]);
        }
    }

    const STATIC_ACCESSORS: &str = r#"{"compilerOptions":{"noLib":true,"target":"ES2021","module":"ESNext","strict":true},"files":["main.ts"]}"#;
    /// `receivers` derived classes of one base with `fields` initialized
    /// static auto-accessors `a0`, `a1`, …, whose transformed backing is fixed
    /// to the base; `x` receives every derived class through one `await`
    /// and reads `x[key]`, `key` being `"a0"` or `"a1"`.
    fn static_accessors(receivers: usize, fields: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export {};\nlet key = \"a0\";\nkey = \"a1\";\nclass Base {\n");
        for field in 0..fields {
            main.push_str(&format!("  static accessor a{field} = {{ v: {field} }};\n"));
        }
        main.push_str("}\nlet o: any = {};\n");
        for receiver in 0..receivers {
            main.push_str(&format!(
                "class D{receiver} extends Base {{}}\no = D{receiver};\n"
            ));
        }
        main.push_str("async function pass(v: any) { return v; }\nasync function late() {\n  const x = await pass(o);\n  const d = x[key];\n}\nlate();\n");
        vec![("main.ts", main)]
    }

    #[test]
    fn derived_classes_reading_fixed_static_accessors_link_each_backing_once() {
        let _sizes = below_half_limit();
        assert_files_linear(
            "fixed static accessors",
            STATIC_ACCESSORS,
            Allocation::Class,
            static_accessors,
        );
        // Every accessor's value, from its backing on the base, beside the
        // classes' other own properties and the built-in member.
        let (kinds, reasons) = files_sources(STATIC_ACCESSORS, &static_accessors(4, 4), "d");
        assert_eq!(
            kinds
                .iter()
                .filter(|kind| *kind == "object_literal")
                .count(),
            4,
            "{kinds:?}"
        );
        assert_eq!(reasons, ["external_code"]);
    }

    const JSON_PROTOTYPE: &str = r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true,"resolveJsonModule":true},"files":["main.ts"]}"#;
    /// `receivers` objects `{ __proto__: data }` sharing one JSON value with
    /// `fields` fields `a0`, `a1`, … as prototype, all held by `x` beside the
    /// value itself, and an exact read `x.a0` and a dynamic read `x[key]`.
    fn json_prototype(receivers: usize, fields: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from(
            "import data from \"./data.json\";\nlet key = \"a0\";\nkey = \"a1\";\nlet x: any = data;\n",
        );
        for _ in 0..receivers {
            main.push_str("x = { __proto__: data };\n");
        }
        main.push_str("const d = x.a0;\nconst e = x[key];\nexport {};\n");
        let fields: Vec<_> = (0..fields)
            .map(|field| format!("\"a{field}\": {field}"))
            .collect();
        vec![
            ("main.ts", main),
            ("data.json", format!("{{ {} }}\n", fields.join(", "))),
        ]
    }

    #[test]
    fn objects_sharing_a_json_prototype_read_it_once_per_operation() {
        let _sizes = below_limit();
        assert_files_linear(
            "json prototype",
            JSON_PROTOTYPE,
            Allocation::Json,
            json_prototype,
        );
        // Row 25: a read of a JSON value yields the value; a dynamic one also
        // the built-in member.
        let files = json_prototype(4, 4);
        assert_eq!(
            files_sources(JSON_PROTOTYPE, &files, "d"),
            (vec!["json_module".to_string()], vec![])
        );
        assert_eq!(
            files_sources(JSON_PROTOTYPE, &files, "e"),
            (
                vec!["json_module".to_string()],
                vec!["external_code".to_string()]
            )
        );
    }

    #[test]
    fn many_receivers_of_one_prototype_run_its_dynamic_read_once_per_field() {
        let _sizes = below_half_limit();
        let access = "  const d = x[key];\n";
        assert_owner_part_once("shared dynamic read", access);
        // Each method, the constructor, the getter's receivers and the
        // built-in member.
        let (sources, reasons) = shared_sources(access, "d");
        assert_eq!(
            sources,
            sites(&[("class", 1), ("function", 4), ("instance", 4)])
        );
        assert_eq!(reasons, ["external_code"]);
    }

    #[test]
    fn many_receivers_of_one_prototype_run_its_exact_read_once() {
        let _sizes = below_limit();
        let access = "  const d = x.m0;\n";
        assert_owner_part_once("shared exact read", access);
        let (sources, reasons) = shared_sources(access, "d");
        assert_eq!(sources, sites(&[("function", 1)]));
        assert!(reasons.is_empty(), "{reasons:?}");
    }

    /// A store `store` of `v` through `x`, whose storage under `key` (None:
    /// the unknown-key field) must hold `v` on every instance, as its own
    /// data, and not on the shared prototype. Reads `r0` and `r1` of two
    /// receivers then find their method and `v`.
    fn assert_stored_per_receiver(store: &str, key: Option<&str>) {
        let access = format!(
            "  const w = {{ stored: 1 }};\n  {store}\n  const r0 = i0.m0;\n  const r1 = i1.m1;\n"
        );
        assert_owner_part_once(store, &access);
        let main = format!("export {{}};\n{}", shared_prototype(4, 4, &access));
        generated("stored per receiver", 4, &main, |_, graph| {
            let binding = (0..graph.nodes.len())
                .find(|&node| {
                    let site = graph.site(node);
                    site.kind == "variable" && site.name.as_deref() == Some("w")
                })
                .expect("binding w");
            let stored: Vec<_> = graph.values[binding].iter().collect();
            assert_eq!(stored.len(), 1, "{store}: w holds {stored:?}");
            let key = key.map(Key::from);
            let holds = |owner: Id| {
                graph
                    .existing_storage(owner, key.as_ref())
                    .is_some_and(|slot| graph.values[slot].contains(stored[0]))
            };
            let instances: Vec<_> = (0..graph.nodes.len())
                .filter(|&node| graph.site(node).kind == "instance")
                .collect();
            assert_eq!(instances.len(), 4, "{store}");
            for &instance in &instances {
                assert!(holds(instance), "{store}: instance {instance} lacks w");
            }
            let prototypes: Vec<_> = graph
                .allocations
                .iter()
                .filter(|(_, kind)| **kind == Allocation::ClassPrototype)
                .map(|(&owner, _)| owner)
                .collect();
            assert_eq!(prototypes.len(), 1, "{store}");
            assert!(!holds(prototypes[0]), "{store}: the prototype holds w");
        });
        for read in ["r0", "r1"] {
            let (sources, reasons) = shared_sources(&access, read);
            assert_eq!(
                sources,
                sites(&[("function", 1), ("object_literal", 1)]),
                "{read}"
            );
            assert!(reasons.is_empty(), "{read}: {reasons:?}");
        }
    }

    #[test]
    fn many_receivers_of_one_prototype_store_dynamically_each_into_its_own_storage() {
        let _sizes = below_limit();
        assert_stored_per_receiver("x[key] = w;", None);
    }

    #[test]
    fn many_receivers_of_one_prototype_store_exactly_each_into_its_own_storage() {
        let _sizes = below_limit();
        assert_stored_per_receiver("x.m0 = w; x.m1 = w;", Some("m0"));
    }

    #[test]
    fn a_getter_on_a_shared_prototype_is_called_once_per_receiver() {
        let _sizes = below_limit();
        let access = "  const d = x.g;\n";
        assert_owner_part_once("shared getter", access);
        let calls: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                let main = format!(
                    "export {{}};\n{}",
                    shared_prototype(size, scaling_sizes()[0], access)
                );
                generated("shared getter calls", size, &main, |solver, _| {
                    solver.implicit.len()
                })
            })
            .collect();
        assert_eq!(calls, scaling_sizes(), "one getter call per receiver");
        let (sources, reasons) = shared_sources(access, "d");
        assert_eq!(sources, sites(&[("instance", 4)]));
        assert!(reasons.is_empty(), "{reasons:?}");
    }

    /// The counted work of a dynamic-key lookup's key walk
    /// (`Solver::dynamic_access`): keys visited on an owner, the names its
    /// walks examined to choose their children, the exact child accesses
    /// they started, and the accessor calls made.
    struct WalkWork {
        key_visits: usize,
        names_examined: usize,
        child_accesses: usize,
        accessor_calls: usize,
    }
    fn walk_work(name: &str, size: usize, main: &str) -> WalkWork {
        let main = format!("export {{}};\n{main}");
        generated(name, size, &main, |solver, graph| {
            assert!(
                graph.boundaries.is_empty(),
                "{name}: solving made a boundary"
            );
            WalkWork {
                key_visits: solver.watches.counts.key_visits,
                names_examined: solver.watches.counts.walk_names_examined,
                child_accesses: solver.watches.counts.child_accesses,
                accessor_calls: solver.implicit.len(),
            }
        })
    }
    /// `receivers` objects `r0`, `r1`, … whose prototypes are `owners`
    /// objects `s0`, `s1`, … in turn (`r{i}` is `{ __proto__: s{i % owners} }`),
    /// each owner with `fields` data fields `a0`, `a1`, … holding an object,
    /// and with `getter`, also a getter `g` that returns its receiver. `o`
    /// holds every receiver. In an async function, `x` receives them through
    /// one `await`, so after the owners' definitions, and `access` follows,
    /// under the dynamic key `key`, `"a0"` or `"a1"`.
    fn shared_owners(
        receivers: usize,
        owners: usize,
        fields: usize,
        getter: bool,
        access: &str,
    ) -> String {
        shared_owners_with(receivers, owners, fields, getter, false, access)
    }
    /// The same; with `direct`, `o` also holds each owner itself, so the
    /// access visits each owner as its own receiver beside the inherited
    /// visits.
    fn shared_owners_with(
        receivers: usize,
        owners: usize,
        fields: usize,
        getter: bool,
        direct: bool,
        access: &str,
    ) -> String {
        let mut main = String::from("let key = \"a0\";\nkey = \"a1\";\n");
        for owner in 0..owners {
            main.push_str(&format!("const s{owner} = {{\n"));
            if getter {
                main.push_str("  get g(): any { return this; },\n");
            }
            for field in 0..fields {
                main.push_str(&format!("  a{field}: {{ v: {field} }},\n"));
            }
            main.push_str("};\n");
        }
        main.push_str("let o: any = {};\n");
        if direct {
            for owner in 0..owners {
                main.push_str(&format!("o = s{owner};\n"));
            }
        }
        for receiver in 0..receivers {
            main.push_str(&format!(
                "const r{receiver} = {{ __proto__: s{} }};\no = r{receiver};\n",
                receiver % owners
            ));
        }
        main.push_str("async function pass(v: any) { return v; }\nasync function late() {\n  const x = await pass(o);\n");
        main.push_str(access);
        main.push_str("}\nlate();\n");
        main
    }
    /// Counted names examined, key visits and child accesses of
    /// `input(receivers, fields)` linear as receivers and fields double
    /// together, as receivers double at a fixed number of fields, and as
    /// fields double at a fixed number of receivers. A walk examines an
    /// owner's names once per operation and owner. A data key has no child
    /// (V4p-1): without an accessor (`getter`) key visits and child accesses
    /// are none at every size.
    fn assert_walk_linear(name: &str, getter: bool, input: impl Fn(usize, usize) -> String) {
        let fixed = scaling_sizes()[0];
        for (shape, sizes) in [
            ("together", scaling_sizes().map(|size| (size, size))),
            ("receivers", scaling_sizes().map(|size| (size, fixed))),
            ("fields", scaling_sizes().map(|size| (fixed, size))),
        ] {
            let work: Vec<_> = sizes
                .iter()
                .map(|&(receivers, fields)| walk_work(name, receivers, &input(receivers, fields)))
                .collect();
            let label = format!("{name}, {shape}");
            let names: Vec<_> = work.iter().map(|w| w.names_examined).collect();
            let visits: Vec<_> = work.iter().map(|w| w.key_visits).collect();
            let children: Vec<_> = work.iter().map(|w| w.child_accesses).collect();
            eprintln!(
                "{label}: names examined {names:?}, key visits {visits:?}, child accesses {children:?}"
            );
            assert_linear(
                &format!("{label}: names examined"),
                &scaling_sizes(),
                &names,
            );
            if getter {
                assert_linear(&format!("{label}: key visits"), &scaling_sizes(), &visits);
                assert_linear(
                    &format!("{label}: child accesses"),
                    &scaling_sizes(),
                    &children,
                );
            } else {
                assert_eq!(visits, [0; 3], "{label}: key visits");
                assert_eq!(children, [0; 3], "{label}: child accesses");
            }
        }
    }
    /// Sources of the binding `name` in `main`, each as its site kind and
    /// line, and the reasons of its unknowns, both sorted.
    fn walk_sources(main: &str, name: &str) -> (Vec<(String, usize)>, Vec<String>) {
        let main = format!("export {{}};\n{main}");
        generated("walk sources", 4, &main, |_, graph| {
            let (results, unknowns) =
                search_binding(graph, name, crate::value_flow::Direction::Sources);
            let mut sites: Vec<_> = results
                .into_iter()
                .map(|r| (r.site.kind, r.site.location.start.line))
                .collect();
            sites.sort();
            let mut reasons: Vec<_> = unknowns.into_iter().map(|u| u.reason).collect();
            reasons.sort();
            (sites, reasons)
        })
    }
    /// The 1-based lines of `main`, as `walk_sources` reports them, that
    /// start with each of `prefixes`.
    fn lines_of(main: &str, prefixes: &[String]) -> Vec<usize> {
        prefixes
            .iter()
            .map(|prefix| {
                main.lines()
                    .position(|text| text.trim_start().starts_with(prefix.as_str()))
                    .unwrap_or_else(|| panic!("no line {prefix}"))
                    + 2
            })
            .collect()
    }
    /// The lines of the field values `a{field}` of every owner.
    fn field_lines(main: &str, fields: usize) -> Vec<(String, usize)> {
        let mut lines = Vec::new();
        for (index, text) in main.lines().enumerate() {
            for field in 0..fields {
                if text.trim_start().starts_with(&format!("a{field}: ")) {
                    lines.push(("object_literal".to_string(), index + 2));
                }
            }
        }
        lines
    }
    /// After a dynamic store `x[key] = w` in `main`, every receiver `r{i}`
    /// holds `w` in its own unknown-key storage. An owner `s{j}` holds it
    /// exactly when `x` also holds the owner itself (`direct`).
    fn assert_stored_on_receivers(main: &str, receivers: usize, owners: usize, direct: bool) {
        let main = format!("export {{}};\n{main}");
        generated("stored on receivers", receivers, &main, |_, graph| {
            let binding = |name: &str| {
                (0..graph.nodes.len())
                    .find(|&node| {
                        let site = graph.site(node);
                        site.kind == "variable" && site.name.as_deref() == Some(name)
                    })
                    .unwrap_or_else(|| panic!("binding {name}"))
            };
            let only = |name: &str| {
                let values: Vec<_> = graph.values[binding(name)].iter().collect();
                assert_eq!(values.len(), 1, "{name} holds {values:?}");
                values[0]
            };
            let stored = only("w");
            let holds = |owner: Id| {
                graph
                    .existing_storage(owner, None)
                    .is_some_and(|slot| graph.values[slot].contains(stored))
            };
            for receiver in 0..receivers {
                assert!(holds(only(&format!("r{receiver}"))), "r{receiver} lacks w");
            }
            for owner in 0..owners {
                let held = holds(only(&format!("s{owner}")));
                if direct {
                    assert!(held, "s{owner}, itself a receiver, lacks w");
                } else {
                    assert!(!held, "s{owner} holds w");
                }
            }
        });
    }

    #[test]
    fn receivers_of_one_shared_owner_read_its_data_keys_once_per_operation() {
        let _sizes = below_limit();
        let access = "  const d = x[key];\n";
        assert_walk_linear("one owner read", false, |receivers, fields| {
            shared_owners(receivers, 1, fields, false, access)
        });
        // Each field's value and the built-in member.
        let main = shared_owners(4, 1, 4, false, access);
        assert_eq!(
            walk_sources(&main, "d"),
            (field_lines(&main, 4), vec!["external_code".to_string()])
        );
    }

    #[test]
    fn receivers_of_distinct_owners_read_each_owners_data_keys_once_per_operation() {
        let _sizes = below_limit();
        let access = "  const d = x[key];\n";
        assert_walk_linear("four owners read", false, |receivers, fields| {
            shared_owners_with(receivers, 4, fields, false, true, access)
        });
        let main = shared_owners(4, 2, 4, false, access);
        let (sources, reasons) = walk_sources(&main, "d");
        assert_eq!(sources, field_lines(&main, 4));
        assert_eq!(sources.len(), 8);
        assert_eq!(reasons, ["external_code"]);
    }

    #[test]
    fn receivers_of_one_shared_owner_store_dynamically_without_visiting_its_data_keys() {
        let _sizes = below_limit();
        let access = "  const w = { stored: 1 };\n  x[key] = w;\n";
        assert_walk_linear("one owner store", false, |receivers, fields| {
            shared_owners(receivers, 1, fields, false, access)
        });
        assert_stored_on_receivers(&shared_owners(4, 1, 4, false, access), 4, 1, false);
    }

    #[test]
    fn receivers_of_distinct_owners_store_dynamically_without_visiting_their_data_keys() {
        let _sizes = below_limit();
        let access = "  const w = { stored: 1 };\n  x[key] = w;\n";
        assert_walk_linear("four owners store", false, |receivers, fields| {
            shared_owners_with(receivers, 4, fields, false, true, access)
        });
        assert_stored_on_receivers(
            &shared_owners_with(8, 4, 4, false, true, access),
            8,
            4,
            true,
        );
    }

    #[test]
    fn a_getter_beside_shared_data_keys_is_called_once_per_receiver_without_visiting_them() {
        let _sizes = below_limit();
        let access = "  const d = x[key];\n";
        assert_walk_linear(
            "shared getter beside data keys",
            true,
            |receivers, fields| shared_owners(receivers, 1, fields, true, access),
        );
        // Each further receiver costs the same whatever the number of data
        // fields: the getter's key and one call, never a visit of a data
        // key.
        let mut added = Vec::new();
        for fields in [scaling_sizes()[0], scaling_sizes()[1]] {
            let work: Vec<_> = [scaling_sizes()[0], scaling_sizes()[1]]
                .iter()
                .map(|&receivers| {
                    walk_work(
                        "getter per receiver",
                        receivers,
                        &shared_owners(receivers, 1, fields, true, access),
                    )
                })
                .collect();
            for (receivers, work) in [scaling_sizes()[0], scaling_sizes()[1]].iter().zip(&work) {
                eprintln!(
                    "getter per receiver at {receivers} receivers and {fields} fields: key \
                     visits {}, child accesses {}, accessor calls {}",
                    work.key_visits, work.child_accesses, work.accessor_calls
                );
                assert_eq!(
                    work.accessor_calls, *receivers,
                    "one getter call per receiver"
                );
            }
            added.push((
                work[1].key_visits - work[0].key_visits,
                work[1].child_accesses - work[0].child_accesses,
            ));
        }
        assert_eq!(
            added[0],
            added[1],
            "the cost of {} more receivers grew with the fields: {added:?}",
            scaling_sizes()[0]
        );
        // The getter's receivers, each field's value and the built-in member.
        let main = shared_owners(4, 1, 4, true, access);
        let receivers: Vec<_> = (0..4).map(|r| format!("const r{r} = ")).collect();
        let mut expected = field_lines(&main, 4);
        expected.extend(
            lines_of(&main, &receivers)
                .into_iter()
                .map(|line| ("object_literal".to_string(), line)),
        );
        expected.sort();
        assert_eq!(
            walk_sources(&main, "d"),
            (expected, vec!["external_code".to_string()])
        );
    }

    #[test]
    fn a_direct_and_an_inherited_visit_of_an_owner_walk_its_data_keys_once() {
        // Each owner is visited as its own receiver, then as the prototype
        // of the receivers. Neither kind of visit walks a data key (V4p-1),
        // so holding the owners as receivers too costs the same at 64 and at
        // 128 fields.
        let access = "  const d = x[key];\n";
        let extra: Vec<_> = [scaling_sizes()[0], scaling_sizes()[1]]
            .iter()
            .map(|&fields| {
                let work = |direct| {
                    walk_work(
                        "direct and inherited",
                        fields,
                        &shared_owners_with(scaling_sizes()[0], 4, fields, false, direct, access),
                    )
                };
                let (inherited, both) = (work(false), work(true));
                eprintln!(
                    "direct and inherited at {fields} fields: child accesses {} inherited \
                     only, {} with the owners as receivers",
                    inherited.child_accesses, both.child_accesses
                );
                both.child_accesses - inherited.child_accesses
            })
            .collect();
        assert_eq!(
            extra[0], extra[1],
            "the owners' own visits walked their keys again"
        );
        // Each owner also reads its own fields.
        let main = shared_owners_with(4, 2, 4, false, true, access);
        let (sources, reasons) = walk_sources(&main, "d");
        assert_eq!(sources, field_lines(&main, 4));
        assert_eq!(reasons, ["external_code"]);
    }

    /// Two distinct async functions. Every call of one async function shares
    /// its result, so a value awaited through `later` alone arrives in the
    /// same round as `x`; awaited through these in turn, it arrives after.
    const LATER: &str = "async function l1(v: any) { return v; }\nasync function l2(v: any) { return v; }\nasync function l3(v: any) { return v; }\n";

    /// The one-owner shape at four fields, where `t` receives the owner
    /// through two distinct async functions and stores `fields` new data
    /// fields `b0`, `b1`, … on it in one wave. The scaling and fingerprint
    /// tests that use it count, or require, visits that find those names
    /// after the owner's first walk.
    fn late_owner_stores(receivers: usize, fields: usize) -> String {
        let mut late = String::from("  const d = x[key];\n  const t = await l2(await l1(s0));\n");
        for field in 0..fields {
            late.push_str(&format!("  t.b{field} = {{ late: {field} }};\n"));
        }
        format!("{LATER}{}", shared_owners(receivers, 1, 4, false, &late))
    }

    /// The one origin the binding `name` holds.
    fn only_binding(graph: &Graph, name: &str) -> Id {
        let slot = (0..graph.nodes.len())
            .find(|&node| {
                let site = graph.site(node);
                site.kind == "variable" && site.name.as_deref() == Some(name)
            })
            .unwrap_or_else(|| panic!("binding {name}"));
        let values: Vec<_> = graph.values[slot].iter().collect();
        assert_eq!(values.len(), 1, "{name} holds {values:?}");
        values[0]
    }
    /// The one class of a program.
    fn only_class(graph: &Graph) -> Id {
        let classes: Vec<_> = (0..graph.nodes.len())
            .filter(|node| graph.allocations.get(node) == Some(&Allocation::Class))
            .collect();
        assert_eq!(classes.len(), 1, "classes {classes:?}");
        classes[0]
    }
    /// Whether the dynamic operation at `line` (as `lines_of` counts it)
    /// first visited `owner` before `key` was one of its own properties,
    /// and `key` is one now.
    fn visited_before(solver: &Solver, graph: &Graph, line: usize, owner: Id, key: &str) -> bool {
        #[allow(clippy::iter_over_hash_type, reason = "a search for one pair")]
        let first = solver
            .watches
            .counts
            .first_visit_names
            .iter()
            .find(|&(&(property, visited), _)| {
                visited == owner
                    && graph.properties[property].key.is_none()
                    && graph.properties[property].location.start.line == line
            })
            .map(|(_, names)| names.clone());
        first.is_some_and(|names| !names.contains(key))
            && graph.own_property(owner, &Key::from(key))
    }

    /// The one-owner shape at four receivers and four fields, whose owner
    /// gains `member` under the key `h`, which arrives through three
    /// distinct async functions. The tests that use it require a visit of
    /// the dynamic read's or store's walk that finds the name after the
    /// owner's first walk. The key `key` may also be `"h"`; the setter, if
    /// any, records its receiver in `seen`.
    fn late_owner_member(member: &str) -> String {
        let access = "  const d = x[key];\n  const w = { stored: 1 };\n  x[key] = w;\n  H = await l3(await l2(await l1(\"h\")));\n";
        format!(
            "let H: any;\nlet seen: any;\n{LATER}{}",
            shared_owners(4, 1, 4, false, access)
                .replace("key = \"a1\";\n", "key = \"a1\";\nkey = \"h\";\n")
                .replace("const s0 = {\n", &format!("const s0 = {{\n{member}"))
        )
    }

    #[test]
    fn a_data_field_defined_on_a_shared_owner_after_its_receivers_reaches_their_dynamic_accesses() {
        let main = late_owner_member("  [H]: { late: 1 },\n");
        // The late field's value beside the others, `w` from each receiver's
        // own unknown-key storage, and the built-in member.
        let mut expected = field_lines(&main, 4);
        expected.extend(
            lines_of(&main, &["[H]: ".to_string(), "const w = ".to_string()])
                .into_iter()
                .map(|line| ("object_literal".to_string(), line)),
        );
        expected.sort();
        assert_eq!(
            walk_sources(&main, "d"),
            (expected, vec!["external_code".to_string()])
        );
        // The store still creates on every receiver, not on the owner.
        assert_stored_on_receivers(&main, 4, 1, false);
        let read = lines_of(&main, &["const d = x[key]".to_string()])[0];
        let main = format!("export {{}};\n{main}");
        generated("late data field", 4, &main, |solver, graph| {
            assert!(graph.boundaries.is_empty());
            // The dynamic read first visited the owner before `h` was one of
            // its own properties.
            let owner = only_binding(graph, "s0");
            assert!(
                visited_before(&solver, graph, read, owner, "h"),
                "the field was defined before the read's first visit"
            );
        });
    }

    /// The declarations of `count` distinct external functions `x0`, `x1`,
    /// …, each called once by the shapes below. A module, so no binding is
    /// script-global; one use per declaration, so no use's unknown reaches
    /// another use.
    fn external_functions(count: usize) -> String {
        let mut main = String::from("export {};\n");
        for index in 0..count {
            main.push_str(&format!(
                "declare function x{index}(value: unknown): void;\n"
            ));
        }
        main
    }

    fn escaping_chain(size: usize) -> String {
        // Shape L10 (docs/value-flow-uncertainty-design.md, section 6): a
        // chain of `size` objects linked by `next`, whose root is passed to
        // `size` external calls. Linking every object of the chain to every
        // call's unknown is quadratic; chained hubs link each (holder, held)
        // pair once.
        let mut main = external_functions(size);
        main.push_str(&format!("const o{size} = {{ leaf: 0 }};\n"));
        for index in (0..size).rev() {
            main.push_str(&format!("const o{index} = {{ next: o{} }};\n", index + 1));
        }
        for index in 0..size {
            main.push_str(&format!("x{index}(o0);\n"));
        }
        main
    }

    #[test]
    fn a_chain_escaping_at_many_calls_links_each_holder_once_in_linear_work() {
        assert_linear_escape("escaping chain", escaping_chain);
    }

    fn escaping_methods(size: usize) -> String {
        // Shape L11: one container with `size` object-valued fields, each
        // holding a method, passed to `size` external calls. Entering every
        // method at every call is quadratic; each method is entered once,
        // through its own hubs.
        let mut main = external_functions(size);
        main.push_str("const container = {\n");
        for index in 0..size {
            main.push_str(&format!(
                "  f{index}: {{ m(p{index}: unknown) {{ return p{index}; }} }},\n"
            ));
        }
        main.push_str("};\n");
        for index in 0..size {
            main.push_str(&format!("x{index}(container);\n"));
        }
        main
    }

    #[test]
    fn a_container_of_methods_escaping_at_many_calls_enters_each_method_once_in_linear_work() {
        assert_linear_escape("escaping methods", escaping_methods);
    }

    /// `count` objects whose built-in `toString` reads are exits that are not
    /// boundaries, each stored into once with `argument`.
    fn builtin_exits(count: usize, argument: &str) -> (String, String) {
        let (mut objects, mut stores) = (String::from("export {};\n"), String::new());
        for index in 0..count {
            objects.push_str(&format!("const b{index} = {{ a: {index} }};\n"));
            stores.push_str(&format!("(b{index}.toString as any).keep = {argument};\n"));
        }
        (objects, stores)
    }

    #[test]
    fn a_chain_escaping_at_many_builtin_reads_links_each_holder_once_in_linear_work() {
        // L10 over exits that are not boundaries: the chain's root is stored
        // into `size` built-in member reads. Exchanging every object of the
        // chain with every read is quadratic; the hubs link each pair once.
        // Before V4a2, R8 also joined each store's boundary to every public
        // property read.
        let input = |size| {
            let (mut main, stores) = builtin_exits(size, "o0");
            main.push_str(&format!("const o{size} = {{ leaf: 0 }};\n"));
            for index in (0..size).rev() {
                main.push_str(&format!("const o{index} = {{ next: o{} }};\n", index + 1));
            }
            main.push_str(&stores);
            main
        };
        assert_linear_escape("chain at built-in reads", input);
    }

    #[test]
    fn methods_escaping_at_many_builtin_reads_enter_each_method_once_in_linear_work() {
        // L11 over exits that are not boundaries: each method's entry makes
        // the reads boundaries, and each method is entered once.
        let input = |size| {
            let (mut main, stores) = builtin_exits(size, "container");
            main.push_str("const container = {\n");
            for index in 0..size {
                main.push_str(&format!(
                    "  f{index}: {{ m(p{index}: unknown) {{ return p{index}; }} }},\n"
                ));
            }
            main.push_str("};\n");
            main.push_str(&stores);
            main
        };
        assert_linear_escape("methods at built-in reads", input);
    }

    #[test]
    fn an_alias_of_many_escaped_routes_handlers_links_each_handler_once_in_linear_work() {
        // `routes` escapes at one call; `routes[name].handler` reads every
        // route's handler, and the read's slot holds the marker. Linking
        // every handler in that slot as held by every route is routes ×
        // handlers; each route links its own handler once.
        let input = |size| {
            let mut main = String::from(
                "export {};\ndeclare function register(v: unknown): void;\nconst routes: any = {\n",
            );
            for index in 0..size {
                main.push_str(&format!(
                    "  r{index}: {{ handler() {{ return {index}; }} }},\n"
                ));
            }
            main.push_str(
                "};\nregister(routes);\nfunction dispatch(name: string) { const route = routes[name]; return route.handler; }\nconst v = dispatch(\"r0\");\nconst w = dispatch(\"r1\");\n",
            );
            main
        };
        // Its worklist steps grew quadratically until a dynamic read walked
        // an owner's keys once per operation and owner: each replay of the
        // read walked every key again (dynamic-walk evidence).
        assert_linear_escape_work("alias of routes", input, true);
    }

    /// Search work for `--sources` of the binding `name` in a generated
    /// input: nodes taken from the queue and edges examined.
    fn search_work(label: &str, size: usize, main: &str, name: &str) -> usize {
        generated(label, size, main, |_, graph| {
            let root = (0..graph.nodes.len())
                .find(|&node| {
                    let site = graph.site(node);
                    site.kind == "variable" && site.name.as_deref() == Some(name)
                })
                .expect("binding slot");
            let mut work = 0;
            super::super::search::search_counted(
                graph,
                root,
                crate::value_flow::Direction::Sources,
                &Control::new(Limits::default(), None),
                &mut work,
            )
            .unwrap();
            work
        })
    }

    /// Work includes summary entries, indexed dispatches and continuations
    /// joined, as well as the queue and actual graph edges. Each generated
    /// program must also produce the selected call's single, exact origin.
    fn matching_scale(label: &str, body: impl Fn(usize) -> String) {
        let sizes = [16, 32, 64];
        let counts: Vec<_> = sizes.iter().map(|&size| {
            let main = format!("export {{}};\nconst x = 'x';\nconst y = 'y';\n{}\nconst chosen = f0(x);\nconst other = f0(y);", body(size));
            generated(label, size, &main, |_, graph| {
                let root = (0..graph.nodes.len()).find(|&n| graph.kind(n) == "variable" && graph.site(n).name.as_deref() == Some("chosen")).expect("chosen");
                let mut work = 0;
                let (results, unknowns) = super::super::search::search_counted(graph, root,
                    crate::value_flow::Direction::Sources, &Control::new(Limits::default(), None), &mut work).unwrap();
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{label} at {size}");
                assert_eq!(results[0].site.location.start.line, 2);
                work
            })
        }).collect();
        assert_linear(label, &sizes, &counts);
    }

    #[test]
    fn matching_many_calls_of_one_wrapper_is_linear() {
        matching_scale("matching sites", |n| {
            let mut body = String::from("function f0(v) { return v; }\n");
            for i in 0..n {
                body.push_str(&format!("const unused{i} = f0({i});\n"));
            }
            body
        });
    }

    #[test]
    fn matching_nested_wrappers_is_linear() {
        matching_scale("matching chain", |n| {
            let mut body = format!("function f{n}(v) {{ return v; }}\n");
            for i in 0..n {
                body.push_str(&format!("function f{i}(v) {{ return f{}(v); }}\n", i + 1));
            }
            body
        });
    }

    #[test]
    fn matching_mutually_recursive_wrappers_is_linear() {
        matching_scale("matching recursion", |n| {
            let mut body = String::from("function f0(v) { return true ? v : f1(v); }\n");
            for i in 1..n {
                body.push_str(&format!(
                    "function f{i}(v) {{ return f{}(v); }}\n",
                    (i + 1) % n
                ));
            }
            body
        });
    }

    /// A chain of `size` objects escaping at one call, which `cur` walks: it
    /// holds every object and every object's marker.
    fn traversed_chain(size: usize) -> String {
        {
            let mut main = String::from("export {};\ndeclare function ext(v: unknown): void;\n");
            main.push_str(&format!("const o{size} = {{ leaf: 0 }};\n"));
            for index in (0..size).rev() {
                main.push_str(&format!("const o{index} = {{ next: o{} }};\n", index + 1));
            }
            main.push_str("ext(o0);\nlet cur: any = o0;\ncur = cur.next;\nconst v = cur;\n");
            main
        }
    }

    #[test]
    fn a_traversed_escaped_chain_is_linked_in_linear_work() {
        assert_linear_escape("traversed chain", traversed_chain);
    }

    #[test]
    fn a_traversed_escaped_chain_is_searched_in_linear_work() {
        // `--sources` of `v` reaches every field through hub chains: each
        // hub must be expanded once per search, not once per node beside it.
        let work: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| search_work("traversed-search", size, &traversed_chain(size), "v"))
            .collect();
        assert_linear("traversed chain search", &scaling_sizes(), &work);
    }

    /// One value is held by `size` escaped routes, so a read of it through
    /// any route held `size` markers keyed by (hub, reason), and so did each
    /// of `size` aliases it passes through: inclusions grew as aliases ×
    /// routes (docs/value-flow-v4a1-evidence.md, "Markers keyed by hub and
    /// reason"). One marker per reason per slot (V4b) makes them linear.
    #[test]
    fn a_value_shared_by_many_escaped_routes_through_many_aliases_is_linear_work() {
        let input = |size| {
            let mut main = String::from(
                "export {};\ndeclare function register(v: unknown): void;\nconst shared = { s: 1 };\nconst routes: any = {\n",
            );
            for index in 0..size {
                main.push_str(&format!("  r{index}: {{ v: shared }},\n"));
            }
            main.push_str(
                "};\nregister(routes);\nlet key = \"r0\";\nkey = \"r1\";\nconst a0 = routes[key].v;\n",
            );
            for index in 1..size {
                main.push_str(&format!("const a{index} = a{};\n", index - 1));
            }
            main
        };
        // Its worklist steps are linear since the dynamic read's walk was
        // shared, as in the alias-of-routes shape.
        assert_linear_escape_work("shared value through aliases", input, true);
    }

    #[test]
    fn repeated_solves_create_the_same_graph_in_the_same_order() {
        // Three or more entries for each ordered container whose order once
        // followed hash order: pending writes (a widened key on classes),
        // pending private reads, implicit-undefined private receivers,
        // pending auto-accessor backing, nullish references and the derived
        // classes of one base. Every collection and solve draws new hash keys,
        // so with three entries an unordered site agrees by chance on all 16
        // runs with probability about (1/6)^15.
        let mut main =
            String::from("let kw = \"name\";\nkw = \"length\";\nclass Base { static s = {}; }\n");
        for index in 0..3 {
            main.push_str(&format!(
                "class C{index} {{}}\n(C{index} as any)[kw] = {index};\n\
                 class P{index} {{ #x = {index}; static read(o: any) {{ return o.#x; }} }}\nP{index}.read({{}});\n\
                 class Q{index} {{ #x = {index}; static read(o?: any) {{ return o.#x; }} }}\nQ{index}.read();\n\
                 class B{index} {{ accessor a = {index}; }}\nconst b{index} = (B{index}.prototype as any).a;\n\
                 const n{index}: any = null;\nconst r{index} = n{index}.x;\n\
                 class D{index} extends Base {{}}\nconst d{index} = D{index}.s;\n"
            ));
        }
        let (_, first) = solved("repeated", 0, &main, false);
        for run in 1..16 {
            let (_, again) = solved("repeated", run, &main, false);
            if again != first {
                let line = first
                    .lines()
                    .zip(again.lines())
                    .position(|(a, b)| a != b)
                    .unwrap_or(0);
                panic!(
                    "run {run} differs from run 0 at fingerprint line {line}:\n{}\n{}",
                    first.lines().nth(line).unwrap_or(""),
                    again.lines().nth(line).unwrap_or("")
                );
            }
        }
    }

    #[test]
    fn skipping_repeated_owner_parts_creates_the_same_graph_in_the_same_order() {
        // An owner part a receiver skips, and a dynamic key a further
        // receiver does not visit, would only have found existing edges and
        // records: running every one of them, and walking every key for every
        // receiver, gives the same nodes, edges, values and boundaries in the
        // same order. The inputs reach
        // shared owners through every access kind, on escaped owners too.
        let shapes = [
            "  const d = x[key];\n",
            "  const d = x.m0;\n  const e = x.g;\n",
            "  const v = { stored: 1 };\n  x[key] = v;\n  x.m1 = v;\n  const r0 = i0.m0;\n",
            // An escaped prototype: lookups through `o`, whose instances do
            // not reach `x`, as a thenable lookup on them reaches external
            // code.
            "  const d = o[key];\n  const e = o.m0;\n  o.m2 = { s: 1 };\n  o[key] = { t: 1 };\n  inspect(Shape.prototype);\n",
            "  const d = o.m0;\n  const e = o.g;\n  inspect(Shape.prototype);\n  inspect(i1);\n",
        ];
        let config = r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#;
        let main = |text: String| (config, vec![("main.ts", text)]);
        let mut inputs: Vec<(&str, Vec<(&'static str, String)>)> = shapes
            .iter()
            .map(|access| {
                main(format!(
                    "export {{}};\ndeclare function inspect(v: unknown): void;\n{}",
                    shared_prototype(6, 5, access)
                ))
            })
            .collect();
        inputs.push(main(PRODUCERS.replace("KEY", "k")));
        // A JSON value shared as a prototype, and static auto-accessors whose
        // backing is fixed to their base.
        inputs.push((JSON_PROTOTYPE, json_prototype(6, 5)));
        inputs.push((STATIC_ACCESSORS, static_accessors(6, 5)));
        // One computed access reaches an escaped object as an inherited
        // candidate, as the receiver itself, then as an inherited candidate
        // again, and a string's built-in members.
        inputs.push(main(
            "export {};\ndeclare function inspect(v: unknown): void;\nconst p: any = { a: 1 };\ninspect(p);\nconst q1: any = { __proto__: p };\nconst q2: any = { __proto__: p };\nlet x: any = q1;\nx = p;\nx = q2;\nx = \"text\";\nx = \"more\";\nconst k = \"a\";\nconst d = x[k];\nx[k] = { s: 1 };\nconst n = x.length;\n".to_string(),
        ));
        // A getter defined on a shared prototype after its receivers' reads.
        inputs.push(main(format!(
            "export {{}};\nlet H: any;\nasync function later(v: any) {{ return v; }}\n{}",
            shared_prototype(
                6,
                5,
                "  const d = x.h;\n  H = await later(await later(await later(\"h\")));\n"
            )
            .replace(
                "  get g(): any { return this; }\n",
                "  get g(): any { return this; }\n  get [H](): any { return this; }\n",
            )
        )));
        // Dynamic reads and stores of receivers sharing owners with data
        // keys and a getter; the same with a data field and with accessors
        // defined on the shared owner after the receivers arrived; and an
        // escaped shared owner with a prototype of its own, which each
        // data key's child walks for one receiver (`Solver::dynamic_access`).
        let dynamic = "  const d = x[key];\n  const w = { stored: 1 };\n  x[key] = w;\n";
        inputs.push(main(format!(
            "export {{}};\n{}",
            shared_owners(6, 2, 5, true, dynamic)
        )));
        for member in [
            "  [H]: { late: 1 },\n",
            "  get [H](): any { return this; },\n  set [H](v: any) { seen = this; },\n",
        ] {
            inputs.push(main(format!("export {{}};\n{}", late_owner_member(member))));
        }
        inputs.push(main(format!(
            "export {{}};\ndeclare function inspect(v: unknown): void;\nconst base = {{ b0: {{ b: 0 }}, a1: {{ b: 1 }} }};\n{}",
            shared_owners(6, 2, 5, true, &format!("{dynamic}  inspect(s0);\n"))
                .replace("const s0 = {\n", "const s0 = {\n  __proto__: base,\n")
        )));
        // One visit finds twelve new names at once, gained as `b0` … `b11`,
        // which is not their key order (`b10` sorts before `b2`): their
        // children are made in key order, as walking every key did.
        inputs.push(main(format!("export {{}};\n{}", late_owner_stores(6, 12))));
        for (index, (config, files)) in inputs.iter().enumerate() {
            let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
            let solve = |every| {
                generated_files_with(
                    "owner parts",
                    index,
                    config,
                    &files,
                    every,
                    |solver, graph| {
                        // The operations in creation order, so that the
                        // children a walk makes are numbered as before.
                        let operations: Vec<_> =
                            graph.properties.iter().map(|p| p.key.clone()).collect();
                        (
                            solver.watches.counts.owner_parts,
                            format!("{}\noperations {operations:?}", fingerprint(graph)),
                        )
                    },
                )
            };
            let ((skipping, skipped), (every, all)) = (solve(false), solve(true));
            eprintln!("input {index}: owner parts {skipping} run, {every} without skipping");
            assert!(skipping < every, "input {index}: no owner part was skipped");
            if skipped != all {
                let line = skipped
                    .lines()
                    .zip(all.lines())
                    .position(|(a, b)| a != b)
                    .unwrap_or(0);
                panic!(
                    "input {index} differs at fingerprint line {line}:\n{}\n{}",
                    skipped.lines().nth(line).unwrap_or(""),
                    all.lines().nth(line).unwrap_or("")
                );
            }
        }
    }

    /// Finding, not fixed (docs/value-flow-determinism-evidence.md): each
    /// `finish_descriptors` pass rescans every pending entry and property, and
    /// a chain of private stores to an undefined receiver adds one pass per
    /// link. `P{i}.f` stores `P{i+1}.f` into the effect of its own store, so
    /// `P{i+1}.f` is entered only by the propagation after that pass. Run with
    /// `--ignored` to reproduce the counts.
    #[test]
    #[ignore = "finding: finish_descriptors passes grow with a chain of private stores"]
    fn chained_private_stores_finish_in_linear_work() {
        let input = |size: usize| {
            let mut main = String::new();
            for index in 0..size {
                let next = if index + 1 < size {
                    format!("P{}.f", index + 1)
                } else {
                    "0".to_string()
                };
                main.push_str(&format!(
                    "class P{index} {{ #x: any; static f() {{ let u: any; u.#x = {next}; }} }}\n"
                ));
            }
            main.push_str("P0.f();\n");
            main
        };
        let (mut rounds, mut examined) = (vec![], vec![]);
        for size in scaling_sizes() {
            let (solver, made) = generated("chained", size, &input(size), |solver, graph| {
                let made = (0..graph.nodes.len())
                    .filter_map(|node| graph.node_unknown(node))
                    .filter(|unknown| {
                        unknown.message
                            == "private receiver is implicit undefined; runtime throwing is not modeled"
                    })
                    .count();
                (solver, made)
            });
            assert_eq!(made, size, "every link is entered");
            rounds.push(solver.finish_counts.descriptor_rounds);
            examined.push(solver.finish_counts.descriptor_examined);
        }
        eprintln!(
            "chained private stores: sizes {:?}, passes {rounds:?}",
            scaling_sizes()
        );
        assert_linear(
            "chained finish_descriptors examined",
            &scaling_sizes(),
            &examined,
        );
    }

    /// Run a generated multi-file input at each of `SIZES` and return its
    /// counted work. `answer` reports the stated answer term of each graph.
    fn files_work(
        name: &str,
        input: impl Fn(usize) -> Vec<(&'static str, String)>,
        answer: impl Fn(&Graph) -> usize + Sync,
    ) -> Vec<(EscapeWork, usize)> {
        scaling_sizes()
            .iter()
            .map(|&size| {
                let files = input(size);
                let (config, files) = files.split_first().unwrap();
                let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
                generated_files(name, size, &config.1, &files, |solver, graph| {
                    assert!(!graph.boundaries.is_empty(), "{name}: no external code");
                    (
                        EscapeWork {
                            links: graph.escape_counts.links,
                            inclusions: graph.values.iter().map(ValueSet::len).sum::<usize>(),
                            edges: graph.edges.len(),
                            steps: solver.work,
                            replayed: solver.watches.counts.replayed,
                        },
                        answer(graph),
                    )
                })
            })
            .collect()
    }
    /// Linear counted work of a generated multi-file input.
    fn assert_linear_files(name: &str, input: impl Fn(usize) -> Vec<(&'static str, String)>) {
        let counts: Vec<_> = files_work(name, input, |_| 0)
            .into_iter()
            .map(|(work, _)| work)
            .collect();
        assert_linear_counts(name, &counts, true);
    }
    /// Sources or sinks of the binding `name` in a solved graph.
    fn search_binding(
        graph: &Graph,
        name: &str,
        direction: crate::value_flow::Direction,
    ) -> (
        Vec<crate::value_flow::Relationship>,
        Vec<crate::value_flow::Unknown>,
    ) {
        let root = (0..graph.nodes.len())
            .find(|&node| {
                let site = graph.site(node);
                site.kind == "variable" && site.name.as_deref() == Some(name)
            })
            .unwrap_or_else(|| panic!("binding slot {name}"));
        super::super::search::search(
            graph,
            root,
            direction,
            &Control::new(Limits::default(), None),
        )
        .unwrap()
    }
    /// The answer of a generated multi-file input at the first size.
    fn answer_files<R: Send>(
        name: &str,
        files: Vec<(&'static str, String)>,
        inspect: impl FnOnce(&Graph) -> R + Send,
    ) -> R {
        let (config, files) = files.split_first().unwrap();
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files(name, scaling_sizes()[0], &config.1, &files, |_, graph| {
            inspect(graph)
        })
    }
    /// `v0` of the unrelated reads module is the literal, `complete`.
    fn assert_reads_complete(graph: &Graph) {
        let (results, unknowns) =
            search_binding(graph, "v0", crate::value_flow::Direction::Sources);
        assert!(unknowns.is_empty(), "{unknowns:?}");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].site.kind, "literal");
    }
    const NO_LIB_MODULES: &str = r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true}}"#;
    /// `size` unrelated reads `o.a` of an object no other file reaches, in a
    /// module of their own.
    fn unrelated_reads(size: usize) -> (&'static str, String) {
        let mut reads = String::from("const o = { a: 1, b: 2 };\n");
        for index in 0..size {
            reads.push_str(&format!("export const v{index} = o.a;\n"));
        }
        ("reads.ts", reads)
    }

    /// L5 with decorated classes (design section 6): `size` decorated classes,
    /// each constructed and its method called, beside `size` unrelated reads.
    /// Each class is one domain at its decorator: a constant number of
    /// escapes per class.
    fn decorated_classes_beside_unrelated_reads(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from(
            "declare function ext(x: unknown): void;\next({ e: 1 });\nfunction track(_v: unknown, _c: unknown) {}\n",
        );
        for index in 0..size {
            main.push_str(&format!(
                "class W{index} {{ @track field = {{ f: {index} }}; m(x: any) {{ return x; }} }}\nexport const w{index} = new W{index}();\nw{index}.m({{ m: {index} }});\n"
            ));
        }
        vec![
            ("tsconfig.json", NO_LIB_MODULES.to_string()),
            ("main.ts", main),
            unrelated_reads(size),
        ]
    }

    #[test]
    fn decorated_classes_beside_unrelated_reads_are_linear_work_and_leave_reads_complete() {
        assert_linear_files(
            "decorated classes",
            decorated_classes_beside_unrelated_reads,
        );
        answer_files(
            "decorated-classes-answer",
            decorated_classes_beside_unrelated_reads(scaling_sizes()[0]),
            assert_reads_complete,
        );
    }

    /// L9 (design section 6): `size` non-literal imports and `size` modules
    /// exporting distinct names, each import's result read for one name.
    /// With `shared`, every module exports the same name `k` and every read
    /// takes it: the answer term *A* = Σ_k M_k · r_k is then `size` × `size`.
    fn non_literal_imports(size: usize, shared: bool) -> Vec<(&'static str, String)> {
        let mut files = vec![("tsconfig.json", NO_LIB_MODULES.to_string())];
        let mut main = String::from("declare const spec: string;\n");
        for index in 0..size {
            let name = if shared {
                "k".to_string()
            } else {
                format!("k{index}")
            };
            main.push_str(&format!(
                "export const r{index} = (await import(spec)).{name};\n"
            ));
        }
        files.push(("main.ts", main));
        files.push(unrelated_reads(size));
        for index in 0..size {
            let name = if shared {
                "k".to_string()
            } else {
                format!("k{index}")
            };
            let file: &'static str = Box::leak(format!("m{index}.ts").into_boxed_str());
            files.push((file, format!("export const {name} = {{ k: {index} }};\n")));
        }
        files
    }
    /// The answer term *A*: the summed answer sizes of the reads of `k`, the
    /// modules' exports each read's value holds.
    fn shared_answer_term(graph: &Graph) -> usize {
        graph
            .properties
            .iter()
            .filter(|property| property.key.as_ref().is_some_and(|key| key.is_text("k")))
            .map(|property| {
                graph.values[property.value]
                    .iter()
                    .filter(|&origin| graph.node_unknown(origin).is_none())
                    .count()
            })
            .sum()
    }

    #[test]
    fn non_literal_imports_of_distinct_names_are_linear_work() {
        assert_linear_files("non-literal imports", |size| {
            non_literal_imports(size, false)
        });
        // A read of one name reports the one module exporting it, beside the
        // import's own unknown and the read's (a read of an external value);
        // unrelated reads stay complete.
        answer_files(
            "non-literal-imports-answer",
            non_literal_imports(scaling_sizes()[0], false),
            |graph| {
                let (results, unknowns) =
                    search_binding(graph, "r0", crate::value_flow::Direction::Sources);
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.location.file, "m0.ts");
                assert_eq!(unknowns.len(), 2, "{unknowns:?}");
                assert!(
                    unknowns
                        .iter()
                        .all(|unknown| unknown.reason == "external_code")
                );
                assert!(
                    unknowns
                        .iter()
                        .any(|unknown| unknown.message.starts_with("a non-literal dynamic import")),
                    "{unknowns:?}"
                );
                assert_reads_complete(graph);
            },
        );
    }

    #[test]
    fn non_literal_imports_of_one_shared_name_cost_their_answer_term() {
        // The design's stated exception (section 6, L9): *M* modules sharing
        // a name read *m* times cost the answers' size *A* = *M* · *m*: each
        // read's value holds every module's export (and, as a read of an
        // external value, hands each to its own unknown). Every count is
        // O(*A* + *n*): its ratio to *A* + *n* does not grow with the size.
        let work = files_work(
            "shared-name imports",
            |size| non_literal_imports(size, true),
            shared_answer_term,
        );
        for ((_, answer), &size) in work.iter().zip(&scaling_sizes()) {
            assert_eq!(*answer, size * size, "A = M · m");
        }
        type Measure = (&'static str, fn(&EscapeWork) -> usize);
        let measures: [Measure; 5] = [
            ("escape links", |w| w.links),
            ("value inclusions", |w| w.inclusions),
            ("total edges", |w| w.edges),
            ("worklist steps", |w| w.steps),
            ("watch replays", |w| w.replayed),
        ];
        for (label, of) in measures {
            let ratios: Vec<f64> = work
                .iter()
                .zip(&scaling_sizes())
                .map(|((w, answer), &size)| of(w) as f64 / (answer + size) as f64)
                .collect();
            eprintln!("shared-name imports {label}: per (A + n) {ratios:?}");
            for step in 1..ratios.len() {
                assert!(
                    ratios[step] <= ratios[step - 1] * 1.125,
                    "shared-name imports {label}: work grew faster than A + n: {ratios:?}"
                );
            }
        }
        answer_files(
            "shared-name-imports-answer",
            non_literal_imports(scaling_sizes()[0], true),
            |graph| {
                let (results, _) =
                    search_binding(graph, "r0", crate::value_flow::Direction::Sources);
                assert_eq!(results.len(), scaling_sizes()[0]);
            },
        );
    }

    /// One project and solve per size. Each module keeps the lexical scope of
    /// its standalone shape. Only L4 is a script. L9 sees all their exports
    /// but reads its own distinct k0..kN names.
    #[test]
    fn combined_unknown_table_shapes_are_linear() {
        let _sizes = below_limit();
        assert_linear_files("combined L1-L13", |size| {
            let mut files = non_literal_imports(size, false);
            files[0].1 = r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true,"jsx":"react-jsx","jsxImportSource":"ext","moduleDetection":"legacy"}}"#.to_owned();
            files.extend([
                ("unrelated.ts", unrelated_calls_and_reads(size)),
                ("fields.ts", escaping_object_fields(size)),
                ("callbacks.ts", retained_callbacks(size)),
                ("script.ts", shared_script_bindings(size)),
                ("generators.ts", deferred_calls_beside_unrelated_reads(size)),
                ("exceptions.ts", exception_chain(size)),
                ("throwing.ts", throwing_callees(size)),
                ("catching.ts", catching_callers(size)),
                ("async.ts", async_chain(size)),
                ("iterations.ts", array_iterations(size)),
                ("instances.ts", escaped_prototype_reads(size)),
                ("chain.ts", escaping_chain(size)),
                ("methods.ts", escaping_methods(size)),
            ]);
            for (name, generated) in [
                (
                    "decorators.ts",
                    decorated_classes_beside_unrelated_reads(size),
                ),
                ("environments.ts", eval_environments(size)),
            ] {
                for (path, source) in generated {
                    if path == "main.ts" {
                        files.push((name, source));
                    }
                }
            }
            for (path, source) in jsx_elements_beside_unrelated_reads(size) {
                if !matches!(path, "tsconfig.json" | "main.ts") {
                    files.push((path, source));
                }
            }
            files
        });
    }

    /// L9 again with literal imports (V4d, design section 6): `size`
    /// literal `import()` calls, each of its own module exporting a distinct
    /// name, each awaited and read for that name. Each import is one
    /// `async_result` with one resolution site, and each namespace one field.
    fn literal_imports(size: usize) -> Vec<(&'static str, String)> {
        let mut files = vec![("tsconfig.json", NO_LIB_MODULES.to_string())];
        let mut main = String::from("declare function ext(x: unknown): void;\next(0);\n");
        for index in 0..size {
            main.push_str(&format!(
                "export const r{index} = (await import(\"./m{index}\")).k{index};\n"
            ));
        }
        files.push(("main.ts", main));
        files.push(unrelated_reads(size));
        for index in 0..size {
            let file: &'static str = Box::leak(format!("m{index}.ts").into_boxed_str());
            files.push((file, format!("export const k{index} = {{ k: {index} }};\n")));
        }
        files
    }

    #[test]
    fn literal_imports_of_distinct_modules_are_linear_work() {
        assert_linear_files("literal imports", literal_imports);
        // The stated answer at one size: a read of one import's name is that
        // module's export, `complete`; unrelated reads stay complete.
        answer_files(
            "literal-imports-answer",
            literal_imports(scaling_sizes()[0]),
            |graph| {
                let (results, unknowns) =
                    search_binding(graph, "r0", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                assert_eq!(results[0].site.location.file, "m0.ts");
                assert_reads_complete(graph);
            },
        );
    }

    /// *M* modules re-exporting a chain (V4d, design section 6): module
    /// `m{i}` re-exports every name of `m{i+1}` (`export *`) and exports one
    /// of its own; the last exports `leaf`. `main` reads `leaf` through a
    /// namespace import and a named import of `m0`, whose namespace object
    /// has one field per name of the chain.
    fn re_export_chain(size: usize) -> Vec<(&'static str, String)> {
        let mut files = vec![("tsconfig.json", NO_LIB_MODULES.to_string())];
        files.push((
            "main.ts",
            "import * as ns from \"./m0\";\nimport { leaf } from \"./m0\";\ndeclare function ext(x: unknown): void;\next(0);\nexport const viaNamespace = ns.leaf;\nexport const viaName = leaf;\n"
                .to_string(),
        ));
        files.push(unrelated_reads(size));
        for index in 0..size {
            let file: &'static str = Box::leak(format!("m{index}.ts").into_boxed_str());
            let text = if index + 1 < size {
                format!(
                    "export * from \"./m{}\";\nexport const own{index} = {{ o: {index} }};\n",
                    index + 1
                )
            } else {
                "export const leaf = { leaf: 1 };\n".to_string()
            };
            files.push((file, text));
        }
        files
    }

    #[test]
    fn a_chain_of_re_exporting_modules_is_linear_work() {
        assert_linear_files("re-export chain", re_export_chain);
        // The stated answer at one size: both reads are the leaf literal of
        // the last module, `complete`.
        answer_files(
            "re-export-chain-answer",
            re_export_chain(scaling_sizes()[0]),
            |graph| {
                let last = format!("m{}.ts", scaling_sizes()[0] - 1);
                for name in ["viaNamespace", "viaName"] {
                    let (results, unknowns) =
                        search_binding(graph, name, crate::value_flow::Direction::Sources);
                    assert!(unknowns.is_empty(), "{name}: {unknowns:?}");
                    assert_eq!(results.len(), 1, "{name}: {results:?}");
                    assert_eq!(results[0].site.kind, "object_literal", "{name}");
                    assert_eq!(results[0].site.location.file, last, "{name}");
                }
                assert_reads_complete(graph);
            },
        );
    }

    /// L12 (design section 6): one function with `size` local bindings and
    /// `size` direct eval sites, and `size` nested blocks each holding a
    /// binding and an eval.
    fn eval_environments(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export function host(x: any) {\n");
        for index in 0..size {
            main.push_str(&format!("  let l{index} = {{ l: {index} }};\n"));
        }
        for index in 0..size {
            main.push_str(&format!("  eval(\"e{index}\");\n"));
        }
        for index in 0..size {
            main.push_str(&format!(
                "  {{ const inner{index} = {{ i: {index} }}; eval(\"in{index}\"); }}\n"
            ));
        }
        main.push_str("  return x;\n}\nhost({ h: 1 });\n");
        vec![
            ("tsconfig.json", NO_LIB_MODULES.to_string()),
            ("main.ts", main),
            unrelated_reads(size),
        ]
    }

    #[test]
    fn eval_environments_are_linear_work_and_stay_in_their_scopes() {
        assert_linear_files("eval environments", eval_environments);
        answer_files(
            "eval-environments-answer",
            eval_environments(scaling_sizes()[0]),
            |graph| {
                // A nested block's binding reaches its own block's eval only.
                let (_, unknowns) =
                    search_binding(graph, "inner0", crate::value_flow::Direction::Sinks);
                let evals: Vec<_> = unknowns
                    .iter()
                    .filter(|unknown| unknown.reason == "unsupported_semantic_form")
                    .collect();
                assert_eq!(evals.len(), 1, "{unknowns:?}");
                assert_reads_complete(graph);
            },
        );
    }

    /// L12's implicit bindings: one function with `size` direct eval sites,
    /// called with `size` distinct objects. Its `this`, all-arguments and
    /// `new.target` slots join the environment hubs once (row 19), so each
    /// argument escapes once, not at each eval.
    fn eval_implicit_bindings(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export const holder = {\n  host(...rest: any[]) {\n");
        for index in 0..size {
            main.push_str(&format!("    eval(\"e{index}\");\n"));
        }
        main.push_str("    return rest;\n  },\n};\n");
        for index in 0..size {
            main.push_str(&format!("holder.host({{ h: {index} }});\n"));
        }
        vec![
            ("tsconfig.json", NO_LIB_MODULES.to_string()),
            ("main.ts", main),
            unrelated_reads(size),
        ]
    }

    #[test]
    fn eval_implicit_bindings_are_linear_work() {
        assert_linear_files("eval implicit bindings", eval_implicit_bindings);
        answer_files(
            "eval-implicit-bindings-answer",
            eval_implicit_bindings(scaling_sizes()[0]),
            assert_reads_complete,
        );
    }

    /// L1 with every deferred family present (design section 6), each family
    /// `size` times in a module of its own beside `size` unrelated reads:
    /// V4b-1's solver-side families, V4b-2's facts-side families, JSX under a
    /// project factory, decorated classes, direct `eval`, literal and
    /// non-literal `import()`, namespace imports, `export default`, enums,
    /// instantiated namespaces, import attributes and rejected accessors.
    fn every_deferred_family(size: usize) -> Vec<(&'static str, String)> {
        let mut jsx = String::from(
            "/** @jsx h */\nimport { h } from \"./h\";\nconst Panel = (p: unknown) => null;\n",
        );
        let mut decorated = String::from("function track(_v: unknown, _c: unknown) {}\n");
        let mut eval = String::from("export function host(x: any) {\n");
        let mut modules = String::from(
            "import * as all from \"./target\";\nimport attributed from \"./target\" with { type: \"json\" };\ndeclare const spec: string;\nexport const whole = all;\nexport const viaAttributed = attributed;\n",
        );
        let mut files = Vec::new();
        for index in 0..size {
            jsx.push_str(&format!(
                "export const e{index} = <Panel a={{{{ a: {index} }}}}>{{{{ c: {index} }}}}</Panel>;\n"
            ));
            decorated.push_str(&format!(
                "class W{index} {{ @track field = {{ f: {index} }}; m(x: any) {{ return x; }} }}\nexport const w{index} = new W{index}();\nw{index}.m({{ m: {index} }});\n"
            ));
            eval.push_str(&format!(
                "  let l{index} = {{ l: {index} }};\n  eval(\"e{index}\");\n"
            ));
            modules.push_str(&format!(
                "export const dyn{index} = (await import(spec)).k{index};\n\
                 export const lit{index} = import(\"./target\");\n\
                 export const via{index} = all.t;\n\
                 export enum En{index} {{ A = {index}, B }}\n\
                 export namespace Ns{index} {{ export const n = {{ n: {index} }}; }}\n\
                 export const acc{index} = {{ get g(x: any) {{ return x; }} }};\n"
            ));
            // Row 25: each import of a JSON module binds its `json_module`
            // value (V4d). Imports are prepended.
            modules.insert_str(
                0,
                &format!("import json{index} from \"./data{index}.json\";\n"),
            );
            modules.push_str(&format!("export const jr{index} = json{index}.d;\n"));
            let file: &'static str = Box::leak(format!("data{index}.json").into_boxed_str());
            files.push((file, format!("{{ \"d\": {index} }}\n")));
        }
        eval.push_str("  return x;\n}\nhost({ h: 1 });\n");
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true,"jsx":"react","resolveJsonModule":true}}"#.to_string(),
            ),
            ("moved.ts", moved_families_beside_unrelated_reads(size)),
            ("facts.ts", facts_families_beside_unrelated_reads(size)),
            ("jsx.tsx", jsx),
            (
                "h.ts",
                "export function h(type: unknown, props: unknown, ...children: unknown[]) { const seen = props; return children; }\n".to_string(),
            ),
            ("decorated.ts", decorated),
            ("eval.ts", eval),
            ("modules.ts", modules),
            (
                "target.ts",
                "export const t = { t: 1 };\nexport default { d: 1 };\n".to_string(),
            ),
            unrelated_reads(size),
        ]
        .into_iter()
        .chain(files)
        .collect()
    }

    #[test]
    fn every_deferred_family_beside_unrelated_reads_is_linear_work_and_leaves_reads_complete() {
        assert_linear_files("every deferred family", every_deferred_family);
        answer_files(
            "every-deferred-family-answer",
            every_deferred_family(scaling_sizes()[0]),
            |graph| {
                // `v0` of each module of unrelated reads is its literal.
                assert_reads_complete(graph);
                let reads = (0..graph.nodes.len())
                    .filter(|&node| {
                        let site = graph.site(node);
                        site.kind == "variable" && site.name.as_deref() == Some("v0")
                    })
                    .count();
                assert_eq!(reads, 3, "moved.ts, facts.ts and reads.ts");
                // Row 25 (V4d): a JSON module's read is its `json_module`
                // value, `complete`.
                let (results, unknowns) =
                    search_binding(graph, "jr0", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "json_module");
                assert_eq!(results[0].site.location.file, "data0.json");
                for node in (0..graph.nodes.len()).filter(|&node| {
                    let site = graph.site(node);
                    site.kind == "variable" && site.name.as_deref() == Some("v0")
                }) {
                    let (results, unknowns) = super::super::search::search(
                        graph,
                        node,
                        crate::value_flow::Direction::Sources,
                        &Control::new(Limits::default(), None),
                    )
                    .unwrap();
                    assert!(unknowns.is_empty(), "{unknowns:?}");
                    assert_eq!(results.len(), 1);
                    assert_eq!(results[0].site.kind, "literal");
                }
            },
        );
    }

    /// L13 with the factories that emit other constructs: `size` elements
    /// each under a bare `eval`, `import` and `return` factory, beside `size`
    /// unrelated reads.
    fn construct_factories(size: usize) -> Vec<(&'static str, String)> {
        let mut eval = String::from("/** @jsx eval */\nconst Code: any = \"1\";\n");
        let mut import = String::from("/** @jsx import */\nconst Mod: any = \"./m.js\";\n");
        let mut ret = String::from("/** @jsx return */\nconst Panel = (p: unknown) => null;\n");
        for index in 0..size {
            eval.push_str(&format!(
                "export function e{index}() {{ <Code a={{{{ a: {index} }}}} />; }}\n"
            ));
            import.push_str(&format!(
                "export const i{index} = <Mod a={{{{ a: {index} }}}} />;\n"
            ));
            ret.push_str(&format!(
                "export function r{index}(): any {{ <Panel a={{{{ a: {index} }}}} />; }}\nr{index}();\n"
            ));
        }
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","moduleResolution":"bundler","strict":true,"jsx":"react"}}"#.to_string(),
            ),
            ("eval.tsx", eval),
            ("import.tsx", import),
            ("return.tsx", ret),
            unrelated_reads(size),
        ]
    }

    #[test]
    fn construct_factories_beside_unrelated_reads_are_linear_work_and_leave_reads_complete() {
        assert_linear_files("construct factories", construct_factories);
        answer_files(
            "construct-factories-answer",
            construct_factories(scaling_sizes()[0]),
            assert_reads_complete,
        );
    }

    /// V4e-1 (design section 6, "n nested patterns"): one object pattern
    /// nested `size` deep over an object literal nested as deep. Each level
    /// is a read of `a` with a default that does not apply (the literal
    /// defines `a`) and a rest of the level's other properties. A second
    /// pattern nested as deep destructures `{}`: each level's default
    /// applies, and is the next level's matched value, which lacks `a`, so
    /// each default applies only once the one above it has. Beside an
    /// external call. Each level's read, default decision and copy is one
    /// unit of work.
    fn nested_object_patterns(size: usize) -> Vec<(&'static str, String)> {
        let mut pattern = String::from("leaf");
        let mut literal = String::from("{ tag: 1 }");
        let mut chain = String::from("{ leaf2 = last }");
        for level in (0..size).rev() {
            pattern = format!("{{ a: {pattern} = d{level}, ...r{level} }}");
            literal = format!("{{ a: {literal}, b{level}: {{ b: {level} }} }}");
            chain = format!("{{ a: {chain} = d{level} }}");
        }
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        for level in 0..size {
            main.push_str(&format!("const d{level} = {{ d: {level} }};\n"));
        }
        main.push_str(&format!(
            "const {pattern} = {literal};\nconst got = leaf;\nconst kept = r0.b0;\nconst last = {{ last: 1 }};\nconst {chain} = {{}};\nconst got2 = leaf2;\n"
        ));
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }

    /// Nesting depths of `nested_object_patterns`: 256 levels exceed the
    /// parser's syntax nesting limit (1,024), so the shape doubles from 32.
    const NESTED: [usize; 3] = [32, 64, 128];

    #[test]
    fn nested_object_patterns_are_linear_work_and_read_their_leaf() {
        let name = "nested object patterns";
        let counts: Vec<EscapeWork> = NESTED
            .iter()
            .map(|&size| {
                let files = nested_object_patterns(size);
                let (config, files) = files.split_first().unwrap();
                let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
                generated_files(name, size, &config.1, &files, |solver, graph| {
                    assert!(!graph.boundaries.is_empty(), "{name}: no external code");
                    EscapeWork {
                        links: graph.escape_counts.links,
                        inclusions: graph.values.iter().map(ValueSet::len).sum::<usize>(),
                        edges: graph.edges.len(),
                        steps: solver.work,
                        replayed: solver.watches.counts.replayed,
                    }
                })
            })
            .collect();
        for (size, count) in NESTED.iter().zip(&counts) {
            eprintln!(
                "{name} at {size}: escape links {}, value inclusions {}, total edges {}, \
                 worklist steps {}, watch replays {}",
                count.links, count.inclusions, count.edges, count.steps, count.replayed
            );
        }
        for (label, of) in [
            (
                "value inclusions",
                (|c: &EscapeWork| c.inclusions) as fn(&EscapeWork) -> usize,
            ),
            ("total edges", |c| c.edges),
            ("worklist steps", |c| c.steps),
            ("watch replays", |c| c.replayed),
        ] {
            let values: Vec<_> = counts.iter().map(of).collect();
            if label != "watch replays" || values[0] > 0 {
                assert_linear(&format!("{name} {label}"), &NESTED, &values);
            } else {
                assert!(values.iter().all(|&v| v == 0), "{name} {label}: {values:?}");
            }
        }
        assert!(counts.iter().all(|count| count.links == 0), "no escape");
        let (config, files) = {
            let files = nested_object_patterns(NESTED[0]);
            let (config, files) = files.split_first().unwrap();
            (config.1.clone(), files.to_vec())
        };
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files(
            "nested-object-patterns-answer",
            NESTED[0],
            &config,
            &files,
            |_, graph| {
                // The innermost read gives the innermost literal: no default
                // applies, and nothing is unknown.
                let (results, unknowns) =
                    search_binding(graph, "got", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                assert_eq!(results[0].site.location.start.line, NESTED[0] + 4);
                // The outermost rest holds the level's other property.
                let (results, unknowns) =
                    search_binding(graph, "kept", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                // Every default of the chain applied: the innermost read
                // gives the last default.
                let (results, unknowns) =
                    search_binding(graph, "got2", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                assert_eq!(results[0].site.location.start.line, NESTED[0] + 7);
            },
        );
    }

    /// V4e-2: one flat array literal of `size` object literals destructured
    /// once, by a pattern with a hole, a default, a nested array and object
    /// pattern and a rest, and iterated by a `for … of` and a spread.
    fn flat_array_pattern(size: usize) -> Vec<(&'static str, String)> {
        let elements: Vec<String> = (0..size).map(|i| format!("{{ t: {i} }}")).collect();
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        main.push_str("const d = { d: 1 };\n");
        main.push_str(&format!("const list = [{}];\n", elements.join(", ")));
        main.push_str(
            "const [first, , second = d, ...rest] = list;\nconst got = rest[0];\nconst gotSecond = second;\nfor (const item of list) {\n  const looped = item;\n}\nconst copied = [...list];\nconst gotCopied = copied[0];\n",
        );
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }

    /// V4e-2: one array pattern nested `size` deep, each level an array
    /// pattern holding an object pattern with a default and a rest, and a
    /// second whose defaults apply in a chain.
    fn nested_array_patterns(size: usize) -> Vec<(&'static str, String)> {
        let mut pattern = String::from("leaf");
        let mut literal = String::from("{ tag: 1 }");
        let mut chain = String::from("[leaf2 = last]");
        for level in (0..size).rev() {
            pattern = format!("[{{ a: {pattern} }} = d{level}, ...r{level}]");
            literal = format!("[{{ a: {literal} }}]");
            chain = format!("[{chain} = e{level}]");
        }
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        for level in 0..size {
            main.push_str(&format!("const d{level} = {{ d: {level} }};\n"));
        }
        main.push_str(&format!(
            "const {pattern} = {literal};\nconst got = leaf;\nconst kept = r0[0];\nconst last = {{ last: 1 }};\n"
        ));
        for level in 0..size {
            main.push_str(&format!("const e{level}: any[] = [];\n"));
        }
        main.push_str(&format!("const {chain} = [];\nconst got2 = leaf2;\n"));
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }

    /// The counted work of `generated` over `NESTED`, printed, each count
    /// asserted linear.
    fn linear_pattern_work(name: &str, files: fn(usize) -> Vec<(&'static str, String)>) {
        let counted: Vec<(EscapeWork, usize)> = NESTED
            .iter()
            .map(|&size| {
                let files = files(size);
                let (config, files) = files.split_first().unwrap();
                let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
                generated_files(name, size, &config.1, &files, |solver, graph| {
                    (
                        EscapeWork {
                            links: graph.escape_counts.links,
                            inclusions: graph.values.iter().map(ValueSet::len).sum::<usize>(),
                            edges: graph.edges.len(),
                            steps: solver.work,
                            replayed: solver.watches.counts.replayed,
                        },
                        solver.default_work,
                    )
                })
            })
            .collect();
        // The default decisions' inspected edges (`may_yield_undefined`).
        let (counts, defaults): (Vec<EscapeWork>, Vec<usize>) = counted.into_iter().unzip();
        eprintln!("{name} default work: sizes {NESTED:?}, counts {defaults:?}");
        if defaults[0] > 0 {
            assert_linear(&format!("{name} default work"), &NESTED, &defaults);
        }
        for (size, count) in NESTED.iter().zip(&counts) {
            eprintln!(
                "{name} at {size}: escape links {}, value inclusions {}, total edges {}, \
                 worklist steps {}, watch replays {}",
                count.links, count.inclusions, count.edges, count.steps, count.replayed
            );
        }
        for (label, of) in [
            (
                "value inclusions",
                (|c: &EscapeWork| c.inclusions) as fn(&EscapeWork) -> usize,
            ),
            ("total edges", |c| c.edges),
            ("worklist steps", |c| c.steps),
            ("watch replays", |c| c.replayed),
        ] {
            let values: Vec<_> = counts.iter().map(of).collect();
            if label != "watch replays" || values[0] > 0 {
                assert_linear(&format!("{name} {label}"), &NESTED, &values);
            } else {
                assert!(values.iter().all(|&v| v == 0), "{name} {label}: {values:?}");
            }
        }
        assert!(counts.iter().all(|count| count.links == 0), "no escape");
    }

    #[test]
    fn a_flat_destructured_array_is_linear_work_and_yields_its_elements() {
        let name = "flat array pattern";
        linear_pattern_work(name, flat_array_pattern);
        let (config, files) = {
            let files = flat_array_pattern(NESTED[0]);
            let (config, files) = files.split_first().unwrap();
            (config.1.clone(), files.to_vec())
        };
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files(
            "flat-array-pattern-answer",
            NESTED[0],
            &config,
            &files,
            |_, graph| {
                // Every element reaches the rest, the loop and the copy. The
                // default does not apply: the literal defines every position
                // with an object literal.
                for root in ["got", "looped", "gotCopied", "gotSecond"] {
                    let (results, unknowns) =
                        search_binding(graph, root, crate::value_flow::Direction::Sources);
                    assert!(unknowns.is_empty(), "{root}: {unknowns:?}");
                    assert_eq!(results.len(), NESTED[0], "{root}: {results:?}");
                    assert!(
                        results
                            .iter()
                            .all(|r| r.site.kind == "object_literal"
                                && r.site.location.start.line == 5),
                        "{root}: {results:?}"
                    );
                }
            },
        );
    }

    #[test]
    fn nested_array_patterns_are_linear_work_and_read_their_leaf() {
        let name = "nested array patterns";
        linear_pattern_work(name, nested_array_patterns);
        let (config, files) = {
            let files = nested_array_patterns(NESTED[0]);
            let (config, files) = files.split_first().unwrap();
            (config.1.clone(), files.to_vec())
        };
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files(
            "nested-array-patterns-answer",
            NESTED[0],
            &config,
            &files,
            |_, graph| {
                // The innermost element gives the innermost literal: no default
                // applies, and nothing is unknown.
                let (results, unknowns) =
                    search_binding(graph, "got", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                assert_eq!(results[0].site.location.start.line, NESTED[0] + 4);
                // The outermost rest holds the outermost level's object.
                let (results, unknowns) =
                    search_binding(graph, "kept", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                // Every default of the chain applied: the innermost element
                // gives the last default.
                let (results, unknowns) =
                    search_binding(graph, "got2", crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{unknowns:?}");
                assert_eq!(results.len(), 1, "{results:?}");
                assert_eq!(results[0].site.kind, "object_literal");
                assert_eq!(results[0].site.location.start.line, NESTED[0] + 7);
            },
        );
    }

    /// V4h-1: `size` pushes of distinct objects into one array, then one
    /// `map` whose callback wraps each element, a `flatMap` and a `filter`
    /// of the result, and a loop over the array.
    fn pushes_then_map(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        main.push_str("const list: object[] = [];\n");
        for i in 0..size {
            main.push_str(&format!("list.push({{ t: {i} }});\n"));
        }
        main.push_str(
            "const mapped = list.map((item) => ({ w: item }));\nconst got = mapped[0];\nconst flat = mapped.flatMap((m) => [m]).filter((m) => m !== undefined);\nconst gotFlat = flat[0];\nfor (const each of list) {\n  const looped = each;\n}\n",
        );
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }
    /// V4h-1: a chain of `size` `map` calls, each on the array the one
    /// before returns, each with its own callback.
    fn chained_maps(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        main.push_str("const c0 = [{ tag: 1 }];\n");
        for i in 1..=size {
            main.push_str(&format!("const c{i} = c{}.map((v{i}) => v{i});\n", i - 1));
        }
        main.push_str(&format!("const got = c{size}[0];\n"));
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }
    /// V4h-3: a chain of `size` `reduce` calls, each on the array the one
    /// before returns as its accumulator, each with its own callback.
    fn chained_reduces(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        main.push_str("const c0 = [{ tag: 1 }];\n");
        for i in 1..=size {
            main.push_str(&format!(
                "const c{i} = c{p}.reduce((acc{i}, v{i}) => acc{i}, c{p});\n",
                p = i - 1
            ));
        }
        main.push_str(&format!("const got = c{size}[0];\n"));
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }
    /// V4h-3: `size` `sort` calls on one array, each with its own
    /// comparator reading both elements it is given.
    fn sorts_of_one_array(size: usize) -> Vec<(&'static str, String)> {
        let mut main = String::from("export {};\ndeclare function x(v: unknown): void;\nx(0);\n");
        main.push_str("const list = [{ tag: 1 }];\n");
        for i in 1..=size {
            main.push_str(&format!(
                "const s{i} = list.sort((a{i}, b{i}) => {{ const l{i} = a{i}; const r{i} = b{i}; return 0; }});\n"
            ));
        }
        main.push_str(&format!("const got = s{size}[0];\n"));
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }
    /// The answers of `files` at the first size: each root `complete`, with
    /// `count` object literals.
    fn assert_method_answers(
        name: &str,
        files: fn(usize) -> Vec<(&'static str, String)>,
        roots: &[(&str, usize)],
    ) {
        let files = files(NESTED[0]);
        let (config, files) = files.split_first().unwrap();
        let files: Vec<_> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
        generated_files(name, NESTED[0], &config.1, &files, |_, graph| {
            for &(root, count) in roots {
                let (results, unknowns) =
                    search_binding(graph, root, crate::value_flow::Direction::Sources);
                assert!(unknowns.is_empty(), "{root}: {unknowns:?}");
                assert_eq!(results.len(), count, "{root}: {results:?}");
                assert!(
                    results.iter().all(|r| r.site.kind == "object_literal"),
                    "{root}: {results:?}"
                );
            }
        });
    }

    #[test]
    fn pushes_into_one_array_then_a_map_are_linear_work() {
        let name = "pushes then map";
        linear_pattern_work(name, pushes_then_map);
        assert_method_answers(
            "pushes-then-map-answer",
            pushes_then_map,
            &[("got", 1), ("gotFlat", 1), ("looped", NESTED[0])],
        );
    }

    #[test]
    fn a_chain_of_maps_is_linear_work() {
        let name = "chained maps";
        linear_pattern_work(name, chained_maps);
        assert_method_answers("chained-maps-answer", chained_maps, &[("got", 1)]);
    }

    #[test]
    fn a_chain_of_reduces_is_linear_work() {
        linear_pattern_work("chained reduces", chained_reduces);
        assert_method_answers("chained-reduces-answer", chained_reduces, &[("got", 1)]);
    }

    #[test]
    fn sorts_of_one_array_with_their_comparators_are_linear_work() {
        linear_pattern_work("sorts of one array", sorts_of_one_array);
        assert_method_answers(
            "sorts-answer",
            sorts_of_one_array,
            &[("got", 1), ("l1", 1), ("r1", 1)],
        );
    }

    fn collection_program(body: String) -> Vec<(&'static str, String)> {
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"target":"ESNext","lib":["esnext"],"module":"ESNext"}}"#
                    .into(),
            ),
            ("main.ts", format!("export {{}};\n{body}")),
        ]
    }

    fn set_then_get_and_iterate(size: usize) -> Vec<(&'static str, String)> {
        let mut body = String::from("const map = new Map();\n");
        for i in 0..size {
            body.push_str(&format!("map.set(0, {{ item: {i} }});\n"));
        }
        body.push_str(
            "const got = map.get(0);\nfor (const pair of map) { const looped = pair[1]; }\n",
        );
        collection_program(body)
    }

    fn chained_collections(size: usize) -> Vec<(&'static str, String)> {
        let mut body = String::from("const c0 = new Set([{}]);\n");
        for i in 1..=size {
            body.push_str(&format!("const c{i} = new Set(c{});\n", i - 1));
        }
        body.push_str(&format!("const [got] = c{size};\n"));
        collection_program(body)
    }

    #[test]
    fn many_map_stores_then_one_read_and_iteration_are_linear() {
        linear_pattern_work("map stores and iteration", set_then_get_and_iterate);
        assert_method_answers(
            "map values",
            set_then_get_and_iterate,
            &[("got", NESTED[0])],
        );
    }

    #[test]
    fn many_collection_constructors_in_a_chain_are_linear() {
        linear_pattern_work("collection constructor chain", chained_collections);
        assert_method_answers(
            "collection chain result",
            chained_collections,
            &[("got", 1)],
        );
    }

    /// V4e-1, owner answer `97fef2e6`: `size` external calls whose results
    /// reach one shared helper, which reads them through an object pattern,
    /// and `size` callers that read the helper's result through an object
    /// pattern. Every call's result is its own `external_code` unknown, and
    /// the solver carries each unknown site as its own value outside the
    /// escape hubs, so the helper's slots hold `size` unknowns and each
    /// caller's slots hold them all: inclusions grow as `size`². Row 4's
    /// interim deferral cut this flow at the helper's pattern. Design section
    /// 6 ("Totals") bounds a slot by one unknown marker per reason; the
    /// marker run that implements that bound must assert this shape linear.
    fn external_results_through_a_destructuring_helper(size: usize) -> Vec<(&'static str, String)> {
        let mut main =
            external_functions(size).replace("value: unknown): void", "value: unknown): any");
        main.push_str("function helper(v: any) { const { a } = v; return a; }\n");
        for index in 0..size {
            main.push_str(&format!(
                "const r{index} = helper(x{index}(0));\nconst {{ b: s{index} }} = r{index};\n"
            ));
        }
        vec![
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true}}"#.to_string(),
            ),
            ("main.ts", main),
        ]
    }

    /// V4e-1's recorded shape, asserted linear (design section 6,
    /// "Totals"): each call's unknown stays at its own node, and every slot
    /// of the helper and of the callers holds the one `external_code`
    /// marker. The paired answer for s0 reaches its own external call and
    /// the two reads of an external value.
    #[test]
    fn external_results_read_through_a_destructuring_helper_are_linear_work() {
        let name = "external results through a destructuring helper";
        let counts: Vec<_> = files_work(
            name,
            external_results_through_a_destructuring_helper,
            |graph| {
                search_binding(graph, "s0", crate::value_flow::Direction::Sources)
                    .1
                    .len()
            },
        );
        for (_, unknowns) in &counts {
            assert_eq!(*unknowns, 3, "{name}: the answer of s0");
        }
        let work: Vec<_> = counts.into_iter().map(|(work, _)| work).collect();
        assert_linear_counts(name, &work, true);
    }

    /// Design section 6 ("Totals"): after solving, no slot holds a located
    /// unknown as a value, an unknown's own node included (it holds its
    /// reason's marker), and every slot holds at most one unknown marker
    /// per reason. So no solver table keyed by arriving values can name a
    /// located unknown. Every solve of these tests checks it
    /// (`generated_files_mut`).
    fn assert_markers(graph: &Graph) {
        for (slot, values) in graph.values.iter().enumerate() {
            let mut reasons = [0usize; super::super::graph::REASONS];
            for value in values {
                let Some(reason) = graph.reason(value) else {
                    continue;
                };
                reasons[reason as usize] += 1;
                assert!(
                    graph.is_marker(value),
                    "slot {slot} {:?} holds the located unknown {value} {:?}",
                    graph.site(slot),
                    graph.node_unknown(value)
                );
            }
            assert!(
                reasons.iter().all(|&count| count <= 1),
                "slot {slot} {:?} holds {reasons:?} unknowns by reason",
                graph.site(slot)
            );
        }
    }

    /// Review finding (ac-2): a classic JSX element under `@jsx return` is a
    /// deferral whose own node is an async function's returned operand. Its
    /// arrival there is its reason's marker, so the resolution tables
    /// (`resolved`, `deferred_pairs`, `decided`) never name a located
    /// unknown.
    #[test]
    fn an_unknown_returned_by_an_async_function_keys_resolution_by_its_marker() {
        let main = "/** @jsx return */\nexport {};\ndeclare function Panel(): any;\nasync function f() { <Panel />; }\nf();\n";
        let named = generated_files(
            "async-jsx-return",
            1,
            r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","jsx":"react","strict":true},"files":["main.tsx"]}"#,
            &[("main.tsx", main)],
            |solver, graph| {
                let tables = [&solver.resolved, &solver.deferred_pairs, &solver.decided];
                let mut pairs = 0;
                let mut located = Vec::new();
                for table in tables {
                    #[allow(
                        clippy::iter_over_hash_type,
                        reason = "a count and a list sorted below"
                    )]
                    for &(_, origin) in table {
                        pairs += 1;
                        if graph.node_unknown(origin).is_some() && !graph.is_marker(origin) {
                            located.push(origin);
                        }
                    }
                }
                located.sort_unstable();
                (pairs, located)
            },
        );
        assert!(named.0 > 0, "the program exercises async return resolution");
        assert!(
            named.1.is_empty(),
            "located unknowns as keys: {:?}",
            named.1
        );
    }

    /// The representation of `assert_markers` on a program whose slots
    /// receive unknowns of all three reasons from several sites each:
    /// through bindings, a shared helper's pattern, a getter's receiver, an
    /// escaped object's hubs, a dynamic read and an unrepresentable key.
    #[test]
    fn every_slot_holds_one_marker_per_reason_and_no_located_unknown() {
        let main = r#"
declare function ext1(): any;
declare function ext2(): any;
declare function keep(value: unknown): void;
function* gen() { yield 1; }
let v: any = ext1();
v = ext2();
v = gen();
v = gen();
const w = v;
function helper(p: any) { const { a } = p; return a; }
const h1 = helper(ext1());
const h2 = helper(gen());
const o = { get g() { let self: any = this; self = ext1(); return self; } };
let r: any = o;
r = ext2();
const got = r.g;
const inner: any = {};
const outer = { a: inner, b: inner };
keep(outer);
keep(w);
const y = inner.k;
declare const k: string;
const dynamic = (w as any)[k];
const box = { item: 1 };
const odd = (box as any)['\uD800'];
let mixed: any = odd;
mixed = dynamic;
mixed = y;
"#;
        let main = format!("export {{}};\n{main}");
        let held = generated("markers", 1, &main, |_, graph| {
            // `generated` checked the representation; these count what the
            // program exercised: slots, other than unknowns' own nodes, that
            // hold a marker of each reason.
            let mut held = [0usize; 3];
            for (slot, values) in graph.values.iter().enumerate() {
                for value in values {
                    if value != slot
                        && let Some(reason) = graph.reason(value)
                    {
                        held[reason as usize] += 1;
                    }
                }
            }
            held
        });
        assert!(held.iter().all(|&slots| slots > 1), "{held:?}");
    }

    /// Owner answer `b574756f` (design Part V, "Possible keys"): a
    /// conversion hook that its own lookup finds on a built-in terminus
    /// returns any string, decided by that lookup's site
    /// (`Solver::builtin`); an unknown hook, a built-in function stored on
    /// the key included, gives any string or symbol. Each key below ends any
    /// key, as before this change: a built-in or unknown hook's call is
    /// external with the key as its receiver, so the key escapes there, and
    /// its lookups then also read what external code may store on it or
    /// delete from it. The direct key's values hold the site's any-string
    /// origin. `tests/value_flow_markers.rs` pins the answers.
    #[test]
    fn a_built_in_hook_found_by_its_own_lookup_gives_any_string() {
        let main = r#"export {};
const direct = {};
const stored = { toString: ({}).toString, valueOf: ({}).valueOf };
const project = { toString() { return "t"; }, valueOf() { return "v"; } };
const o1: any = {};
o1[direct as any] = 1;
const o2: any = {};
o2[stored as any] = 2;
const o3: any = {};
o3[project as any] = 3;
"#;
        let keys = generated("built-in hooks", 1, main, |solver, graph| {
            let mut keys = BTreeMap::new();
            for (&property, &(slot, _, _)) in &graph.runtime_keys {
                let line = graph.properties[property].location.start.line;
                let values = graph.key_values[&slot];
                let computed = graph.values[values].iter().any(|value| {
                    graph.node_unknown(value).is_none() && graph.kind(value) == "computed"
                });
                let bits = solver.possible.get(&values).copied().unwrap_or(0);
                keys.insert(line, (computed, bits));
            }
            keys
        });
        let any = KEY_PROTO | KEY_THEN | KEY_CONSTRUCTOR | KEY_ITERATOR;
        assert_eq!(keys[&6], (true, any), "the direct built-in hooks");
        assert_eq!(keys[&8].1, any, "built-ins stored on the key");
        assert_eq!(keys[&10].1, any, "project hooks");
    }

    /// Only a key conversion's built-in hook registers work on its callee:
    /// a numeric or string conversion's built-in hook has no key values to
    /// reach, so its arrivals read no table (`Solver::builtin_callee`).
    #[test]
    fn only_a_key_conversion_registers_its_built_in_hook() {
        let registered = |main: &str| {
            generated("built-in hook registration", 1, main, |solver, _| {
                solver.builtin_hooks.values().count()
            })
        };
        assert_eq!(
            registered("export {};\nconst n = +({});\nconst s = `${{}}`;\n"),
            0
        );
        assert!(
            registered("export {};\nconst o: any = {};\nconst k = {};\no[k as any] = 1;\n") > 0
        );
    }

    /// Sizes of `a_self_spreading_accumulator_is_recorded`, small because its
    /// work grows as `size`³.
    const ACCUMULATED: [usize; 3] = [8, 16, 32];

    /// Recorded, not asserted linear (review of V4e-1, optional advice): one
    /// binding rebuilt `size` times as `{ ...acc, kI: … }`. Flow insensitive,
    /// the binding holds every copy, so each copy copies every key of every
    /// copy: fields grow as `size`² (the answer's size) and copy work as
    /// `size`³. No unknown is involved, so the marker run does not bound it;
    /// V7's representation and budget work owns it.
    #[test]
    fn a_self_spreading_accumulator_is_recorded() {
        let name = "self-spreading accumulator";
        for size in ACCUMULATED {
            let mut main = String::from("export {};\nlet acc: any = {};\n");
            for index in 0..size {
                main.push_str(&format!(
                    "acc = {{ ...acc, k{index}: {{ v: {index} }} }};\n"
                ));
            }
            main.push_str("const got = acc.k0;\n");
            let (inclusions, edges, steps, results, unknowns) =
                generated(name, size, &main, |solver, graph| {
                    let (results, unknowns) =
                        search_binding(graph, "got", crate::value_flow::Direction::Sources);
                    (
                        graph.values.iter().map(ValueSet::len).sum::<usize>(),
                        graph.edges.len(),
                        solver.work,
                        results.len(),
                        unknowns.len(),
                    )
                });
            eprintln!(
                "{name} at {size}: value inclusions {inclusions}, total edges {edges}, worklist steps {steps}"
            );
            // `acc.k0` is the one literal stored under `k0`, `complete`.
            assert_eq!((results, unknowns), (1, 0), "{name} at {size}");
        }
    }

    // V4p-1: a public change of an object runs no lookup again. What a
    // lookup needs from state its owner gains later reaches it along edges
    // or through the owner's lists, never by running it again.

    /// An object literal and a class, each with a getter `g` returning its
    /// receiver, a setter `s` recording its receiver, a method `m` and a data
    /// member `d`: the class's are static, and read and stored at the top
    /// level, as the literal's are. Three distinct instances of the class
    /// also use instance members of the same names through its prototype,
    /// in a function declared before the class.
    const SYNTACTIC_MEMBERS: &str = r#"let seenC: any;
let seenO: any;
let seenL: any;
let seenI: any;
function viaI(i: any) {
  const gi = i.g;
  i.s = { stored: "i" };
  const mi = i.m;
  const di = i.d;
}
function makeO() { return { data: "o" }; }
function makeC() { return { data: "c" }; }
function makeL() { return { data: "l" }; }
const o = { get g(): any { return this; }, set s(v: any) { seenO = this; }, m() { return 2; }, d: makeO() };
const gl = { get g(): any { return this; } }.g;
const dl = { d: makeL() }.d;
const sl = ({ set s(v: any) { seenL = this; } }.s = { stored: "l" });
const go = o.g;
o.s = { stored: "o" };
const mo = o.m;
const dO = o.d;
class C {
  static get g(): any { return this; }
  static set s(v: any) { seenC = this; }
  static m() { return 1; }
  static d = makeC();
  get g(): any { return this; }
  set s(v: any) { seenI = this; }
  m() { return 3; }
  d = { data: "i" };
}
class D1 extends C {}
class D2 extends C {}
const gc = C.g;
C.s = { stored: "c" };
const g1 = D1.g;
const g2 = D2.g;
D1.s = { stored: "d1" };
D2.s = { stored: "d2" };
const mc = C.m;
const dc = C.d;
viaI(new C());
viaI(new C());
viaI(new C());
"#;

    #[test]
    fn syntactic_members_are_found_by_reads_and_stores_run_before_their_values_arrive() {
        let main = SYNTACTIC_MEMBERS;
        let line = |prefix: &str| lines_of(main, &[prefix.to_string()])[0];
        let site = |kind: &str, prefix: &str| vec![(kind.to_string(), line(prefix))];
        let instances: Vec<_> = main
            .lines()
            .enumerate()
            .filter(|(_, text)| text.starts_with("viaI(new C())"))
            .map(|(index, _)| ("instance".to_string(), index + 2))
            .collect();
        assert_eq!(instances.len(), 3);
        // The getters return each receiver, the setters record each one.
        assert_eq!(
            walk_sources(main, "go"),
            (site("object_literal", "const o = "), vec![])
        );
        assert_eq!(
            walk_sources(main, "seenO"),
            (site("object_literal", "const o = "), vec![])
        );
        // The static accessors are shared by the two derived classes through
        // their constructor chain: each is its own receiver, and the getter's
        // one return slot holds all three (calls are not told apart).
        let classes: Vec<_> = lines_of(
            main,
            &[
                "class C".to_string(),
                "class D1".to_string(),
                "class D2".to_string(),
            ],
        )
        .into_iter()
        .map(|line| ("class".to_string(), line))
        .collect();
        assert_eq!(walk_sources(main, "seenC"), (classes.clone(), vec![]));
        for name in ["gc", "g1", "g2"] {
            assert_eq!(
                walk_sources(main, name),
                (classes.clone(), vec![]),
                "{name}"
            );
        }
        assert_eq!(walk_sources(main, "gi"), (instances.clone(), vec![]));
        assert_eq!(walk_sources(main, "seenI"), (instances.clone(), vec![]));
        // The methods and the data members.
        for (name, prefix) in [
            ("mo", "const o = "),
            ("mc", "static m()"),
            ("mi", "m() { return 3; }"),
        ] {
            let (methods, unknowns) = walk_sources(main, name);
            assert_eq!(methods.len(), 1, "{name}: {methods:?}");
            assert_eq!((methods[0].1, unknowns), (line(prefix), vec![]), "{name}");
        }
        assert_eq!(
            walk_sources(main, "dO"),
            (site("object_literal", "function makeO()"), vec![])
        );
        assert_eq!(
            walk_sources(main, "dc"),
            (site("object_literal", "function makeC()"), vec![])
        );
        assert_eq!(
            walk_sources(main, "di"),
            (site("object_literal", "d = { data: \"i\" }"), vec![])
        );
        assert_eq!(
            walk_sources(main, "gl"),
            (site("object_literal", "const gl = "), vec![])
        );
        assert_eq!(
            walk_sources(main, "dl"),
            (site("object_literal", "function makeL()"), vec![])
        );
        assert_eq!(
            walk_sources(main, "seenL"),
            (site("object_literal", "const sl = "), vec![])
        );
        // Lookups ran before the members' values had arrived.
        let lines = lines_of(
            main,
            &[
                "class C".to_string(),
                "const gl = ".to_string(),
                "const sl = ".to_string(),
                "const dl = ".to_string(),
                "class D1".to_string(),
                "class D2".to_string(),
            ],
        );
        let main = format!("export {{}};\n{main}");
        generated("syntactic members", 3, &main, |solver, graph| {
            assert!(graph.boundaries.is_empty());
            let counts = &solver.watches.counts;
            eprintln!(
                "syntactic members: accessor calls before their slot's arrival {:?}",
                counts.early_accessors
            );
            // The getter and setter of the class and of two object
            // literals, each read or stored with its owner as the receiver,
            // were called before the arrival at the accessor's slot was
            // processed. A receiver that reaches an accessor through a
            // shared prototype or constructor chain (the derived classes,
            // the instances) reaches it only after that arrival, in every
            // program tried: the chain's link is processed later. Those are
            // shown by their answers above.
            let class = lines[0];
            let (getter, setter) = (lines[1], lines[2]);
            for expected in [
                ("getter", "g", "class", class, class),
                ("setter", "s", "class", class, class),
                ("getter", "g", "object_literal", getter, getter),
                ("setter", "s", "object_literal", setter, setter),
            ] {
                let expected = (
                    expected.0.to_string(),
                    expected.1.to_string(),
                    expected.2.to_string(),
                    expected.3,
                    expected.4,
                );
                assert!(
                    counts.early_accessors.contains(&expected),
                    "{expected:?} ran after its slot's arrival"
                );
            }
            // The data members `d` of the class and of an object literal
            // were read before their values arrived.
            let literal = (0..graph.nodes.len())
                .find(|node| {
                    graph.allocations.get(node) == Some(&Allocation::Object)
                        && graph.site(*node).location.start.line == lines[3]
                })
                .expect("the literal read under `d`");
            let class = (0..graph.nodes.len())
                .find(|node| {
                    graph.allocations.get(node) == Some(&Allocation::Class)
                        && graph.site(*node).location.start.line == lines[0]
                })
                .expect("class C");
            let mut expected = vec![(class, "d".to_string()), (literal, "d".to_string())];
            expected.sort();
            let early: Vec<_> = counts
                .early_field_reads
                .iter()
                .filter(|(origin, key)| {
                    graph
                        .existing_storage(*origin, Some(&Key::from(key.as_str())))
                        .is_some_and(|field| !graph.values[field].is_empty())
                })
                .cloned()
                .collect();
            assert_eq!(early, expected);
        });
        // Under a schedule that delays every arrival at an accessor slot
        // until nothing else is pending, every receiver, the two derived
        // classes and the three instances through the shared constructor
        // chain and prototype included, reaches the accessors before their
        // arrivals; the answers are the same.
        let text = main.clone();
        generated_delayed("syntactic members delayed", 3, &text, |solver, graph| {
            let counts = &solver.watches.counts;
            // The receivers of `kind` `key` calls on an owner of `owner` kind.
            let receivers = |kind: &str, key: &str, owner: &str| -> BTreeSet<usize> {
                counts
                    .early_accessors
                    .iter()
                    .filter(|entry| entry.0 == kind && entry.1 == key && entry.2 == owner)
                    .map(|entry| entry.4)
                    .collect()
            };
            let (class, d1, d2) = (lines[0], lines[4], lines[5]);
            let instances: BTreeSet<usize> = text
                .lines()
                .enumerate()
                .filter(|(_, line)| line.starts_with("viaI(new C())"))
                .map(|(index, _)| index + 1)
                .collect();
            for (kind, key) in [("getter", "g"), ("setter", "s")] {
                let statics = receivers(kind, key, "class");
                assert_eq!(statics, BTreeSet::from([class, d1, d2]), "{kind} {key}");
                let inherited = receivers(kind, key, "prototype");
                assert_eq!(inherited, instances, "{kind} {key}");
            }
            let _ = graph;
        });
        // The same exact sources and unknowns as under the normal schedule,
        // for the reads and stores that ran before the accessors' arrivals.
        let delayed = |name: &str| {
            let main = format!("export {{}};\n{}", SYNTACTIC_MEMBERS);
            generated_delayed("syntactic members delayed answers", 3, &main, |_, graph| {
                let (results, unknowns) =
                    search_binding(graph, name, crate::value_flow::Direction::Sources);
                let mut sites: Vec<_> = results
                    .into_iter()
                    .map(|r| (r.site.kind, r.site.location.start.line))
                    .collect();
                sites.sort();
                let mut reasons: Vec<_> = unknowns.into_iter().map(|u| u.reason).collect();
                reasons.sort();
                (sites, reasons)
            })
        };
        for name in ["gc", "g1", "g2", "seenC"] {
            assert_eq!(delayed(name), (classes.clone(), vec![]), "{name} delayed");
        }
        for name in ["gi", "seenI"] {
            assert_eq!(delayed(name), (instances.clone(), vec![]), "{name} delayed");
        }
    }

    /// An object `o`, and three instances of one class `C`, read under a
    /// dynamic key, spread and destructured with a rest before each gains a
    /// field late: the object `late` on `o`, and on each instance `own`, and
    /// on their shared prototype `late`, all through three distinct async
    /// functions.
    fn late_fields() -> String {
        format!(
            r#"{LATER}{}{}let key = "a";
key = "z";
const o: any = {{ a: {{ v: "a" }} }};
const d = o[key];
const s = {{ ...o }};
const {{ a, ...rest }} = o;
const sLate = s.late;
const restLate = rest.late;
class C {{}}
let x: any = new C();
x = new C();
x = new C();
const dx = x[key];
const sx = {{ ...x }};
const {{ a: ax, ...restx }} = x;
const sxOwn = sx.own;
const restxOwn = restx.own;
async function later() {{
  const t = await l3(await l2(await l1(o)));
  t.late = {{ v: "late" }};
  const p = await m3(await m2(await m1(C.prototype)));
  p.late = {{ v: "proto" }};
  const u = await n3(await n2(await n1(x)));
  u.own = {{ v: "own" }};
}}
later();
"#,
            LATER.replace('l', "m"),
            LATER.replace('l', "n"),
        )
    }

    #[test]
    fn a_field_stored_after_a_dynamic_read_a_spread_and_a_rest_ran_reaches_all_three() {
        let main = late_fields();
        let literal = |prefix: &str| {
            (
                "object_literal".to_string(),
                lines_of(&main, &[prefix.to_string()])[0],
            )
        };
        let (late, own, proto) = (
            literal("t.late = "),
            literal("u.own = "),
            literal("p.late = "),
        );
        let (found, _) = walk_sources(&main, "d");
        for expected in [literal("const o: any = "), late.clone()] {
            assert!(found.contains(&expected), "d lacks {expected:?}: {found:?}");
        }
        assert_eq!(walk_sources(&main, "sLate"), (vec![late.clone()], vec![]));
        assert_eq!(walk_sources(&main, "restLate"), (vec![late], vec![]));
        // Through the shared prototype and on each of three receivers.
        let (found, _) = walk_sources(&main, "dx");
        for expected in [own.clone(), proto] {
            assert!(
                found.contains(&expected),
                "dx lacks {expected:?}: {found:?}"
            );
        }
        assert_eq!(walk_sources(&main, "sxOwn"), (vec![own.clone()], vec![]));
        assert_eq!(walk_sources(&main, "restxOwn"), (vec![own], vec![]));
        // The fields were stored after the lookups and copies first ran.
        let reads = lines_of(
            &main,
            &[
                "const d = o[key]".to_string(),
                "const dx = x[key]".to_string(),
            ],
        );
        let copies = lines_of(
            &main,
            &[
                "const s = ".to_string(),
                "const { a, ...rest }".to_string(),
                "const sx = ".to_string(),
                "const { a: ax, ...restx }".to_string(),
            ],
        );
        let main = format!("export {{}};\n{main}");
        generated("late fields", 3, &main, |solver, graph| {
            let counts = &solver.watches.counts;
            // The dynamic reads first visited `o`, the prototype and each
            // instance before the field each gains was an own property.
            let o = only_binding(graph, "o");
            assert!(visited_before(&solver, graph, reads[0], o, "late"));
            let class = only_class(graph);
            let prototype = graph.classes[&class].prototype;
            assert!(visited_before(&solver, graph, reads[1], prototype, "late"));
            let instances: Vec<Id> = graph.values[(0..graph.nodes.len())
                .find(|&node| {
                    let site = graph.site(node);
                    site.kind == "variable" && site.name.as_deref() == Some("x")
                })
                .expect("x")]
            .iter()
            .collect();
            assert_eq!(instances.len(), 3);
            for &instance in &instances {
                assert!(visited_before(&solver, graph, reads[1], instance, "own"));
            }
            // Each of the spread and the rest of `o` copied `late`, and each
            // of those of `x` copied each instance's `own`, at a public change
            // after it first ran.
            let line = |origin: Id| graph.site(origin).location.start.line;
            let mut expected = vec![
                (copies[0], "late".to_string(), line(o)),
                (copies[1], "late".to_string(), line(o)),
            ];
            for &instance in &instances {
                expected.push((copies[2], "own".to_string(), line(instance)));
                expected.push((copies[3], "own".to_string(), line(instance)));
            }
            expected.sort();
            let late: Vec<_> = counts.late_copied.iter().cloned().collect();
            assert_eq!(late, expected, "names first copied late");
        });
    }

    /// `receivers` instances of one class `C`, held by `x`, read under an
    /// exact key `f0` and a dynamic key and spread, before `fields` named
    /// fields arrive late: `f0`, `f1`, … on the shared prototype and `h0`,
    /// `h1`, … on the first instance.
    fn late_shared_fields(receivers: usize, fields: usize) -> String {
        let mut main = format!(
            "{LATER}{}let key = \"f0\";\nkey = \"h0\";\nclass C {{ m() {{ return 1; }} }}\nlet x: any;\n",
            LATER.replace('l', "m")
        );
        for receiver in 0..receivers {
            main.push_str(&format!("const i{receiver} = new C();\nx = i{receiver};\n"));
        }
        main.push_str(
            "const e = x.f0;\nconst d = x[key];\nconst s = { ...x };\nconst sh = s.h0;\n",
        );
        main.push_str(
            "async function late() {\n  const p = await l3(await l2(await l1(C.prototype)));\n",
        );
        for field in 0..fields {
            main.push_str(&format!("  p.f{field} = {{ p: {field} }};\n"));
        }
        main.push_str("  const o = await m3(await m2(await m1(i0)));\n");
        for field in 0..fields {
            main.push_str(&format!("  o.h{field} = {{ o: {field} }};\n"));
        }
        main.push_str("}\nlate();\n");
        main
    }

    #[test]
    fn receivers_of_one_class_gaining_late_fields_run_their_lookups_once() {
        let fixed = scaling_sizes()[0];
        for (shape, sizes) in [
            ("together", scaling_sizes().map(|size| (size, size))),
            ("receivers", scaling_sizes().map(|size| (size, fixed))),
            ("fields", scaling_sizes().map(|size| (fixed, size))),
        ] {
            let counts: Vec<_> = sizes
                .iter()
                .map(|&(receivers, fields)| {
                    let main = format!("export {{}};\n{}", late_shared_fields(receivers, fields));
                    generated("late shared fields", receivers, &main, |solver, graph| {
                        assert!(graph.boundaries.is_empty());
                        let counts = &solver.watches.counts;
                        (
                            counts.lookups_run,
                            counts.public_change_lookups,
                            counts.walk_names_examined,
                        )
                    })
                })
                .collect();
            let label = format!("late shared fields, {shape}");
            eprintln!(
                "{label}: (lookups run, lookups queued by a public change, names walks examined) {counts:?}"
            );
            // The walks' names, the finishing pass's included, which
            // examines only descriptor keys and special spellings.
            assert_linear(
                &format!("{label}: names walks examined"),
                &scaling_sizes(),
                &counts.iter().map(|c| c.2).collect::<Vec<_>>(),
            );
            assert_linear(
                &format!("{label}: lookups run"),
                &scaling_sizes(),
                &counts.iter().map(|c| c.0).collect::<Vec<_>>(),
            );
            assert_eq!(
                counts.iter().map(|c| c.1).collect::<Vec<_>>(),
                [0; 3],
                "{label}: lookups queued by a public change"
            );
        }
        // Every late field reaches the reads.
        let main = late_shared_fields(4, 3);
        let literal = |prefix: &str| {
            (
                "object_literal".to_string(),
                lines_of(&main, &[prefix.to_string()])[0],
            )
        };
        let (found, _) = walk_sources(&main, "d");
        for prefix in [
            "p.f0 = ", "p.f1 = ", "p.f2 = ", "o.h0 = ", "o.h1 = ", "o.h2 = ",
        ] {
            assert!(
                found.contains(&literal(prefix)),
                "d lacks {prefix}: {found:?}"
            );
        }
        assert_eq!(walk_sources(&main, "e"), (vec![literal("p.f0 = ")], vec![]));
        assert_eq!(
            walk_sources(&main, "sh"),
            (vec![literal("o.h0 = ")], vec![])
        );
    }

    #[test]
    fn a_copy_copies_stored_and_defined_names_but_not_a_slot_a_read_reserved() {
        // `o.r` only reserves a slot; `o.y` is stored, before and after the
        // spread ran, and `d` is defined.
        let main = format!(
            "{LATER}const o: any = {{ d: {{ v: \"d\" }} }};\nconst r = o.r;\nconst s = {{ ...o }};\nconst sy = s.y;\nconst sd = s.d;\nasync function later() {{\n  const t = await l3(await l2(await l1(o)));\n  t.y = {{ v: \"y\" }};\n  const q = t.q;\n}}\nlater();\n"
        );
        let literal = |prefix: &str| {
            (
                "object_literal".to_string(),
                lines_of(&main, &[prefix.to_string()])[0],
            )
        };
        assert_eq!(walk_sources(&main, "sy"), (vec![literal("t.y = ")], vec![]));
        assert_eq!(
            walk_sources(&main, "sd"),
            (vec![literal("const o: any = ")], vec![])
        );
        let main = format!("export {{}};\n{main}");
        generated("copy names", 1, &main, |_, graph| {
            let target = (0..graph.nodes.len())
                .find(|&node| {
                    graph.allocations.get(&node) == Some(&Allocation::Object)
                        && graph.site(node).location.start.line
                            == main
                                .lines()
                                .position(|l| l.starts_with("const s = "))
                                .unwrap()
                                + 1
                })
                .expect("the spread's object");
            let names: Vec<String> = graph
                .public_keys(target)
                .into_iter()
                .filter_map(|key| match key {
                    Key::Text(name) => Some(name.to_string()),
                    _ => None,
                })
                .collect();
            assert_eq!(names, ["d", "y"], "the spread's own names");
        });
    }

    #[test]
    fn a_dynamic_read_takes_own_properties_but_not_a_slot_a_read_reserved() {
        // `o.optional` only reserves a slot, before or after the dynamic read
        // first visits `o`; `a` is defined and `b` stored.
        for order in [
            "const r = o.optional;\nconst d = o[key];\n",
            "const d = o[key];\nconst r = o.optional;\n",
        ] {
            let main = format!(
                "export {{}};\nlet key = \"a\";\nkey = \"b\";\nconst o: any = {{ a: {{ v: 1 }} }};\no.b = {{ v: 2 }};\n{order}"
            );
            generated("union names", 1, &main, |_, graph| {
                let o = only_binding(graph, "o");
                let names: Vec<String> = graph
                    .union_keys(o)
                    .into_iter()
                    .filter_map(|key| match key {
                        Key::Text(name) => Some(name.to_string()),
                        _ => None,
                    })
                    .collect();
                assert_eq!(names, ["a", "b"], "{order}");
            });
        }
    }

    #[test]
    fn an_escape_runs_again_the_private_lookups_that_visited_its_owner() {
        // `this.#value` runs on the initialized instance, which then escapes
        // through `sink`: V4p-1 keeps escape replays, private lookups'
        // included.
        let main = "export {};\ndeclare function sink(v: any): void;\nclass C { #value = { v: 1 }; read() { return this.#value; } }\nconst c = new C();\nconst got = c.read();\nsink(c);\n";
        generated("private escape", 1, main, |mut solver, graph| {
            let c = only_binding(graph, "c");
            let private: Vec<_> = solver
                .watches
                .escaped(c)
                .into_iter()
                .filter(|&(property, _)| {
                    graph.properties[property]
                        .key
                        .as_ref()
                        .is_some_and(Key::is_private)
                })
                .collect();
            assert_eq!(private.len(), 1, "{private:?}");
        });
    }

    /// An object `o` with `getters` literal getters `g0`, `g1`, …, read under
    /// a dynamic key.
    fn getters_read_dynamically(getters: usize) -> String {
        let mut main =
            String::from("export {};\nlet key = \"g0\";\nkey = \"g1\";\nconst o: any = {\n");
        for getter in 0..getters {
            main.push_str(&format!(
                "  get g{getter}(): any {{ return {{ v: {getter} }}; }},\n"
            ));
        }
        main.push_str("};\nconst d = o[key];\n");
        main
    }

    #[test]
    fn the_finishing_pass_examines_a_name_once_per_walk() {
        // The reviewer's shape (owner ruling 2): one dynamic read of an
        // owner with `g` literal getters, whose children exist, and `m` data
        // fields that arrive one per finishing pass. The walk examines the
        // getters' names and the special spellings once, not at every pass.
        let examined: Vec<_> = scaling_sizes()
            .iter()
            .map(|&size| {
                let main = getters_read_dynamically(size);
                generated_files_with(
                    "finishing pass",
                    size,
                    r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#,
                    &[("main.ts", main.as_str())],
                    false,
                    |mut solver, graph| {
                        let o = only_binding(graph, "o");
                        let control = Control::new(Limits::default(), None);
                        for field in 0..size {
                            graph.store_field(o, &Key::from(format!("late{field}").as_str()));
                            solver.complete_walks(graph, &control).unwrap();
                        }
                        // Every name a walk examined: the walk's own, the
                        // getters' included, and the finishing passes'.
                        solver.watches.counts.walk_names_examined
                    },
                )
            })
            .collect();
        assert_linear(
            "names the finishing pass examined",
            &scaling_sizes(),
            &examined,
        );
    }

    #[test]
    fn a_walk_examines_each_name_it_may_need_once_and_data_names_never() {
        // The reviewer's round-5 variant: between data fields arriving one
        // per finishing pass, `o.flags` is stored. Only `flags` is a name the
        // walk may need a child for (a special spelling), so the finishing
        // passes examine it once, and the data fields and the existing
        // getters never.
        let main = getters_read_dynamically(64);
        generated_files_with(
            "once per walk",
            64,
            r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#,
            &[("main.ts", main.as_str())],
            false,
            |mut solver, graph| {
                let o = only_binding(graph, "o");
                let control = Control::new(Limits::default(), None);
                let before = solver.watches.counts.walk_names_examined;
                for field in 0..128 {
                    if field == 64 {
                        graph.store_field(o, &Key::from("flags"));
                    } else {
                        graph.store_field(o, &Key::from(format!("late{field}").as_str()));
                    }
                    solver.complete_walks(graph, &control).unwrap();
                }
                assert_eq!(
                    solver.watches.counts.walk_names_examined - before,
                    1,
                    "names the finishing passes examined"
                );
            },
        );
    }

    #[test]
    fn a_class_walk_does_not_examine_again_the_names_its_reads_reserved() {
        // The round-6 program (owner ruling 3): the walk of `C[k]` already
        // has children under the class's `name` and `length`; each child's
        // read reserves its field, which records both names after the
        // walk's cursor. The finishing pass finds the existing children by
        // key and examines neither name again.
        let main = "export {};\nclass C { static left = 1; static right = 2 }\nfunction read(k: \"left\" | \"right\") { return C[k] }\nread(\"left\")\nread(\"right\")\n";
        generated("class walk", 1, main, |solver, graph| {
            assert!(graph.boundaries.is_empty());
            let class = only_class(graph);
            assert!(
                graph.walk_names_since(class, 0).1 >= 2,
                "the reads reserved `name` and `length`"
            );
            // The finishing passes examined neither name again.
            assert_eq!(solver.watches.counts.finishing_names_examined, 0);
        });
    }

    /// Every binding's answer in both directions, keyed by name, file, line
    /// and direction, and the solved graph's fingerprint under `GRAPH`, for
    /// the project of `config` solved with `skipped`'s arrival work skipped.
    fn answers_skipping(
        config: &std::path::Path,
        skipped: Option<Table>,
    ) -> BTreeMap<String, String> {
        let project = crate::project::Project::load(config).unwrap();
        crate::project::semantic::worker(&project, None, |parser, control| {
            let file = project
                .sources
                .ids()
                .find(|&file| project.bindings.reference_file_is_searched(file))
                .unwrap();
            let mut source = crate::project::semantic::Source::new(
                crate::project::semantic::CheckerInputs::from_project(&project, Some(&control)),
                parser,
            );
            let mut facts = super::super::facts::Facts::collect(
                &project,
                &mut source,
                &control,
                (file, crate::Span { start: 0, end: 0 }),
                false,
            )?;
            let mut solver = Solver::new(&mut facts.graph, &control)?;
            solver.marks.skipped = skipped;
            run(&mut solver, &mut facts.graph, &control)?;
            let graph = &facts.graph;
            let mut answers = BTreeMap::from([(GRAPH.to_string(), fingerprint(graph))]);
            for node in 0..graph.nodes.len() {
                let site = graph.site(node);
                if site.kind != "variable" || site.role.as_deref() != Some("binding") {
                    continue;
                }
                for direction in [
                    crate::value_flow::Direction::Sources,
                    crate::value_flow::Direction::Sinks,
                ] {
                    let answer = super::super::search::search(graph, node, direction, &control)?;
                    answers.insert(
                        format!(
                            "{} {}:{} {direction:?}",
                            site.name.clone().unwrap_or_default(),
                            site.location.file,
                            site.location.start.line
                        ),
                        format!("{answer:?}"),
                    );
                }
            }
            Ok(answers)
        })
        .unwrap()
    }
    /// Per per-slot table, the reads that found nothing for their slot
    /// (`SlotTable::misses`) while solving the project of `config`.
    fn table_misses(config: &std::path::Path) -> Vec<(&'static str, usize)> {
        let project = crate::project::Project::load(config).unwrap();
        crate::project::semantic::worker(&project, None, |parser, control| {
            let file = project
                .sources
                .ids()
                .find(|&file| project.bindings.reference_file_is_searched(file))
                .unwrap();
            let mut source = crate::project::semantic::Source::new(
                crate::project::semantic::CheckerInputs::from_project(&project, Some(&control)),
                parser,
            );
            let mut facts = super::super::facts::Facts::collect(
                &project,
                &mut source,
                &control,
                (file, crate::Span { start: 0, end: 0 }),
                false,
            )?;
            let mut solver = Solver::new(&mut facts.graph, &control)?;
            run(&mut solver, &mut facts.graph, &control)?;
            Ok(vec![
                ("heritage", solver.heritage.misses()),
                ("heritage_prototypes", solver.heritage_prototypes.misses()),
                ("prototype_values", solver.prototype_values.misses()),
                ("calls", solver.calls.misses()),
                ("receivers", solver.receivers.misses()),
                ("properties", solver.properties.misses()),
                ("keys", solver.keys.misses()),
                ("conversions", solver.conversions.misses()),
                ("initializations", solver.initializations.misses()),
                ("iterations", solver.iterations.misses()),
                ("copy_sources", solver.copy_sources.misses()),
                ("default_receivers", solver.default_receivers.misses()),
                ("default_values", solver.default_values.misses()),
                ("prototypes", solver.prototypes.misses()),
                ("key_readers", solver.key_readers.misses()),
                ("key_hooks", solver.key_hooks.misses()),
                ("builtin_hooks", solver.builtin_hooks.misses()),
                ("deletion_receivers", solver.deletion_receivers.misses()),
                ("deletion_keys", solver.deletion_keys.misses()),
                ("protocol_values", solver.protocol_values.misses()),
                ("resolution_operands", solver.resolution_operands.misses()),
                ("super_bases", solver.super_bases.misses()),
                ("probes", solver.probes.misses()),
            ])
        })
        .unwrap()
    }
    /// An arrival reads a per-slot table only for a slot the table holds
    /// work for: no read in any fixture project, or in the programs below,
    /// finds nothing. The programs are a construction whose class
    /// initializes nothing, reached through a call, and conversions that are
    /// not key conversions.
    #[test]
    fn no_arrival_reads_a_table_that_holds_nothing_for_its_slot() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/value-flow");
        // Every project under the fixtures, at any depth (`indexed-replay`
        // keeps two), but the corpus snapshot's.
        let mut configs = Vec::new();
        let mut pending = vec![root.clone()];
        while let Some(directory) = pending.pop() {
            if directory == root.join("command-center-c-v0") {
                continue;
            }
            for entry in std::fs::read_dir(&directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else if path.file_name().is_some_and(|name| name == "tsconfig.json") {
                    configs.push(path);
                }
            }
        }
        configs.sort();
        let fixtures = configs.len();
        let directory = std::env::temp_dir().join(format!(
            "tsparse-solver-table-misses-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        for (name, main) in [
            (
                "construction",
                "export {};\nclass C { constructor() {} }\nfunction id(x: any) { return x; }\nconst D = id(C);\nnew D();\n",
            ),
            (
                "conversions",
                "export {};\nconst n = +({});\nconst s = `${{}}`;\nconst o: any = {};\nconst k = {};\no[k as any] = 1;\n",
            ),
        ] {
            let program = directory.join(name);
            std::fs::create_dir_all(&program).unwrap();
            std::fs::write(
                program.join("tsconfig.json"),
                r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"ESNext","strict":false},"files":["main.ts"]}"#,
            )
            .unwrap();
            std::fs::write(program.join("main.ts"), main).unwrap();
            configs.push(program.join("tsconfig.json"));
        }
        assert!(fixtures > 50, "{configs:?}");
        eprintln!(
            "projects solved: {} ({fixtures} fixture projects and {} programs)",
            configs.len(),
            configs.len() - fixtures
        );
        let mut missed = Vec::new();
        for config in &configs {
            for (table, misses) in table_misses(config) {
                if misses > 0 {
                    missed.push(format!("{}: {table} {misses}", config.display()));
                }
            }
        }
        std::fs::remove_dir_all(&directory).unwrap();
        assert!(missed.is_empty(), "{missed:#?}");
    }
    const GRAPH: &str = "solved graph";
    /// A program for one table's test: a fixture family, or one `main.ts`.
    enum Program {
        Fixture(&'static str),
        Main(&'static str),
        /// A configuration and one source file, both whole.
        File {
            config: &'static str,
            name: &'static str,
            text: &'static str,
        },
    }
    /// Solve `program` normally and with `table`'s arrival work skipped,
    /// as if its registrations had not marked their slots, and assert that
    /// `observed` (a binding's answer, or `GRAPH`) differs. A registration
    /// path that did not mark its slot would skip the same work.
    fn assert_table_work_observed(table: Table, program: Program, observed: &str) {
        let solve = |skipped| match &program {
            Program::Fixture(family) => answers_skipping(
                &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("fixtures/value-flow")
                    .join(family)
                    .join("tsconfig.json"),
                skipped,
            ),
            Program::Main(_) | Program::File { .. } => {
                let main;
                let (config, name, text) = match &program {
                    Program::Main(text) => {
                        main = format!("export {{}};\n{text}");
                        (
                            r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","module":"ESNext","strict":false},"files":["main.ts"]}"#,
                            "main.ts",
                            main.as_str(),
                        )
                    }
                    Program::File { config, name, text } => (*config, *name, *text),
                    Program::Fixture(_) => unreachable!(),
                };
                let nonce = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos();
                let directory = std::env::temp_dir().join(format!(
                    "tsparse-solver-table-{table:?}-{}-{nonce}",
                    std::process::id()
                ));
                std::fs::create_dir_all(&directory).unwrap();
                std::fs::write(directory.join("tsconfig.json"), config).unwrap();
                std::fs::write(directory.join(name), text).unwrap();
                let answers = answers_skipping(&directory.join("tsconfig.json"), skipped);
                std::fs::remove_dir_all(&directory).unwrap();
                answers
            }
        };
        let (normal, without) = (solve(None), solve(Some(table)));
        let answer = normal
            .get(observed)
            .unwrap_or_else(|| panic!("{table:?}: no answer {observed}"));
        assert_ne!(
            Some(answer),
            without.get(observed),
            "{table:?}: {observed} does not need the table's work"
        );
        // Skipping one table's arrival work stays deterministic: the same
        // run again gives the same answers.
        assert_eq!(normal, solve(None), "{table:?}");
    }
    /// One test per table an arrival consults (`registry::Table`): a
    /// program whose answer needs the table's work. For four tables
    /// (DefaultReceivers, DefaultValues, BuiltinHooks, KeyHooks) no program
    /// searched had an answer that needs it alone; for the two default
    /// tables the finishing passes decide each pattern default the arrivals
    /// did not. Those four compare the solved graph (`GRAPH`) of two solves
    /// of the same program, with and without the table's work (owner ruling
    /// 2 of V7a).
    macro_rules! table_work_tests {
        ($($name:ident: $table:ident, $program:expr, $observed:expr;)*) => {
            $(
                #[test]
                fn $name() {
                    assert_table_work_observed(Table::$table, $program, $observed);
                }
            )*
        };
    }
    table_work_tests! {
        arrivals_do_heritage_work: Heritage,
            Program::Fixture("class-inheritance"), "Base main.ts:4 Sinks";
        arrivals_do_heritage_prototype_work: HeritagePrototypes,
            Program::Main("function id(x: any) { return x; }\nfunction F(this: any) {}\nF.prototype = id(5);\nclass D extends (F as any) {}\nconst r = new D().m;\n"),
            "D main.ts:5 Sinks";
        arrivals_do_call_work: Calls,
            Program::Fixture("accessors"), "box main.ts:4 Sinks";
        arrivals_do_receiver_work: Receivers,
            Program::Main("function id(x: any) { return x; }\nclass B { constructor() { } }\nclass D extends B { constructor() { super(); } }\nconst C = id(id(D));\nconst made = new C();\n"),
            "B main.ts:3 Sinks";
        arrivals_do_conversion_work: Conversions,
            Program::Fixture("conversions"), "Base main.ts:16 Sinks";
        arrivals_do_initialization_work: Initializations,
            Program::Fixture("class-inheritance"), "fromReplacement main.ts:39 Sources";
        arrivals_do_key_work: Keys,
            Program::Fixture("dynamic-keys"), "element main.ts:14 Sources";
        arrivals_do_property_work: Properties,
            Program::Fixture("classes"), "Box main.ts:4 Sinks";
        arrivals_do_prototype_work: Prototypes,
            Program::Fixture("construction"), "first main.ts:2 Sinks";
        arrivals_do_iteration_work: Iterations,
            Program::Fixture("spread-arguments"), "aliasValue main.ts:51 Sources";
        arrivals_do_copy_work: CopySources,
            Program::Fixture("async-return"), "copy main.ts:26 Sinks";
        arrivals_do_default_receiver_work: DefaultReceivers,
            Program::Main("declare const e: any;\nfunction id(x: any) { return x; }\nconst source = id(e);\nconst { a = 2 } = source;\nconst b = a;\n"),
            GRAPH;
        arrivals_do_default_value_work: DefaultValues,
            Program::Main("declare function ext(x: any): void;\nfunction id(x: any) { return x; }\nconst src = { a: 1 };\nconst { a = 2 } = src;\nconst b: any = a;\nconst later = id(id(id(ext)));\nlater(src);\nconst c = b.foo;\nconst d = c.bar(b);\n"),
            GRAPH;
        arrivals_do_resolution_work: ResolutionOperands,
            Program::Fixture("async-await"), "awaited main.ts:13 Sinks";
        arrivals_do_key_reader_work: KeyReaders,
            Program::File {
                config: r#"{ "compilerOptions": { "noLib": true } }"#,
                name: "app.ts",
                text: "const p = {tag: 'p'};\nconst key = {item: p, toString() {this.seen = this.item; return 'item';}};\nconst home = {put(k: any, v: any) {super[k] = v;}};\nhome.put(key, p);\nconst converted = key.seen;\nconst got = home.item;\nexport {};\n",
            },
            "got app.ts:6 Sources";
        arrivals_do_builtin_hook_work: BuiltinHooks,
            Program::Main("function id(x: any) { return x; }\nconst o: any = { a: 1, b: 2 };\nconst got = o[id({})];\n"),
            GRAPH;
        arrivals_do_key_hook_work: KeyHooks,
            Program::Main("function id(x: any) { return x; }\nconst o: any = { a: 1, b: 2 };\nconst key: any = { toString: id(function () { return \"b\"; }) };\nconst got = o[key];\n"),
            GRAPH;
        arrivals_do_deletion_receiver_work: DeletionReceivers,
            Program::Main("function id(x: any) { return x; }\nconst o = { a: 1 };\nconst p = id(o);\ndelete p.a;\nconst { a = 2 } = o;\nconst got = a;\n"),
            "a main.ts:6 Sources";
        arrivals_do_deletion_key_work: DeletionKeys,
            Program::Main("function id(x: any) { return x; }\nconst o: any = { a: 1 };\nconst key = id(\"a\");\ndelete o[key];\nconst { a = 2 } = o;\nconst got = a;\n"),
            "a main.ts:6 Sources";
        arrivals_do_protocol_work: ProtocolValues,
            Program::Main("function f(...a: any[]) { return a; }\nfunction id(x: any) { return x; }\nconst arr: any = [1, 2];\narr[Symbol.iterator] = id(function () { return [3][Symbol.iterator](); });\nconst r = f(...arr);\n"),
            "arr main.ts:4 Sinks";
        arrivals_do_probe_work: Probes,
            Program::Fixture("async-return"), "copy main.ts:26 Sinks";
        arrivals_do_prototype_value_work: PrototypeValues,
            Program::File {
                config: r#"{"compilerOptions":{"lib":["esnext"],"target":"ES2022","strict":true}}"#,
                name: "main.ts",
                text: "export {};\nconst handler = {};\nconst proxy = new Proxy({}, handler);\nconst lit: any = { __proto__: proxy };\nconst k = Symbol.iterator;\nconst viaIn = k in lit;\nconst viaGet = lit[k];\nlit[k] = 1;\nconst word = \"probe\";\nconst wordIn = word in lit;\nconst other = { p: 2 };\nconst unrelated = other.p;\n",
            },
            "viaGet main.ts:7 Sources";
        arrivals_do_super_base_work: SuperBases,
            Program::Fixture("object-super"), "absent main.ts:7 Sources";
        arrivals_do_flattening_work: Flattened,
            Program::Main("const a = { tag: 1 };\nconst nested = [[a]];\nconst flat = nested.flat();\nconst got = flat[0];\n"),
            "got main.ts:5 Sources";
        arrivals_do_array_from_work: ArrayFromItems,
            Program::Main("const a = { tag: 1 };\nconst set = new Set([a]);\nconst copied = Array.from(set);\nconst got = copied[0];\n"),
            "got main.ts:5 Sources";
    }
}
