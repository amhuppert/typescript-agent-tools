//! Runtime transfer owner: ECMA-262 environments, assignment, EvaluateCall,
//! ReturnStatement, PropertyDefinitionEvaluation, property [[Get]]/[[Set]] and
//! expression evaluation; TS 7.0.2 tstransforms/typeeraser.go and live ES
//! module emit. These are runtime rules, not checker inference.
use super::super::source::constants::SyntacticConstant;
use super::super::source::{EffectivePropertyName, ElementAccessName, ExpressionRoot};
use super::super::{Source, location};
use super::graph::{
    Access, Allocation, Argument, Call, Class, Copy, Definition, Function, Graph, Id,
    Initialization, Iteration, Key, Member, PatternDefault, Property, Report, Resolution, Resolve,
    RuntimeEntry, StepAt, StepName, ThrownExit, constructor_key, field_step, node_step, proto_key,
    prototype_key, raw_key, site, step,
};
use crate::analysis::AnalysisError;
use crate::hash::{FastMap, FastSet};
use crate::project::program::jsx;
use crate::project::{
    Project,
    binding::{OccurrenceTarget, SymbolId, ValueDenotation, roles},
    sources::FileId,
};
use crate::references::Location;
use crate::resources::Control;
use crate::source::SourcePosition;
use crate::syntax::PrivatePlacement;
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId, Span, syntax};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

/// The namespace objects `Facts::prepare_namespaces` builds, by module: each
/// export's key with its binding slots, or `None` for an export with no
/// examined declaration.
type PreparedNamespaces = Vec<(FileId, Vec<(Key, Option<Vec<Id>>)>)>;

/// Row 31: the unknown of an accessor TypeScript rejects.
/// Row 31: a private name where TypeScript accepts no expression
/// (`syntax::private_placement`'s `Expression`), including an element
/// access's key, which defers its access.
/// Row 4's interim deferral: the patterns of `for … in`, `for await` and
/// `catch` heads (V4f and the later breadth session).
const PATTERN_DEFERRED: &str = "destructuring is deferred: its initializer escapes here and the names it binds receive this unknown";
/// Row 31: a method or accessor in an assignment pattern.
const TARGET_MEMBER: &str = "a method or accessor cannot be a destructuring target; it is a deferral here: its function and a computed name's value escape here";
const MISPLACED_PRIVATE: &str = "a private name is valid only as a class member's name, a property access's name or the left operand of `in` in a class; it is a deferral here";
pub(super) const REJECTED_ACCESSOR: &str = "an accessor TypeScript rejects (a getter with parameters, a setter without exactly one, or with an optional or rest one) is a syntax error in the emitted code; it is a deferral here, and its function escapes";

/// Row 18: the unknown of a non-literal `import()`.
const NON_LITERAL_IMPORT: &str = "a non-literal dynamic import may load any module, or code outside the examined universe; its resolution is the summary namespace and this unknown";

/// How TypeScript 7.0.2 emit treats a syntax node it does not keep.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Erasure {
    /// Type syntax: it has no runtime value.
    Type,
    /// Ambient syntax (declaration files and `declare`): erased, but it names
    /// values that external code supplies at runtime.
    Ambient,
    /// Bodyless overload/abstract signatures and their names/parameters emit
    /// no runtime evaluation. Their declaration can still select an implementation.
    Signature,
}

/// The erasure of `id`, given its parent's (`inherited`, from a pre-order
/// walk). Type syntax is TypeScript `isPartOfTypeNode` unless
/// `isExpressionNode`, a type parameter, or the type-declaration half of
/// `isInAmbientOrTypeNode`; ambient syntax is that operation's
/// `NodeFlags.Ambient` half.
pub(super) fn erasure(
    ast: &Ast<'_>,
    parents: &[Option<NodeId>],
    id: NodeId,
    inherited: Option<Erasure>,
) -> Option<Erasure> {
    if matches!(inherited, Some(Erasure::Type | Erasure::Signature)) {
        return inherited;
    }
    // Every ancestor is classified already, so the type-declaration search
    // stops at `id` itself.
    // `typeeraser.go` also removes an index signature (`KindIndexSignature`),
    // a class member with no runtime value, whatever its modifiers.
    // TypeScript also parses `?T`, `T?`, `T!`, `!T`, `*`, `T=` and `...T` in
    // a type position, as the JSDoc type kinds of `IsTypeNodeKind`, which
    // `IsPartOfTypeNode` does not count. They are type syntax only, and
    // `typeeraser.go` removes the annotation that holds them (its
    // `KindParameter` arm drops the whole `Type`); found by the upstream
    // corpus inventory (V4b-5, owner ruling 5).
    if matches!(
        ast.node(id).syntax_kind,
        K::TypeParameter
            | K::IndexSignature
            | K::JSDocAllType
            | K::JSDocNullableType
            | K::JSDocNonNullableType
            | K::JSDocOptionalType
            | K::JSDocVariadicType
    ) || (syntax::is_part_of_type_node(ast, parents, id)
        && !syntax::is_expression_node(ast, parents, id))
        || syntax::is_in_type_declaration(ast, |_| None, id)
    {
        return Some(Erasure::Type);
    }
    if inherited == Some(Erasure::Ambient) || syntax::is_ambient(ast, id) {
        return Some(Erasure::Ambient);
    }
    // TypeScript runtimesyntax `visitModuleDeclaration`
    // (`shouldEmitModuleDeclaration`, `isInstantiatedModule`): a namespace
    // whose instance state is non-instantiated emits nothing, like type
    // syntax. The state is the binder's owner's (`module_instance_state`).
    if ast.node(id).syntax_kind == K::ModuleDeclaration
        && crate::project::binding::module_instance_state(ast, id)
            == crate::project::binding::ModuleInstanceState::NonInstantiated
    {
        return Some(Erasure::Type);
    }
    if ast.node(id).syntax_kind == K::PropertyDeclaration
        && syntax::has_modifier(ast, ast.node(id), K::AbstractKeyword)
    {
        return Some(Erasure::Signature);
    }
    // TypeScript tstransforms/typeeraser removes the whole bodyless callable,
    // including computed names, rather than evaluating an external body.
    (matches!(
        ast.node(id).syntax_kind,
        K::FunctionDeclaration
            | K::MethodDeclaration
            | K::GetAccessor
            | K::SetAccessor
            | K::Constructor
    ) && syntax::id(ast.node(id), "body").is_none())
    .then_some(Erasure::Signature)
}

/// `erasure` of one node, classifying its ancestors first.
pub(super) fn erasure_at(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> Option<Erasure> {
    let mut chain = Vec::new();
    let mut current = Some(id);
    while let Some(node) = current {
        chain.push(node);
        current = parents[node.index()];
    }
    chain.iter().rev().fold(None, |inherited, &node| {
        erasure(ast, parents, node, inherited)
    })
}

/// ECMA-262 PropertyDefinitionEvaluation / ClassElementEvaluation method, within
/// V3j's examined-body boundary. FunctionFlags owns async/generator syntax;
/// IsAssignmentTarget keeps a destructuring target out of literal storage.
/// Facts and declaration selection use this same admission question.
pub(super) fn ordinary_method(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    ast.node(id).syntax_kind == K::MethodDeclaration
        && ordinary_callable(ast, parents, id, |parent| admitted_class(ast, parent))
}

/// ECMA-262 PropertyDefinitionEvaluation's examined ordinary object callable.
/// Getter arity is zero; a setter has exactly one ordinary identifier parameter.
/// This is not the checker's GetSetAccessorValueParameter erasure question.
/// TypeScript IsObjectLiteralMethod remains the narrower syntax operation.
fn ordinary_object_callable(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    callable_shape(ast, id) == Shape::Ordinary && object_member(ast, parents, id)
}

/// Whether `id` is a member of an object literal that evaluates to a new
/// object (not a destructuring target).
fn object_member(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    parents[id.index()].is_some_and(|literal| {
        ast.node(literal).syntax_kind == K::ObjectLiteralExpression
            && syntax::assignment_target(ast, |n| parents[n.index()], literal).is_none()
    })
}

/// A method, getter or setter of an object literal that is an assignment
/// target. TypeScript rejects it (`checkObjectLiteralDestructuringPropertyAssignment`,
/// "Property assignment expected"): owner ruling 5's row, a deferral at the
/// member. Its function is admitted like any object-literal member's, and the
/// function and a computed name's value escape into the member's unknown;
/// it binds no name and defines no field.
fn target_member(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    callable_shape(ast, id) != Shape::None
        && parents[id.index()].is_some_and(|literal| {
            ast.node(literal).syntax_kind == K::ObjectLiteralExpression
                && syntax::assignment_target(ast, |n| parents[n.index()], literal).is_some()
        })
}

/// An accessor of an object literal or an admitted class whose shape
/// TypeScript rejects (`callable_shape`'s `RejectedAccessor`): row 31's
/// deferral at the member (`Operation::Deferred`).
fn rejected_accessor(
    ast: &Ast<'_>,
    parents: &[Option<NodeId>],
    id: NodeId,
    admitted_class: impl Fn(NodeId) -> bool,
) -> bool {
    callable_shape(ast, id) == Shape::RejectedAccessor
        && (object_member(ast, parents, id) || parents[id.index()].is_some_and(admitted_class))
}

/// ClassElementEvaluation and PropertyDefinitionEvaluation share body/arity
/// admission; class ownership does not widen TypeScript IsObjectLiteralMethod.
/// Collection supplies the already-allocated classes so a large class's
/// modifiers are classified once, rather than scanning all siblings per method.
fn ordinary_callable(
    ast: &Ast<'_>,
    parents: &[Option<NodeId>],
    id: NodeId,
    admitted_class: impl Fn(NodeId) -> bool,
) -> bool {
    ordinary_object_callable(ast, parents, id)
        || callable_shape(ast, id) == Shape::Ordinary
            && parents[id.index()].is_some_and(admitted_class)
}

/// What `callable_shape` decides for a member callable.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// A method, or an accessor of the arity ECMAScript accepts.
    Ordinary,
    /// A getter with parameters (TS1054), a setter without exactly one
    /// (TS1049), or with an optional (TS1051) or rest (TS1053) one, all with
    /// a body: syntax errors in the emitted JavaScript, deferred at the
    /// member.
    RejectedAccessor,
    /// Anything else: no body, an invalid function kind, or no member
    /// callable.
    None,
}

/// The arity and body admission of a member callable. A setter's one
/// parameter is an identifier or a destructuring pattern (row 4's deferral
/// binds a pattern).
fn callable_shape(ast: &Ast<'_>, id: NodeId) -> Shape {
    let node = ast.node(id);
    let flags = syntax::function_flags(ast, id);
    // `typeeraser.go` erases an explicit `this` parameter, so arity counts
    // the parameters that remain.
    let parameters: Vec<NodeId> = syntax::ids(node, "parameters")
        .iter()
        .copied()
        .filter(|&parameter| !syntax::is_this_parameter(ast, parameter))
        .collect();
    let ordinary = match node.syntax_kind {
        K::MethodDeclaration => true,
        K::GetAccessor => parameters.is_empty(),
        K::SetAccessor => {
            parameters.len() == 1 && {
                let parameter = ast.node(parameters[0]);
                syntax::id(parameter, "name").is_some_and(|name| {
                    matches!(
                        ast.node(name).syntax_kind,
                        K::Identifier | K::ObjectBindingPattern | K::ArrayBindingPattern
                    )
                }) && syntax::id(parameter, "dotDotDotToken").is_none()
                    && syntax::id(parameter, "questionToken").is_none()
            }
        }
        _ => return Shape::None,
    };
    // Async and generator methods are modeled callables: their calls'
    // values are deferrals (rows 3 and 16).
    if syntax::id(node, "body").is_none() || flags.is_invalid() {
        Shape::None
    } else if ordinary {
        Shape::Ordinary
    } else {
        Shape::RejectedAccessor
    }
}

pub(super) fn ordinary_accessor(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    matches!(ast.node(id).syntax_kind, K::GetAccessor | K::SetAccessor)
        && ordinary_callable(ast, parents, id, |parent| admitted_class(ast, parent))
}

/// ECMA-262 ClassDefinitionEvaluation / MakeClassConstructor admission.
/// Heritage and decorators retain their syntax owners. A decorated class is
/// admitted too: its body is modeled, and its decorators are one domain at
/// the first of them (row 17, `Facts::file`).
pub(super) fn admitted_class(ast: &Ast<'_>, id: NodeId) -> bool {
    matches!(
        ast.node(id).syntax_kind,
        K::ClassDeclaration | K::ClassExpression
    )
}

/// ECMA-262 2026 (17th edition), Well-Known Symbols table. `metadata`
/// is a TypeScript library proposal entry, not an admitted runtime standard.
const WELL_KNOWN_SYMBOLS: &[&str] = &[
    "asyncDispose",
    "asyncIterator",
    "dispose",
    "hasInstance",
    "isConcatSpreadable",
    "iterator",
    "match",
    "matchAll",
    "replace",
    "search",
    "species",
    "split",
    "toPrimitive",
    "toStringTag",
    "unscopables",
];

/// The own property keys of `Object.prototype`, the built-in terminus of
/// every plain object's lookup: ECMA-262 2026 (17th edition) §20.1.3.1–7, and
/// the normative-optional legacy §20.1.3.8–9 (`__proto__` and the accessor
/// methods), which were Annex B.2.2 through the 16th edition. A read under
/// one of these keys reaches built-in, external code.
const OBJECT_PROTOTYPE: [&str; 12] = [
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__proto__",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
];

/// ECMA-262 2026 (17th edition), String/Number/Boolean/BigInt/Symbol
/// prototype properties (§22.1.3, §21.1.3, §20.3.3, §21.2.3, §20.4.3),
/// including the normative-optional legacy String methods (formerly Annex B).
/// `length` on strings is handled by StringGetOwnProperty, not this terminus.
const STRING_PROTOTYPE: &[&str] = &[
    "constructor",
    "at",
    "charAt",
    "charCodeAt",
    "codePointAt",
    "concat",
    "endsWith",
    "includes",
    "indexOf",
    "isWellFormed",
    "lastIndexOf",
    "localeCompare",
    "match",
    "matchAll",
    "normalize",
    "padEnd",
    "padStart",
    "repeat",
    "replace",
    "replaceAll",
    "search",
    "slice",
    "split",
    "startsWith",
    "substring",
    "toLocaleLowerCase",
    "toLocaleUpperCase",
    "toLowerCase",
    "toString",
    "toUpperCase",
    "toWellFormed",
    "trim",
    "trimEnd",
    "trimStart",
    "valueOf",
    "anchor",
    "big",
    "blink",
    "bold",
    "fixed",
    "fontcolor",
    "fontsize",
    "italics",
    "link",
    "small",
    "strike",
    "sub",
    "substr",
    "sup",
    "trimLeft",
    "trimRight",
];
const NUMBER_PROTOTYPE: &[&str] = &[
    "constructor",
    "toExponential",
    "toFixed",
    "toLocaleString",
    "toPrecision",
    "toString",
    "valueOf",
];
const BOOLEAN_PROTOTYPE: &[&str] = &["constructor", "toString", "valueOf"];
const BIGINT_PROTOTYPE: &[&str] = &["constructor", "toLocaleString", "toString", "valueOf"];
const SYMBOL_PROTOTYPE: &[&str] = &["constructor", "description", "toString", "valueOf"];

/// ECMA-262 2026 §22.2.6 and Annex B.2.4.1, independently audited in
/// V3aa. The bool identifies getter-only prototype accessors; all other
/// entries are writable methods/data. TypeScript's RegExp interface census
/// below consumes this same owner, including its symbol keys.
const REGEXP_PROTOTYPE: &[(&str, bool)] = &[
    ("constructor", false),
    ("exec", false),
    ("dotAll", true),
    ("flags", true),
    ("global", true),
    ("hasIndices", true),
    ("ignoreCase", true),
    ("multiline", true),
    ("source", true),
    ("sticky", true),
    ("test", false),
    ("toString", false),
    ("unicode", true),
    ("unicodeSets", true),
    ("compile", false),
];
const REGEXP_SYMBOLS: &[&str] = &["match", "matchAll", "replace", "search", "split"];

/// Every text key that `lookup`, `regexp_member` or `promise_member` may
/// classify as other than plain data or elements on some receiver kind:
/// a function's or class's `name`, `length`, `caller`, `arguments` and
/// `prototype`, an array's `length`, a RegExp's `lastIndex` and its
/// prototype's accessors, and `__proto__`. Beside an owner's descriptor
/// keys, these are the only names under which a dynamic walk can need an
/// exact child (`Solver::complete_walks`); whether it does, those
/// functions decide.
#[allow(
    clippy::disallowed_methods,
    reason = "constant arrays, collected into an ordered set"
)]
pub(super) fn special_names() -> impl Iterator<Item = &'static str> {
    FUNCTION_COMPUTED
        .iter()
        .copied()
        .chain([
            "caller",
            "arguments",
            "prototype",
            LENGTH,
            REGEXP_LAST_INDEX,
            PROTO,
        ])
        .chain(REGEXP_PROTOTYPE.iter().map(|&(name, _)| name))
}
pub(super) const REGEXP_LAST_INDEX: &str = "lastIndex";

/// OrdinaryGet / OrdinarySetWithOwnDescriptor for RegExp instances.
/// lastIndex uses allocated own storage, never a terminus or read-site value.
/// A class DefineField can shadow a prototype accessor; an ordinary store
/// cannot. Unsupported descriptor changes retain the shared explicit boundary.
pub(super) fn regexp_member(key: &Key, access: Access, object: Member) -> Member {
    let accessor = match key {
        Key::Text(name) => REGEXP_PROTOTYPE
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, accessor)| *accessor),
        Key::Symbol(name) => REGEXP_SYMBOLS.contains(name).then_some(false),
        Key::Private { .. } => None,
    };
    match (access, accessor) {
        (Access::Load, Some(_)) => Member::Field { terminus: true },
        (Access::Store, Some(true)) => Member::DefinedOrDeferred(
            "store through a getter-only RegExp prototype accessor cannot create an own field",
        ),
        _ => object,
    }
}

/// `Promise.prototype`'s string-keyed members (ECMA-262 27.2.5), all data
/// properties; its one symbol-keyed member is `Symbol.toStringTag`.
const PROMISE_PROTOTYPE: [&str; 4] = ["constructor", "then", "catch", "finally"];

/// OrdinaryGet for an `async_result` (V4c): its own fields, then
/// `Promise.prototype`, then `Object.prototype`. A read of a `Promise.prototype`
/// member reaches that built-in terminus; every store is an ordinary object's.
pub(super) fn promise_member(key: &Key, access: Access, object: Member) -> Member {
    let builtin = match key {
        Key::Text(name) => PROMISE_PROTOTYPE.contains(&name.as_str()),
        Key::Symbol(name) => *name == "toStringTag",
        Key::Private { .. } => false,
    };
    if access == Access::Load && builtin {
        Member::Field { terminus: true }
    } else {
        object
    }
}

#[derive(Clone, Copy)]
pub(super) enum Primitive {
    String(usize),
    Number,
    Boolean,
    BigInt,
}

/// ECMA-262 StringGetOwnProperty: CanonicalNumericIndexString followed by
/// integral, non-negative, non-negative-zero and string-length checks. Reuse
/// the number spelling owner; array numeric-name abstraction is wider.
fn string_index(key: &str, length: f64) -> bool {
    crate::numbers::numeric_literal_name_value(key)
        .is_some_and(|n| n >= 0.0 && n.fract() == 0.0 && n < length)
}

/// ECMA-262 ToObject / StringGetOwnProperty and the shared terminus table.
/// None retains the ordinary unsupported/unknown receiver boundary. The two
/// flags denote language-created own values and external prototype reads;
/// a dynamic key can have both. No primitive storage or wrapper is allocated.
pub(super) fn primitive_read(graph: &Graph, origin: Id, property: usize) -> Option<(bool, bool)> {
    if !graph.primitive(origin)
        || graph.nullish_origins.contains(&origin)
        || graph.instanceof_properties.contains(&property)
    {
        return None;
    }
    let kind = graph.primitive_kinds.get(&origin).copied();
    let computed = graph.kind(origin) == "computed";
    let symbol = graph.kind(origin) == "symbol";
    if kind.is_none() && !computed && !symbol {
        return None;
    }
    let string_length = match kind {
        Some(Primitive::String(length)) => Some(length as f64),
        _ if computed => Some(9_007_199_254_740_991.0),
        _ => None,
    };
    let Some(key) = graph.properties[property].key.as_ref() else {
        return Some((string_length.is_some(), true));
    };
    let own = matches!(key, Key::Text(name) if string_length.is_some_and(|len| name == "length" || string_index(name, len)));
    let external = match key {
        Key::Private { .. } => return None,
        Key::Text(name) => {
            OBJECT_PROTOTYPE.contains(&name.as_str())
                || (computed || matches!(kind, Some(Primitive::String(_))))
                    && STRING_PROTOTYPE.contains(&name.as_str())
                || (computed || matches!(kind, Some(Primitive::Number)))
                    && NUMBER_PROTOTYPE.contains(&name.as_str())
                || (computed || matches!(kind, Some(Primitive::Boolean)))
                    && BOOLEAN_PROTOTYPE.contains(&name.as_str())
                || (computed || matches!(kind, Some(Primitive::BigInt)))
                    && BIGINT_PROTOTYPE.contains(&name.as_str())
                || (computed || symbol) && SYMBOL_PROTOTYPE.contains(&name.as_str())
        }
        Key::Symbol(name) => {
            (computed || matches!(kind, Some(Primitive::String(_)))) && *name == "iterator"
                || (computed || matches!(kind, Some(Primitive::BigInt))) && *name == "toStringTag"
                || (computed || symbol) && matches!(*name, "toPrimitive" | "toStringTag")
        }
    };
    Some((own, external))
}

/// The own string keys of `Array.prototype`, the built-in terminus of every
/// array's lookup before `Object.prototype`: ECMA-262 2026 (17th edition)
/// §23.1.3.1–39. Its symbol keys (§23.1.3.40–41, `%Symbol.iterator%` and
/// `%Symbol.unscopables%`) are classified separately by typed identity.
/// A read under one of these keys reaches built-in,
/// external code.
const ARRAY_PROTOTYPE: [&str; 39] = [
    "at",
    "concat",
    "constructor",
    "copyWithin",
    "entries",
    "every",
    "fill",
    "filter",
    "find",
    "findIndex",
    "findLast",
    "findLastIndex",
    "flat",
    "flatMap",
    "forEach",
    "includes",
    "indexOf",
    "join",
    "keys",
    "lastIndexOf",
    "map",
    "pop",
    "push",
    "reduce",
    "reduceRight",
    "reverse",
    "shift",
    "slice",
    "some",
    "sort",
    "splice",
    "toLocaleString",
    "toReversed",
    "toSorted",
    "toSpliced",
    "toString",
    "unshift",
    "values",
    "with",
];

/// Whether a read of `key` on a `json_module` value may reach its built-in
/// terminus (design Part V terminus table): a JSON value is an object, an
/// array, a string, a number, a boolean or `null`, so the union of
/// `Array.prototype`, the primitive wrapper prototypes and
/// `Object.prototype`, with the array and string iterators.
pub(super) fn json_terminus(key: &Key) -> bool {
    match key {
        Key::Text(name) => {
            let name = name.as_str();
            OBJECT_PROTOTYPE.contains(&name)
                || ARRAY_PROTOTYPE.contains(&name)
                || STRING_PROTOTYPE.contains(&name)
                || NUMBER_PROTOTYPE.contains(&name)
                || BOOLEAN_PROTOTYPE.contains(&name)
        }
        Key::Symbol(name) => matches!(*name, "iterator" | "unscopables"),
        Key::Private { .. } => false,
    }
}

/// An array's own `length` (ECMA-262 Array exotic objects): language-defined,
/// not a terminus read. A read computes a number; a write is ArraySetLength.
const LENGTH: &str = "length";

/// ECMA-262 2026 §20.2.3, Function.prototype's own string members,
/// including the legacy caller/arguments accessors. Symbol.hasInstance is
/// a symbol, never the string "Symbol.hasInstance"; lookup classifies it separately.
const FUNCTION_PROTOTYPE: [&str; 7] = [
    "constructor",
    "apply",
    "bind",
    "call",
    "toString",
    "caller",
    "arguments",
];
/// SetFunctionName and SetFunctionLength define non-writable own values.
const FUNCTION_COMPUTED: [&str; 2] = ["name", LENGTH];
const FUNCTION_SPECIAL_WRITE: &str = "writes to function name/length or legacy caller/arguments have special descriptor semantics; their effects are deferred";

/// Language-created public own names, using the same inventory as lookup.
/// Dynamic stores also admit the built-in Annex B setter; reads already carry
/// a terminus unknown. This is not enumeration of internal graph storage.
pub(super) fn dynamic_keys(kind: Allocation, access: Access) -> Vec<&'static str> {
    let mut keys = match kind {
        Allocation::Array => vec![LENGTH],
        Allocation::RegExp => vec![REGEXP_LAST_INDEX],
        Allocation::Function | Allocation::Class => FUNCTION_COMPUTED.to_vec(),
        Allocation::Object
        | Allocation::Map
        | Allocation::Set
        | Allocation::MapIterator
        | Allocation::ClassPrototype
        | Allocation::AsyncResult
        | Allocation::Json
        | Allocation::Enum => Vec::new(),
    };
    if access == Access::Store {
        keys.push(PROTO);
    }
    keys
}

/// What the exact `key` addresses on each modeled receiver kind (design
/// Part V, built-in terminus table). On a plain object it is the object's
/// own field, then `Object.prototype`. On an array every numeric name
/// (`numbers.rs`, TypeScript `isNumericLiteralName`) addresses the one
/// elements slot: a may abstraction that merges indices, and names such as
/// "1.5" and "-1" that are not array indices; `length` is the array's own;
/// any other key is its own field, then `Array.prototype` and
/// `Object.prototype`. Functions retain exact numeric fields, their own
/// computed name/length and the Function.prototype/Object.prototype boundary.
/// Only a read reaches a terminus. Special writes are classified here too,
/// so the solver never reconstructs a key or descriptor decision.
pub(super) fn lookup(
    key: &Key,
    access: Access,
    implicit_instanceof: bool,
) -> (Member, Member, Member, Member) {
    let read = access == Access::Load;
    let key = match key {
        Key::Private { .. } => {
            let field = Member::Field { terminus: false };
            return (field, field, field, field);
        }
        Key::Text(key) => key.as_str(),
        Key::Symbol(symbol) => {
            let field = Member::Field { terminus: false };
            let array = Member::Field {
                terminus: read && matches!(*symbol, "iterator" | "unscopables"),
            };
            let function = Member::Field {
                // ECMA-262 InstanceofOperator / OrdinaryHasInstance: only
                // the implicit Function.prototype branch runs no user code.
                // Authored storage, descriptors and opaque links still use
                // the ordinary property solver.
                terminus: read && *symbol == "hasInstance" && !implicit_instanceof,
            };
            return (field, array, function, function);
        }
    };
    let object = OBJECT_PROTOTYPE.contains(&key);
    let array = if crate::numbers::is_numeric_literal_name(key) {
        Member::Elements
    } else if key == LENGTH {
        if read {
            Member::Computed
        } else {
            Member::ArrayLength
        }
    } else {
        Member::Field {
            terminus: read && (object || ARRAY_PROTOTYPE.contains(&key)),
        }
    };
    let function =
        if !read && (FUNCTION_COMPUTED.contains(&key) || matches!(key, "caller" | "arguments")) {
            Member::DeferredWrite(FUNCTION_SPECIAL_WRITE)
        } else if FUNCTION_COMPUTED.contains(&key) {
            Member::Computed
        } else {
            Member::Field {
                terminus: read && (object || FUNCTION_PROTOTYPE.contains(&key)),
            }
        };
    if !read && key == PROTO {
        return (
            Member::PrototypeSetter,
            Member::PrototypeSetter,
            Member::PrototypeSetter,
            Member::PrototypeSetter,
        );
    }
    let class = if !read && key == "prototype" {
        Member::DeferredWrite("a class prototype property is non-writable; stores are deferred")
    } else if read && FUNCTION_COMPUTED.contains(&key) {
        Member::DefinedOrComputed
    } else if !read && FUNCTION_COMPUTED.contains(&key) {
        Member::DefinedOrDeferred(FUNCTION_SPECIAL_WRITE)
    } else {
        function
    };
    (
        Member::Field {
            terminus: read && object,
        },
        array,
        function,
        class,
    )
}

/// TypeScript transformPublicFieldInitializer / transformPropertyWorker /
/// transformConstructorBody: native public fields define even without a value;
/// downlevel static fields without initializers emit nothing, and legacy
/// instance assignment emit omits uninitialized declarations. Optional and
/// definite-assignment tokens do not change these runtime actions.
fn field_action(
    define: bool,
    standard: bool,
    is_static: bool,
    initialized: bool,
) -> Option<Operation> {
    if standard || define && (!is_static || initialized) {
        Some(Operation::Initialize)
    } else if initialized {
        Some(Operation::Access(Access::Store))
    } else {
        None
    }
}

/// ClassElementEvaluation and transformAutoAccessor field admission. Erasure is
/// separate: abstract/declare syntax is removed before runtime collection.
pub(super) fn ordinary_field(ast: &Ast<'_>, parents: &[Option<NodeId>], id: NodeId) -> bool {
    field_shape(ast, id) && parents[id.index()].is_some_and(|class| admitted_class(ast, class))
}

fn field_shape(ast: &Ast<'_>, id: NodeId) -> bool {
    ast.node(id).syntax_kind == K::PropertyDeclaration
}

/// Whether the rest parameter at `position` of `parameters` is one TypeScript
/// 7.0.2 accepts, which FunctionDeclarationInstantiation binds to a new array
/// of the arguments after the fixed parameters: the rest arm of
/// `checkGrammarParameterList`, last (TS1014), with no trailing comma
/// (TS1013), `?` (TS1047) or initializer (TS1048).
fn valid_rest(
    ast: &Ast<'_>,
    parameters: &[NodeId],
    position: usize,
    control: &Control,
) -> Result<bool, crate::resources::Stop> {
    let parameter = ast.node(parameters[position]);
    Ok(position + 1 == parameters.len()
        && syntax::id(parameter, "questionToken").is_none()
        && syntax::id(parameter, "initializer").is_none()
        && !syntax::has_trailing_comma(ast, parameters[position], Some(control))?)
}

/// Whether `statement` is a `for … of` that row 8's iteration models
/// (V4e-2): not a `for await`, whose asynchronous iteration stays deferred
/// at the statement.
fn modeled_for_of(ast: &Ast<'_>, statement: NodeId) -> bool {
    let syntax = ast.node(statement);
    syntax.syntax_kind == K::ForOfStatement && syntax::id(syntax, "awaitModifier").is_none()
}

/// Whether the declaration `owner` of a binding pattern is bound by a
/// `for … in`, `for await` or `catch` head, whose value no modeled row
/// supplies yet: its pattern keeps row 4's interim deferral (V4f, and the
/// later breadth session). A `for … of` head is iterated (V4e-2).
fn header_declaration(ast: &Ast<'_>, parents: &[Option<NodeId>], owner: NodeId) -> bool {
    ast.node(owner).syntax_kind == K::VariableDeclaration
        && parents[owner.index()].is_some_and(|parent| {
            ast.node(parent).syntax_kind == K::CatchClause
                || parents[parent.index()].is_some_and(|statement| {
                    matches!(
                        ast.node(statement).syntax_kind,
                        K::ForOfStatement | K::ForInStatement
                    ) && !modeled_for_of(ast, statement)
                })
        })
}

/// Row 4 for the binding element `element`: the node whose interim
/// deferral it keeps, or None when its pattern is modeled (V4e). A pattern
/// a `for … in`, `for await` or `catch` head binds keeps its root's
/// (`header_declaration`). TypeScript `WalkUpBindingElementsAndPatterns`
/// finds the owner the same way.
fn binding_interim(ast: &Ast<'_>, parents: &[Option<NodeId>], element: NodeId) -> Option<NodeId> {
    let mut pattern = parents[element.index()]?;
    loop {
        let owner = parents[pattern.index()]?;
        if ast.node(owner).syntax_kind == K::BindingElement {
            pattern = parents[owner.index()]?;
            continue;
        }
        return header_declaration(ast, parents, owner).then_some(pattern);
    }
}

/// Whether the object or array literal `literal` is an assignment pattern
/// that V4e models (`DestructuringAssignmentEvaluation`): the target of an
/// ordinary `=` assignment or the head of a `for … of`
/// (`modeled_for_of`), reached through object and array patterns, their
/// rests and their defaults. The head of a `for … in` or `for await`
/// keeps row 4's interim deferral. The climb is
/// `syntax::assignment_target`'s, with a default's `=` as a step.
fn modeled_assignment_pattern(ast: &Ast<'_>, parents: &[Option<NodeId>], literal: NodeId) -> bool {
    let mut node = literal;
    loop {
        let Some(parent) = parents[node.index()] else {
            return false;
        };
        let syntax = ast.node(parent);
        match syntax.syntax_kind {
            K::ParenthesizedExpression
            | K::NonNullExpression
            | K::ObjectLiteralExpression
            | K::ArrayLiteralExpression
            | K::SpreadAssignment
            | K::SpreadElement => node = parent,
            K::PropertyAssignment if syntax::id(syntax, "initializer") == Some(node) => {
                node = parent;
            }
            K::BinaryExpression
                if syntax::id(syntax, "left") == Some(node)
                    && syntax::id(syntax, "operatorToken")
                        .is_some_and(|op| ast.node(op).syntax_kind == K::EqualsToken) =>
            {
                // A default of an element (`{ a: { b } = d }`, `[{ b } = d]`)
                // climbs on; any other `=` is the assignment.
                match parents[parent.index()] {
                    Some(element)
                        if ast.node(element).syntax_kind == K::PropertyAssignment
                            && syntax::id(ast.node(element), "initializer") == Some(parent) =>
                    {
                        node = element;
                    }
                    Some(element) if ast.node(element).syntax_kind == K::ArrayLiteralExpression => {
                        node = parent;
                    }
                    _ => return true,
                }
            }
            K::ForOfStatement if syntax::id(syntax, "initializer") == Some(node) => {
                return modeled_for_of(ast, parent);
            }
            _ => return false,
        }
    }
}

/// The `Object.prototype.__proto__` accessor: a write under this key calls
/// its setter rather than defining a data property.
const PROTO: &str = "__proto__";

/// Which shared owner spells a property operation's key.
#[derive(Clone, Copy)]
enum Name {
    /// `o.p`: the name's runtime key (`access_name_key`).
    Dot,
    /// `o[k]`: the literal-key syntax (`element_access_name_syntax`).
    Element,
    /// An object-literal member: its runtime key
    /// (`runtime_property_key_syntax`).
    Member,
    /// Class names use the same exact spelling, without object-literal __proto__ syntax.
    ClassMember,
    Private(bool),
    PrototypeInitializer,
    /// A key the JSX transform writes (`fixed_names`, by index): a factory
    /// member, a props attribute or `children`, a development field. With
    /// `true`, its name node spells it in source (an attribute name), which
    /// selects the field as an object literal's key does.
    Fixed(usize, bool),
    /// An object pattern element's key (ECMA-262 `PropertyBindingInitialization`
    /// and `PropertyDestructuringAssignmentEvaluation` evaluate the same
    /// `PropertyName` an object-literal member does): its runtime key
    /// (`runtime_property_key_syntax`). The read names no member, so it
    /// roots no selection.
    Pattern,
}

/// A property operation whose key is spelled after the file's captured tree
/// is released.
#[derive(Clone, Copy)]
pub(super) enum Operation {
    Access(Access),
    Define(Definition),
    Initialize,
    Auto {
        identity: Id,
        owner: Id,
        fixed: Option<Id>,
    },
    /// A declaration with no emitted store still projects existing storage.
    Project,
    /// An accessor TypeScript rejects (`Shape::RejectedAccessor`, row 31):
    /// one unknown exchanged with the (owner, key) field, as a collision's
    /// is (row 28), into which the accessor function escapes.
    Deferred,
}
struct Pending {
    name: ExpressionRoot,
    /// The slot of an element access's or computed name's key operand,
    /// whose values a trap or an enumeration may receive (rows 36 and 37).
    key: Option<Id>,
    spelling: Name,
    receiver: Id,
    value: Id,
    operation: Operation,
    location: Location,
    name_location: Location,
}
impl Pending {
    /// PropertyDefinitionEvaluation / transformAutoAccessor: instance
    /// redirectors live on the prototype, separately from the construction
    /// receiver that receives their backing initialization.
    fn definition_owner(&self) -> Id {
        match self.operation {
            Operation::Auto { owner, .. } => owner,
            _ => self.receiver,
        }
    }
}

/// An anonymous `export default function`, whose binder declaration is
/// anchored at its `default` keyword (`collect.rs` `default_keyword`).
struct DefaultExport {
    file: FileId,
    anchor: Span,
    location: Location,
    origin: Id,
}

/// A decorated accessor and another accessor of its class and placement,
/// which `getAllAccessorDeclarations` pairs with it when their property
/// names match (`Facts::pair_accessors`): the bindings the other's
/// annotations would read for the metadata, and the decorator domain.
struct AccessorPair {
    decorated: ExpressionRoot,
    pair: ExpressionRoot,
    bindings: Vec<Id>,
    unknown: Id,
    location: Location,
}

/// One runtime declaration of a TypeScript enum or namespace
/// (`runtimesyntax.go` `visitEnumDeclaration`, `visitModuleDeclaration`): its
/// emit `(function (N) { … })(N || (N = {}))` runs its body on `container`,
/// the binding's value, or one fresh object per merged declaration's symbol
/// when the binding holds no function or class (`Facts::finish_declarations`).
struct DeclaredObject {
    binding: Id,
    container: Id,
    location: Location,
    enumeration: bool,
}

/// What an import of a JSON module reads (row 25): its value, or a property
/// of it under the key, if it spells one exactly.
enum JsonRead {
    Value,
    Property(Option<Key>),
}

/// A selected name's read (`Facts::select_denoted`), and the read nodes of
/// the binding's actual uses, which hold what the solver computes for them
/// (owner ruling 6, point 2).
#[derive(Clone)]
pub(super) struct SelectedDenoted {
    pub read: Id,
    pub reads: Vec<Id>,
}

/// The binding a selected name with no slot of its own denotes, which
/// `Facts::name_value` matches each read against (`selected_reads`).
struct SelectedBinding {
    denotation: ValueDenotation,
    /// For a denotation without an identity (`Undecided`), the occurrence
    /// index's targets of the selected name, which a read of it shares.
    symbols: Vec<SymbolId>,
}

/// One enum member whose reverse mapping `Facts::reverse_mappings` decides
/// once its initializer can be classified (`runtimesyntax.go`
/// `transformEnumMember`).
struct EnumMember {
    /// The enum declaration's container, the emit's `E`.
    container: Id,
    /// The member's initializer, if any.
    initializer: Option<ExpressionRoot>,
    /// The member's value slot.
    value: Id,
    /// Whether the member stores anything (a private name stores nothing).
    stored: bool,
    location: Location,
    name_location: Location,
    /// Whether this member is the first of its declaration.
    first: bool,
}

struct IntrinsicRead {
    receiver: NodeId,
    symbol: &'static str,
    declaration: (FileId, Span),
}

/// Test-only: per project configuration, a syntax kind that takes the
/// no-row failure, so a test reaches it through `Project::value_flow`. Keyed
/// by configuration, so concurrent tests of other projects are unaffected.
#[cfg(test)]
pub(super) static FORCED_NO_ROW: std::sync::Mutex<Vec<(std::path::PathBuf, K)>> =
    std::sync::Mutex::new(Vec::new());

#[derive(Default)]
pub(super) struct Facts {
    pub graph: Graph,
    #[cfg(test)]
    eager_syntax_slots: bool,
    /// Test-only: walked runtime syntax of this kind takes the no-row
    /// failure (`FORCED_NO_ROW`).
    #[cfg(test)]
    unclassified: Option<K>,
    pub bindings: FastMap<SymbolId, Id>,
    pub expressions: FastMap<(FileId, Span), Id>,
    /// The modeled functions each named function declaration binds.
    pub declared: FastMap<Id, Vec<usize>>,
    /// Each admitted member, by its name token: exact own storage, or an
    /// instance field projected over its class construction receiver. Accessors identify
    /// the readable property, never either descriptor callable. A literal
    /// computed name (`["k"]`) is recorded at its whole span, which either
    /// bracket selects. Runtime keys retain a projection over solved storage;
    /// patterns and prototype-initializer syntax have no admitted field.
    pub members: FastMap<(FileId, Span), super::graph::OwnProperty>,
    /// The name of each enum member and namespace export the emit stores
    /// on its enum or namespace object (`runtimesyntax.go`
    /// `transformEnumMember`'s `E["A"] = …`, `visitModuleDeclaration`'s
    /// `N.x = …`), by its file and name span: that field of every object the
    /// declaration's container holds. Selecting the name roots there (owner
    /// ruling 5), as an object-literal member's name roots at `members`.
    pub declared_members: FastMap<(FileId, Span), super::graph::OwnProperty>,
    defined: FastSet<Id>,
    /// Each binding read: the binding, the read's value and its location.
    reads: Vec<(Id, Id, Location)>,
    /// Per binding with no examined definition, its reads' own unknowns, in
    /// read order: a selection of the binding itself stands for every read.
    pub external_reads: FastMap<Id, Vec<Id>>,
    /// The name of each dot `delete`, by deletion, spelled before release.
    deletion_names: Vec<(usize, ExpressionRoot)>,
    /// The key of each element an object rest's pattern names besides the
    /// rest, by copy (`graph.copies`), spelled before release.
    rest_exclusions: Vec<(usize, ExpressionRoot)>,
    external_writes: Vec<(Id, Id, Location)>,
    pending: Vec<Pending>,
    /// The exact keys of `Name::Fixed` operations.
    fixed_names: Vec<String>,
    literal_keys: Vec<(Id, ExpressionRoot)>,
    /// Each private name, with the value and the tested operand of a
    /// `#x in o` test it names.
    private_checks: Vec<(ExpressionRoot, Option<Id>, Option<Id>)>,
    private_entries: FastMap<(FileId, Span), RuntimeEntry>,
    defaults: Vec<DefaultExport>,
    symbols: HashMap<&'static str, Id>,
    /// Whether any examined code reads `new.target` (row 21).
    new_target_read: bool,
    /// The namespace object of each module that one is made for
    /// (`namespace`), by module; its fields are filled after every file.
    namespaces: BTreeMap<FileId, Id>,
    /// The summary namespace of non-literal `import()` (row 18), once one
    /// exists.
    summary: Option<Id>,
    /// The `json_module` origin of each JSON module read (row 25), by file.
    json_modules: BTreeMap<FileId, Id>,
    /// The runtime enum and namespace declarations, in walk order.
    declared_objects: Vec<DeclaredObject>,
    /// The members of the file's enum declarations, in source order, whose
    /// reverse mappings `reverse_mappings` stores.
    enum_members: Vec<EnumMember>,
    /// The bindings a function or class declaration initializes, which an
    /// enum or namespace merged with them extends (`finish_declarations`).
    callable_bindings: FastSet<Id>,
    /// Row 17's candidate accessor pairs, resolved once their names are
    /// spelled (`pair_accessors`).
    accessor_pairs: Vec<AccessorPair>,
    /// Export bindings made from their declaration (`export_binding`), by
    /// declaration anchor.
    declared_exports: BTreeMap<(FileId, usize, usize), Id>,
    /// The variable each `import x = A.b` alias emits (`alias_slot`), by the
    /// alias's file and name span.
    alias_slots: BTreeMap<(FileId, usize, usize), Id>,
    /// What the selected name reads when it is a field or a JSON property
    /// with no binding (`select_denoted`).
    pub selected_denoted: Option<SelectedDenoted>,
    selected_binding: Option<SelectedBinding>,
    selected_reads: Vec<Id>,
    /// The module and export name of each export whose denotation is the
    /// selected binding's (`prepare_namespaces`).
    selected_exports: Vec<(FileId, Key)>,
}
impl Facts {
    #[cfg(test)]
    pub fn collect(
        project: &Project,
        source: &mut Source<'_, '_>,
        control: &Control,
        selected: (FileId, Span),
        selected_name: bool,
    ) -> Result<Self, AnalysisError> {
        let mut facts = Self::default();
        facts.populate(project, source, control, Some(selected), selected_name)?;
        Ok(facts)
    }

    pub(super) fn populate(
        &mut self,
        project: &Project,
        source: &mut Source<'_, '_>,
        control: &Control,
        selected: Option<(FileId, Span)>,
        selected_name: bool,
    ) -> Result<(), AnalysisError> {
        #[cfg(test)]
        {
            self.unclassified = FORCED_NO_ROW
                .lock()
                .expect("forced kinds")
                .iter()
                .find(|(config, _)| *config == project.config)
                .map(|&(_, kind)| kind);
        }
        let facts = self;
        if let Some(selected) = selected.filter(|_| selected_name) {
            facts.selected_binding = project
                .bindings
                .value_denotation(selected.0, selected.1.start)
                .cloned()
                .map(|denotation| SelectedBinding {
                    denotation,
                    symbols: match project
                        .bindings
                        .index
                        .occurrence_at(selected.0, selected.1.start)
                        .map(|o| o.target)
                    {
                        Some(OccurrenceTarget::Symbols(symbols)) => symbols.to_vec(),
                        _ => Vec::new(),
                    },
                });
        }
        let mut files: Vec<_> = project
            .sources
            .ids()
            .filter(|&f| project.bindings.reference_file_is_searched(f))
            .collect();
        files.sort_by(|&a, &b| {
            project
                .sources
                .get(a)
                .display
                .cmp(&project.sources.get(b).display)
        });
        // Row 25: a JSON module has no code; its value is one
        // `json_module` origin, which its imports read.
        let json = |file| {
            super::super::CheckerInputs::from_project(project, Some(control))
                .bindings
                .file_is_json(file)
        };
        // Every other file's syntax is captured in this order, first by
        // `intrinsic_reads`, so it can be parsed ahead.
        let code = files.iter().copied().filter(|&file| !json(file)).collect();
        source.parse_ahead(code, |source| {
            for file in files {
                control.check().map_err(super::super::resource_failure)?;
                if json(file) {
                    continue;
                }
                let intrinsics = Self::intrinsic_reads(project, source, file, control)?;
                {
                    let (ast, parents, positions) = source.positioned_syntax(file)?;
                    facts.file(
                        project,
                        file,
                        (ast, parents, positions),
                        &intrinsics,
                        control,
                        selected.filter(|s| s.0 == file).map(|s| s.1),
                    )?;
                }
                facts.properties(source, control)?;
                facts.pair_accessors(source, control)?;
                source.release_syntax(file);
            }
            Ok::<_, AnalysisError>(())
        })?;
        facts.finish_declarations(control)?;
        let exports = facts.prepare_namespaces(project, control)?;
        facts.default_exports(project)?;
        facts.finish_namespaces(project, control, exports)?;
        // Only a selection of the name token itself reads what the name
        // denotes; an expression that starts with it (`En.Num`) is its own
        // value.
        if let Some(selected) =
            selected.filter(|s| selected_name && !facts.declared_members.contains_key(s))
        {
            facts.select_denoted(project, selected)?;
        }
        // Row 21: once any `new.target` is read, every function has a slot,
        // so that `super(…)` can forward the incoming value.
        if facts.new_target_read {
            for function in 0..facts.graph.functions.len() {
                facts.new_target(function);
            }
        }
        // ECMA-262 GetValue/PutValue can reach an Object Environment
        // Record's [[Get]]/[[Set]]. Ambient syntax emits no binding, so a
        // read may return any external value: each read has its own unknown,
        // which reaches no other use (R16, family row 32). Values project
        // writes store in the binding still reach its reads through it.
        let mut reads = std::mem::take(&mut facts.reads);
        reads.sort_by(|a, b| a.2.cmp(&b.2).then(a.1.cmp(&b.1)));
        for (binding, current, location) in reads {
            control.check().map_err(super::super::resource_failure)?;
            if !facts.defined.contains(&binding) {
                let unknown = facts.graph.boundary(
                    location.clone(),
                    "binding has no examined runtime definition; access may invoke external code with writes or callbacks",
                );
                facts
                    .graph
                    .edge(unknown, current, Some(step(StepName::Escape, &location)));
                facts
                    .external_reads
                    .entry(binding)
                    .or_default()
                    .push(unknown);
            }
        }
        for (binding, stored, location) in std::mem::take(&mut facts.external_writes) {
            control.check().map_err(super::super::resource_failure)?;
            if !facts.defined.contains(&binding) {
                let unknown = facts.graph.boundary(location.clone(),
                    "binding write has no examined runtime definition; an external setter may retain the value or enter callbacks");
                facts
                    .graph
                    .edge(stored, unknown, Some(step(StepName::Escape, &location)));
            }
        }
        facts.script_globals(project, control)?;
        Ok(())
    }
    /// ECMA-262 GlobalDeclarationInstantiation: a script's top-level
    /// bindings live in the realm's global environment, which every other
    /// script in the realm shares (P16). Each has one unknown at its
    /// declaration (R4): external code may read it and, unless it is
    /// immutable, replace it. Global declaration ownership comes from the
    /// binder.
    fn script_globals(
        &mut self,
        project: &Project,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let inputs = super::super::CheckerInputs::from_project(project, Some(control));
        let mut global_declarations = FastSet::default();
        for file in project.sources.ids() {
            for span in inputs.bindings.global_declaration_anchors(file) {
                control.check().map_err(super::super::resource_failure)?;
                global_declarations.insert((file, span));
            }
        }
        let mut shared = Vec::new();
        #[allow(
            clippy::iter_over_hash_type,
            reason = "collected, then sorted totally below"
        )]
        for (&symbol, &slot) in &self.bindings {
            control.check().map_err(super::super::resource_failure)?;
            if self.defined.contains(&slot)
                && project
                    .bindings
                    .index
                    .sites(symbol)
                    .iter()
                    .any(|site| global_declarations.contains(&(site.file, site.span)))
            {
                shared.push(slot);
            }
        }
        // Slots are distinct; two symbols may share a declaration site.
        shared.sort_by(|&a, &b| self.graph.compare_locations(a, b).then(a.cmp(&b)));
        shared.dedup();
        for slot in shared {
            let unknown = self.graph.boundary(
                self.graph.location(slot),
                "script-global binding is shared with every script in the realm; other scripts may read or replace it",
            );
            self.graph.expose_binding(unknown, slot);
        }
        Ok(())
    }
    fn runtime_property(
        &mut self,
        pending: &Pending,
        singleton: bool,
        key_root: Option<ExpressionRoot>,
    ) -> Result<(), AnalysisError> {
        let access = match pending.operation {
            Operation::Access(access) => access,
            _ => Access::Store,
        };
        let slot = match key_root {
            Some(root) => *self
                .expressions
                .get(&(root.file, root.site.span))
                .ok_or_else(|| super::super::internal("runtime key has no owned value slot"))?,
            None => self.graph.node(
                site("literal", None, None, pending.name_location.clone()),
                Report::Origin,
            ),
        };
        self.graph
            .convert(slot, None, pending.name_location.clone(), None);
        let index = self.graph.properties.len();
        self.graph
            .runtime_keys
            .insert(index, (slot, singleton, pending.name_location.clone()));
        if matches!(pending.spelling, Name::Member | Name::ClassMember) {
            self.graph
                .member_operations
                .insert(index, pending.operation);
            #[allow(clippy::disallowed_methods, reason = "any")]
            let instances = self
                .graph
                .classes
                .values()
                .any(|class| class.receiver == pending.receiver);
            let backing = match pending.operation {
                Operation::Auto { identity, .. } => Some(identity),
                _ => None,
            };
            let name = (pending.name.file, pending.name.site.span);
            if matches!(
                (pending.spelling, pending.operation),
                (Name::Member, Operation::Access(Access::Store))
            ) {
                self.declared_members.insert(
                    name,
                    Graph::runtime_property(pending.receiver, index, true, None),
                );
            } else {
                self.members.insert(
                    name,
                    Graph::runtime_property(pending.receiver, index, instances, backing),
                );
            }
        }
        self.graph.properties.push(Property {
            receiver: pending.receiver,
            key: None,
            value: pending.value,
            access,
            location: pending.location.clone(),
            object: Member::Field { terminus: true },
            array: Member::Field { terminus: true },
            function: Member::Field { terminus: true },
            class: Member::Field { terminus: true },
        });
        Ok(())
    }
    /// The reverse mappings of the file's enum members (`runtimesyntax.go`
    /// `transformEnumMember`): the emit stores `E[value] = "name"` unless the
    /// member's value is a string. TypeScript decides with the checker's
    /// `GetEnumMemberValue`, which value flow does not run; it needs only a
    /// sound choice of storage, which syntax gives
    /// (`Source::syntactic_constant`, the owner of `IsSyntacticallyString`):
    /// - a certainly numeric value has a numeric key, which an enum object's
    ///   numeric reads take as its reverse mapping (`Allocation::Enum`). An
    ///   initializer that syntax decides is a number is one, and so is an
    ///   auto value after such a member, or first (`computeEnumMemberValue`
    ///   counts up from the previous number, from 0);
    /// - a syntactic string has none;
    /// - every other member, a constant TypeScript evaluates included, keeps
    ///   the emit's store of its name under its value as a runtime key: wider
    ///   than TypeScript's choice, but sound.
    fn reverse_mappings(
        &mut self,
        source: &mut Source<'_, '_>,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        let mut numeric = true;
        for member in std::mem::take(&mut self.enum_members) {
            control.check().map_err(super::super::resource_failure)?;
            if member.first {
                numeric = true;
            }
            let constant = match member.initializer {
                Some(root) => source.syntactic_constant(root)?,
                None if numeric => SyntacticConstant::Number,
                None => SyntacticConstant::Other,
            };
            numeric = constant == SyntacticConstant::Number;
            if constant != SyntacticConstant::Other || !member.stored {
                continue;
            }
            // `E[E["A"] = value] = "A"`: the name, under the value converted
            // to a key.
            let label = self.graph.node(
                site("expression", None, None, member.name_location),
                Report::Internal,
            );
            self.computed(label, super::graph::KeyClass::AnyString);
            self.graph
                .convert(member.value, None, member.location.clone(), None);
            let index = self.graph.properties.len();
            self.graph
                .runtime_keys
                .insert(index, (member.value, true, member.location.clone()));
            let field = Member::Field { terminus: true };
            self.graph.properties.push(Property {
                receiver: member.container,
                key: None,
                value: label,
                access: Access::Store,
                location: member.location,
                object: field,
                array: field,
                function: field,
                class: field,
            });
        }
        Ok(())
    }
    /// Spells pending syntax-known names and retains exact literal-origin
    /// metadata through Source's owners before syntax release. Access and
    /// definition keys share the same retained slots and monotone solver.
    /// `checkGrammarPrivateIdentifier` forbids the reserved `#constructor`
    /// name; unresolved private names retain their lexical-lookup boundary.
    /// Unrepresentable identities retain their
    /// boundary, while all other spelling failures remain whole failures.
    fn properties(
        &mut self,
        source: &mut Source<'_, '_>,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        self.reverse_mappings(source, control)?;
        for (origin, root) in std::mem::take(&mut self.literal_keys) {
            match source.element_access_name_syntax(root) {
                Ok(ElementAccessName::Text(key)) => {
                    self.graph.literal_keys.insert(origin, key.into());
                }
                Ok(_) => return Err(super::super::internal("literal key has no spelling")),
                Err(AnalysisError::Semantic(error))
                    if error.reason
                        == crate::analysis::SemanticFailureReason::UnrepresentableIdentity
                            .into() =>
                {
                    self.graph.unrepresentable_keys.insert(origin);
                }
                Err(error) => return Err(error),
            }
        }
        for (deletion, root) in std::mem::take(&mut self.deletion_names) {
            match source.access_name_key(root) {
                Ok(key) => self.graph.deletions[deletion].name = Some(key.into()),
                // No exact spelling: the deletion may remove any key.
                Err(AnalysisError::Semantic(error))
                    if error.reason
                        == crate::analysis::SemanticFailureReason::UnrepresentableIdentity
                            .into() => {}
                Err(error) => return Err(error),
            }
        }
        for (copy, root) in std::mem::take(&mut self.rest_exclusions) {
            match source.runtime_property_key_syntax(root) {
                Ok(EffectivePropertyName::Text(key)) => {
                    self.graph.copies[copy].excluded.push(key.into());
                }
                // A dynamic or unrepresentable key excludes nothing, so the
                // rest holds a superset of what it receives.
                Ok(EffectivePropertyName::Dynamic(_)) => {}
                Err(AnalysisError::Semantic(error))
                    if error.reason
                        == crate::analysis::SemanticFailureReason::UnrepresentableIdentity
                            .into() => {}
                Err(error) => return Err(error),
            }
        }
        for (root, value, operand) in std::mem::take(&mut self.private_checks) {
            let description = source
                .private_identifier_text(root)
                .map_err(AnalysisError::from)?;
            let declaration = source.declaration_from_expression_root(root)?;
            if description == "#constructor"
                || source
                    .lookup_private_identifier_declaration(&description, declaration, None, |_| {})
                    .map_err(AnalysisError::from)?
                    .is_none()
            {
                // Row 31: a deferral at the name. An access's own operation
                // takes its unknown below; a `#x in o` test's value is it.
                let unknown = self.graph.unknown(
                    source.declaration_location(declaration)?,
                    "unsupported_semantic_form",
                    "private name has no lexical declaration",
                );
                if let Some(value) = value {
                    self.graph.edge(unknown, value, None);
                }
                if let Some(operand) = operand {
                    self.graph
                        .edge(operand, unknown, Some(node_step(StepName::Escape, unknown)));
                }
            }
        }
        let mut resolved = Vec::new();
        for pending in std::mem::take(&mut self.pending) {
            control.check().map_err(super::super::resource_failure)?;
            if let Name::Private(_) = pending.spelling {
                let description = source
                    .private_identifier_text(pending.name)
                    .map_err(AnalysisError::from)?;
                let declaration = source.declaration_from_expression_root(pending.name)?;
                // `checkGrammarPrivateIdentifier` forbids `#constructor`.
                if let Some((class, _)) = (description != "#constructor")
                    .then(|| {
                        source.lookup_private_identifier_declaration(
                            &description,
                            declaration,
                            None,
                            |_| {},
                        )
                    })
                    .transpose()
                    .map_err(AnalysisError::from)?
                    .flatten()
                {
                    let key = Key::Private {
                        class: source.declaration_location(class)?,
                        name: description,
                    };
                    resolved.push((pending, key));
                } else {
                    // Row 31: a deferral at the operation: a load's value
                    // receives it, and a stored or defined value escapes, as
                    // does an access's evaluated receiver.
                    let unknown = self.graph.unknown(
                        pending.location.clone(),
                        "unsupported_semantic_form",
                        "private name has no lexical declaration",
                    );
                    if matches!(pending.operation, Operation::Access(_)) {
                        self.graph.edge(
                            pending.receiver,
                            unknown,
                            Some(step(StepName::Escape, &pending.location)),
                        );
                    }
                    match pending.operation {
                        Operation::Access(Access::Load) => {
                            self.graph.edge(unknown, pending.value, None)
                        }
                        _ => self.graph.edge(
                            pending.value,
                            unknown,
                            Some(step(StepName::Escape, &pending.location)),
                        ),
                    }
                }
                continue;
            }
            let spelled = match pending.spelling {
                Name::Private(_) => unreachable!(),
                Name::PrototypeInitializer => {
                    // Row 15 (P15): `{ __proto__: e }` gives the literal the
                    // object values of `e` as its prototype and creates no
                    // field; `null` leaves the chain empty.
                    let links = self.graph.prototype_links(pending.receiver);
                    self.graph.transfer(
                        pending.value,
                        links,
                        Some(super::graph::field_step(
                            StepName::FieldStore,
                            proto_key(),
                            &pending.location,
                        )),
                        super::graph::Filter::Objects,
                    );
                    self.graph
                        .prototype_initializers
                        .push((pending.value, pending.receiver));
                    Ok(None)
                }
                Name::Fixed(index, _) => Ok(Some(self.fixed_names[index].clone())),
                Name::Dot => source.access_name_key(pending.name).map(Some),
                Name::Element => match source.element_access_name_syntax(pending.name) {
                    Ok(ElementAccessName::Text(key)) => Ok(Some(key)),
                    Ok(kind @ (ElementAccessName::Entity | ElementAccessName::None)) => {
                        self.runtime_property(
                            &pending,
                            matches!(kind, ElementAccessName::Entity),
                            Some(pending.name),
                        )?;
                        Ok(None)
                    }
                    Err(error) => Err(error),
                },
                Name::Member | Name::ClassMember | Name::Pattern => {
                    match source.runtime_property_key_syntax(pending.name) {
                        Ok(EffectivePropertyName::Text(key)) => Ok(Some(key)),
                        Ok(EffectivePropertyName::Dynamic(root)) => {
                            let singleton = matches!(
                                source.element_access_name_syntax(root)?,
                                ElementAccessName::Entity
                            );
                            self.runtime_property(&pending, singleton, Some(root))?;
                            Ok(None)
                        }
                        Err(error) => Err(error),
                    }
                }
            };
            let key = match spelled {
                Ok(Some(key)) => key,
                Ok(None) => continue,
                Err(AnalysisError::Semantic(error))
                    if error.reason
                        == crate::analysis::SemanticFailureReason::UnrepresentableIdentity
                            .into() =>
                {
                    // Row 27: the key is dynamic, and one unknown at the
                    // name exchanges with the operation's value only.
                    let property = self.graph.properties.len();
                    if matches!(pending.spelling, Name::Element) {
                        self.runtime_property(&pending, false, Some(pending.name))?;
                    } else {
                        let (expression, _) = source.index_property_name_syntax(pending.name)?;
                        self.runtime_property(&pending, false, expression)?;
                    }
                    self.graph.unrepresentable_operations.insert(property);
                    let unknown = self.graph.unknown(
                        pending.name_location.clone(),
                        "unrepresentable_identity",
                        "property name has no exact scalar spelling",
                    );
                    match self.graph.properties[property].access {
                        Access::Load => self.graph.edge(unknown, pending.value, None),
                        Access::Store => self.graph.edge(pending.value, unknown, None),
                    }
                    continue;
                }
                Err(error) => return Err(error),
            };
            resolved.push((pending, Key::from(key)));
        }
        // Validate all definitions before installing any: neither source order
        // nor worklist order may silently choose a descriptor in a collision.
        #[allow(clippy::disallowed_methods, reason = "collected into a set")]
        let construction_receivers: FastSet<_> = self
            .graph
            .classes
            .values()
            .map(|class| class.receiver)
            .collect();
        let mut definitions: HashMap<(Id, Key), Vec<Definition>> = HashMap::new();
        let mut private_owners = HashMap::new();
        let mut private_collisions = HashSet::new();
        for (pending, key) in &resolved {
            let parts: &[Definition] = match pending.operation {
                Operation::Define(Definition::Data) | Operation::Initialize => &[Definition::Data],
                Operation::Define(Definition::Getter) => &[Definition::Getter],
                Operation::Define(Definition::Setter) => &[Definition::Setter],
                Operation::Auto { .. } => &[Definition::Getter, Definition::Setter],
                Operation::Access(_) | Operation::Project | Operation::Deferred => &[],
            };
            if !parts.is_empty() {
                if key.is_private()
                    && let Some(previous) = private_owners.insert(key.clone(), pending.receiver)
                    && previous != pending.receiver
                {
                    private_collisions.insert(key.clone());
                }
                definitions
                    .entry((pending.definition_owner(), key.clone()))
                    .or_default()
                    .extend_from_slice(parts);
            }
        }
        #[allow(
            clippy::disallowed_methods,
            reason = "pure filter collected into a set"
        )]
        let collisions: HashSet<_> = definitions
            .into_iter()
            .filter_map(|(key, definitions)| {
                let class_definition = matches!(
                    self.graph.allocations.get(&key.0),
                    Some(Allocation::Class | Allocation::ClassPrototype)
                ) || construction_receivers.contains(&key.0);
                let collision = class_definition
                    && definitions.len() > 1
                    && !(definitions.len() == 2
                        && definitions.contains(&Definition::Getter)
                        && definitions.contains(&Definition::Setter))
                    || definitions.iter().any(|d| *d != Definition::Data)
                        && (definitions.contains(&Definition::Data)
                            || definitions
                                .iter()
                                .filter(|d| **d == Definition::Getter)
                                .count()
                                > 1
                            || definitions
                                .iter()
                                .filter(|d| **d == Definition::Setter)
                                .count()
                                > 1);
                collision.then_some(key)
            })
            .collect();
        for (pending, key) in resolved {
            control.check().map_err(super::super::resource_failure)?;
            let definition =
                !matches!(pending.operation, Operation::Access(_) | Operation::Project);
            let rejected = definition
                && self
                    .graph
                    .definition_boundary(pending.definition_owner(), Some(&key))
                    .is_some();
            let collided = definition
                && (rejected
                    || private_collisions.contains(&key)
                    || collisions.contains(&(pending.definition_owner(), key.clone())));
            if collided {
                // Row 28: one unknown at the definition, exchanged with the
                // colliding `(owner, key)` field only. An instance member's
                // owner is each construction's receiver, whose field receives
                // the unknown when the instance is initialized. Colliding
                // candidates stay installed, a may-superset of every order;
                // a nonconfigurable redefinition throws and installs nothing.
                let message = "duplicate/colliding definitions or a nonconfigurable property definition are deferred";
                let owner = pending.definition_owner();
                if construction_receivers.contains(&owner) {
                    let unknown = self.graph.unknown(
                        pending.location.clone(),
                        "unsupported_semantic_form",
                        message,
                    );
                    self.graph.initializations.push(Initialization {
                        receiver: owner,
                        key: Some(key.clone()),
                        value: unknown,
                        backing: None,
                        definition: Definition::Data,
                        location: pending.location.clone(),
                        key_operand: None,
                    });
                } else {
                    self.graph
                        .collision(owner, Some(&key), pending.location.clone(), message);
                }
                if rejected {
                    continue;
                }
            }
            if matches!(pending.spelling, Name::ClassMember | Name::Private(true))
                && !matches!(pending.operation, Operation::Define(_))
            {
                let instances = construction_receivers.contains(&pending.receiver);
                if !collided {
                    self.members.insert(
                        (pending.name.file, pending.name.site.span),
                        Graph::field_property(pending.receiver, &key, instances),
                    );
                }
            }
            let access = match pending.operation {
                Operation::Project => continue,
                Operation::Deferred => {
                    let unknown = self.graph.collision(
                        pending.receiver,
                        Some(&key),
                        pending.location.clone(),
                        REJECTED_ACCESSOR,
                    );
                    self.graph.edge(
                        pending.value,
                        unknown,
                        Some(step(StepName::Escape, &pending.location)),
                    );
                    continue;
                }
                Operation::Initialize => {
                    self.graph.initializations.push(Initialization {
                        receiver: pending.receiver,
                        key: Some(key),
                        value: pending.value,
                        backing: None,
                        definition: Definition::Data,
                        location: pending.location,
                        key_operand: pending.key,
                    });
                    continue;
                }
                Operation::Auto {
                    identity,
                    owner,
                    fixed,
                } => {
                    let instances = construction_receivers.contains(&pending.receiver);
                    let property = self.graph.define_auto(
                        owner,
                        &key,
                        identity,
                        fixed,
                        pending.receiver,
                        instances,
                    );
                    if !collided {
                        self.members
                            .insert((pending.name.file, pending.name.site.span), property);
                    }
                    self.graph.initializations.push(Initialization {
                        receiver: pending.receiver,
                        key: Some(key),
                        value: pending.value,
                        backing: Some(identity),
                        definition: Definition::Data,
                        location: pending.location,
                        key_operand: pending.key,
                    });
                    continue;
                }
                Operation::Define(definition) => {
                    if key.is_private() {
                        self.graph.private_declaration(
                            pending.receiver,
                            &key,
                            pending.value,
                            definition,
                        );
                        if definition == Definition::Data {
                            self.graph.private_methods.insert(key.clone());
                        }
                        let instances = construction_receivers.contains(&pending.receiver);
                        if !collided {
                            self.members.insert(
                                (pending.name.file, pending.name.site.span),
                                Graph::field_property(pending.receiver, &key, instances),
                            );
                        }
                        self.graph.initializations.push(Initialization {
                            receiver: pending.receiver,
                            key: Some(key),
                            value: pending.value,
                            backing: None,
                            definition,
                            location: pending.location,
                            key_operand: None,
                        });
                        continue;
                    }
                    let property = self.graph.define(
                        pending.receiver,
                        &key,
                        pending.value,
                        definition,
                        (&pending.location).into(),
                    );
                    // An object literal's own member, or a class method or
                    // accessor, exists before any code reaches its owner.
                    self.graph.definite(pending.receiver, &key);
                    // Row 37: a computed name's evaluated key is one of the
                    // owner's keys, even when its spelling is known.
                    if let Some(slot) = pending.key {
                        let values = self.graph.key_value_slot(slot);
                        let keys = self.graph.keys(pending.receiver);
                        self.graph.edge(values, keys, None);
                    }
                    // A colliding declaration stays unadmitted for selection:
                    // its anchor is its own located unknown. A key the JSX
                    // transform synthesizes has no name to select.
                    if !collided && !matches!(pending.spelling, Name::Fixed(_, false)) {
                        self.members
                            .insert((pending.name.file, pending.name.site.span), property);
                    }
                    continue;
                }
                Operation::Access(access) => access,
            };
            // An enum member's or namespace export's store (the only
            // member-spelled stores): its name's field.
            if matches!(pending.spelling, Name::Member) && access == Access::Store {
                self.declared_members.insert(
                    (pending.name.file, pending.name.site.span),
                    Graph::instance_field(pending.receiver, key.clone()),
                );
            }
            if key.is_private()
                && let Some(entry) = self
                    .private_entries
                    .get(&(pending.name.file, pending.name.site.span))
            {
                self.graph
                    .private_entries
                    .insert(self.graph.properties.len(), *entry);
            }
            let (object, array, function, class) = lookup(&key, access, false);
            // Rows 36 and 37: a literal element key is still an evaluated
            // operand that a trap or an enumeration may receive.
            if let Some(slot) = pending.key {
                self.graph
                    .key_operands
                    .insert(self.graph.properties.len(), slot);
            }
            self.graph.properties.push(Property {
                receiver: pending.receiver,
                object,
                array,
                function,
                class,
                key: Some(key),
                value: pending.value,
                access,
                location: pending.location,
            });
        }
        Ok(())
    }
    /// ES module emit keeps `export default function` as the module's default
    /// export binding: the binder's symbol anchored at its `default` keyword,
    /// which default imports resolve to. With no use the slot is still the
    /// export, so the closed-project rule can classify an uncalled export.
    fn default_exports(&mut self, project: &Project) -> Result<(), AnalysisError> {
        #[allow(
            clippy::disallowed_methods,
            reason = "sorted by slot; entries that tie insert the same slot"
        )]
        let mut bound: Vec<_> = self.bindings.iter().map(|(&s, &slot)| (slot, s)).collect();
        bound.sort_by_key(|&(slot, _)| slot);
        let mut anchored = FastMap::default();
        for (slot, symbol) in bound {
            for site in project.bindings.index.sites(symbol) {
                anchored.entry((site.file, site.span)).or_insert(slot);
            }
        }
        for (&(file, start, end), &slot) in &self.declared_exports {
            anchored.entry((file, Span { start, end })).or_insert(slot);
        }
        for export in std::mem::take(&mut self.defaults) {
            let slot = match anchored.get(&(export.file, export.anchor)) {
                Some(&slot) => slot,
                None => self.graph.node(
                    site(
                        "variable",
                        Some("binding"),
                        Some("default".into()),
                        export.location.clone(),
                    ),
                    Report::Destination,
                ),
            };
            self.graph.edge(
                export.origin,
                slot,
                Some(step(StepName::Initialize, &export.location)),
            );
            self.declared_exports
                .entry((export.file, export.anchor.start, export.anchor.end))
                .or_insert(slot);
            self.graph.exports.insert(slot);
            self.defined.insert(slot);
        }
        Ok(())
    }
    /// Row 17: link each candidate accessor pair whose property names
    /// `GetPropertyNameForPropertyNameNode` spells the same
    /// (`effective_property_name_syntax`), as `getAllAccessorDeclarations`
    /// pairs them; a dynamic name pairs with nothing. A name with no exact
    /// spelling pairs, a superset of the compiler's pairs.
    fn pair_accessors(
        &mut self,
        source: &mut Source<'_, '_>,
        control: &Control,
    ) -> Result<(), AnalysisError> {
        for pair in std::mem::take(&mut self.accessor_pairs) {
            control.check().map_err(super::super::resource_failure)?;
            let mut spell = |root| match source.effective_property_name_syntax(root) {
                Ok(EffectivePropertyName::Text(text)) => Ok(Some(Some(text))),
                Ok(EffectivePropertyName::Dynamic(_)) => Ok(None),
                Err(AnalysisError::Semantic(error))
                    if error.reason
                        == crate::analysis::SemanticFailureReason::UnrepresentableIdentity
                            .into() =>
                {
                    Ok(Some(None))
                }
                Err(error) => Err(error),
            };
            let paired = match (spell(pair.decorated)?, spell(pair.pair)?) {
                (Some(Some(a)), Some(Some(b))) => a == b,
                (Some(_), Some(_)) => true,
                _ => false,
            };
            if paired {
                for binding in pair.bindings {
                    self.graph.edge(
                        binding,
                        pair.unknown,
                        Some(step(StepName::Escape, &pair.location)),
                    );
                }
            }
        }
        Ok(())
    }
    /// The namespace object of module `file` (ECMA-262
    /// `GetModuleNamespace`; Part V's `namespace` origin): one per module,
    /// whose field `k` is export `k` read as a live binding. Made on first
    /// use; `finish_namespaces` fills its fields once every file is walked.
    fn namespace(&mut self, project: &Project, file: FileId) -> Id {
        if let Some(&origin) = self.namespaces.get(&file) {
            return origin;
        }
        let location = location(
            super::super::CheckerInputs::from_project(project, None),
            file,
            Span { start: 0, end: 0 },
        );
        let origin = self
            .graph
            .node(site("namespace", None, None, location), Report::Origin);
        self.allocation(origin, "namespace", Allocation::Object);
        self.graph.module_namespaces.insert(origin);
        self.namespaces.insert(file, origin);
        origin
    }
    /// The objects of the runtime enum and namespace declarations
    /// (`runtimesyntax.go` `visitEnumDeclaration`, `visitModuleDeclaration`).
    /// Each declaration's emit evaluates `N || (N = {})`, so its container
    /// holds the binding's value. A binding that no function or class
    /// declaration initializes gets one object (`namespace`) for all its
    /// declarations, at the first, which `N = {}` stores; it is an enum
    /// object if any of them is an enum. A function or class merged with a
    /// namespace or enum is the object itself, as TypeScript requires the
    /// namespace to follow it.
    fn finish_declarations(&mut self, control: &Control) -> Result<(), AnalysisError> {
        let declared = std::mem::take(&mut self.declared_objects);
        let enumerations: FastSet<Id> = declared
            .iter()
            .filter(|object| object.enumeration)
            .map(|object| object.binding)
            .collect();
        let mut made: FastMap<Id, Id> = FastMap::default();
        for object in declared {
            control.check().map_err(super::super::resource_failure)?;
            self.graph.edge(object.binding, object.container, None);
            if self.callable_bindings.contains(&object.binding)
                || made.contains_key(&object.binding)
            {
                continue;
            }
            let origin = self.graph.node(
                site("namespace", None, None, object.location.clone()),
                Report::Origin,
            );
            let allocation = if enumerations.contains(&object.binding) {
                Allocation::Enum
            } else {
                Allocation::Object
            };
            self.allocation(origin, "namespace", allocation);
            self.graph.edge(
                origin,
                object.binding,
                Some(step(StepName::Initialize, &object.location)),
            );
            self.defined.insert(object.binding);
            made.insert(object.binding, origin);
        }
        Ok(())
    }
    /// The value of JSON module `file` (row 25, `json_module`): one origin
    /// per file, located at its root value, standing for every value of the
    /// file (`Allocation::Json`). Made on first use.
    fn json_module(&mut self, project: &Project, file: FileId) -> Id {
        if let Some(&origin) = self.json_modules.get(&file) {
            return origin;
        }
        let inputs = super::super::CheckerInputs::from_project(project, None);
        let root = crate::project::binding::JsonFacts::ROOT;
        let span = inputs
            .bindings
            .json_facts(crate::project::binding::BoundJson { file, value: root })
            .describe(root)
            .span
            .unwrap_or(Span { start: 0, end: 0 });
        let origin = self.graph.node(
            site("json_module", None, None, location(inputs, file, span)),
            Report::Origin,
        );
        self.allocation(origin, "json_module", Allocation::Json);
        // A namespace field holding it reads an examined value.
        self.defined.insert(origin);
        self.json_modules.insert(file, origin);
        origin
    }
    /// What a namespace export of JSON module `file` holds (row 25): the
    /// file's value, or, for a property's `value` (`export { item } from
    /// "./d.json"`), a read of that property of it (`json_value_read`). A
    /// value nested deeper is a located deferral at the module.
    fn json_export(
        &mut self,
        project: &Project,
        file: FileId,
        value: crate::project::binding::JsonValueId,
    ) -> Id {
        let origin = self.json_module(project, file);
        let location = self.graph.location(origin);
        match Self::json_value_read(project, file, value) {
            Some(JsonRead::Value) => origin,
            Some(read) => {
                let slot = self.graph.node(
                    site("expression", None, None, location.clone()),
                    Report::Internal,
                );
                self.json_read(project, file, read, slot, location);
                self.defined.insert(slot);
                slot
            }
            None => self.graph.unknown(
                location,
                "unsupported_semantic_form",
                "a module exports a value nested in a JSON module's value, which no import reads; the export is this unknown",
            ),
        }
    }
    /// A read of JSON module `file` into `current` at `location` (row 25):
    /// its value, or a property of it, which is an ordinary property read
    /// of the value (`Solver::json_access`): the value, its stores and its
    /// prototype's members.
    fn json_read(
        &mut self,
        project: &Project,
        file: FileId,
        read: JsonRead,
        current: Id,
        location: Location,
    ) {
        let origin = self.json_module(project, file);
        let JsonRead::Property(key) = read else {
            self.graph
                .edge(origin, current, Some(step(StepName::Import, &location)));
            return;
        };
        let receiver = self.graph.node(
            site("expression", None, None, location.clone()),
            Report::Internal,
        );
        self.graph
            .edge(origin, receiver, Some(step(StepName::Import, &location)));
        let (object, array, function, class) = match key.as_ref() {
            Some(key) => lookup(key, Access::Load, false),
            None => {
                let field = Member::Field { terminus: true };
                (field, field, field, field)
            }
        };
        // A read of a JSON value's property yields the value itself as well
        // as what was stored under the key (`Solver::json_access`).
        self.graph.properties.push(Property {
            receiver,
            key,
            value: current,
            access: Access::Load,
            location,
            object,
            array,
            function,
            class,
        });
    }
    /// The summary namespace of non-literal `import()` (row 18): one origin
    /// for the program, located at the first such import. Its field `k`
    /// holds export `k` of every module whose namespace exports no `then`,
    /// and search reports those namespaces as its origins.
    fn summary(&mut self, location: Location) -> Id {
        if let Some(summary) = self.summary {
            return summary;
        }
        let summary = self.graph.node(
            site("namespace", Some("summary"), None, location),
            Report::Internal,
        );
        self.allocation(summary, "namespace", Allocation::Object);
        self.graph.module_namespaces.insert(summary);
        self.graph.set_report(summary, Report::Internal);
        self.summary = Some(summary);
        summary
    }
    /// The modules whose namespace object value flow builds, each with the
    /// binding slots of its exports: those a literal `import()` loaded, those
    /// an alias to the module object reads (`import * as`, `export * as`,
    /// `import = require`), and, once a non-literal `import()` exists, every
    /// module. The binding slots exist before `default_exports` anchors
    /// anonymous defaults, so both name one slot.
    fn prepare_namespaces(
        &mut self,
        project: &Project,
        control: &Control,
    ) -> Result<PreparedNamespaces, AnalysisError> {
        let mut modules: BTreeSet<FileId> = self.namespaces.keys().copied().collect();
        // Which module's namespace object each module-object symbol is, so
        // that an export holding one (`export * as`, a re-exported namespace
        // import) demands that module too. Lookup only.
        let mut objects: FastMap<SymbolId, FileId> = FastMap::default();
        for file in project.sources.ids() {
            control.check().map_err(super::super::resource_failure)?;
            let Some(namespace) = project.bindings.module_namespace(file) else {
                continue;
            };
            for &symbol in namespace.object.iter() {
                objects.insert(symbol, file);
            }
            if self.summary.is_some()
                || namespace
                    .object
                    .iter()
                    .any(|symbol| self.bindings.contains_key(symbol))
            {
                modules.insert(file);
            }
        }
        let mut pending: VecDeque<FileId> = modules.iter().copied().collect();
        let mut prepared = Vec::with_capacity(modules.len());
        while let Some(file) = pending.pop_front() {
            let Some(namespace) = project.bindings.module_namespace(file) else {
                continue;
            };
            let mut exports = Vec::with_capacity(namespace.exports.len());
            for (name, target) in namespace.exports.iter() {
                control.check().map_err(super::super::resource_failure)?;
                let slots = match target {
                    crate::project::binding::module_namespaces::ExportTarget::Symbols(symbols) => {
                        let mut slots = Vec::with_capacity(symbols.len());
                        for (symbol, declaration) in symbols.iter() {
                            slots.push(self.export_binding(
                                project,
                                *symbol,
                                declaration.as_ref(),
                            )?);
                            if let Some(&other) = objects.get(symbol)
                                && modules.insert(other)
                            {
                                pending.push_back(other);
                            }
                        }
                        Some(slots)
                    }
                    // Row 25: a re-exported JSON module's value or property
                    // is that JSON module's value, whose reads yield it.
                    crate::project::binding::module_namespaces::ExportTarget::Denoted(
                        denotation @ ValueDenotation::Json { file: json, value },
                    ) => {
                        if self.reads_selected(project, None, denotation) {
                            self.selected_exports
                                .push((file, Key::Text(name.to_string())));
                        }
                        Some(vec![self.json_export(project, *json, *value)])
                    }
                    // What a reference to the export reads, as the binder
                    // decides it: an `import x = A.b` alias's variable or
                    // namespace field, a field of one object, or a located
                    // deferral (`read_denoted`), at the module.
                    crate::project::binding::module_namespaces::ExportTarget::Denoted(
                        denotation,
                    ) => {
                        if self.reads_selected(project, None, denotation) {
                            self.selected_exports
                                .push((file, Key::Text(name.to_string())));
                        }
                        let namespace = self.namespace(project, file);
                        let location = self.graph.location(namespace);
                        let slot = self.graph.node(
                            site("expression", None, None, location.clone()),
                            Report::Internal,
                        );
                        self.read_denoted(project, denotation, slot, location)?;
                        self.defined.insert(slot);
                        Some(vec![slot])
                    }
                    crate::project::binding::module_namespaces::ExportTarget::External => None,
                };
                exports.push((Key::Text(name.to_string()), slots));
            }
            prepared.push((file, exports));
        }
        Ok(prepared)
    }
    /// Fill each prepared namespace object: field `k` reads export `k`'s
    /// binding, whose reads give an unexamined binding its own unknown; an
    /// export with no examined declaration is external. The module-object
    /// bindings hold the namespace. With a summary namespace (row 18), each
    /// module's field `k` feeds the summary's field `k`, one edge per export,
    /// and a module exporting `then`, which dynamic import may assimilate
    /// (P20), escapes at that export instead.
    fn finish_namespaces(
        &mut self,
        project: &Project,
        control: &Control,
        prepared: PreparedNamespaces,
    ) -> Result<(), AnalysisError> {
        for (file, exports) in prepared {
            control.check().map_err(super::super::resource_failure)?;
            let namespace = self.namespace(project, file);
            let module_location = self.graph.location(namespace);
            let mut then = None;
            // A module with `export =`: interop decides what a dynamic import
            // yields, so its value escapes at that export, as a `then`
            // export's module does.
            let export_equals = project
                .bindings
                .module_namespace(file)
                .is_some_and(|namespace| namespace.object.is_empty());
            for (key, slots) in &exports {
                match slots {
                    Some(slots) => {
                        for &slot in slots {
                            let location = self.graph.location(slot);
                            self.graph.define_intrinsic(
                                namespace,
                                key,
                                slot,
                                Definition::Data,
                                StepAt::Node(slot),
                            );
                            let field = self.graph.field(namespace, key);
                            self.reads.push((slot, field, location.clone()));
                            // A re-export of the selected binding: the
                            // namespace field is where its importers read it.
                            if self
                                .selected_exports
                                .iter()
                                .any(|(f, k)| *f == file && k == key)
                            {
                                self.selected_reads.push(field);
                            }
                            if key.is_text("then") && then.is_none() {
                                then = Some(location);
                            }
                        }
                    }
                    None => {
                        let unknown = self.graph.boundary(
                            module_location.clone(),
                            "a module export has no examined runtime definition; its value is external",
                        );
                        self.graph.define_intrinsic(
                            namespace,
                            key,
                            unknown,
                            Definition::Data,
                            (&module_location).into(),
                        );
                        if key.is_text("then") && then.is_none() {
                            then = Some(module_location.clone());
                        }
                    }
                }
            }
            let object = project
                .bindings
                .module_namespace(file)
                .map(|namespace| namespace.object.clone())
                .unwrap_or_default();
            for symbol in object.iter() {
                if let Some(&slot) = self.bindings.get(symbol) {
                    self.graph.edge(
                        namespace,
                        slot,
                        Some(step(StepName::Initialize, &module_location)),
                    );
                    self.defined.insert(slot);
                    self.graph.immutable_bindings.insert(slot);
                }
            }
            let Some(summary) = self.summary else {
                continue;
            };
            if export_equals {
                let location = exports
                    .iter()
                    .find(|(key, _)| key.is_text("default"))
                    .and_then(|(_, slots)| slots.as_ref()?.first().copied())
                    .map_or_else(|| module_location.clone(), |slot| self.graph.location(slot));
                let unknown = self.graph.boundary(
                    location.clone(),
                    "a dynamic import of a module with export = yields what module interop makes of its value; the value escapes here",
                );
                self.graph
                    .edge(namespace, unknown, Some(step(StepName::Escape, &location)));
                continue;
            }
            if let Some(location) = then {
                let unknown = self.graph.boundary(
                    location.clone(),
                    "dynamic import may assimilate this module's namespace through its then export; the namespace escapes here",
                );
                self.graph
                    .edge(namespace, unknown, Some(step(StepName::Escape, &location)));
                continue;
            }
            for (key, _) in &exports {
                let field = self.graph.field(namespace, key);
                self.graph.define_intrinsic(
                    summary,
                    key,
                    field,
                    Definition::Data,
                    (&module_location).into(),
                );
            }
            let namespace_step = self
                .graph
                .step_id(step(StepName::Namespace, &module_location));
            self.graph
                .report_sources
                .entry(summary)
                .or_default()
                .push((namespace, namespace_step));
        }
        Ok(())
    }
    /// The binding of a module export's `symbol`. A symbol no occurrence
    /// names, such as an anonymous `export default e` that no import reads,
    /// has no site in the index: its binding is made from its `declaration`
    /// and registered at that anchor, where `default_exports` gives it the
    /// exported value.
    fn export_binding(
        &mut self,
        project: &Project,
        symbol: SymbolId,
        declaration: Option<&crate::project::binding::Site>,
    ) -> Result<Id, AnalysisError> {
        if self.bindings.contains_key(&symbol) || !project.bindings.index.sites(symbol).is_empty() {
            return self.binding(project, symbol);
        }
        let declaration = declaration.ok_or_else(|| {
            super::super::internal("a module export resolves to a symbol with no declaration")
        })?;
        let location = location(
            super::super::CheckerInputs::from_project(project, None),
            declaration.file,
            declaration.span,
        );
        let slot = self.graph.node(
            site(
                "variable",
                Some("binding"),
                Some(declaration.name.to_string()),
                location,
            ),
            Report::Destination,
        );
        self.graph.exports.insert(slot);
        self.bindings.insert(symbol, slot);
        let span = declaration.span;
        self.declared_exports
            .insert((declaration.file, span.start, span.end), slot);
        Ok(slot)
    }
    /// A callable alias can have an emitted slot even without a lexical
    /// reference. An unread anonymous default has only its export anchor.
    pub(super) fn alias_roots(&self, project: &Project, selected: &super::Selected) -> Vec<Id> {
        if let Some(ValueDenotation::Alias { file, span, .. }) = project
            .bindings
            .value_denotation(selected.file, selected.span.start)
            && let Some(&slot) = self.alias_slots.get(&(*file, span.start, span.end))
        {
            return vec![slot];
        }
        let mut roots = Vec::new();
        for &symbol in &selected.symbols {
            for site in project.bindings.index.sites(symbol) {
                if let Some(&slot) =
                    self.declared_exports
                        .get(&(site.file, site.span.start, site.span.end))
                {
                    roots.push(slot);
                }
            }
        }
        roots
    }

    /// The variable an `import x = A.b` alias emits (`var x = A.b`), by the
    /// alias's `file` and name `span` (`ValueDenotation::Alias`). Its
    /// declaration defines it with the emit's read of `A.b`; one that value
    /// flow does not walk (an ambient one) stays undefined, so each read of
    /// it is its own unknown.
    fn alias_slot(&mut self, project: &Project, file: FileId, span: Span, name: &str) -> Id {
        if let Some(&slot) = self.alias_slots.get(&(file, span.start, span.end)) {
            return slot;
        }
        let location = location(
            super::super::CheckerInputs::from_project(project, None),
            file,
            span,
        );
        let slot = self.graph.node(
            site(
                "variable",
                Some("binding"),
                Some(name.to_string()),
                location,
            ),
            Report::Destination,
        );
        self.alias_slots.insert((file, span.start, span.end), slot);
        slot
    }
    /// A load of the exact key `key` of `receiver` into `current` at
    /// `location`, as a dot access spells it.
    fn field_load(&mut self, receiver: Id, key: &str, current: Id, location: Location) {
        let key = Key::from(key);
        let (object, array, function, class) = lookup(&key, Access::Load, false);
        self.graph.properties.push(Property {
            receiver,
            key: Some(key),
            value: current,
            access: Access::Load,
            location,
            object,
            array,
            function,
            class,
        });
    }
    /// A read at `location` of the object of `owner` (a field's owner,
    /// `ValueDenotation::Field`): its binding, or an external read when no
    /// examined file declares it (row 5).
    fn owner_object(
        &mut self,
        project: &Project,
        owner: SymbolId,
        location: &Location,
    ) -> Result<Id, AnalysisError> {
        let object = self.graph.node(
            site("expression", None, None, location.clone()),
            Report::Internal,
        );
        match self.owner_binding(project, owner)? {
            Some(binding) => self.read(binding, object, location.clone()),
            None => {
                let unknown = self.graph.boundary(
                    location.clone(),
                    "runtime identifier has no examined lexical value; access may invoke external code with writes or callbacks",
                );
                self.graph
                    .edge(unknown, object, Some(step(StepName::Escape, location)));
            }
        }
        Ok(object)
    }
    /// The receiver a call of the identifier whose token starts at `start`
    /// in `file` passes when the emit qualifies it (`N.f()`, a tag `N.t\`\``;
    /// `GetReferencedExportContainer`, `ValueDenotation::Field` with
    /// `qualified`): its owner's object, read at `location`.
    fn qualified_receiver(
        &mut self,
        project: &Project,
        file: FileId,
        start: usize,
        location: &Location,
    ) -> Result<Option<Id>, AnalysisError> {
        match project.bindings.value_denotation(file, start) {
            Some(&ValueDenotation::Field {
                owner,
                qualified: true,
                ..
            }) => self.owner_object(project, owner, location).map(Some),
            _ => Ok(None),
        }
    }
    /// Record `current`, a read at `start` in `file` of `denotation`, when
    /// it reads the selected binding (`selected_binding`): the same field of
    /// the same owner, however the emit qualifies it; the same `import =`
    /// alias variable or JSON value; for a value linking does not identify,
    /// the same occurrence targets.
    fn match_selected_read(
        &mut self,
        project: &Project,
        file: FileId,
        start: usize,
        denotation: &ValueDenotation,
        current: Id,
    ) {
        if self.reads_selected(project, Some((file, start)), denotation) {
            self.selected_reads.push(current);
        }
    }
    /// Whether a read of `denotation` (at `site`, a name token's file and
    /// start, for an identifier read) reads the selected binding
    /// (`match_selected_read`). An export has no site: a value linking
    /// does not identify matches only by an identifier's targets.
    fn reads_selected(
        &self,
        project: &Project,
        site: Option<(FileId, usize)>,
        denotation: &ValueDenotation,
    ) -> bool {
        let Some(selected) = &self.selected_binding else {
            return false;
        };
        match (&selected.denotation, denotation) {
            (
                ValueDenotation::Field { owner, name, .. },
                ValueDenotation::Field {
                    owner: other,
                    name: other_name,
                    ..
                },
            ) => owner == other && name == other_name,
            (ValueDenotation::Undecided, ValueDenotation::Undecided) => {
                !selected.symbols.is_empty() && site.is_some_and(|(file, start)| {
                    matches!(
                        project
                            .bindings
                            .index
                            .occurrence_at(file, start)
                            .map(|o| o.target),
                        Some(OccurrenceTarget::Symbols(symbols)) if *symbols == *selected.symbols
                    )
                })
            }
            (ValueDenotation::Undecided, _) | (_, ValueDenotation::Undecided) => false,
            (a, b) => a == b,
        }
    }
    /// A selected name with no binding, prepared before the graph is solved:
    /// a read of it (`read_denoted`, the same read every use of the name
    /// makes) and the read nodes of its uses (`match_selected_read`).
    /// Selection answers sources at the read and sinks from the uses' reads.
    fn select_denoted(
        &mut self,
        project: &Project,
        selected: (FileId, Span),
    ) -> Result<(), AnalysisError> {
        let Some(denotation) = project
            .bindings
            .value_denotation(selected.0, selected.1.start)
            .cloned()
        else {
            return Ok(());
        };
        let location = location(
            super::super::CheckerInputs::from_project(project, None),
            selected.0,
            selected.1,
        );
        let read = self
            .graph
            .view(site("variable", Some("binding"), None, location.clone()));
        self.read_denoted(project, &denotation, read, location)?;
        let reads = std::mem::take(&mut self.selected_reads);
        self.selected_denoted = Some(SelectedDenoted { read, reads });
        Ok(())
    }
    /// GetValue of what the binder says a name denotes into `current`, read
    /// at `location` (`ValueDenotation`): a field of one object
    /// (`owner_object`); a JSON value or property (row 25, `json_read`); an
    /// `import =` alias's variable; for a value linking does not identify, a
    /// located deferral. The one read every use of a name makes, and the one
    /// a selection of the name makes (`select_denoted`).
    fn read_denoted(
        &mut self,
        project: &Project,
        denotation: &ValueDenotation,
        current: Id,
        location: Location,
    ) -> Result<(), AnalysisError> {
        match denotation {
            ValueDenotation::Field { owner, name, .. } => {
                let receiver = self.owner_object(project, *owner, &location)?;
                self.field_load(receiver, name, current, location);
            }
            &ValueDenotation::Json { file, value } => {
                match Self::json_value_read(project, file, value) {
                    Some(read) => self.json_read(project, file, read, current, location),
                    None => {
                        let unknown = self.graph.unknown(
                            location,
                            "unsupported_semantic_form",
                            "the binder resolves this to a value nested in a JSON module's value, which no import reads; the read is this unknown",
                        );
                        self.graph.edge(unknown, current, None);
                    }
                }
            }
            ValueDenotation::Alias { file, span, name } => {
                let slot = self.alias_slot(project, *file, *span, name);
                self.read(slot, current, location);
            }
            ValueDenotation::Undecided => {
                let unknown = self.graph.unknown(
                    location,
                    "unsupported_semantic_form",
                    "the binder resolves this through an alias to a value it does not identify (a library member, a property of another value, or a member an enum or namespace lacks); the read is this unknown",
                );
                self.graph.edge(unknown, current, None);
            }
        }
        Ok(())
    }
    /// The binding of `owner`, whose object a field read reads
    /// (`ValueDenotation::Field`), when value flow has one: an examined
    /// declaration of it, or a module export's slot (`export_binding`).
    /// `None` for an owner that only an unexamined declaration file
    /// declares (`import { once } from "events"`, a static of the class an
    /// `export =` declares there): its object is external.
    fn owner_binding(
        &mut self,
        project: &Project,
        owner: SymbolId,
    ) -> Result<Option<Id>, AnalysisError> {
        if self.bindings.contains_key(&owner) || !project.bindings.index.sites(owner).is_empty() {
            return self.binding(project, owner).map(Some);
        }
        Ok(None)
    }
    fn binding(&mut self, project: &Project, symbol: SymbolId) -> Result<Id, AnalysisError> {
        if let Some(&slot) = self.bindings.get(&symbol) {
            return Ok(slot);
        }
        let declarations = project.bindings.index.sites(symbol);
        let declaration = declarations.first().ok_or_else(|| {
            super::super::internal("a bound lexical symbol has no declaration site")
        })?;
        let location = location(
            super::super::CheckerInputs::from_project(project, None),
            declaration.file,
            declaration.span,
        );
        let slot = self.graph.node(
            site(
                "variable",
                Some("binding"),
                Some(declaration.name.to_string()),
                location,
            ),
            Report::Destination,
        );
        if project
            .bindings
            .index
            .occurrences_of(symbol)
            .iter()
            .any(|o| o.roles & roles::EXPORT != 0)
        {
            self.graph.exports.insert(slot);
        }
        self.bindings.insert(symbol, slot);
        Ok(slot)
    }
    fn identifier(
        &mut self,
        project: &Project,
        file: FileId,
        span: Span,
    ) -> Result<Vec<Id>, AnalysisError> {
        let targets: Vec<_> = match project
            .bindings
            .index
            .occurrence_at(file, span.start)
            .map(|o| o.target)
        {
            Some(OccurrenceTarget::Symbols(symbols)) => symbols
                .iter()
                .map(|&symbol| self.binding(project, symbol))
                .collect::<Result<_, _>>()?,
            Some(
                OccurrenceTarget::Unsearched
                | OccurrenceTarget::NotReference(_)
                | OccurrenceTarget::Missing(_)
                | OccurrenceTarget::Unresolved(_),
            )
            | None => Vec::new(),
        };
        Ok(targets)
    }
    /// The all-arguments target of function `function` (row 20), which
    /// dispatch and external entry fill with every argument.
    fn all_arguments(&mut self, function: usize) -> Id {
        if let Some(all) = self.graph.functions[function].arguments {
            return all;
        }
        let location = self.graph.location(self.graph.functions[function].origin);
        let all = self
            .graph
            .node(site("arguments", None, None, location), Report::Internal);
        self.graph.functions[function].arguments = Some(all);
        all
    }
    /// The `new.target` slot of function `function` (row 21).
    fn new_target(&mut self, function: usize) -> Id {
        self.new_target_read = true;
        if let Some(slot) = self.graph.functions[function].new_target {
            return slot;
        }
        let location = self.graph.location(self.graph.functions[function].origin);
        let slot = self
            .graph
            .node(site("new_target", None, None, location), Report::Internal);
        self.graph.functions[function].new_target = Some(slot);
        slot
    }
    /// How a read of the value `value` of JSON module `file` reads it
    /// (row 25): the module's value, or a property of it, which an import
    /// binds; `None` for a value nested deeper.
    fn json_value_read(
        project: &Project,
        file: FileId,
        value: crate::project::binding::JsonValueId,
    ) -> Option<JsonRead> {
        let root = crate::project::binding::JsonFacts::ROOT;
        if value == root {
            return Some(JsonRead::Value);
        }
        let (object, key) = super::super::CheckerInputs::from_project(project, None)
            .bindings
            .json_facts(crate::project::binding::BoundJson { file, value: root })
            .property_key(value)?;
        (object == root).then(|| JsonRead::Property(key.as_str().map(Key::from)))
    }
    /// GetValue of a binding at `location` into `current`. A binding with no
    /// examined definition gives each read its own unknown (`Facts::collect`).
    fn read(&mut self, binding: Id, current: Id, location: Location) {
        self.graph.edge(binding, current, None);
        self.reads.push((binding, current, location));
    }
    /// ECMA-262 well-known intrinsic reads, gated by lexical resolveName and
    /// captured Program library provenance. Key spelling stays with Source.
    fn intrinsic_reads(
        project: &Project,
        source: &mut Source<'_, '_>,
        file: FileId,
        control: &Control,
    ) -> Result<FastMap<NodeId, IntrinsicRead>, AnalysisError> {
        let candidates = {
            let (ast, parents) = source.captured_syntax(file)?;
            let mut candidates = Vec::new();
            for id in ast.walk() {
                control.check().map_err(super::super::resource_failure)?;
                let node = ast.node(id);
                let dot = node.syntax_kind == K::PropertyAccessExpression;
                if !dot && node.syntax_kind != K::ElementAccessExpression {
                    continue;
                }
                if syntax::access_kind(ast, |n| parents[n.index()], id) != syntax::AccessKind::Read
                {
                    continue;
                }
                let Some(receiver) = syntax::id(node, "expression") else {
                    continue;
                };
                if ast.node(receiver).syntax_kind != K::Identifier {
                    continue;
                }
                let Some(declaration) =
                    project
                        .bindings
                        .library_global_at(file, ast.token_span(receiver), "Symbol")
                else {
                    continue;
                };
                let Some(name) = syntax::id(node, if dot { "name" } else { "argumentExpression" })
                else {
                    continue;
                };
                if ast.node(name).syntax_kind == K::PrivateIdentifier {
                    continue;
                }
                candidates.push((
                    id,
                    receiver,
                    dot,
                    ExpressionRoot {
                        file,
                        site: crate::project::binding::flow::Site::new(ast, name),
                    },
                    declaration,
                ));
            }
            candidates
        };
        let mut reads = FastMap::default();
        for (id, receiver, dot, name, declaration) in candidates {
            let spelled = if dot {
                source.access_name_key(name).map(Some)
            } else {
                source
                    .element_access_name_syntax(name)
                    .map(|name| match name {
                        ElementAccessName::Text(text) => Some(text),
                        _ => None,
                    })
            };
            let key = match spelled {
                Ok(Some(key)) => key,
                Ok(None) => continue,
                // The ordinary property path retains this exact-name boundary.
                Err(AnalysisError::Semantic(error))
                    if error.reason
                        == crate::analysis::SemanticFailureReason::UnrepresentableIdentity
                            .into() =>
                {
                    continue;
                }
                Err(error) => return Err(error),
            };
            if let Some(symbol) = WELL_KNOWN_SYMBOLS.iter().copied().find(|s| *s == key) {
                reads.insert(
                    id,
                    IntrinsicRead {
                        receiver,
                        symbol,
                        declaration,
                    },
                );
            }
        }
        Ok(reads)
    }
    fn file(
        &mut self,
        project: &Project,
        file: FileId,
        (ast, parents, positions): (
            &Ast<'_>,
            &[Option<NodeId>],
            super::super::source::Positions<'_, '_>,
        ),
        intrinsics: &FastMap<NodeId, IntrinsicRead>,
        control: &Control,
        selected: Option<Span>,
    ) -> Result<(), AnalysisError> {
        let inputs = super::super::CheckerInputs::from_project(project, Some(control));
        // A node's token positions, read from the table its tree was built
        // with on a parsing thread (V7i), or computed as that table is.
        let display = inputs.sources.get(file).display.as_str();
        let loc = |id| {
            let (start, end) = positions.of(id);
            Location {
                file: display.to_owned(),
                start,
                end,
            }
        };
        // A step's place, borrowed from the source: no location is made.
        let place = |id| {
            let (start, end) = positions.of(id);
            (display, start, end)
        };
        let mut erased = FastMap::default();
        let read_start = self.reads.len();
        let write_start = self.external_writes.len();
        let mut runtime = Vec::new();
        let mut slots = FastMap::default();
        // The final-tree traversal and erasure (`erasure`) remain the syntax
        // owners' decisions; erased syntax contributes no examined facts.
        for (index, id) in ast.walk().enumerate() {
            if index % 65_536 == 0 {
                control.check().map_err(super::super::resource_failure)?;
            }
            let inherited = parents[id.index()].and_then(|p| erased.get(&p).copied());
            if let Some(erasure) = erasure(ast, parents, id, inherited) {
                erased.insert(id, erasure);
                continue;
            }
            runtime.push(id);
            #[cfg(test)]
            if self.eager_syntax_slots {
                // Test-only legacy control: the old collector allocated every
                // non-erased walked node before intrinsic and transfer rows.
                let slot = self
                    .graph
                    .node(site("expression", None, None, loc(id)), Report::Internal);
                slots.insert(id, slot);
            }
        }
        let delete_targets: FastSet<_> = runtime
            .iter()
            .filter_map(|&id| {
                (ast.node(id).syntax_kind == K::DeleteExpression)
                    .then(|| syntax::id(ast.node(id), "expression"))
                    .flatten()
                    .and_then(|operand| syntax::delete_reference(ast, operand))
            })
            .collect();
        // Recognize before ordinary identifier collection: the intrinsic read
        // does not evaluate an unknown ambient constructor value.
        let mut intrinsic = FastMap::default();
        let mut intrinsic_receivers = FastSet::default();
        for &id in &runtime {
            if delete_targets.contains(&id) {
                continue;
            }
            let Some(&IntrinsicRead {
                receiver,
                symbol,
                declaration: (declaration_file, declaration_span),
            }) = intrinsics.get(&id)
            else {
                continue;
            };
            let origin = *self.symbols.entry(symbol).or_insert_with(|| {
                let origin = self.graph.node(
                    site(
                        "symbol",
                        None,
                        Some(format!("Symbol.{symbol}")),
                        location(inputs, declaration_file, declaration_span),
                    ),
                    Report::Origin,
                );
                self.graph.include(origin, origin);
                self.graph.literal_keys.insert(origin, Key::Symbol(symbol));
                origin
            });
            intrinsic.insert(id, origin);
            intrinsic_receivers.insert(receiver);
        }
        // ECMA-262 evaluation needs a value slot when an emission row or
        // consumer asks for it, even before any origin or edge has arrived.
        // This is the sole runtime syntax-slot owner. It reuses erasure; it
        // does not classify syntax or transfer kinds. The map is file-local.
        macro_rules! value {
            ($id:expr) => {{
                let node = $id;
                if erased.contains_key(&node) {
                    None
                } else {
                    Some(*slots.entry(node).or_insert_with(|| {
                        self.graph
                            .node(site("expression", None, None, loc(node)), Report::Internal)
                    }))
                }
            }};
        }
        macro_rules! slot {
            ($id:expr) => {
                value!($id).expect("runtime value")
            };
        }
        macro_rules! receiver {
            ($call:expr) => {{
                let call = $call;
                syntax::call_receiver(ast, call)
                    .map_err(super::super::internal)?
                    .map(|(_, receiver)| {
                        value!(receiver).ok_or_else(|| {
                            super::super::internal("call receiver has no runtime slot")
                        })
                    })
                    .transpose()
            }};
        }
        let root = |id: NodeId| ExpressionRoot {
            file,
            site: crate::project::binding::flow::Site::new(ast, id),
        };
        // ECMA-262 computed PropertyName evaluation and element access
        // consume their key operand even when its expression row only emits
        // a deferred effect. Request it as part of recording the operation,
        // before the file-local owner is released. This reads the operand;
        // static/dynamic key spelling remains properties()'s shared owner.
        macro_rules! pending {
            (name: $name:expr, $($fields:tt)*) => {{
                let name = $name;
                let mut pending = Pending { name: root(name), key: None, $($fields)* };
                let key = if matches!(pending.spelling, Name::Element) {
                    Some(name)
                } else if ast.node(name).syntax_kind == K::ComputedPropertyName {
                    Some(syntax::id(ast.node(name), "expression").ok_or_else(|| {
                        super::super::internal("computed name has no expression")
                    })?)
                } else {
                    None
                };
                if let Some(key) = key {
                    pending.key = Some(slot!(key));
                }
                self.pending.push(pending);
            }};
        }
        // A property access's receiver slot and key name, with the owner that
        // spells the key; invalid super-private syntax has no runtime access.
        macro_rules! property {
            ($access:expr) => {{
                (|| -> Result<Option<(Id, NodeId, Name)>, AnalysisError> {
                    let access = $access;
                    let syntax = ast.node(access);
                    let receiver = syntax::id(syntax, "expression")
                        .and_then(|id| value!(id))
                        .ok_or_else(|| {
                            super::super::internal("property access has no runtime receiver")
                        })?;
                    let (field, spelling) = if syntax.syntax_kind == K::PropertyAccessExpression {
                        ("name", Name::Dot)
                    } else {
                        ("argumentExpression", Name::Element)
                    };
                    let name = syntax::id(syntax, field)
                        .ok_or_else(|| super::super::internal("property access has no key"))?;
                    // `super.#x` and an element access keyed by a private name
                    // (`syntax::private_placement`) are invalid: no access.
                    if ast.node(name).syntax_kind == K::PrivateIdentifier
                        && (syntax::id(syntax, "expression")
                            .is_some_and(|id| ast.node(id).syntax_kind == K::SuperKeyword)
                            || syntax::private_placement(ast, parents, name)
                                != PrivatePlacement::Access)
                    {
                        return Ok(None);
                    }
                    Ok(Some((
                        receiver,
                        name,
                        if ast.node(name).syntax_kind == K::PrivateIdentifier {
                            Name::Private(false)
                        } else {
                            spelling
                        },
                    )))
                })()
            }};
        }
        // Whether an array literal evaluates to a new array, rather than being
        // a destructuring target.
        let allocates = |literal: NodeId| {
            syntax::assignment_target(ast, |n| parents[n.index()], literal).is_none()
        };
        // Whether `id` is a tagged template's own literal: the template, its
        // head, a span or a span's literal, never a substitution. The tagged
        // template's row evaluates it.
        let tagged = |id: NodeId| {
            let parent = |child: NodeId, field: &str| {
                parents[child.index()]
                    .filter(|&parent| syntax::id(ast.node(parent), field) == Some(child))
            };
            let template = match ast.node(id).syntax_kind {
                K::TemplateExpression | K::NoSubstitutionTemplateLiteral => Some(id),
                K::TemplateHead => parent(id, "head"),
                K::TemplateSpan => parents[id.index()],
                K::TemplateMiddle | K::TemplateTail => {
                    parent(id, "literal").and_then(|span| parents[span.index()])
                }
                _ => None,
            };
            template
                .and_then(|template| parent(template, "template"))
                .is_some_and(|call| ast.node(call).syntax_kind == K::TaggedTemplateExpression)
        };
        // Allocate classes before entries: an explicit constructor is the
        // class object's implementation, never a second function origin.
        let mut classes = FastMap::default();
        for &id in &runtime {
            control.check().map_err(super::super::resource_failure)?;
            if admitted_class(ast, id) {
                let origin = slot!(id);
                self.allocation(origin, "class", Allocation::Class);
                let prototype = self.make_constructor(origin);
                self.graph
                    .allocations
                    .insert(prototype, Allocation::ClassPrototype);
                let results = self
                    .graph
                    .node(site("return", None, None, loc(id)), Report::Internal);
                let receiver = self
                    .graph
                    .node(site("this", None, None, loc(id)), Report::Destination);
                let heritage = syntax::heritage_elements(ast, id, K::ExtendsKeyword)
                    .first()
                    .copied();
                let base = heritage.and_then(|base| value!(base));
                let error_base = heritage
                    .and_then(|base| syntax::id(ast.node(base), "expression"))
                    .is_some_and(|callee| {
                        ast.identifier_name(callee) == Some("Error")
                            && project
                                .bindings
                                .library_global_at(file, ast.token_span(callee), "Error")
                                .is_some()
                    });
                let input = if base.is_some() {
                    // Lookup must watch these slots before a heritage value arrives.
                    self.graph.prototype_links(origin);
                    self.graph.prototype_links(prototype);
                    self.graph
                        .node(site("this", None, None, loc(id)), Report::Internal)
                } else {
                    receiver
                };
                self.graph.classes.insert(
                    origin,
                    Class {
                        error_base,
                        receiver,
                        input,
                        base,
                        implicit: syntax::find_constructor_declaration(ast, id).is_none(),
                        prototype,
                        results,
                        sites: BTreeSet::new(),
                    },
                );
                classes.insert(id, syntax::find_constructor_declaration(ast, id));
            }
        }
        let mut functions = FastMap::default();
        let mut handler_regions = Vec::new();
        let mut header_values = FastMap::default();
        let top = self.graph.node(
            site("thrown", None, None, loc(ast.root_id())),
            Report::Internal,
        );
        self.graph.escape_thrown(top, ThrownExit::File);
        let mut region = |id, handler| {
            let (start, end) = positions.of(id);
            handler_regions.push((start, end, handler));
        };
        let mut rejected_rests = FastSet::default();
        for &id in &runtime {
            control.check().map_err(super::super::resource_failure)?;
            let node = ast.node(id);
            let kind = node.syntax_kind;
            if kind == K::TryStatement
                && let Some(clause) = syntax::id(node, "catchClause")
                && let Some(block) = syntax::id(node, "tryBlock")
            {
                let caught = syntax::id(ast.node(clause), "variableDeclaration").map(|_| {
                    let location = loc(clause);
                    let slot = self.graph.node(
                        site("caught", None, None, location.clone()),
                        Report::Internal,
                    );
                    let unknown = self.graph.unknown(
                        location,
                        "external_code",
                        "the runtime or external code may throw at this catch",
                    );
                    self.graph.edge(unknown, slot, None);
                    header_values.insert(clause, slot);
                    slot
                });
                region(block, super::graph::Region::Protected(caught));
            }
            let mut names = Vec::new();
            if matches!(
                kind,
                K::VariableDeclaration
                    | K::Parameter
                    | K::BindingElement
                    | K::FunctionDeclaration
                    | K::FunctionExpression
                    | K::ClassDeclaration
                    | K::ClassExpression
                    | K::EnumDeclaration
                    | K::ModuleDeclaration
            ) {
                if let Some(name) = syntax::id(node, "name")
                    .filter(|&name| ast.node(name).syntax_kind == K::Identifier)
                {
                    names = self.identifier(project, file, ast.token_span(name))?;
                    for &binding in &names {
                        if matches!(kind, K::VariableDeclaration | K::BindingElement)
                            && syntax::combined_node_flags(ast, parents, id)
                                & crate::compiler::node::CONST
                                != 0
                        {
                            self.graph.immutable_bindings.insert(binding);
                        }
                        if !matches!(kind, K::FunctionDeclaration | K::FunctionExpression)
                            || syntax::id(node, "body").is_some()
                        {
                            self.defined.insert(binding);
                        }
                        self.graph.set_role(
                            binding,
                            if kind == K::Parameter {
                                "parameter"
                            } else {
                                "binding"
                            },
                        );
                    }
                }
            }
            let class = if classes.contains_key(&id) {
                Some(id)
            } else {
                parents[id.index()].filter(|class| classes.get(class) == Some(&Some(id)))
            };
            let implicit = class == Some(id) && classes[&id].is_none();
            let constructor = class.is_some() && class != Some(id);
            if matches!(
                kind,
                K::FunctionDeclaration | K::FunctionExpression | K::ArrowFunction
            ) || ordinary_callable(ast, parents, id, |parent| classes.contains_key(&parent))
                || rejected_accessor(ast, parents, id, |parent| classes.contains_key(&parent))
                || target_member(ast, parents, id)
                || constructor
                || implicit
            {
                let flags = syntax::function_flags(ast, id);
                if flags.is_invalid() && !implicit {
                    continue;
                }
                let origin = slot!(class.unwrap_or(id));
                if class.is_none() {
                    self.function_object(origin, kind, flags);
                    if flags.is_generator() {
                        // Row 16: a generator function's own `prototype` is
                        // the prototype of its generator objects, which stay
                        // deferred: a deferral at the function.
                        let unknown = self.graph.unknown(
                            loc(id),
                            "unsupported_semantic_form",
                            "a generator function's prototype is the prototype of its generator objects, which are deferred",
                        );
                        self.graph.define_intrinsic(
                            origin,
                            prototype_key(),
                            unknown,
                            Definition::Data,
                            place(id).into(),
                        );
                    }
                }
                let returns = self
                    .graph
                    .node(site("return", None, None, loc(id)), Report::Destination);
                let mut fixed = Vec::new();
                let mut rest = None;
                let parameters = syntax::ids(node, "parameters");
                for (position, &parameter) in parameters.iter().enumerate() {
                    // Explicit TS `this` parameters are erased by typeeraser.
                    if syntax::is_this_parameter(ast, parameter) {
                        continue;
                    }
                    let Some(name) = syntax::id(ast.node(parameter), "name")
                        .filter(|&n| ast.node(n).syntax_kind == K::Identifier)
                    else {
                        // A pattern's argument escapes into its deferral
                        // (row 4), with the pattern's row. A rest pattern's
                        // input is its rest array, which holds every
                        // argument from its position on.
                        if syntax::id(ast.node(parameter), "dotDotDotToken").is_some()
                            && valid_rest(ast, parameters, position, control)
                                .map_err(super::super::resource_failure)?
                        {
                            let array = slot!(parameter);
                            self.allocation(array, "rest", Allocation::Array);
                            rest = Some(self.graph.elements(array));
                        } else {
                            fixed.push(slot!(parameter));
                        }
                        continue;
                    };
                    let targets = self.identifier(project, file, ast.token_span(name))?;
                    let [target] = targets[..] else {
                        return Err(super::super::internal(
                            "ordinary parameter has no unique lexical binding",
                        ));
                    };
                    if syntax::id(ast.node(parameter), "dotDotDotToken").is_none() {
                        fixed.push(target);
                    } else if valid_rest(ast, parameters, position, control)
                        .map_err(super::super::resource_failure)?
                    {
                        // The parameter's own slot is its array: one origin
                        // per function, whatever a call passes. The binding
                        // holds it; the extra arguments are its elements.
                        let array = slot!(parameter);
                        self.allocation(array, "rest", Allocation::Array);
                        self.graph.edge(
                            array,
                            target,
                            Some(step(StepName::Rest, place(parameter))),
                        );
                        rest = Some(self.graph.elements(array));
                    } else {
                        // Row 31: a deferral at the parameter. Its argument
                        // position stays taken, as a pattern's does, and the
                        // argument escapes there; at runtime the binding
                        // would hold an array, so it receives the unknown.
                        rejected_rests.insert(parameter);
                        fixed.push(slot!(parameter));
                    }
                }
                let receiver = if let Some(class) = class {
                    {
                        let class = slot!(class);
                        Some(self.graph.classes[&class].receiver)
                    }
                } else {
                    (kind != K::ArrowFunction).then(|| {
                        self.graph
                            .node(site("this", None, None, loc(id)), Report::Destination)
                    })
                };
                functions.insert(id, self.graph.functions.len());
                for &binding in &names {
                    self.declared
                        .entry(binding)
                        .or_default()
                        .push(self.graph.functions.len());
                }
                let thrown = self
                    .graph
                    .node(site("thrown", None, None, loc(id)), Report::Internal);
                if let Some(body) = syntax::id(node, "body") {
                    region(body, super::graph::Region::Body(thrown));
                }
                for &parameter in parameters {
                    region(parameter, super::graph::Region::Body(thrown));
                }
                let mut function = Function::new(origin, fixed, rest, receiver, returns, thrown);
                if flags.is_generator() {
                    // Row 16: each call's value is a deferral at the call.
                    function.generator = true;
                } else if flags.is_async() {
                    // Row 3 (V4c): every call's value is the function's one
                    // `async_result`, located at the function, whose
                    // resolution slot is the return slot.
                    let result = self
                        .graph
                        .node(site("async_result", None, None, loc(id)), Report::Origin);
                    self.allocation(result, "async_result", Allocation::AsyncResult);
                    self.graph.resolution_slot(result, returns, Some(thrown));
                    function.result = Some(result);
                }
                if flags.is_async() {
                    self.graph.escape_thrown(thrown, ThrownExit::AsyncFunction);
                }
                self.graph.functions.push(function);
            }
        }
        // InitializeInstanceElements runs at construction. Only the initializer
        // belongs to this owner: a computed name, heritage or static field
        // executes where the class is defined.
        #[allow(
            clippy::iter_over_hash_type,
            reason = "Handlers::file sorts all regions by source span before building the index"
        )]
        for (&class, &constructor) in &classes {
            if let Some(&function) = functions.get(&constructor.unwrap_or(class)) {
                for &member in syntax::ids(ast.node(class), "members") {
                    if ast.node(member).syntax_kind == K::PropertyDeclaration
                        && !syntax::is_static(ast, member)
                        && let Some(initializer) = syntax::id(ast.node(member), "initializer")
                    {
                        region(
                            initializer,
                            super::graph::Region::Body(self.graph.functions[function].thrown),
                        );
                    }
                }
            }
        }
        let nested = self.graph.handlers.file(display, top, handler_regions);
        // Runtime PutValue applies after type erasure, whereas TS accessKind
        // is a source-reference role query. Record the canonical write-only
        // targets here so erased wrappers cannot accidentally invoke a getter.
        let mut write_only = delete_targets;
        // Located deferrals (uncertainty design, section 5): one unknown per
        // site, into which the construct's operands escape and which its
        // value and targets receive. Keyed by the site's node (file-local).
        let mut deferrals: FastMap<NodeId, Id> = FastMap::default();
        // Row 19: the file's binder scopes, once a direct eval needs them,
        // and the environment hubs of each scope that holds one, by scope.
        let mut environments: Option<crate::project::binding::environments::Environments> = None;
        let mut environment_hubs: FastMap<crate::project::binding::ScopeId, Id> =
            FastMap::default();
        // Row 19: the hub pair of each this-container or home container that
        // holds a direct eval, and the slots joined to it.
        let mut container_hubs: FastMap<NodeId, Id> = FastMap::default();
        let mut container_slots: FastSet<(NodeId, Id)> = FastSet::default();
        // Row 18: the non-literal `import()` calls an `await` resolves
        // directly, whose promise no other code sees.
        let mut awaited: FastSet<NodeId> = FastSet::default();
        // What the dynamic `import()` at `call` loads: a module of the
        // universe with a namespace object or a JSON module of the universe
        // (row 25), or one outside it (also an unresolved specifier or an
        // examined script); `None` for a non-literal specifier (row 18),
        // whose request the binder does not record.
        let import_target = |call: NodeId| -> Option<Option<FileId>> {
            let specifier = *syntax::ids(ast.node(call), "arguments").first()?;
            inputs
                .bindings
                .dynamic_import_file(file, ast.token_span(specifier))
                .map(|target| {
                    target.filter(|&target| {
                        project.bindings.reference_file_is_searched(target)
                            && (project.bindings.module_namespace(target).is_some()
                                || inputs.bindings.file_is_json(target))
                    })
                })
        };
        // Whether module `target` has `export =`, so that its aliases
        // denote the exported value (`ModuleNamespace::object`).
        let export_equals = |target: FileId| {
            project
                .bindings
                .module_namespace(target)
                .is_some_and(|namespace| namespace.object.is_empty())
        };
        macro_rules! deferral {
            ($node:expr, $reason:expr, $message:expr) => {{
                let node: NodeId = $node;
                match deferrals.get(&node) {
                    Some(&unknown) => unknown,
                    None => {
                        let unknown = self.graph.unknown(loc(node), $reason, $message);
                        deferrals.insert(node, unknown);
                        unknown
                    }
                }
            }};
        }
        // ReturnStatement and an arrow's expression body: `from`, returned by
        // `function`, reaches its return slot with a `return` step at
        // `step_node`. An async function's return is instead thenable
        // resolution at `site` into its resolution slot (rows 2 and 3, V4c).
        macro_rules! returned {
            ($function:expr, $from:expr, $step_node:expr, $site:expr) => {{
                let (function, from): (usize, Id) = ($function, $from);
                let returns = self.graph.functions[function].returns;
                if self.graph.functions[function].result.is_some() {
                    let site: NodeId = $site;
                    self.graph.resolutions.push(Resolution {
                        operand: from,
                        value: returns,
                        resolve: Resolve::Return(self.graph.functions[function].thrown),
                        location: loc(site),
                    });
                } else {
                    let node: NodeId = $step_node;
                    self.graph
                        .edge(from, returns, Some(step(StepName::Return, place(node))));
                }
            }};
        }
        macro_rules! escape {
            ($from:expr, $unknown:expr, $node:expr) => {{
                let from: Option<Id> = $from;
                if let Some(from) = from {
                    self.graph
                        .edge(from, $unknown, Some(step(StepName::Escape, place($node))));
                }
            }};
        }
        // Row 31: the deferral of an access `property!` rejects. An element
        // access keyed by a private name is deferred at that name, with the
        // name's own unknown (its `PrivateIdentifier` row), and its receiver
        // escapes there; `super.#x` is deferred at the access.
        macro_rules! invalid_private_access {
            ($access:expr) => {{
                let access: NodeId = $access;
                let syntax = ast.node(access);
                match syntax::id(syntax, "argumentExpression")
                    .filter(|&key| ast.node(key).syntax_kind == K::PrivateIdentifier)
                {
                    Some(key) if syntax.syntax_kind == K::ElementAccessExpression => {
                        let unknown =
                            deferral!(key, "unsupported_semantic_form", MISPLACED_PRIVATE);
                        escape!(
                            syntax::id(syntax, "expression").and_then(|receiver| value!(receiver)),
                            unknown,
                            key
                        );
                        unknown
                    }
                    _ => deferral!(
                        access,
                        "unsupported_semantic_form",
                        "super cannot access a private name; it is a deferral here"
                    ),
                }
            }};
        }
        // Runtime syntax that reaches the walker with no row (owner ruling
        // 4). After V4b every runtime form has a row, a model or a listed
        // deferral, so this is a broken internal invariant, not an
        // unsupported runtime form: the request fails with `Internal`
        // (design Part V failure table), naming the kind and location. A
        // source program that reaches it is a missing row, to be given its
        // own row and targets, never a generic rule.
        macro_rules! no_row {
            ($id:expr) => {{
                let id: NodeId = $id;
                let at = loc(id);
                return Err(super::super::internal(&format!(
                    "runtime syntax {:?} at {}:{}:{} has no value-flow row; every runtime form needs one",
                    ast.node(id).syntax_kind,
                    at.file,
                    at.start.line,
                    at.start.column
                )));
            }};
        }
        // Row 4's deferral for the pattern of declaration `owner`, keyed by
        // the outermost pattern.
        macro_rules! pattern {
            ($owner:expr) => {{
                let owner: NodeId = $owner;
                let pattern = syntax::id(ast.node(owner), "name").unwrap_or(owner);
                deferral!(
                    pattern,
                    "unsupported_semantic_form",
                    "destructuring is deferred: its initializer escapes here and the names it binds receive this unknown"
                )
            }};
        }
        // GetValue of an identifier with no examined lexical binding (row
        // 5): a function's `arguments` (row 20), a JSON module's imported
        // value (row 25), else an external read with its own unknown.
        // Row 20: the `arguments` object at `at`, read into `current`: the
        // this-container function's all-arguments target escapes into one
        // deferral there, which is its value. False where no function holds
        // `at`. An identifier and a JSX factory named `arguments` share it.
        macro_rules! arguments_value {
            ($at:expr, $current:expr) => {{
                let at: NodeId = $at;
                let current: Id = $current;
                let function = syntax::this_container(ast, parents, at, false, false)
                    .and_then(|container| functions.get(&container).copied());
                if let Some(function) = function {
                    let all = self.all_arguments(function);
                    let unknown = deferral!(
                        at,
                        "unsupported_semantic_form",
                        "the arguments object holds every argument of its function's calls; it is not modeled"
                    );
                    escape!(Some(all), unknown, at);
                    self.graph.edge(unknown, current, None);
                    true
                } else {
                    false
                }
            }};
        }
        // Row 19 (P13, P21): a direct eval at `at`, looked up at the binder
        // scope `scope`, with `operands` its evaluated arguments and
        // `current` its value: one deferral at the call, whose domain is the
        // whole `PerformEval` environment. Every scope from `scope` outward
        // owns two environment hubs, made once: a read hub fed by its value
        // bindings and its parent's read hub, and a write hub feeding its
        // assignable bindings and its parent's write hub (design section 6).
        // The eval reads its this-container's `this`, arguments and
        // `new.target`, and its home object for `super`.
        macro_rules! direct_eval {
            ($at:expr, $scope:expr, $operands:expr, $current:expr) => {{
                let at: NodeId = $at;
                let scope: Option<crate::project::binding::ScopeId> = $scope;
                let current: Id = $current;
                let unknown = deferral!(
                    at,
                    "unsupported_semantic_form",
                    "a direct eval may read and write every binding visible here, and reads its function's this, arguments, new.target and home object; its code is not examined"
                );
                for operand in $operands {
                    escape!(Some(operand), unknown, at);
                }
                self.graph.edge(unknown, current, None);
                let environments =
                    environments.get_or_insert_with(|| project.bindings.environments(file));
                let mut below: Option<Id> = None;
                let mut next = scope;
                while let Some(scope) = next {
                    let (key, made) = match environment_hubs.get(&scope) {
                        Some(&key) => (key, false),
                        None => {
                            let location = environments
                                .owner(scope)
                                .map_or_else(|| loc(at), |span| location(inputs, file, span));
                            let key = self
                                .graph
                                .node(site("environment", None, None, location), Report::Internal);
                            for &(anchor, assignable) in environments.names(scope) {
                                for binding in self.identifier(project, file, anchor)? {
                                    self.graph.leave_hub(key, binding);
                                    if assignable
                                        && !self.graph.immutable_bindings.contains(&binding)
                                    {
                                        self.graph.enter_hub(key, binding);
                                    }
                                }
                            }
                            environment_hubs.insert(scope, key);
                            (key, true)
                        }
                    };
                    match below {
                        Some(child) => self.graph.link_hubs(child, key),
                        None => self.graph.escape_direct(key, unknown),
                    }
                    if !made {
                        break;
                    }
                    below = Some(key);
                    next = environments.parent(scope);
                }
                // GetThisEnvironment: the this-container's `this`, arguments
                // and `new.target`, an arrow's being its container's; and
                // GetSuperContainer's home object, an object literal or a
                // class's prototype (the class, for static code). They join
                // one hub pair per container, made once, which each eval in
                // it reaches with two edges (design section 6): a value
                // there escapes once, not at each eval.
                let mut implicit: Vec<(NodeId, Id)> = Vec::new();
                if let Some(container) = syntax::this_container(ast, parents, at, false, false) {
                    if let Some(&function) = functions.get(&container) {
                        if let Some(receiver) = self.graph.functions[function].receiver {
                            implicit.push((container, receiver));
                        }
                        let all = self.all_arguments(function);
                        implicit.push((container, all));
                        let target = self.new_target(function);
                        implicit.push((container, target));
                    } else if matches!(
                        ast.node(container).syntax_kind,
                        K::PropertyDeclaration | K::ClassStaticBlockDeclaration
                    ) && let Some(class_slot) = parents[container.index()].and_then(|c| value!(c))
                        && let Some(entry) = self.graph.classes.get(&class_slot)
                    {
                        let receiver = if syntax::is_static(ast, container) {
                            class_slot
                        } else {
                            entry.receiver
                        };
                        implicit.push((container, receiver));
                    }
                }
                let mut home = syntax::super_container(ast, parents, at, true);
                while home.is_some_and(|c| ast.node(c).syntax_kind == K::ArrowFunction) {
                    home = syntax::super_container(ast, parents, home.unwrap(), true);
                }
                if let Some(container) = home
                    && let Some(owner) = parents[container.index()]
                {
                    if ast.node(owner).syntax_kind == K::ObjectLiteralExpression {
                        if let Some(literal) = value!(owner) {
                            implicit.push((container, literal));
                        }
                    } else if let Some(class_slot) = value!(owner)
                        && let Some(entry) = self.graph.classes.get(&class_slot)
                    {
                        let home = if syntax::is_static(ast, container) {
                            class_slot
                        } else {
                            entry.prototype
                        };
                        implicit.push((container, home));
                    }
                }
                let mut linked: Vec<Id> = Vec::new();
                for (container, slot) in implicit {
                    let key = match container_hubs.get(&container) {
                        Some(&key) => key,
                        None => {
                            let key = self.graph.node(
                                site("environment", None, None, loc(container)),
                                Report::Internal,
                            );
                            container_hubs.insert(container, key);
                            key
                        }
                    };
                    if container_slots.insert((container, slot)) {
                        self.graph.leave_hub(key, slot);
                    }
                    if !linked.contains(&key) {
                        linked.push(key);
                        self.graph.escape_direct(key, unknown);
                    }
                }
            }};
        }
        // The value of the entity name `reference` of an `import x = A.b.c`
        // alias, as the emit evaluates it (`var x = A.b.c`): a read of the
        // head identifier (its bindings, or an external read where it has
        // none), then each qualified name's member.
        // A runtime name whose lexical lookup finds no binding: a function's
        // `arguments` (row 20), else an external read (row 5).
        macro_rules! unresolved {
            ($name:expr, $current:expr) => {{
                let name: NodeId = $name;
                let current: Id = $current;
                let text = ast.identifier_name(name).unwrap_or("");
                if text == "arguments" && arguments_value!(name, current) {
                } else {
                    let unknown = self.graph.boundary(
                        loc(name),
                        "runtime identifier has no examined lexical value; access may invoke external code with writes or callbacks",
                    );
                    self.graph
                        .edge(unknown, current, Some(step(StepName::Escape, place(name))));
                }
            }};
        }
        // GetValue of the runtime name `name` into `current`, as the binder
        // decides what it denotes (`Bindings::value_denotation`): a field of
        // the object of one enum, class or namespace symbol, which the emit
        // reads as `E.A` or `N.x`, also through any aliases of it; a JSON
        // value (row 25), which an import or alias binds; a located deferral
        // for an alias of a value it does not identify; else the bindings
        // its lookup finds, or `unresolved!`.
        macro_rules! name_value {
            ($name:expr, $current:expr) => {{
                let name: NodeId = $name;
                let current: Id = $current;
                match project
                    .bindings
                    .value_denotation(file, ast.token_span(name).start)
                    .cloned()
                {
                    Some(denotation) => {
                        self.read_denoted(project, &denotation, current, loc(name))?;
                        self.match_selected_read(
                            project,
                            file,
                            ast.token_span(name).start,
                            &denotation,
                            current,
                        );
                    }
                    None => {
                        let targets = self.identifier(project, file, ast.token_span(name))?;
                        if targets.is_empty() {
                            unresolved!(name, current);
                        }
                        for target in targets {
                            self.read(target, current, loc(name));
                        }
                    }
                }
            }};
        }
        // The value of an `import x = A.b.c` module reference as the emit
        // evaluates it (`var x = A.b.c`, `N.x = A.b.c`): its head name, then
        // each property.
        macro_rules! entity_value {
            ($reference:expr) => {{
                let reference: NodeId = $reference;
                let mut chain = Vec::new();
                let mut head = reference;
                while ast.node(head).syntax_kind == K::QualifiedName {
                    chain.push(head);
                    head = syntax::id(ast.node(head), "left")
                        .ok_or_else(|| super::super::internal("qualified name has no left"))?;
                }
                let mut receiver = self
                    .graph
                    .node(site("expression", None, None, loc(head)), Report::Internal);
                name_value!(head, receiver);
                for &qualified in chain.iter().rev() {
                    let right = syntax::id(ast.node(qualified), "right")
                        .ok_or_else(|| super::super::internal("qualified name has no right"))?;
                    let value = self.graph.node(
                        site("expression", None, None, loc(qualified)),
                        Report::Internal,
                    );
                    pending! { name: right,
                        spelling: Name::Dot,
                        receiver,
                        value,
                        operation: Operation::Access(Access::Load),
                        location: loc(qualified),
                        name_location: loc(right),
                    };
                    receiver = value;
                }
                receiver
            }};
        }
        // Row 4 (interim): every target of a `for … in` or `for await` head
        // receives `unknown`; its defaults and computed keys escape into it.
        // Nested patterns share it.
        macro_rules! assign_targets {
            ($root:expr, $unknown:expr, $at:expr) => {{
                let unknown: Id = $unknown;
                let at: NodeId = $at;
                let mut stack: Vec<NodeId> = vec![$root];
                while let Some(target) = stack.pop() {
                    let target = syntax::skip_outer_expressions_ex(ast, target, false);
                    let target_node = ast.node(target);
                    match target_node.syntax_kind {
                        K::ArrayLiteralExpression => {
                            for &element in syntax::ids(target_node, "elements") {
                                match ast.node(element).syntax_kind {
                                    K::OmittedExpression => {}
                                    K::SpreadElement => {
                                        if let Some(next) =
                                            syntax::id(ast.node(element), "expression")
                                        {
                                            stack.push(next);
                                        }
                                    }
                                    _ => stack.push(element),
                                }
                            }
                        }
                        K::ObjectLiteralExpression => {
                            for &property in syntax::ids(target_node, "properties") {
                                let property_node = ast.node(property);
                                match property_node.syntax_kind {
                                    K::PropertyAssignment => {
                                        if let Some(name) = syntax::id(property_node, "name")
                                            .filter(|&n| {
                                                ast.node(n).syntax_kind == K::ComputedPropertyName
                                            })
                                        {
                                            escape!(
                                                syntax::id(ast.node(name), "expression")
                                                    .and_then(|key| value!(key)),
                                                unknown,
                                                name
                                            );
                                        }
                                        if let Some(next) = syntax::id(property_node, "initializer")
                                        {
                                            stack.push(next);
                                        };
                                    }
                                    K::ShorthandPropertyAssignment => {
                                        if let Some(next) = syntax::id(property_node, "name") {
                                            stack.push(next);
                                        };
                                        escape!(
                                            syntax::id(
                                                property_node,
                                                "objectAssignmentInitializer"
                                            )
                                            .and_then(|default| value!(default)),
                                            unknown,
                                            property
                                        );
                                    }
                                    K::SpreadAssignment => {
                                        if let Some(next) = syntax::id(property_node, "expression")
                                        {
                                            stack.push(next);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        // A default, `target = value`.
                        K::BinaryExpression
                            if syntax::id(target_node, "operatorToken").is_some_and(
                                |operator| ast.node(operator).syntax_kind == K::EqualsToken,
                            ) =>
                        {
                            if let Some(next) = syntax::id(target_node, "left") {
                                stack.push(next);
                            };
                            escape!(
                                syntax::id(target_node, "right")
                                    .and_then(|default| value!(default)),
                                unknown,
                                target
                            );
                        }
                        K::Identifier => {
                            for binding in self.identifier(project, file, ast.token_span(target))? {
                                self.graph.edge(
                                    unknown,
                                    binding,
                                    Some(step(StepName::Assign, place(at))),
                                );
                                self.external_writes.push((binding, unknown, loc(target)));
                            }
                        }
                        K::PropertyAccessExpression | K::ElementAccessExpression => {
                            if let Some((receiver, name, spelling)) = property!(target)? {
                                pending! { name: name,
                                    spelling,
                                    receiver,
                                    value: unknown,
                                    operation: Operation::Access(Access::Store),
                                    location: loc(target),
                                    name_location: loc(name),
                                };
                            }
                        }
                        _ => {}
                    }
                }
            }};
        }
        // Rows 4 and 6 (V4e): ECMA-262 `BindingInitialization` of a binding
        // pattern (`assignment` false) and `DestructuringAssignmentEvaluation`
        // of an assignment pattern (true) whose matched value is `matched`;
        // `at` is the declaration or assignment. An object pattern element
        // is a property read of its key on the matched value
        // (`KeyedBindingInitialization`, `[[Get]]` with getters invoked), whose
        // default applies where the read may be `undefined`
        // (`PatternDefault`); a rest element is a new `rest` object that
        // `CopyDataProperties` fills with the other own properties. An array
        // pattern iterates the matched value (V4e-2, the arm below).
        //
        // One rule for every pattern (O1): a member target routes through
        // its own selected slot and is written only, and a default's
        // element drops a known `undefined` (`Filter::Defined`), whether the
        // pattern is an object or an array pattern and wherever it sits.
        macro_rules! destructure {
            ($root:expr, $matched:expr, $assignment:expr, $at:expr, $defaulted:expr) => {{
                let assignment: bool = $assignment;
                let at: NodeId = $at;
                // The third part: whether a default stands in front of the
                // target (a defaulted parameter, element or key).
                let mut stack: Vec<(NodeId, Id, bool)> = vec![($root, $matched, $defaulted)];
                while let Some((target, value, defaulted)) = stack.pop() {
                    let target = if assignment {
                        syntax::skip_outer_expressions_ex(ast, target, false)
                    } else {
                        target
                    };
                    let target_node = ast.node(target);
                    match target_node.syntax_kind {
                        K::ObjectBindingPattern | K::ObjectLiteralExpression => {
                            // Each element: its key, its target, its default
                            // and whether it is the rest.
                            let mut elements = Vec::new();
                            let field = if assignment { "properties" } else { "elements" };
                            for &element in syntax::ids(target_node, field) {
                                let node = ast.node(element);
                                let name = syntax::id(node, "name");
                                match node.syntax_kind {
                                    K::BindingElement
                                        if syntax::id(node, "dotDotDotToken").is_some() =>
                                    {
                                        elements.push((element, None, name, None, true));
                                    }
                                    K::BindingElement => elements.push((
                                        element,
                                        syntax::id(node, "propertyName").or(name),
                                        name,
                                        syntax::id(node, "initializer"),
                                        false,
                                    )),
                                    K::PropertyAssignment => {
                                        let initializer = syntax::id(node, "initializer");
                                        let defaulted = initializer.filter(|&initializer| {
                                            let syntax = ast.node(initializer);
                                            syntax.syntax_kind == K::BinaryExpression
                                                && syntax::id(syntax, "operatorToken").is_some_and(
                                                    |op| ast.node(op).syntax_kind == K::EqualsToken,
                                                )
                                        });
                                        match defaulted {
                                            Some(binary) => elements.push((
                                                element,
                                                name,
                                                syntax::id(ast.node(binary), "left"),
                                                syntax::id(ast.node(binary), "right"),
                                                false,
                                            )),
                                            None => elements.push((
                                                element,
                                                name,
                                                initializer,
                                                None,
                                                false,
                                            )),
                                        }
                                    }
                                    K::ShorthandPropertyAssignment => elements.push((
                                        element,
                                        name,
                                        name,
                                        syntax::id(node, "objectAssignmentInitializer"),
                                        false,
                                    )),
                                    K::SpreadAssignment => elements.push((
                                        element,
                                        None,
                                        syntax::id(node, "expression"),
                                        None,
                                        true,
                                    )),
                                    // Row 31: a method or accessor is no
                                    // target. Its row defers it at the member,
                                    // into which the matched value escapes too.
                                    _ => {
                                        let unknown = deferral!(
                                            element,
                                            "unsupported_semantic_form",
                                            TARGET_MEMBER
                                        );
                                        escape!(Some(value), unknown, element);
                                    }
                                }
                            }
                            for &(element, key, inner, default, rest) in &elements {
                                let Some(inner) = inner else {
                                    continue;
                                };
                                if rest {
                                    let object = self.graph.node(
                                        site("rest", None, None, loc(element)),
                                        Report::Origin,
                                    );
                                    self.graph.allocations.insert(object, Allocation::Object);
                                    let node = self.graph.node(
                                        site("expression", None, None, loc(element)),
                                        Report::Internal,
                                    );
                                    let copy = self.graph.copies.len();
                                    self.graph.copies.push(Copy {
                                        source: value,
                                        target: object,
                                        excluded: Vec::new(),
                                        at: node,
                                        step: StepName::Rest,
                                    });
                                    for &(_, named, _, _, other) in &elements {
                                        // A private name names no property
                                        // (row 31 below).
                                        if let (Some(named), false) = (named, other)
                                            && ast.node(named).syntax_kind != K::PrivateIdentifier
                                        {
                                            self.rest_exclusions.push((copy, root(named)));
                                        }
                                    }
                                    stack.push((inner, object, false));
                                    continue;
                                }
                                let Some(key) = key else {
                                    continue;
                                };
                                // Row 31: a private name is no pattern key
                                // (`syntax::private_placement`). A deferral
                                // at the name, into which the matched value
                                // and the default escape; the element's
                                // target receives it.
                                if ast.node(key).syntax_kind == K::PrivateIdentifier {
                                    let unknown = deferral!(
                                        key,
                                        "unsupported_semantic_form",
                                        MISPLACED_PRIVATE
                                    );
                                    escape!(Some(value), unknown, key);
                                    escape!(default.and_then(|default| value!(default)), unknown, key);
                                    stack.push((inner, unknown, false));
                                    continue;
                                }
                                let read = self.graph.node(
                                    site("expression", None, None, loc(element)),
                                    Report::Internal,
                                );
                                let emitted = super::graph::ReferenceEvaluation {
                                    entry: runtime_entry(
                                        ast,
                                        parents,
                                        &functions,
                                        &slots,
                                        &self.graph,
                                        element,
                                    ),
                                    guards: Vec::new(),
                                    optional: false,
                                };
                                self.graph.references.insert(read, emitted);
                                pending! { name: key,
                                    spelling: Name::Pattern,
                                    receiver: value,
                                    value: read,
                                    operation: Operation::Access(Access::Load),
                                    location: loc(element),
                                    name_location: loc(key),
                                };
                                let element_value = match default.and_then(|default| value!(default)) {
                                    Some(default) => {
                                        let element_value = self.graph.node(
                                            site("expression", None, None, loc(element)),
                                            Report::Internal,
                                        );
                                        // An `undefined` read takes the
                                        // default instead (`Filter::Defined`).
                                        // A nested array pattern drops it
                                        // itself too (its arm below).
                                        self.graph.transfer(
                                            read,
                                            element_value,
                                            None,
                                            super::graph::Filter::Defined,
                                        );
                                        self.graph.pattern_defaults.push(PatternDefault {
                                            read,
                                            default,
                                            value: element_value,
                                            element: None,
                                        });
                                        element_value
                                    }
                                    None => read,
                                };
                                stack.push((inner, element_value, element_value != read));
                            }
                        }
                        // Rows 4 and 8 (V4e-2): ECMA-262
                        // `IteratorBindingInitialization` and
                        // `IteratorDestructuringAssignmentEvaluation`. The
                        // pattern iterates the matched value through the
                        // iteration rule (`Solver::iterate`), and every
                        // element receives its yields: elements are
                        // index-insensitive. A hole binds nothing; a rest
                        // element is a new `rest` array whose elements are
                        // the yields; a default applies unless every
                        // iterated array defines the element's position
                        // (`PatternDefault::element`). The one rule for a
                        // default in front of an array pattern (a
                        // parameter's, a binding element's, an object key's
                        // or an array element's): GetIterator of `undefined`
                        // throws a runtime-created TypeError (row 9), so a
                        // known `undefined` the matched value holds, the
                        // value the default replaces, yields nothing; the
                        // pattern's iteration of it does nothing
                        // (`Iteration::defaulted`, `Solver::iterate`). A
                        // pattern with no default in front keeps the
                        // iteration's located unknown for it.
                        K::ArrayBindingPattern | K::ArrayLiteralExpression => {
                            let yielded = self.graph.node(
                                site("expression", None, None, loc(target)),
                                Report::Internal,
                            );
                            self.graph.iterations.push(Iteration {
                                operand: value,
                                yielded,
                                location: loc(target),
                                defaulted,
                                optional_iterable: false,
                            });
                            for (position, &element) in
                                syntax::ids(target_node, "elements").iter().enumerate()
                            {
                                let node = ast.node(element);
                                let (inner, default, rest) = match node.syntax_kind {
                                    K::OmittedExpression => continue,
                                    K::BindingElement => (
                                        syntax::id(node, "name"),
                                        syntax::id(node, "initializer"),
                                        syntax::id(node, "dotDotDotToken").is_some(),
                                    ),
                                    K::SpreadElement => (syntax::id(node, "expression"), None, true),
                                    K::BinaryExpression
                                        if syntax::id(node, "operatorToken").is_some_and(|op| {
                                            ast.node(op).syntax_kind == K::EqualsToken
                                        }) =>
                                    {
                                        (syntax::id(node, "left"), syntax::id(node, "right"), false)
                                    }
                                    _ => (Some(element), None, false),
                                };
                                let Some(inner) = inner else {
                                    continue;
                                };
                                if rest {
                                    let array = self.graph.node(
                                        site("rest", None, None, loc(element)),
                                        Report::Origin,
                                    );
                                    self.graph.allocations.insert(array, Allocation::Array);
                                    let elements = self.graph.elements(array);
                                    self.graph.edge(
                                        yielded,
                                        elements,
                                        Some(step(StepName::Rest, place(element))),
                                    );
                                    stack.push((inner, array, false));
                                    continue;
                                }
                                let element_value = match default.and_then(|default| value!(default)) {
                                    Some(default) => {
                                        let element_value = self.graph.node(
                                            site("expression", None, None, loc(element)),
                                            Report::Internal,
                                        );
                                        // An `undefined` yield takes the
                                        // default instead (`Filter::Defined`).
                                        self.graph.transfer(
                                            yielded,
                                            element_value,
                                            None,
                                            super::graph::Filter::Defined,
                                        );
                                        self.graph.pattern_defaults.push(PatternDefault {
                                            read: yielded,
                                            default,
                                            value: element_value,
                                            element: Some((self.graph.iterations.len() - 1, position)),
                                        });
                                        element_value
                                    }
                                    None => yielded,
                                };
                                stack.push((inner, element_value, element_value != yielded));
                            }
                        }
                        K::Identifier if !assignment => {
                            for binding in self.identifier(project, file, ast.token_span(target))? {
                                self.graph.edge(
                                    value,
                                    binding,
                                    Some(step(StepName::Initialize, place(target))),
                                );
                            }
                        }
                        K::Identifier => {
                            let bindings = self.identifier(project, file, ast.token_span(target))?;
                            if bindings.is_empty() {
                                // Rows 5 and 32: a write to a name with no
                                // examined binding escapes at its own site.
                                let unknown = self.graph.boundary(
                                    loc(target),
                                    "runtime identifier has no examined lexical value; access may invoke external code with writes or callbacks",
                                );
                                self.graph.edge(
                                    value,
                                    unknown,
                                    Some(step(StepName::Escape, place(target))),
                                );
                            }
                            for binding in bindings {
                                self.graph.edge(
                                    value,
                                    binding,
                                    Some(step(StepName::Assign, place(at))),
                                );
                                self.external_writes.push((binding, value, loc(target)));
                            }
                        }
                        K::PropertyAccessExpression | K::ElementAccessExpression if assignment => {
                            if let Some((receiver, name, spelling)) = property!(target)? {
                                // As for a `=` target (V3b): the target is
                                // written only (an array rest's member, whose
                                // `SpreadElement` parent TypeScript
                                // `accessKind` reads, is no load), and its
                                // own slot, which selection maps the access
                                // to, holds what is assigned and the store
                                // writes it.
                                write_only.insert(target);
                                let assigned = slot!(target);
                                self.graph.edge(value, assigned, None);
                                pending! { name: name,
                                    spelling,
                                    receiver,
                                    value: assigned,
                                    operation: Operation::Access(Access::Store),
                                    location: loc(target),
                                    name_location: loc(name),
                                };
                            } else {
                                // Row 31: an invalid private access; the
                                // stored value escapes into its deferral.
                                let unknown = invalid_private_access!(target);
                                escape!(Some(value), unknown, target);
                            }
                        }
                        // Any other target is no reference (row 31): its
                        // value escapes into a deferral there.
                        _ => {
                            let unknown = deferral!(
                                target,
                                "unsupported_semantic_form",
                                "an assignment to a target that is not a reference is invalid; it is a deferral here"
                            );
                            escape!(Some(value), unknown, target);
                        }
                    }
                }
            }};
        }
        // A parameter property's emitted initialization of `value` into the
        // field `name` of the construction receiver. TS runtimesyntax
        // visitClassDeclaration/Expression and visitConstructorBody emit an
        // empty native field (`empty`, which holds nothing) plus a set;
        // classfields transformConstructorBody/PropertyWorker replace both
        // with one value-bearing downlevel action.
        macro_rules! parameter_property {
            ($at:expr, $receiver:expr, $name:expr, $empty:expr, $value:expr) => {{
                let (receiver, name, empty, value): (Id, NodeId, Id, Id) =
                    ($receiver, $name, $empty, $value);
                let id_location = loc($at);
                let options = inputs.semantic_options();
                if options.emit_standard_class_fields {
                    pending! { name: name,
                        spelling: Name::ClassMember,
                        receiver,
                        value: empty,
                        operation: Operation::Initialize,
                        location: id_location.clone(),
                        name_location: loc(name),
                    };
                }
                let operation =
                    if options.use_define_for_class_fields && !options.emit_standard_class_fields {
                        Operation::Initialize
                    } else {
                        Operation::Access(Access::Store)
                    };
                pending! { name: name,
                    spelling: Name::ClassMember,
                    receiver,
                    value,
                    operation,
                    location: id_location,
                    name_location: loc(name),
                };
            }};
        }
        // GetThisContainer's `this` at `node`: the receiver of its function
        // or class member, or a deferral where none is modeled. The `this`
        // row and the JSX development `self` argument both read it.
        macro_rules! this_value {
            ($node:expr) => {{
                let at: NodeId = $node;
                // GetThisContainer skips arrows and a method's computed
                // name, and stops at deferred class/member boundaries.
                let target =
                    syntax::this_container(ast, parents, at, false, false).and_then(|container| {
                        if matches!(
                            ast.node(container).syntax_kind,
                            K::PropertyDeclaration | K::ClassStaticBlockDeclaration
                        ) {
                            let class = parents[container.index()]?;
                            let class_slot = slot!(class);
                            self.graph.classes.get(&class_slot).map(|class_entry| {
                                if syntax::is_static(ast, container) {
                                    class_slot
                                } else {
                                    class_entry.receiver
                                }
                            })
                        } else {
                            functions
                                .get(&container)
                                .and_then(|&function| self.graph.functions[function].receiver)
                        }
                    });
                if let Some(slot) = target
                    && syntax::this_container(ast, parents, at, true, false).is_some_and(
                        |container| ast.node(container).syntax_kind == K::ArrowFunction,
                    )
                {
                    self.graph.captured.insert(slot);
                }
                target.unwrap_or_else(|| {
                    self.graph.unknown(
                        loc(at),
                        "unsupported_semantic_form",
                        "top-level or deferred-container this binding is not modeled",
                    )
                })
            }};
        }
        // GetSuperContainer's `super` at `at` into `current`: the actual
        // receiver, whose property reads look up the home's base, or, for a
        // `super(…)` call whose value slot is `call` (already collected), its
        // base constructor. The `super` row and a JSX factory whose head is
        // `super` share it.
        macro_rules! super_value {
            ($at:expr, $current:expr, $call:expr) => {{
                let id: NodeId = $at;
                let current: Id = $current;
                let call_value: Option<Id> = $call;
                let call = call_value.is_some();
                'super_value: {
                    // GetSuperContainer supplies the lexical home; ordinary
                    // nested functions stop the search, arrows preserve it.
                    let mut container = syntax::super_container(ast, parents, id, true);
                    while container.is_some_and(|c| ast.node(c).syntax_kind == K::ArrowFunction) {
                        container = syntax::super_container(ast, parents, container.unwrap(), true);
                    }
                    if let Some(container) =
                        container.filter(|&c| !call || ast.node(c).syntax_kind == K::Constructor)
                    {
                        let class_node = parents[container.index()];
                        let actual_receiver =
                            syntax::this_container(ast, parents, id, false, false)
                                .and_then(|container| functions.get(&container))
                                .and_then(|&f| self.graph.functions[f].receiver);
                        if !call
                            && class_node.is_some_and(|home| {
                                ast.node(home).syntax_kind == K::ObjectLiteralExpression
                            })
                            && matches!(
                                ast.node(container).syntax_kind,
                                K::MethodDeclaration | K::GetAccessor | K::SetAccessor
                            )
                            && functions.contains_key(&container)
                            && let Some(actual) = actual_receiver
                        {
                            // MakeMethod retains the lexical home, even when the
                            // callable moves. Object literals have the Object.prototype
                            // terminus; their own fields are never the super base.
                            let base = self.graph.super_terminus(loc(id), Allocation::Object);
                            self.graph.edge(actual, current, None);
                            self.graph.super_lookups.insert(current, base);
                            // A `__proto__` literal or store changes the
                            // home's prototype (rows 14 and 15).
                            if let Some(home) = class_node.and_then(|home| value!(home)) {
                                self.graph.super_home(home, base);
                            }
                            break 'super_value;
                        }
                        let static_ = syntax::is_static(ast, container);
                        if let Some(class_origin) = class_node
                            .and_then(|id| value!(id))
                            .filter(|origin| self.graph.classes.contains_key(origin))
                        {
                            let entry = &self.graph.classes[&class_origin];
                            let (prototype, input, initialized, derived) = (
                                entry.prototype,
                                entry.input,
                                entry.receiver,
                                entry.base.is_some(),
                            );
                            let base = if derived {
                                self.graph.prototype_links(if call || static_ {
                                    class_origin
                                } else {
                                    prototype
                                })
                            } else if !call {
                                // ClassDefinitionEvaluation: a base class home ends
                                // at Object.prototype (instance) or Function.prototype
                                // (static). An empty lookup-only allocation lets the
                                // ordinary key/terminus owner answer it, without
                                // reading the home object's own methods.
                                self.graph.super_terminus(
                                    loc(id),
                                    if static_ {
                                        Allocation::Function
                                    } else {
                                        Allocation::Object
                                    },
                                )
                            } else {
                                // Row 31: `super(…)` in a base class is an
                                // invalid form, a deferral at `super`.
                                let unknown = deferral!(
                                    id,
                                    "unsupported_semantic_form",
                                    "super construction requires a derived class; it is a deferral here"
                                );
                                self.graph.edge(unknown, current, None);
                                break 'super_value;
                            };
                            if call {
                                self.graph.edge(base, current, None);
                                if let Some(call_slot) = call_value {
                                    // Calls are collected in traversal order, before their callee token.
                                    if let Some(index) =
                                        self.graph.calls.iter().position(|c| c.value == call_slot)
                                    {
                                        self.graph.super_calls.insert(index, class_origin);
                                        let invoked = self.graph.calls[index].invoked;
                                        self.graph.set_kind(invoked, "constructed");
                                        self.graph.calls[index].receiver = Some(input);
                                        self.graph.edge(call_slot, initialized, None);
                                    }
                                }
                            } else {
                                let actual = actual_receiver.unwrap_or(if static_ {
                                    class_origin
                                } else {
                                    initialized
                                });
                                self.graph.edge(actual, current, None);
                                self.graph.super_lookups.insert(current, base);
                            }
                            break 'super_value;
                        }
                    }
                    // Row 31: `super` where TypeScript rejects it is a
                    // deferral at `super`, which is its value.
                    let unknown = deferral!(
                        id,
                        "unsupported_semantic_form",
                        "super outside a method or a derived class's constructor is invalid; it is a deferral here"
                    );
                    self.graph.edge(unknown, current, None);
                }
            }};
        }
        // Row 22: `import.meta` at `at` into `current`, a host object, an
        // external value there. The meta-property row and a JSX factory
        // whose head is `import.meta` share it.
        macro_rules! import_meta_value {
            ($at:expr, $current:expr) => {{
                let at: NodeId = $at;
                let unknown = self.graph.boundary(
                    loc(at),
                    "import.meta is a host object; its value is external",
                );
                self.graph
                    .edge(unknown, $current, Some(step(StepName::Escape, place(at))));
            }};
        }
        // Row 21: `new.target` at `at` into `current`, the this-container's
        // slot. The meta-property row and a JSX factory whose head is
        // `new.target` share it.
        macro_rules! new_target_value {
            ($at:expr, $current:expr) => {{
                let at: NodeId = $at;
                let current: Id = $current;
                let container = syntax::this_container(ast, parents, at, false, false);
                match container.and_then(|container| functions.get(&container).copied()) {
                    Some(function) => {
                        let slot = self.new_target(function);
                        self.graph.edge(slot, current, None);
                    }
                    // A field initializer or static block: undefined.
                    None if container.is_some_and(|container| {
                        matches!(
                            ast.node(container).syntax_kind,
                            K::PropertyDeclaration | K::ClassStaticBlockDeclaration
                        )
                    }) => {}
                    None => {
                        // Row 31: `new.target` outside a function.
                        let unknown = deferral!(
                            at,
                            "unsupported_semantic_form",
                            "new.target outside a function is invalid; it is a deferral here"
                        );
                        self.graph.edge(unknown, current, None);
                    }
                }
            }};
        }
        // Row 6 (V4e): `{ ...e }` at `at` copies `e`'s own properties into
        // the literal `literal` as own data (`CopyDataProperties`, getters
        // invoked; `Copy`). Object literals and JSX props objects (`{...e}`
        // attributes, the props object the transform builds) share it.
        macro_rules! object_spread {
            ($literal:expr, $operand:expr, $at:expr) => {{
                let literal: Id = $literal;
                let at: NodeId = $at;
                let operand: Option<Id> = $operand;
                if let Some(operand) = operand {
                    let node = self
                        .graph
                        .node(site("expression", None, None, loc(at)), Report::Internal);
                    self.graph.copies.push(Copy {
                        source: operand,
                        target: literal,
                        excluded: Vec::new(),
                        at: node,
                        step: StepName::Spread,
                    });
                }
            }};
        }
        // Row 17 (P26, P33): a class with any decorator, on the class, a
        // member, an accessor or a parameter, is one domain at its first
        // decorator. Every decorator's value, the class, its prototype, the
        // receiver of each construction (`addInitializer` callbacks receive
        // each instance) and each decorated member's initial value escape
        // there; under `experimentalDecorators` with `emitDecoratorMetadata`,
        // so does each class the metadata of a decorated declaration names.
        // The class binding receives the unknown, and the decorated members'
        // slots receive it with their owners' storage. The body is modeled.
        let mut decorator_domains: FastMap<NodeId, Id> = FastMap::default();
        // The bindings the metadata serializer may read for `annotations`:
        // the head of each type reference's entity name (`typeserializer.go`
        // emits a class it names as a value), a superset of what it emits.
        macro_rules! metadata_bindings {
            ($annotations:expr) => {{
                let mut bindings: Vec<Id> = Vec::new();
                let mut stack: Vec<NodeId> = $annotations;
                while let Some(type_node) = stack.pop() {
                    for child in ast.children(type_node) {
                        stack.push(child);
                    }
                    if ast.node(type_node).syntax_kind != K::TypeReference {
                        continue;
                    }
                    let mut name = syntax::id(ast.node(type_node), "typeName");
                    while let Some(qualified) =
                        name.filter(|&n| ast.node(n).syntax_kind == K::QualifiedName)
                    {
                        name = syntax::id(ast.node(qualified), "left");
                    }
                    if let Some(name) = name.filter(|&n| ast.node(n).syntax_kind == K::Identifier) {
                        for binding in self.identifier(project, file, ast.token_span(name))? {
                            bindings.push(binding);
                        }
                    }
                }
                bindings
            }};
        }
        for &class in runtime.iter().filter(|&id| classes.contains_key(id)) {
            control.check().map_err(super::super::resource_failure)?;
            let class_node = ast.node(class);
            let decorated = |node: NodeId| syntax::has_modifier(ast, ast.node(node), K::Decorator);
            let members = syntax::ids(class_node, "members");
            let parameters = |member: NodeId| syntax::ids(ast.node(member), "parameters");
            // The class's own, its members' and their parameters', in
            // syntax order.
            let mut decorated_nodes = vec![class];
            for &member in members {
                decorated_nodes.push(member);
                for &parameter in parameters(member) {
                    decorated_nodes.push(parameter);
                }
            }
            let mut decorators = Vec::new();
            for &node in &decorated_nodes {
                for &modifier in syntax::ids(ast.node(node), "modifiers") {
                    if ast.node(modifier).syntax_kind == K::Decorator {
                        decorators.push(modifier);
                    }
                }
            }
            let Some(&first) = decorators.iter().min_by_key(|&&d| ast.node(d).span.start) else {
                continue;
            };
            let unknown = deferral!(
                first,
                "unsupported_semantic_form",
                "decorators may replace or wrap this class and its decorated members, and receive the class, its prototype and every instance; this unknown stands for them"
            );
            for &decorator in &decorators {
                decorator_domains.insert(decorator, unknown);
            }
            let origin = slot!(class);
            let (prototype, receiver) = {
                let entry = &self.graph.classes[&origin];
                (entry.prototype, entry.receiver)
            };
            for escaping in [origin, prototype, receiver] {
                escape!(Some(escaping), unknown, first);
            }
            self.graph.edge(unknown, origin, None);
            // The decorators receive the class before its declaration's
            // binding holds it: a search-only edge lets `--sinks` of the
            // binding reach them, as row 21's `new.target` edges do.
            if class_node.syntax_kind == K::ClassDeclaration
                && let Some(name) = syntax::id(class_node, "name")
            {
                let escape = self.graph.step_id(step(StepName::Escape, place(first)));
                for binding in self.identifier(project, file, ast.token_span(name))? {
                    self.graph
                        .report_edges
                        .entry(binding)
                        .or_default()
                        .push((origin, unknown, escape));
                }
            }
            let metadata = {
                let options = inputs.semantic_options();
                options.experimental_decorators && options.emit_decorator_metadata
            };
            // TypeScript `ts.go`/`metadata.go` (`getOldTypeMetadata`,
            // `shouldAddTypeMetadata`, `shouldAddParamTypesMetadata`,
            // `shouldAddReturnTypeMetadata`): the type annotations whose
            // serialization (`typeserializer.go`) may name a class.
            let mut serialized: Vec<NodeId> = Vec::new();
            let constructor = syntax::find_constructor_declaration(ast, class)
                .filter(|&c| syntax::id(ast.node(c), "body").is_some());
            if metadata
                && (decorated(class)
                    || constructor.is_some_and(|c| parameters(c).iter().any(|&p| decorated(p))))
                && let Some(constructor) = constructor
            {
                for &parameter in parameters(constructor) {
                    if let Some(annotation) = syntax::id(ast.node(parameter), "type") {
                        serialized.push(annotation);
                    }
                }
            }
            for &member in members {
                let kind = ast.node(member).syntax_kind;
                let member_decorated =
                    decorated(member) || parameters(member).iter().any(|&p| decorated(p));
                if !member_decorated || kind == K::Constructor {
                    continue;
                }
                // The decorated member's initial value.
                match kind {
                    K::MethodDeclaration | K::GetAccessor | K::SetAccessor => {
                        escape!(value!(member), unknown, first);
                    }
                    K::PropertyDeclaration => {
                        escape!(
                            syntax::id(ast.node(member), "initializer").and_then(|i| value!(i)),
                            unknown,
                            first
                        );
                    }
                    _ => {}
                }
                if !metadata {
                    continue;
                }
                if matches!(
                    kind,
                    K::MethodDeclaration | K::GetAccessor | K::SetAccessor | K::PropertyDeclaration
                ) && let Some(annotation) = syntax::id(ast.node(member), "type")
                {
                    serialized.push(annotation);
                }
                if matches!(kind, K::MethodDeclaration | K::GetAccessor | K::SetAccessor) {
                    for &parameter in parameters(member) {
                        if let Some(annotation) = syntax::id(ast.node(parameter), "type") {
                            serialized.push(annotation);
                        }
                    }
                }
                // `getAccessorTypeNode` and `getParametersOfDecoratedDeclaration`
                // read a decorated accessor's pair too: the getter's return
                // type and the setter's parameter types of the accessor
                // `getAllAccessorDeclarations` pairs with it, one of the same
                // placement whose name `GetPropertyNameForPropertyNameNode`
                // spells the same. Names are spelled after the walk
                // (`pair_accessors`), so each candidate is kept with the
                // bindings its annotations would read.
                if matches!(kind, K::GetAccessor | K::SetAccessor)
                    && let Some(name) = syntax::id(ast.node(member), "name")
                {
                    for &pair in members {
                        let pair_kind = ast.node(pair).syntax_kind;
                        if pair == member
                            || !matches!(pair_kind, K::GetAccessor | K::SetAccessor)
                            || syntax::is_static(ast, pair) != syntax::is_static(ast, member)
                        {
                            continue;
                        }
                        let Some(pair_name) = syntax::id(ast.node(pair), "name") else {
                            continue;
                        };
                        let mut annotations = Vec::new();
                        if let Some(annotation) = syntax::id(ast.node(pair), "type") {
                            annotations.push(annotation);
                        }
                        for &parameter in parameters(pair) {
                            if let Some(annotation) = syntax::id(ast.node(parameter), "type") {
                                annotations.push(annotation);
                            }
                        }
                        let bindings = metadata_bindings!(annotations);
                        if !bindings.is_empty() {
                            self.accessor_pairs.push(AccessorPair {
                                decorated: root(name),
                                pair: root(pair_name),
                                bindings,
                                unknown,
                                location: loc(first),
                            });
                        }
                    }
                }
            }
            // Each type reference the serializer may emit as a value: its
            // entity name's head is read at the decorator.
            for binding in metadata_bindings!(serialized) {
                self.graph
                    .edge(binding, unknown, Some(step(StepName::Escape, place(first))));
            }
        }
        // Object literals a JSX props object takes the properties of
        // (`jsx::Part::Flattened`): their slot is the props object's.
        let mut flattened: FastSet<NodeId> = FastSet::default();
        for &id in &runtime {
            control.check().map_err(super::super::resource_failure)?;
            let node = ast.node(id);
            // The element's call row owns the JSX syntax it lowers.
            if jsx::consumed(ast, parents, id) {
                continue;
            }
            if syntax::is_optional_chain_root(ast, id) {
                let current = slot!(id);
                self.graph.optional_evaluations.insert(current);
            }
            macro_rules! field {
                ($name:expr) => {
                    syntax::id(node, $name).and_then(|id| value!(id))
                };
            }
            macro_rules! transfer {
                ($from:expr, $to:expr, $kind:expr $(,)?) => {{
                    let from: Option<Id> = $from;
                    let to: Id = $to;
                    let kind: Option<StepName> = $kind;
                    if let Some(from) = from {
                        self.graph
                            .edge(from, to, kind.map(|kind| step(kind, place(id))));
                    }
                }};
            }
            if let Some(&origin) = intrinsic.get(&id) {
                let current = slot!(id);
                self.graph.edge(origin, current, None);
                continue;
            }
            if intrinsic_receivers.contains(&id) {
                let current = slot!(id);
                // Selecting the constructor still observes an external value.
                // This unknown is local to that expression, not an ambient-read
                // effect: the admitted property read has its own intrinsic value.
                let unknown = self.graph.unknown(
                    loc(id),
                    "external_code",
                    "intrinsic constructor is an external value",
                );
                self.graph.edge(unknown, current, None);
                continue;
            }
            // ECMA-262 DeleteExpression Evaluation does not GetValue of a
            // Reference. Generic child collection still evaluates its base/key,
            // and non-reference operands normally (comma/conditional/calls).
            if node.syntax_kind == K::DeleteExpression {
                let current = slot!(id);
                self.computed(current, super::graph::KeyClass::Boolean);
                let operand = syntax::id(node, "expression")
                    .ok_or_else(|| super::super::internal("delete lacks operand"))?;
                if let Some(target) = syntax::delete_reference(ast, operand) {
                    write_only.insert(target);
                    let target_node = ast.node(target);
                    // Row 12: an invalid or throwing `delete` is a deferral
                    // with no operands, whose value is its unknown.
                    if target_node.syntax_kind == K::Identifier {
                        let unknown = self.graph.unknown(loc(id), "unsupported_semantic_form",
                            "delete of an identifier reference is invalid in strict code or depends on environment bindings");
                        self.graph.edge(unknown, current, None);
                    } else {
                        let base = syntax::id(target_node, "expression")
                            .ok_or_else(|| super::super::internal("delete reference lacks base"))?;
                        let key = syntax::id(target_node, "argumentExpression");
                        if let Some(key) = key {
                            let key_slot = slot!(key);
                            self.graph.convert(key_slot, None, loc(key), None);
                        }
                        if ast.node(base).syntax_kind == K::SuperKeyword
                            || syntax::id(target_node, "name").is_some_and(|name| {
                                ast.node(name).syntax_kind == K::PrivateIdentifier
                            })
                        {
                            let unknown = self.graph.unknown(loc(id), "unsupported_semantic_form",
                                "delete of super or a private name is invalid or throws; no property transfer is performed");
                            self.graph.edge(unknown, current, None);
                        } else {
                            let emitted = super::graph::ReferenceEvaluation {
                                entry: runtime_entry(
                                    ast,
                                    parents,
                                    &functions,
                                    &slots,
                                    &self.graph,
                                    id,
                                ),
                                guards: syntax::optional_chain_guards(ast, target)
                                    .iter()
                                    .map(|&guard| slot!(guard))
                                    .collect(),
                                optional: syntax::is_optional_chain_root(ast, target),
                            };
                            self.graph.references.insert(current, emitted);
                            let emitted = super::graph::Deletion {
                                receiver: slot!(base),
                                key: key.map(|key| slot!(key)),
                                name: None,
                                location: loc(id),
                            };
                            // A dot reference's name is spelled with the
                            // other property names (`properties`).
                            if key.is_none()
                                && let Some(name) = syntax::id(target_node, "name")
                            {
                                self.deletion_names
                                    .push((self.graph.deletions.len(), root(name)));
                            }
                            self.graph.deletions.push(emitted);
                        }
                    }
                }
                continue;
            }
            // ECMA-262 Assignment Operators / Update Expressions: evaluate the
            // Reference once, GetValue for read-modify-write, then PutValue through
            // the same binding/[[Set]] owner. TS IsAssignmentOperator and
            // skipOuterExpressions own token classification and erased wrappers.
            let assignment = (node.syntax_kind == K::BinaryExpression)
                .then(|| syntax::id(node, "operatorToken").map(|op| ast.node(op).syntax_kind))
                .flatten()
                .filter(|&op| syntax::is_assignment_operator(op));
            let update = matches!(
                node.syntax_kind,
                K::PrefixUnaryExpression | K::PostfixUnaryExpression
            ) && matches!(syntax::number(node, "operator"), Some(op) if op == K::PlusPlusToken.number() || op == K::MinusMinusToken.number());
            // Row 4 (V4e): the `=` of an element's default in a modeled object
            // or array assignment pattern assigns nothing itself:
            // `destructure` applies the default where the element may be
            // `undefined`.
            if assignment == Some(K::EqualsToken)
                && parents[id.index()].is_some_and(|element| match ast.node(element).syntax_kind {
                    K::PropertyAssignment => {
                        syntax::id(ast.node(element), "initializer") == Some(id)
                            && parents[element.index()].is_some_and(|literal| {
                                modeled_assignment_pattern(ast, parents, literal)
                            })
                    }
                    K::ArrayLiteralExpression => modeled_assignment_pattern(ast, parents, element),
                    _ => false,
                })
            {
                continue;
            }
            if assignment.is_some() || update {
                let current = slot!(id);
                let simple = assignment == Some(K::EqualsToken);
                let logical = matches!(
                    assignment,
                    Some(
                        K::BarBarEqualsToken
                            | K::AmpersandAmpersandEqualsToken
                            | K::QuestionQuestionEqualsToken
                    )
                );
                let target = syntax::id(node, if update { "operand" } else { "left" })
                    .ok_or_else(|| super::super::internal("assignment has no target"))?;
                let target = syntax::skip_outer_expressions_ex(ast, target, false);
                let old = value!(target)
                    .ok_or_else(|| super::super::internal("assignment target has no slot"))?;
                let stored = if simple || logical {
                    let right = field!("right")
                        .ok_or_else(|| super::super::internal("assignment has no right value"))?;
                    self.graph
                        .edge(right, current, Some(step(StepName::Assign, place(id))));
                    if logical {
                        self.graph
                            .edge(old, current, Some(step(StepName::Select, place(id))));
                    }
                    right
                } else {
                    // `+=` may concatenate; every other compound or update
                    // operator gives a number.
                    self.computed(
                        current,
                        if assignment == Some(K::PlusEqualsToken) {
                            super::graph::KeyClass::AnyString
                        } else {
                            super::graph::KeyClass::Numeric
                        },
                    );
                    self.graph.convert(old, None, loc(id), Some(current));
                    if let Some(right) = field!("right") {
                        self.graph.convert(right, None, loc(id), Some(current));
                    }
                    if node.syntax_kind == K::PostfixUnaryExpression {
                        // ToNumeric's old value is the expression result; the new
                        // numeric value has a distinct origin at the same site.
                        // The role preserves that bounded distinction publicly;
                        // neither origin evaluates or encodes a numeric constant.
                        let stored = self.graph.node(
                            site("computed", Some("write_back"), None, loc(id)),
                            Report::Origin,
                        );
                        self.graph
                            .key_classes
                            .insert(stored, super::graph::KeyClass::Numeric);
                        self.graph.include(stored, stored);
                        self.graph
                            .transfer(current, stored, None, super::graph::Filter::Unknowns);
                        stored
                    } else {
                        current
                    }
                };
                if syntax::assignment_reference(ast, target).is_none() {
                    if simple
                        && matches!(
                            ast.node(target).syntax_kind,
                            K::ObjectLiteralExpression | K::ArrayLiteralExpression
                        )
                    {
                        // Rows 4 and 6 (V4e): `DestructuringAssignmentEvaluation`
                        // of the right value.
                        destructure!(target, stored, true, id, false);
                    } else {
                        // Row 31: an assignment to a target that is not a
                        // reference, an early ReferenceError.
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "an assignment to a target that is not a reference is invalid; it is a deferral here"
                        );
                        escape!(Some(stored), unknown, id);
                        self.graph.edge(unknown, current, None);
                    }
                    continue;
                }
                match ast.node(target).syntax_kind {
                    K::Identifier => {
                        let bindings = self.identifier(project, file, ast.token_span(target))?;
                        if bindings.is_empty() {
                            // Rows 5 and 32: a write to a name with no
                            // examined binding escapes at its own site, the
                            // name's external unknown, which its read shares.
                            let unknown = self.graph.boundary(
                                loc(target),
                                "runtime identifier has no examined lexical value; access may invoke external code with writes or callbacks",
                            );
                            self.graph.edge(
                                stored,
                                unknown,
                                Some(step(StepName::Escape, place(target))),
                            );
                        }
                        for binding in bindings {
                            self.graph.edge(
                                stored,
                                binding,
                                Some(step(StepName::Assign, place(id))),
                            );
                            self.external_writes.push((binding, stored, loc(id)));
                        }
                    }
                    K::PropertyAccessExpression | K::ElementAccessExpression => {
                        if let Some((receiver, name, spelling)) = property!(target)? {
                            let stored = if simple {
                                write_only.insert(target);
                                self.graph.edge(stored, old, None);
                                old
                            } else {
                                stored
                            };
                            pending! { name: name,
                                spelling,
                                receiver,
                                value: stored,
                                operation: Operation::Access(Access::Store),
                                location: loc(id),
                                name_location: loc(name),
                            };
                        } else {
                            // Row 31: `super.#x = v` and `o[#x] = v` are
                            // invalid; the stored value escapes into the
                            // access's deferral.
                            let unknown = invalid_private_access!(target);
                            escape!(Some(stored), unknown, target);
                        }
                    }
                    _ => {
                        return Err(super::super::internal(
                            "classified assignment reference changed kind",
                        ));
                    }
                }
                continue;
            }
            #[cfg(test)]
            if self.unclassified == Some(node.syntax_kind) {
                no_row!(id);
            }
            match node.syntax_kind {
                K::Identifier => {
                    // Names are exact binder identities. Declaration/property
                    // names do not become runtime reads merely by being tokens;
                    // a property access's name is its key (the access row).
                    // A meta-property's name (`new.target`, `import.meta`)
                    // carries nothing; the meta-property has its row.
                    let property_name = parents[id.index()].is_some_and(|parent| {
                        let parent = ast.node(parent);
                        matches!(
                            parent.syntax_kind,
                            K::PropertyAccessExpression | K::MetaProperty
                        ) && syntax::id(parent, "name") == Some(id)
                    });
                    if !property_name && syntax::is_expression_node(ast, parents, id) {
                        // GetValue is a consumer even without a lexical target:
                        // a later computed-key operation still needs this slot.
                        let current = slot!(id);
                        // A component tag name is a read (row 1); an
                        // intrinsic one is the element row's string.
                        name_value!(id, current);
                    }
                }
                K::VariableDeclaration | K::Parameter => {
                    if parents[id.index()].is_some_and(|parent| {
                        syntax::is_parameter_property_declaration(ast, node, ast.node(parent))
                    }) {
                        let constructor = parents[id.index()].expect("parameter constructor");
                        let admitted = functions
                            .get(&constructor)
                            .and_then(|&function| self.graph.functions[function].receiver);
                        if let (Some(receiver), Some(name)) = (
                            admitted,
                            syntax::id(node, "name").filter(|&name| {
                                ast.node(name).syntax_kind == K::Identifier
                                    && syntax::id(node, "dotDotDotToken").is_none()
                            }),
                        ) {
                            let targets = self.identifier(project, file, ast.token_span(name))?;
                            let [target] = targets[..] else {
                                return Err(super::super::internal(
                                    "parameter property has no unique binding",
                                ));
                            };
                            let empty = slot!(id);
                            parameter_property!(id, receiver, name, empty, target);
                        } else if parents[constructor.index()]
                            .is_some_and(|class| classes.contains_key(&class))
                        {
                            // Row 31: a parameter property TypeScript rejects
                            // (a pattern or rest, or a constructor without a
                            // body) is a deferral at the parameter, into which
                            // its argument escapes. A rest one is still
                            // emitted (`this.rest = rest`, TS1317): its
                            // written target, the field, receives the unknown.
                            let unknown = deferral!(
                                id,
                                "unsupported_semantic_form",
                                "a parameter property TypeScript rejects is a deferral here"
                            );
                            escape!(value!(id), unknown, id);
                            if let (Some(receiver), Some(name)) = (
                                admitted,
                                syntax::id(node, "name")
                                    .filter(|&name| ast.node(name).syntax_kind == K::Identifier),
                            ) {
                                // The parameter's own slot is its rest
                                // array, so the native empty field gets an
                                // empty slot of its own.
                                let empty = self.graph.node(
                                    site("expression", None, None, loc(id)),
                                    Report::Internal,
                                );
                                parameter_property!(id, receiver, name, empty, unknown);
                            }
                        }
                    }
                    // The value a `for … of`, `for … in` or `catch` head
                    // gives its declaration.
                    let header = parents[id.index()].and_then(|parent| {
                        if ast.node(parent).syntax_kind == K::CatchClause {
                            header_values.get(&parent).copied()
                        } else {
                            parents[parent.index()]
                                .and_then(|statement| header_values.get(&statement).copied())
                        }
                    });
                    let initializer = field!("initializer").or(header);
                    // Row 23 (interim, until V4e): the binding holds the
                    // initializer's identity, and the resource escapes at the
                    // declaration.
                    if node.syntax_kind == K::VariableDeclaration
                        && parents[id.index()].is_some_and(|list| {
                            ast.node(list).flags & crate::compiler::node::USING != 0
                        })
                    {
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "a using declaration's resource escapes here; its disposal is deferred"
                        );
                        // The resource is the initializer, or each value a
                        // `for … of` head's iteration gives it.
                        escape!(initializer, unknown, id);
                    }
                    if let Some(name) = syntax::id(node, "name") {
                        if ast.node(name).syntax_kind == K::Identifier {
                            let rejected = rejected_rests.contains(&id).then(|| {
                                // Row 31: a rejected rest parameter.
                                let unknown = deferral!(
                                    id,
                                    "unsupported_semantic_form",
                                    "a rest parameter TypeScript rejects (not last, followed by a comma, optional or initialized) is a deferral here"
                                );
                                escape!(value!(id), unknown, id);
                                escape!(field!("initializer"), unknown, id);
                                unknown
                            });
                            for target in self.identifier(project, file, ast.token_span(name))? {
                                if let Some(unknown) = rejected {
                                    self.graph.edge(unknown, target, None);
                                    continue;
                                }
                                transfer!(
                                    initializer,
                                    target,
                                    Some(
                                        if parents[id.index()]
                                            .is_some_and(
                                                |p| ast.node(p).syntax_kind == K::CatchClause
                                            )
                                        {
                                            StepName::Catch
                                        } else if node.syntax_kind == K::Parameter {
                                            StepName::ParameterDefault
                                        } else {
                                            StepName::Initialize
                                        }
                                    ),
                                );
                            }
                        } else if header_declaration(ast, parents, id) {
                            // Row 4 (interim, until V4f and the later breadth
                            // session): a `for … in`, `for await` or `catch`
                            // head's pattern is a deferral into which its
                            // value escapes; its binding elements bind the
                            // names.
                            let unknown = pattern!(id);
                            escape!(field!("initializer"), unknown, name);
                            if node.syntax_kind == K::Parameter {
                                escape!(value!(id), unknown, name);
                            }
                        } else if node.syntax_kind == K::Parameter {
                            // Rows 4 and 6 (V4e): a pattern parameter
                            // destructures its argument, or its default (as a
                            // parameter name receives it).
                            let matched = slot!(id);
                            transfer!(
                                field!("initializer"),
                                matched,
                                Some(StepName::ParameterDefault)
                            );
                            destructure!(name, matched, false, id, field!("initializer").is_some());
                        } else if let Some(matched) = initializer {
                            // Rows 4, 6 and 8 (V4e): a declaration destructures
                            // its initializer, or a `for … of` head each
                            // value its iteration yields.
                            destructure!(name, matched, false, id, false);
                        }
                    }
                }
                // Row 4 (interim, until V4f and the later breadth session):
                // each name a `for … in`, `for await` or `catch` head's
                // pattern binds receives that pattern's deferral
                // (`binding_interim`); defaults and computed keys under it
                // escape into it. An element of a modeled object or array
                // pattern is its owner's (`destructure`).
                K::BindingElement => {
                    if let Some(interim) = binding_interim(ast, parents, id) {
                        let unknown =
                            deferral!(interim, "unsupported_semantic_form", PATTERN_DEFERRED);
                        escape!(field!("initializer"), unknown, id);
                        if let Some(key) = syntax::id(node, "propertyName")
                            .filter(|&key| ast.node(key).syntax_kind == K::ComputedPropertyName)
                        {
                            escape!(
                                syntax::id(ast.node(key), "expression").and_then(|key| value!(key)),
                                unknown,
                                key
                            );
                        }
                        if let Some(name) = syntax::id(node, "name")
                            .filter(|&name| ast.node(name).syntax_kind == K::Identifier)
                        {
                            for target in self.identifier(project, file, ast.token_span(name))? {
                                self.graph.edge(unknown, target, None);
                            }
                        }
                    }
                }
                K::ObjectBindingPattern | K::ArrayBindingPattern => {}
                K::PropertyDeclaration
                    if field_shape(ast, id)
                        && parents[id.index()]
                            .is_some_and(|class| classes.contains_key(&class)) =>
                {
                    let current = slot!(id);
                    let class = parents[id.index()].expect("field class");
                    let class_slot = slot!(class);
                    if let Some(class_entry) = self.graph.classes.get(&class_slot) {
                        let static_field = syntax::is_static(ast, id);
                        let receiver = if static_field {
                            class_slot
                        } else {
                            class_entry.receiver
                        };
                        let name = syntax::id(node, "name")
                            .ok_or_else(|| super::super::internal("field has no name"))?;
                        let options = inputs.semantic_options();
                        let operation = if syntax::has_modifier(ast, node, K::AccessorKeyword) {
                            // classfields.getClassFacts / shouldTransformAutoAccessorsInCurrentClass:
                            // at ESNext only emitted ordinary instance initializers
                            // force hoisting under Set semantics. Reuse runtime
                            // collection's erasure decision, not source modifiers.
                            let transformed = !options.target_retains_auto_accessors()
                                || !options.use_define_for_class_fields
                                    && syntax::ids(ast.node(class), "members").iter().any(
                                        |&member| {
                                            !erased.contains_key(&member)
                                                && field_shape(ast, member)
                                                // getClassFacts: only public fields use Set;
                                                // private initializers never force this hoist.
                                                && syntax::id(ast.node(member), "name").is_some_and(|name| ast.node(name).syntax_kind != K::PrivateIdentifier)
                                                && !syntax::is_static(ast, member)
                                                && !syntax::has_modifier(
                                                    ast,
                                                    ast.node(member),
                                                    K::AccessorKeyword,
                                                )
                                                && syntax::id(ast.node(member), "initializer")
                                                    .is_some()
                                        },
                                    );
                            // transformAutoAccessor / tryGetClassThis: transformed
                            // anonymous pre-ESNext classes get a generated class
                            // reference; ESNext hoisting alone does not create one.
                            let fixed = (static_field
                                && transformed
                                && (!options.target_retains_auto_accessors()
                                    || syntax::id(ast.node(class), "name").is_some()))
                            .then_some(class_slot);
                            Operation::Auto {
                                identity: current,
                                owner: if static_field {
                                    class_slot
                                } else {
                                    class_entry.prototype
                                },
                                fixed,
                            }
                        } else if ast.node(name).syntax_kind == K::PrivateIdentifier {
                            Operation::Initialize
                        } else {
                            field_action(
                                options.use_define_for_class_fields,
                                options.emit_standard_class_fields,
                                static_field,
                                field!("initializer").is_some(),
                            )
                            .unwrap_or(Operation::Project)
                        };
                        pending! { name: name,
                            spelling: if ast.node(name).syntax_kind == K::PrivateIdentifier {
                                Name::Private(true)
                            } else {
                                Name::ClassMember
                            },
                            receiver,
                            value: field!("initializer").unwrap_or(current),
                            operation,
                            location: loc(id),
                            name_location: loc(name),
                        };
                    }
                }
                K::ClassStaticBlockDeclaration
                    if parents[id.index()].is_some_and(|class| classes.contains_key(&class)) => {}
                // A heritage clause is syntax only. Its extends expression
                // retains its own row; implements/type arguments are erased.
                K::HeritageClause | K::SemicolonClassElement => {}
                K::FunctionDeclaration
                | K::FunctionExpression
                | K::ArrowFunction
                | K::MethodDeclaration
                | K::GetAccessor
                | K::SetAccessor
                | K::Constructor
                | K::ClassDeclaration
                | K::ClassExpression
                    if !matches!(
                        node.syntax_kind,
                        K::MethodDeclaration | K::GetAccessor | K::SetAccessor
                    ) || functions.contains_key(&id) =>
                {
                    let current = slot!(id);
                    // Class bindings exist independently of explicit or
                    // implicit constructor entries; named expressions use the
                    // binder's inner-name symbol through the same operation.
                    if classes.contains_key(&id) {
                        self.initialize_callable(project, file, ast, id, current, &loc, &place)?;
                    }
                    if let Some(&function) = functions.get(&id) {
                        if matches!(
                            node.syntax_kind,
                            K::MethodDeclaration | K::GetAccessor | K::SetAccessor
                        ) {
                            // A method's name defines its literal's field;
                            // it is neither a lexical read nor a function-name
                            // binding. Key spelling and storage stay Pending's.
                            let literal = parents[id.index()].ok_or_else(|| {
                                super::super::internal("method has no object literal")
                            })?;
                            let name = syntax::id(node, "name")
                                .ok_or_else(|| super::super::internal("method has no name"))?;
                            // An object-literal member's private name defers
                            // the member (its `PrivateIdentifier` row).
                            let private_member = ast.node(name).syntax_kind == K::PrivateIdentifier
                                && matches!(
                                    syntax::private_placement(ast, parents, name),
                                    PrivatePlacement::ObjectLiteralMember(_)
                                );
                            if target_member(ast, parents, id) {
                                let unknown =
                                    deferral!(id, "unsupported_semantic_form", TARGET_MEMBER);
                                escape!(Some(current), unknown, id);
                                if ast.node(name).syntax_kind == K::ComputedPropertyName {
                                    escape!(
                                        syntax::id(ast.node(name), "expression")
                                            .and_then(|key| value!(key)),
                                        unknown,
                                        name
                                    );
                                }
                            } else if !private_member {
                                pending! { name: name,
                                    spelling: if ast.node(name).syntax_kind == K::PrivateIdentifier {
                                        Name::Private(true)
                                    } else if classes.contains_key(&literal) {
                                        Name::ClassMember
                                    } else {
                                        Name::Member
                                    },
                                    receiver: {
                                        let literal_slot = slot!(literal);
                                        match self.graph.classes.get(&literal_slot) {
                                            Some(class) if !syntax::is_static(ast, id) => {
                                                if ast.node(name).syntax_kind == K::PrivateIdentifier {
                                                    class.receiver
                                                } else {
                                                    class.prototype
                                                }
                                            }
                                            _ => literal_slot,
                                        }
                                    },
                                    value: current,
                                    operation: if rejected_accessor(ast, parents, id, |parent| classes.contains_key(&parent)) {
                                        Operation::Deferred
                                    } else {
                                        Operation::Define(match node.syntax_kind {
                                            K::GetAccessor => Definition::Getter,
                                            K::SetAccessor => Definition::Setter,
                                            _ => Definition::Data,
                                        })
                                    },
                                    location: loc(id),
                                    name_location: loc(name),
                                };
                            }
                        } else if !classes.contains_key(&id) && node.syntax_kind != K::Constructor {
                            self.initialize_callable(
                                project, file, ast, id, current, &loc, &place,
                            )?;
                        }
                        match syntax::id(node, "body") {
                            Some(body) if ast.node(body).syntax_kind == K::Block => {
                                // TypeScript ForEachReturnStatement owns which
                                // returns belong to this function's body.
                                let generator = self.graph.functions[function].generator;
                                for statement in syntax::return_statements(ast, body) {
                                    if let Some(from) =
                                        syntax::id(ast.node(statement), "expression")
                                            .and_then(|id| value!(id))
                                    {
                                        returned!(function, from, statement, statement);
                                        if generator {
                                            // Row 16: each returned value
                                            // escapes at its own `return`;
                                            // the returns stay the
                                            // selectable return slot, whose
                                            // `--sinks` a selection links to
                                            // these exits.
                                            let unknown = deferral!(
                                                statement,
                                                "unsupported_semantic_form",
                                                "a generator's returned value is its iteration's last result, which is deferred; it escapes here"
                                            );
                                            escape!(Some(from), unknown, statement);
                                            self.graph.functions[function]
                                                .return_exits
                                                .push(unknown);
                                        }
                                    }
                                }
                            }
                            body => {
                                if let Some(body) = body
                                    && let Some(from) = value!(body)
                                {
                                    returned!(function, from, id, body);
                                }
                            }
                        }
                    }
                }
                K::SuperKeyword => {
                    let current = slot!(id);
                    let call = parents[id.index()]
                        .filter(|&p| {
                            ast.node(p).syntax_kind == K::CallExpression
                                && syntax::id(ast.node(p), "expression") == Some(id)
                        })
                        .map(|p| slot!(p));
                    super_value!(id, current, call);
                }
                K::ThisKeyword if !syntax::is_part_of_type_node(ast, parents, id) => {
                    let current = slot!(id);
                    let target = this_value!(id);
                    self.graph.edge(target, current, None);
                }
                K::ParenthesizedExpression
                | K::AsExpression
                | K::TypeAssertionExpression
                | K::NonNullExpression
                | K::SatisfiesExpression
                | K::ExpressionWithTypeArguments => {
                    let current = slot!(id);
                    transfer!(field!("expression"), current, None)
                }
                K::ConditionalExpression => {
                    let current = slot!(id);
                    transfer!(field!("whenTrue"), current, Some(StepName::Select));
                    transfer!(field!("whenFalse"), current, Some(StepName::Select));
                }
                K::BinaryExpression => {
                    let current = slot!(id);
                    let operator =
                        syntax::id(node, "operatorToken").map(|o| ast.node(o).syntax_kind);
                    match operator {
                        Some(
                            K::BarBarToken | K::AmpersandAmpersandToken | K::QuestionQuestionToken,
                        ) => {
                            transfer!(field!("left"), current, Some(StepName::Select));
                            transfer!(field!("right"), current, Some(StepName::Select));
                        }
                        Some(K::InstanceOfKeyword) => {
                            // ECMA-262 InstanceofOperator: GetMethod on the RHS,
                            // Call with RHS as this and LHS as argument zero.
                            // Its boolean is computed, never the hook's return.
                            self.computed(current, super::graph::KeyClass::Boolean);
                            let receiver = field!("right").ok_or_else(|| {
                                super::super::internal("instanceof has no RHS slot")
                            })?;
                            let argument = field!("left").ok_or_else(|| {
                                super::super::internal("instanceof has no LHS slot")
                            })?;
                            let callee = self
                                .graph
                                .node(site("callee", None, None, loc(id)), Report::Internal);
                            let returned = self
                                .graph
                                .node(site("return", None, None, loc(id)), Report::Internal);
                            let invoked = self
                                .graph
                                .node(site("invoked", None, None, loc(id)), Report::Destination);
                            self.graph.transfer(
                                returned,
                                current,
                                None,
                                super::graph::Filter::Unknowns,
                            );
                            let key = Key::Symbol("hasInstance");
                            let (object, array, function, class) = lookup(&key, Access::Load, true);
                            self.graph
                                .instanceof_properties
                                .insert(self.graph.properties.len());
                            self.graph.properties.push(Property {
                                receiver,
                                key: Some(key),
                                value: callee,
                                access: Access::Load,
                                location: loc(id),
                                object,
                                array,
                                function,
                                class,
                            });
                            let emitted = Call {
                                callee,
                                instance: None,
                                receiver: Some(receiver),
                                arguments: vec![Argument {
                                    value: argument,
                                    spread: false,
                                }],
                                value: returned,
                                invoked,
                                location: loc(id),
                            };
                            // Ordinary instanceof has no user-defined @@hasInstance call.
                            self.graph.summarized_calls.insert(self.graph.calls.len());
                            self.graph.calls.push(emitted);
                        }
                        Some(K::InKeyword) => {
                            self.computed(current, super::graph::KeyClass::Boolean);
                            if let Some(left) = syntax::id(node, "left")
                                && ast.node(left).syntax_kind != K::PrivateIdentifier
                                && let Some(operand) = value!(left)
                            {
                                self.graph.convert(operand, None, loc(id), Some(current));
                                // HasProperty's traversal of the right
                                // operand, for the key it may hand to a
                                // trap (design Part V, row 36).
                                if let Some(receiver) = field!("right") {
                                    let index = self.graph.properties.len();
                                    let value = self.graph.node(
                                        site("expression", None, None, loc(id)),
                                        Report::Internal,
                                    );
                                    let field = Member::Field { terminus: false };
                                    self.graph.properties.push(Property {
                                        receiver,
                                        key: None,
                                        value,
                                        access: Access::Load,
                                        location: loc(id),
                                        object: field,
                                        array: field,
                                        function: field,
                                        class: field,
                                    });
                                    self.graph.memberships.insert(index, operand);
                                }
                            }
                        }
                        Some(
                            K::PlusToken
                            | K::MinusToken
                            | K::AsteriskToken
                            | K::AsteriskAsteriskToken
                            | K::SlashToken
                            | K::PercentToken
                            | K::AmpersandToken
                            | K::BarToken
                            | K::CaretToken
                            | K::LessThanLessThanToken
                            | K::GreaterThanGreaterThanToken
                            | K::GreaterThanGreaterThanGreaterThanToken
                            | K::LessThanToken
                            | K::LessThanEqualsToken
                            | K::GreaterThanToken
                            | K::GreaterThanEqualsToken
                            | K::EqualsEqualsToken
                            | K::ExclamationEqualsToken,
                        ) => {
                            // ToNumeric/ToPrimitive; IsLooselyEqual gates each
                            // direction by the opposite operand's runtime values.
                            self.computed(
                                current,
                                match operator {
                                    Some(K::PlusToken) => super::graph::KeyClass::AnyString,
                                    Some(
                                        K::LessThanToken
                                        | K::LessThanEqualsToken
                                        | K::GreaterThanToken
                                        | K::GreaterThanEqualsToken
                                        | K::EqualsEqualsToken
                                        | K::ExclamationEqualsToken,
                                    ) => super::graph::KeyClass::Boolean,
                                    _ => super::graph::KeyClass::Numeric,
                                },
                            );
                            let equality = matches!(
                                operator,
                                Some(K::EqualsEqualsToken | K::ExclamationEqualsToken)
                            );
                            for (operand, opposite) in [
                                (field!("left"), field!("right")),
                                (field!("right"), field!("left")),
                            ] {
                                if let Some(operand) = operand {
                                    self.graph.convert(
                                        operand,
                                        if equality { opposite } else { None },
                                        loc(id),
                                        Some(current),
                                    );
                                }
                            }
                        }
                        Some(K::CommaToken) => {
                            transfer!(field!("right"), current, None)
                        }
                        Some(K::EqualsEqualsEqualsToken | K::ExclamationEqualsEqualsToken) => {
                            self.computed(current, super::graph::KeyClass::Boolean)
                        }
                        _ => {
                            // Row 31: a deferred operator, a deferral whose
                            // operands escape and whose value is its unknown.
                            self.origin(current, "computed");
                            let unknown = deferral!(
                                id,
                                "unsupported_semantic_form",
                                "operator conversions or writes may invoke runtime code; this operator is a deferral here"
                            );
                            escape!(field!("left"), unknown, id);
                            escape!(field!("right"), unknown, id);
                            self.graph.edge(unknown, current, None);
                        }
                    }
                }
                K::PrefixUnaryExpression => {
                    let current = slot!(id);
                    let operator = syntax::number(node, "operator");
                    self.computed(
                        current,
                        if operator == Some(K::ExclamationToken.number()) {
                            super::graph::KeyClass::Boolean
                        } else {
                            super::graph::KeyClass::Numeric
                        },
                    );
                    if [K::PlusToken, K::MinusToken, K::TildeToken]
                        .iter()
                        .any(|k| operator == Some(k.number()))
                    {
                        if let Some(operand) = field!("operand") {
                            self.graph.convert(operand, None, loc(id), Some(current));
                        }
                    } else if operator != Some(K::ExclamationToken.number()) {
                        // Row 31: a deferred operator.
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "unary mutation effects are deferred; this operator is a deferral here"
                        );
                        escape!(field!("operand"), unknown, id);
                        self.graph.edge(unknown, current, None);
                    }
                }
                K::VoidExpression => {
                    let current = slot!(id);
                    // ECMA-262 void evaluates its operand and returns undefined.
                    // Keep the public computed origin and retain only the fact
                    // IsLooselyEqual needs; the operand's own effects stay live.
                    self.computed(current, super::graph::KeyClass::Undefined);
                    self.graph.nullish_origins.insert(current);
                }
                K::TypeOfExpression => {
                    let current = slot!(id);
                    self.computed(current, super::graph::KeyClass::TypeOf)
                }
                K::CallExpression | K::NewExpression => {
                    let current = slot!(id);
                    // ECMA-262 EvaluateCall's direct eval branch (row 19):
                    // decided by spelling, so that a shadowing binding the
                    // call also dispatches to keeps the eval's domain. The
                    // call itself stays an ordinary call of what `eval` reads.
                    if node.syntax_kind == K::CallExpression
                        && let Some(callee) = syntax::id(node, "expression")
                            .map(|callee| syntax::skip_outer_expressions(ast, callee))
                            .filter(|&callee| {
                                ast.identifier_name(callee)
                                    .is_some_and(syntax::spells_direct_eval)
                            })
                    {
                        let scope = project.bindings.lookup_scope(
                            file,
                            K::Identifier,
                            ast.node(callee).span,
                        );
                        let operands: Vec<Id> = syntax::ids(node, "arguments")
                            .iter()
                            .filter_map(|&argument| value!(argument))
                            .collect();
                        direct_eval!(id, scope, operands, current);
                    }
                    let arguments = syntax::ids(node, "arguments");
                    let import = syntax::is_import_call(ast, id).then(|| import_target(id));
                    if let Some(Some(None)) = import {
                        // Row 11: a literal specifier resolved outside the
                        // universe, or not at all, loads external code: an
                        // external call whose arguments escape and whose
                        // value is its unknown.
                        let unknown = self.graph.boundary(
                            loc(id),
                            "dynamic import of a module outside the examined universe loads external code; its value is unknown",
                        );
                        for &argument in arguments {
                            escape!(value!(argument), unknown, id);
                        }
                        self.graph
                            .edge(unknown, current, Some(step(StepName::Escape, place(id))));
                    } else if let Some(Some(Some(target))) = import {
                        // Row 11 in the universe (V4d; ECMA-262
                        // `ContinueDynamicImport`): the call's value is one
                        // `async_result` at the call, whose resolution is
                        // thenable resolution of what the module evaluates
                        // to (`Resolve::Import`): its namespace, so a
                        // namespace exporting `then` is a deferral at the
                        // import (P20). A JSON module's namespace is its
                        // `json_module` value (row 40). An `export =`
                        // module's namespace holds its value as `default`,
                        // and the binder types the import with that value's
                        // own members too (its synthetic default), so the
                        // resolution is both. The host reads the options.
                        self.allocation(current, "async_result", Allocation::AsyncResult);
                        let resolved = self
                            .graph
                            .node(site("expression", None, None, loc(id)), Report::Internal);
                        self.graph.resolution_slot(current, resolved, None);
                        let operand = self
                            .graph
                            .node(site("expression", None, None, loc(id)), Report::Internal);
                        let at = Some(step(StepName::Import, place(id)));
                        if inputs.bindings.file_is_json(target) {
                            let value = self.json_module(project, target);
                            self.graph.edge(value, operand, at);
                        } else {
                            let namespace = self.namespace(project, target);
                            self.graph.edge(namespace, operand, at);
                            if export_equals(target) {
                                let value = self.graph.field(namespace, &Key::from("default"));
                                self.graph.edge(value, operand, at);
                            }
                        }
                        self.graph.resolutions.push(Resolution {
                            operand,
                            value: resolved,
                            resolve: Resolve::Import,
                            location: loc(id),
                        });
                        if arguments.len() > 1 {
                            let unknown = self
                                .graph
                                .boundary(loc(id), "the host reads a dynamic import's options");
                            for &argument in &arguments[1..] {
                                escape!(value!(argument), unknown, id);
                            }
                        }
                    } else if let Some(None) = import {
                        // Row 18: a non-literal specifier may name any
                        // module. Its resolution is the summary namespace
                        // and the call's own unknown; a promise used other
                        // than by `await` lets the summary escape there. The
                        // specifier converts; the host reads the options.
                        let unknown = self.graph.boundary(loc(id), NON_LITERAL_IMPORT);
                        if let Some(specifier) = arguments.first().and_then(|&a| value!(a)) {
                            self.graph.convert(specifier, None, loc(id), None);
                        }
                        for &argument in arguments.iter().skip(1) {
                            escape!(value!(argument), unknown, id);
                        }
                        if !awaited.contains(&id) {
                            let summary = self.summary(loc(id));
                            escape!(Some(summary), unknown, id);
                            self.graph.edge(
                                unknown,
                                current,
                                Some(step(StepName::Escape, place(id))),
                            );
                        }
                    } else {
                        let callee = field!("expression")
                            .ok_or_else(|| super::super::internal("call has no runtime callee"))?;
                        // A spread's own slot holds what its iteration
                        // yields (its row); the graph positions each one.
                        let arguments: Vec<Argument> = syntax::ids(node, "arguments")
                            .iter()
                            .map(|&a| {
                                let value = value!(a).ok_or_else(|| {
                                    super::super::internal("call argument has no runtime slot")
                                })?;
                                let spread = ast.node(a).syntax_kind == K::SpreadElement;
                                Ok(Argument { value, spread })
                            })
                            .collect::<Result<_, AnalysisError>>()?;
                        let construction = node.syntax_kind == K::NewExpression;
                        // ECMA-262 Map ( [ iterable ] ) and Set ( [ iterable ] ):
                        // lexical identity of the direct constructor, independent of its type.
                        if construction
                            && let Some(callee) = syntax::id(node, "expression")
                            && ast.node(callee).syntax_kind == K::Identifier
                            && let Some(name @ ("Map" | "Set")) = ast.identifier_name(callee)
                            && project
                                .bindings
                                .library_global_at(file, ast.token_span(callee), name)
                                .is_some()
                        {
                            let map = name == "Map";
                            self.allocation(
                                current,
                                if map { "map" } else { "set" },
                                if map {
                                    Allocation::Map
                                } else {
                                    Allocation::Set
                                },
                            );
                            for (operand, position) in Argument::positions(&arguments) {
                                if !matches!(
                                    position,
                                    super::graph::Position::Exact(0)
                                        | super::graph::Position::AtLeast(0)
                                ) {
                                    break;
                                }
                                let values = self.graph.collection_values(current);
                                let yielded = if map {
                                    let entry = self
                                        .graph
                                        .node(site("entry", None, None, loc(id)), Report::Internal);
                                    // AddEntriesFromIterable reads Get(nextItem, "0") and "1".
                                    let keys = self.graph.map_keys(current);
                                    self.field_load(entry, "0", keys, loc(id));
                                    self.field_load(entry, "1", values, loc(id));
                                    entry
                                } else {
                                    values
                                };
                                self.graph.iterations.push(Iteration {
                                    operand,
                                    yielded,
                                    location: loc(id),
                                    defaulted: false,
                                    optional_iterable: true,
                                });
                            }
                            continue;
                        }
                        // ECMA-262 Array.from ( items [ , mapfn [ , thisArg ] ] ):
                        // the library global's own `from`, summarized per
                        // argument value (`BuiltinMethods::new`).
                        if !construction
                            && (1..=3).contains(&arguments.len())
                            && arguments.iter().all(|argument| !argument.spread)
                            && let Some(callee) = syntax::id(node, "expression")
                            && ast.node(callee).syntax_kind == K::PropertyAccessExpression
                            && let Some(name) = syntax::id(ast.node(callee), "name")
                            && ast.identifier_name(name) == Some("from")
                            && let Some(global) = syntax::id(ast.node(callee), "expression")
                            && ast.node(global).syntax_kind == K::Identifier
                            && ast.identifier_name(global) == Some("Array")
                            && project
                                .bindings
                                .library_global_at(file, ast.token_span(global), "Array")
                                .is_some()
                        {
                            self.graph.array_from_calls.insert(self.graph.calls.len());
                        }
                        let instance = construction.then(|| {
                            self.graph
                                .node(site("instance", None, None, loc(id)), Report::Internal)
                        });
                        let invoked = self.graph.node(
                            site(
                                if construction {
                                    "constructed"
                                } else {
                                    "invoked"
                                },
                                None,
                                None,
                                loc(id),
                            ),
                            Report::Destination,
                        );
                        let emitted = Call {
                            callee,
                            instance,
                            receiver: if construction {
                                instance
                            } else {
                                match receiver!(id)? {
                                    Some(receiver) => Some(receiver),
                                    // A name the emit qualifies (`N.f()`,
                                    // `GetReferencedExportContainer`) passes
                                    // its object as the receiver.
                                    None => match syntax::id(node, "expression")
                                        .map(|callee| syntax::skip_outer_expressions(ast, callee))
                                        .filter(|&callee| {
                                            ast.node(callee).syntax_kind == K::Identifier
                                        }) {
                                        Some(callee) => self.qualified_receiver(
                                            project,
                                            file,
                                            ast.token_span(callee).start,
                                            &loc(id),
                                        )?,
                                        None => None,
                                    },
                                }
                            },
                            arguments,
                            value: current,
                            invoked,
                            location: loc(id),
                        };
                        self.graph.calls.push(emitted);
                    }
                }
                K::TaggedTemplateExpression if syntax::is_tagged_template_chain(ast, id) => {
                    // Row 31: the tag and each substitution escape into one
                    // deferral, which is the expression's value.
                    let current = slot!(id);
                    let unknown = deferral!(
                        id,
                        "unsupported_semantic_form",
                        "a tagged template in an optional chain, which TypeScript rejects (TS1358), is a deferral here"
                    );
                    escape!(field!("tag"), unknown, id);
                    if let Some(template) = syntax::id(node, "template") {
                        let parts = syntax::template_parts(ast, template)
                            .map_err(super::super::internal)?;
                        for substitution in parts.substitutions {
                            escape!(value!(substitution), unknown, id);
                        }
                    }
                    self.graph.edge(unknown, current, None);
                }
                // EvaluateCall of a tagged template: its arguments are
                // GetTemplateObject's strings array, then each substitution's
                // value, unconverted (ArgumentListEvaluation). The template's
                // own slot is that array, one per site whatever runs it, and
                // holds the site's raw array under `raw`. Each piece is one
                // computed origin among the raw elements and, unless an
                // invalid escape cooks it to `undefined`, the strings
                // elements.
                K::TaggedTemplateExpression => {
                    let current = slot!(id);
                    let callee = field!("tag").ok_or_else(|| {
                        super::super::internal("tagged template has no runtime tag")
                    })?;
                    let template = syntax::id(node, "template")
                        .ok_or_else(|| super::super::internal("tagged template has no template"))?;
                    let parts =
                        syntax::template_parts(ast, template).map_err(super::super::internal)?;
                    let strings = value!(template)
                        .ok_or_else(|| super::super::internal("template has no runtime slot"))?;
                    self.allocation(strings, "template_strings", Allocation::Array);
                    let raw = self.graph.node(
                        site("template_raw", None, None, loc(template)),
                        Report::Internal,
                    );
                    self.allocation(raw, "template_raw", Allocation::Array);
                    let raw_field = self.graph.initial_data(strings, &"raw".into());
                    self.graph.edge(
                        raw,
                        raw_field,
                        Some(field_step(StepName::FieldStore, raw_key(), place(template))),
                    );
                    let cooked = self.graph.elements(strings);
                    let raws = self.graph.elements(raw);
                    for piece in parts.pieces {
                        // A no-substitution template's slot is the array, so
                        // its one piece is a node of its own at the same span.
                        let origin = if piece == template {
                            self.graph
                                .node(site("computed", None, None, loc(piece)), Report::Origin)
                        } else {
                            let slot = value!(piece).ok_or_else(|| {
                                super::super::internal("template piece has no runtime slot")
                            })?;
                            self.origin(slot, "computed");
                            slot
                        };
                        self.graph.edge(
                            origin,
                            raws,
                            Some(step(StepName::ElementsStore, place(piece))),
                        );
                        let cooked_valid = syntax::template_cooked(ast, piece)
                            .ok_or_else(|| super::super::internal("template piece has no flags"))?;
                        // Row 38 (P38): a piece used as a key has its exact
                        // cooked and raw values. A value with no exact
                        // spelling keeps the any-string class.
                        let exact = |field: &str| match ast.node(piece).field(field) {
                            Some(crate::Value::Text(text)) => Some(Key::Text(text.to_string())),
                            Some(crate::Value::Utf16(units)) => {
                                String::from_utf16(units).ok().map(Key::Text)
                            }
                            _ => None,
                        };
                        let mut keys = Vec::new();
                        let mut exact_all = true;
                        for (field, present) in [("text", cooked_valid), ("rawText", true)] {
                            if !present {
                                continue;
                            }
                            match exact(field) {
                                Some(key) => keys.push(key),
                                None if field == "rawText" && cooked_valid => {}
                                None => exact_all = false,
                            }
                        }
                        if exact_all && !keys.is_empty() {
                            self.graph.exact_keys.insert(origin, keys);
                        }
                        if cooked_valid {
                            self.graph.edge(
                                origin,
                                cooked,
                                Some(step(StepName::ElementsStore, place(piece))),
                            );
                        }
                    }
                    let mut arguments = vec![Argument {
                        value: strings,
                        spread: false,
                    }];
                    for substitution in parts.substitutions {
                        let slot = value!(substitution).ok_or_else(|| {
                            super::super::internal("template substitution has no runtime slot")
                        })?;
                        arguments.push(Argument {
                            value: slot,
                            spread: false,
                        });
                    }
                    let invoked = self
                        .graph
                        .node(site("invoked", None, None, loc(id)), Report::Destination);
                    // A tag the emit qualifies (`N.t\`\``) passes its object.
                    let receiver = match receiver!(id)? {
                        Some(receiver) => Some(receiver),
                        None => match syntax::id(node, "tag")
                            .map(|tag| syntax::skip_outer_expressions(ast, tag))
                            .filter(|&tag| ast.node(tag).syntax_kind == K::Identifier)
                        {
                            Some(tag) => self.qualified_receiver(
                                project,
                                file,
                                ast.token_span(tag).start,
                                &loc(id),
                            )?,
                            None => None,
                        },
                    };
                    let emitted = Call {
                        callee,
                        instance: None,
                        receiver,
                        arguments,
                        value: current,
                        invoked,
                        location: loc(id),
                    };
                    self.graph.calls.push(emitted);
                }
                K::TemplateExpression
                | K::TemplateSpan
                | K::TemplateHead
                | K::TemplateMiddle
                | K::TemplateTail
                | K::NoSubstitutionTemplateLiteral
                    if tagged(id) => {}
                K::TemplateExpression => {
                    let current = slot!(id);
                    self.origin(current, "computed");
                    let parts = syntax::template_parts(ast, id).map_err(super::super::internal)?;
                    for substitution in parts.substitutions {
                        if let Some(operand) = value!(substitution) {
                            self.graph.convert(operand, None, loc(id), Some(current));
                        }
                    }
                }
                K::TemplateSpan | K::TemplateHead | K::TemplateMiddle | K::TemplateTail => {}
                // A props object's flattened spread allocates nothing: its
                // properties are the props object's (`jsx::Part::Flattened`).
                K::ObjectLiteralExpression if flattened.contains(&id) => {}
                K::ObjectLiteralExpression => {
                    let current = slot!(id);
                    // Each evaluation allocates an ordinary object whose lookup
                    // is its own properties, then Object.prototype.
                    self.allocation(current, "object_literal", Allocation::Object);
                }
                // ArrayAccumulation: each evaluation allocates an array, and
                // each element initializes its one elements slot; an elision
                // defines nothing, and a spread adds what iterating its
                // operand yields (rows 6 and 8, V4e-2: `Solver::iterate`). A
                // destructuring target (TypeScript IsAssignmentTarget)
                // allocates nothing: its pattern's row iterates the matched
                // value. The leading ordinary elements are the positions the
                // literal always defines (`Graph::defines_index`).
                K::ArrayLiteralExpression if allocates(id) => {
                    let current = slot!(id);
                    self.allocation(current, "array_literal", Allocation::Array);
                    // The leading ordinary elements (before the first hole or
                    // spread) and every value the literal writes into its
                    // elements, in order (`Graph::array_literals`).
                    let (mut prefix, mut open, mut sources) = (0, true, Vec::new());
                    for &element in syntax::ids(node, "elements") {
                        match ast.node(element).syntax_kind {
                            K::OmittedExpression => open = false,
                            K::SpreadElement => {
                                open = false;
                                let operand = syntax::id(ast.node(element), "expression")
                                    .and_then(|operand| value!(operand))
                                    .ok_or_else(|| {
                                        super::super::internal("spread has no runtime operand")
                                    })?;
                                let yielded = slot!(element);
                                self.graph.iterations.push(Iteration {
                                    operand,
                                    yielded,
                                    location: loc(element),
                                    defaulted: false,
                                    optional_iterable: false,
                                });
                                let elements = self.graph.elements(current);
                                self.graph.edge(
                                    yielded,
                                    elements,
                                    Some(step(StepName::ElementsStore, place(element))),
                                );
                                sources.push(yielded);
                            }
                            _ => {
                                if open {
                                    prefix += 1;
                                }
                                let from = value!(element).ok_or_else(|| {
                                    super::super::internal("array element has no runtime slot")
                                })?;
                                let elements = self.graph.elements(current);
                                self.graph.edge(
                                    from,
                                    elements,
                                    Some(step(StepName::ElementsStore, place(element))),
                                );
                                sources.push(from);
                            }
                        }
                    }
                    if prefix > 0 {
                        self.graph.array_literals.insert(
                            current,
                            super::graph::ArrayLiteral {
                                prefix,
                                sources: sources.into_boxed_slice(),
                            },
                        );
                    }
                }
                // ArgumentListEvaluation: an ordinary call's spread iterates
                // its operand into its own slot, which the call row passes.
                // A dynamic import's spread stays deferred with it.
                K::SpreadElement
                    if parents[id.index()].is_some_and(|call| {
                        matches!(
                            ast.node(call).syntax_kind,
                            K::CallExpression | K::NewExpression
                        ) && !syntax::is_import_call(ast, call)
                    }) =>
                {
                    let current = slot!(id);
                    let operand = field!("expression")
                        .ok_or_else(|| super::super::internal("spread has no runtime operand"))?;
                    self.graph.iterations.push(Iteration {
                        operand,
                        yielded: current,
                        location: loc(id),
                        defaulted: false,
                        optional_iterable: false,
                    });
                }
                // An allocating array literal's elision or spread: its row
                // classifies the element.
                K::OmittedExpression | K::SpreadElement
                    if parents[id.index()].is_some_and(|literal| {
                        ast.node(literal).syntax_kind == K::ArrayLiteralExpression
                            && allocates(literal)
                    }) => {}
                K::PropertyAccessExpression | K::ElementAccessExpression => {
                    let current = slot!(id);
                    match property!(id)? {
                        None => {
                            // Row 31: an invalid form, a deferral whose
                            // value is its unknown.
                            let unknown = invalid_private_access!(id);
                            self.graph.edge(unknown, current, None);
                        }
                        // `=` targets are written by the assignment row, and
                        // destructuring targets are deferred with their pattern;
                        // every other access reads ([[Get]]).
                        Some((receiver, name, spelling)) => {
                            if !write_only.contains(&id)
                                && syntax::access_kind(ast, |n| parents[n.index()], id)
                                    != syntax::AccessKind::Write
                            {
                                let emitted = super::graph::ReferenceEvaluation {
                                    entry: runtime_entry(
                                        ast,
                                        parents,
                                        &functions,
                                        &slots,
                                        &self.graph,
                                        id,
                                    ),
                                    guards: syntax::optional_chain_guards(ast, id)
                                        .iter()
                                        .map(|&guard| slot!(guard))
                                        .collect(),
                                    optional: syntax::is_optional_chain_root(ast, id),
                                };
                                self.graph.references.insert(current, emitted);
                                pending! { name: name,
                                    spelling,
                                    receiver,
                                    value: current,
                                    operation: Operation::Access(Access::Load),
                                    location: loc(id),
                                    name_location: loc(name),
                                };
                            }
                        }
                    }
                }
                K::StringLiteral
                | K::NumericLiteral
                | K::BigIntLiteral
                | K::TrueKeyword
                | K::FalseKeyword
                | K::NullKeyword
                | K::NoSubstitutionTemplateLiteral
                | K::RegularExpressionLiteral => {
                    if syntax::is_expression_node(ast, parents, id) {
                        let current = slot!(id);
                        self.origin(current, "literal");
                        if matches!(
                            node.syntax_kind,
                            K::StringLiteral | K::NumericLiteral | K::NoSubstitutionTemplateLiteral
                        ) {
                            self.literal_keys.push((current, root(id)));
                        }
                        let primitive = match node.syntax_kind {
                            K::StringLiteral | K::NoSubstitutionTemplateLiteral => {
                                // The scanner already decoded escapes. Only count its exact
                                // UTF-16 projection; never turn these units into identity text.
                                let length = match node.field("text") {
                                    Some(crate::Value::Text(text)) => text.encode_utf16().count(),
                                    Some(crate::Value::Utf16(units)) => units.len(),
                                    _ => {
                                        return Err(super::super::internal(
                                            "string literal lacks decoded text",
                                        ));
                                    }
                                };
                                Some(Primitive::String(length))
                            }
                            K::NumericLiteral => Some(Primitive::Number),
                            K::BigIntLiteral => Some(Primitive::BigInt),
                            K::TrueKeyword | K::FalseKeyword => Some(Primitive::Boolean),
                            _ => None,
                        };
                        if let Some(primitive) = primitive {
                            self.graph.primitive_kinds.insert(current, primitive);
                        }
                        if node.syntax_kind == K::NullKeyword {
                            self.graph.nullish_origins.insert(current);
                        }
                        if node.syntax_kind == K::RegularExpressionLiteral {
                            self.graph.allocations.insert(current, Allocation::RegExp);
                            // RegExpAlloc defines writable, non-enumerable,
                            // non-configurable lastIndex = +0. Its initial value
                            // is computed at allocation, not the object identity
                            // and not a fresh value at each read.
                            let initial = self.graph.node(
                                site(
                                    "computed",
                                    Some("initial_value"),
                                    Some(REGEXP_LAST_INDEX.into()),
                                    loc(id),
                                ),
                                Report::Origin,
                            );
                            let field = self
                                .graph
                                .initial_data(current, &Key::from(REGEXP_LAST_INDEX));
                            self.graph.edge(initial, field, None);
                        }
                    }
                }
                K::PropertyAssignment | K::ShorthandPropertyAssignment => {
                    // PropertyDefinitionEvaluation defines an own data
                    // property of the literal's object. In a destructuring
                    // pattern (TypeScript IsAssignmentTarget) the literal
                    // allocates nothing: its assignment is deferred whole.
                    let literal = parents[id.index()]
                        .ok_or_else(|| super::super::internal("property has no object literal"))?;
                    let name = syntax::id(node, "name")
                        .ok_or_else(|| super::super::internal("property has no name"))?;
                    if syntax::assignment_target(ast, |n| parents[n.index()], literal).is_some() {
                        continue;
                    }
                    // A private name's row defers the member.
                    if ast.node(name).syntax_kind == K::PrivateIdentifier {
                        continue;
                    }
                    let stored = if node.syntax_kind == K::PropertyAssignment {
                        field!("initializer")
                    } else if syntax::id(node, "objectAssignmentInitializer").is_some() {
                        // `{a = 1}` outside a pattern: a grammar error, a
                        // deferral into which the initializer escapes (row 31).
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "a shorthand initializer outside destructuring is invalid; it is a deferral here"
                        );
                        escape!(
                            syntax::id(node, "objectAssignmentInitializer")
                                .and_then(|initializer| value!(initializer)),
                            unknown,
                            id
                        );
                        None
                    } else {
                        let current = slot!(id);
                        // `{x}`: the IdentifierReference x's value, under "x".
                        name_value!(name, current);
                        Some(current)
                    };
                    if let (Some(receiver), Some(stored)) = (value!(literal), stored) {
                        pending! { name: name,
                            spelling: if syntax::is_proto_setter(ast, node) {
                                Name::PrototypeInitializer
                            } else {
                                Name::Member
                            },
                            receiver,
                            value: stored,
                            operation: Operation::Define(Definition::Data),
                            location: loc(id),
                            name_location: loc(name),
                        };
                    }
                }
                K::PrivateIdentifier
                    if match syntax::private_placement(ast, parents, id) {
                        PrivatePlacement::Access | PrivatePlacement::InLeft => true,
                        PrivatePlacement::ClassMember => {
                            parents[id.index()].is_some_and(|member| {
                                functions.contains_key(&member) || field_shape(ast, member)
                            })
                        }
                        _ => false,
                    } =>
                {
                    let test = parents[id.index()].filter(|&parent| {
                        ast.node(parent).syntax_kind == K::BinaryExpression
                            && syntax::id(ast.node(parent), "left") == Some(id)
                    });
                    let value = test.map(|test| slot!(test));
                    let operand = test
                        .and_then(|test| syntax::id(ast.node(test), "right"))
                        .and_then(|right| value!(right));
                    self.private_checks.push((root(id), value, operand));
                    if let Some(entry) =
                        runtime_entry(ast, parents, &functions, &slots, &self.graph, id)
                    {
                        self.private_entries
                            .insert((file, root(id).site.span), entry);
                    }
                }
                // Row 31: a private identifier where TypeScript rejects it
                // (`syntax::private_placement`).
                K::PrivateIdentifier => match syntax::private_placement(ast, parents, id) {
                    // The member is deferred at its name: its value escapes,
                    // and the object's arbitrary-key storage holds the
                    // unknown. No field is keyed by the name's text.
                    PrivatePlacement::ObjectLiteralMember(member) => {
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "a private name cannot name an object-literal member; the member is a deferral here: its value escapes, and the object may hold this unknown under any key"
                        );
                        let value = if ast.node(member).syntax_kind == K::PropertyAssignment {
                            syntax::id(ast.node(member), "initializer")
                                .and_then(|value| value!(value))
                        } else {
                            value!(member)
                        };
                        escape!(value, unknown, id);
                        if let Some(literal) = parents[member.index()] {
                            let literal = slot!(literal);
                            let unknown_key = self.graph.unknown_key(literal);
                            self.graph.edge(unknown, unknown_key, None);
                            // As for a spread copy, the resolution lookups
                            // count it (V4c).
                            self.graph.any_key_literals.insert(literal);
                        }
                    }
                    // The pattern's row covers the name (row 4's interim
                    // deferral, or `destructure`'s deferral at the name),
                    // and the enum's row makes one at an enum member's name.
                    PrivatePlacement::Pattern | PrivatePlacement::EnumMember => {}
                    // Unreached: a class field always passes `field_shape`,
                    // and a class method or accessor that reaches the walker
                    // has a body (`erasure` removes bodiless ones), so it is
                    // in `functions` and takes the row above.
                    PrivatePlacement::ClassMember => no_row!(id),
                    // An expression: its value is the unknown.
                    PrivatePlacement::Expression
                    | PrivatePlacement::Access
                    | PrivatePlacement::InLeft => {
                        let unknown = deferral!(id, "unsupported_semantic_form", MISPLACED_PRIVATE);
                        let current = slot!(id);
                        self.graph.edge(unknown, current, None);
                    }
                },
                // A literal member's name: its row classifies the key.
                K::ComputedPropertyName
                    if parents[id.index()].is_some_and(|member| {
                        // A binding element's key is its pattern's operand
                        // (row 4, the `BindingElement` row).
                        // An enum member's name belongs to its enum's row.
                        matches!(
                            ast.node(member).syntax_kind,
                            K::PropertyAssignment
                                | K::ShorthandPropertyAssignment
                                | K::BindingElement
                                | K::EnumMember
                        ) || functions.contains_key(&member)
                            || field_shape(ast, member)
                                && parents[member.index()]
                                    .is_some_and(|class| classes.contains_key(&class))
                    }) => {}
                K::SourceFile
                | K::Block
                | K::ExpressionStatement
                | K::VariableStatement
                | K::VariableDeclarationList
                | K::IfStatement
                | K::WhileStatement
                | K::DoStatement
                | K::ForStatement
                | K::SwitchStatement
                | K::CaseBlock
                | K::CaseClause
                | K::DefaultClause
                | K::BreakStatement
                | K::ContinueStatement
                | K::ReturnStatement
                | K::LabeledStatement
                | K::EmptyStatement
                | K::DebuggerStatement
                | K::EndOfFileToken => {}
                K::ImportDeclaration
                | K::ImportClause
                | K::NamedImports
                | K::ImportSpecifier
                | K::NamespaceImport
                | K::ExportDeclaration
                | K::NamedExports
                | K::NamespaceExport
                | K::ExportSpecifier
                | K::ImportEqualsDeclaration
                | K::ExternalModuleReference
                    if node.syntax_kind != K::ImportEqualsDeclaration
                        || syntax::flag(node, "isTypeOnly")
                        || !syntax::id(node, "moduleReference").is_some_and(|reference| {
                            matches!(
                                ast.node(reference).syntax_kind,
                                K::QualifiedName | K::Identifier
                            )
                        }) =>
                {
                    // Live alias identity is already resolved by the lexical
                    // index, never duplicated here: an alias to a module
                    // object (`import * as`, `export * as`, `import =
                    // require`) reads the module's namespace object
                    // (`finish_namespaces`). A side-effect-only import adds
                    // nothing (row 26): an in-universe module's top level is
                    // examined, and an external module's code is covered by
                    // the lemma.
                }
                // `import x = A.b` (`runtimesyntax.go`): the emit's
                // `var x = A.b`, or `N.x = A.b` where namespace `N` exports
                // it. The alias's variable holds that read's value
                // (`alias_slot`), which every read through the alias reads
                // (`ValueDenotation::Alias`) and an exported one's field
                // stores.
                K::ImportEqualsDeclaration => {
                    if let Some(name) = syntax::id(node, "name")
                        && let Some(reference) = syntax::id(node, "moduleReference")
                    {
                        let value = entity_value!(reference);
                        let text = ast.identifier_name(name).unwrap_or("");
                        let slot = self.alias_slot(project, file, ast.token_span(name), text);
                        self.graph
                            .edge(value, slot, Some(step(StepName::Initialize, place(name))));
                        self.defined.insert(slot);
                    }
                }
                // `import x = N.y`: the entity name is not an expression;
                // its declaration reads it (above).
                K::QualifiedName
                    if {
                        let mut owner = parents[id.index()];
                        while let Some(parent) =
                            owner.filter(|&p| ast.node(p).syntax_kind == K::QualifiedName)
                        {
                            owner = parents[parent.index()];
                        }
                        owner.is_some_and(|owner| {
                            ast.node(owner).syntax_kind == K::ImportEqualsDeclaration
                        })
                    } => {}
                // `export default e` and `export = e`. An identifier is an
                // alias, which importers resolve to its binding. Another
                // expression is the anonymous export the binder anchors at
                // its keyword: importers' bindings receive its value
                // (`default_exports`). A qualified name whose receiver is no
                // namespace resolves no further for importers, so its value
                // escapes at the export.
                K::ExportAssignment => {
                    if let Some(expression) = syntax::id(node, "expression") {
                        if !crate::project::binding::is_entity(ast, expression) {
                            if let Some(origin) = value!(expression) {
                                self.defaults.push(DefaultExport {
                                    file,
                                    anchor: crate::project::binding::default_keyword(ast, node),
                                    location: loc(id),
                                    origin,
                                });
                            }
                        } else if ast.node(expression).syntax_kind != K::Identifier {
                            // `export default A.b` and `export = A.b`: the
                            // emit's `exports.default = A.b` snapshots the
                            // read, which importers read through the alias's
                            // variable (`ValueDenotation::Alias`), as an
                            // `import x = A.b` alias's.
                            if let Some(value) = value!(expression) {
                                let anchor = crate::project::binding::default_keyword(ast, node);
                                let name = if syntax::flag(node, "isExportEquals") {
                                    "export="
                                } else {
                                    "default"
                                };
                                let slot = self.alias_slot(project, file, anchor, name);
                                self.graph.edge(
                                    value,
                                    slot,
                                    Some(step(StepName::Initialize, place(id))),
                                );
                                self.defined.insert(slot);
                            }
                        }
                    }
                }
                // Enums and instantiated or const-enum-only namespaces
                // (`runtimesyntax.go` `visitEnumDeclaration`,
                // `visitModuleDeclaration`; Part V namespace and enum row).
                // The emit runs the body on `N || (N = {})`, this
                // declaration's container (`finish_declarations`), and makes
                // each export a field of it: `N.f = f` for a function,
                // class, enum, namespace or `import =` alias, whose own
                // binding the body reads, and for an exported variable the
                // field itself, as the emit rewrites its references to
                // `N.x` (a field store and load of the binding). A nested
                // exported namespace or enum also reads its field, which a
                // merged declaration fills. An enum member stores its value
                // (`E["A"] = value`, a `computed` auto value without an
                // initializer), which references to it read (`unresolved!`),
                // and its reverse mapping (`reverse_mapping`). A `const`
                // enum is modeled as its object, whose reads give the values
                // inlining would. Ambient declarations and non-instantiated
                // namespaces are erased (`erasure`, `module_instance_state`).
                K::EnumDeclaration | K::ModuleDeclaration => {
                    let container = self
                        .graph
                        .node(site("expression", None, None, loc(id)), Report::Internal);
                    if let Some(name) = syntax::id(node, "name")
                        .filter(|&name| ast.node(name).syntax_kind == K::Identifier)
                    {
                        for binding in self.identifier(project, file, ast.token_span(name))? {
                            self.declared_objects.push(DeclaredObject {
                                binding,
                                container,
                                location: loc(id),
                                enumeration: node.syntax_kind == K::EnumDeclaration,
                            });
                        }
                    }
                    if node.syntax_kind == K::EnumDeclaration {
                        let mut first = true;
                        for &member in syntax::ids(node, "members") {
                            let member_node = ast.node(member);
                            let Some(name) = syntax::id(member_node, "name") else {
                                continue;
                            };
                            let initializer = syntax::id(member_node, "initializer");
                            let value = match initializer.and_then(|i| value!(i)) {
                                Some(value) => value,
                                None => {
                                    let auto = self.graph.node(
                                        site("expression", None, None, loc(name)),
                                        Report::Internal,
                                    );
                                    self.computed(auto, super::graph::KeyClass::AnyString);
                                    auto
                                }
                            };
                            let private = ast.node(name).syntax_kind == K::PrivateIdentifier;
                            self.enum_members.push(EnumMember {
                                container,
                                initializer: initializer.map(root),
                                value,
                                stored: !private,
                                location: loc(member),
                                name_location: loc(name),
                                first,
                            });
                            first = false;
                            // Row 31: a private name is no enum member name
                            // (`checkEnumMember`): a deferral at the name,
                            // into which the value and the enum object, the
                            // emit's store target, escape.
                            if private {
                                let unknown =
                                    deferral!(name, "unsupported_semantic_form", MISPLACED_PRIVATE);
                                escape!(Some(value), unknown, name);
                                escape!(Some(container), unknown, name);
                                continue;
                            }
                            pending! { name: name,
                                spelling: Name::Member,
                                receiver: container,
                                value,
                                operation: Operation::Access(Access::Store),
                                location: loc(member),
                                name_location: loc(name),
                            };
                            // References to the member are no binding's
                            // (`ENUM_MEMBER`): `unresolved!` reads its field.
                            // Its reverse mapping waits for `reverse_mappings`.
                        }
                    } else if let Some(body) = syntax::id(node, "body") {
                        // The exported names of the body; a dotted
                        // `namespace A.B` exports its inner namespace. Each
                        // export's binding is stored into its field and
                        // loaded back from it. The emit rewrites references
                        // to an exported variable, a nested namespace or enum
                        // and an exported `import =` alias to the field
                        // (`N.x`). A function's or class's own references
                        // stay its local binding, but an alias of it
                        // (`import a = N.f`, read as `N.f`) and a binding
                        // reached through another alias are the field too,
                        // so the field is the binding (a sound superset for
                        // the local references).
                        let mut names: Vec<NodeId> = Vec::new();
                        // Exported `import a = X.y` aliases: their field holds
                        // the entity's value (`N.a = X.y`), whatever the
                        // binder resolves `X.y` to (an enum member, a JSON
                        // value or an unexamined target included).
                        let mut entities: Vec<(NodeId, NodeId)> = Vec::new();
                        if ast.node(body).syntax_kind == K::ModuleDeclaration
                            && let Some(name) = syntax::id(ast.node(body), "name")
                        {
                            names.push(name);
                        }
                        let statements = if ast.node(body).syntax_kind == K::ModuleBlock {
                            syntax::ids(ast.node(body), "statements")
                        } else {
                            &[]
                        };
                        for &statement in statements {
                            let statement_node = ast.node(statement);
                            if erased.contains_key(&statement)
                                || !syntax::has_modifier(ast, statement_node, K::ExportKeyword)
                            {
                                continue;
                            }
                            match statement_node.syntax_kind {
                                K::VariableStatement => {
                                    let list = syntax::id(statement_node, "declarationList");
                                    let mut stack: Vec<NodeId> = Vec::new();
                                    for &declaration in list
                                        .map(|list| syntax::ids(ast.node(list), "declarations"))
                                        .unwrap_or_default()
                                    {
                                        if let Some(name) =
                                            syntax::id(ast.node(declaration), "name")
                                        {
                                            stack.push(name);
                                        }
                                    }
                                    while let Some(target) = stack.pop() {
                                        let target_node = ast.node(target);
                                        if target_node.syntax_kind == K::Identifier {
                                            names.push(target);
                                        } else {
                                            for &element in syntax::ids(target_node, "elements") {
                                                if let Some(name) =
                                                    syntax::id(ast.node(element), "name")
                                                {
                                                    stack.push(name);
                                                }
                                            }
                                        }
                                    }
                                }
                                K::ImportEqualsDeclaration
                                    if syntax::id(statement_node, "moduleReference")
                                        .is_some_and(|reference| {
                                            matches!(
                                                ast.node(reference).syntax_kind,
                                                K::QualifiedName | K::Identifier
                                            )
                                        }) =>
                                {
                                    if let Some(name) = syntax::id(statement_node, "name")
                                        && let Some(reference) =
                                            syntax::id(statement_node, "moduleReference")
                                    {
                                        entities.push((name, reference));
                                    }
                                }
                                _ => {
                                    if let Some(name) = syntax::id(statement_node, "name") {
                                        names.push(name);
                                    }
                                }
                            }
                        }
                        for (name, _) in entities {
                            let text = ast.identifier_name(name).unwrap_or("");
                            let value = self.alias_slot(project, file, ast.token_span(name), text);
                            pending! { name: name,
                                spelling: Name::Member,
                                receiver: container,
                                value,
                                operation: Operation::Access(Access::Store),
                                location: loc(name),
                                name_location: loc(name),
                            };
                            // An in-project target's binding, which the body's
                            // references resolve to, reads the field back.
                            for binding in self.identifier(project, file, ast.token_span(name))? {
                                pending! { name: name,
                                    spelling: Name::Member,
                                    receiver: container,
                                    value: binding,
                                    operation: Operation::Access(Access::Load),
                                    location: loc(name),
                                    name_location: loc(name),
                                };
                            }
                        }
                        for name in names {
                            if ast.node(name).syntax_kind != K::Identifier {
                                continue;
                            }
                            for binding in self.identifier(project, file, ast.token_span(name))? {
                                pending! { name: name,
                                    spelling: Name::Member,
                                    receiver: container,
                                    value: binding,
                                    operation: Operation::Access(Access::Store),
                                    location: loc(name),
                                    name_location: loc(name),
                                };
                                pending! { name: name,
                                    spelling: Name::Member,
                                    receiver: container,
                                    value: binding,
                                    operation: Operation::Access(Access::Load),
                                    location: loc(name),
                                    name_location: loc(name),
                                };
                            }
                        }
                    }
                }
                // The enum declaration's row escapes each member's value; a
                // namespace's statements keep their own rows.
                K::EnumMember | K::ModuleBlock => {}
                // Import attributes (`with { type: "json" }`) of a static
                // import or re-export, which the host reads: the deferral rule
                // at the clause (owner ruling 283b7741), into which each
                // attribute's value, a string literal, escapes. It binds
                // nothing.
                K::ImportAttributes => {
                    let unknown = deferral!(
                        id,
                        "unsupported_semantic_form",
                        "import attributes are read by the host; their values escape here"
                    );
                    for &attribute in syntax::ids(node, "elements") {
                        escape!(
                            syntax::id(ast.node(attribute), "value").and_then(|v| value!(v)),
                            unknown,
                            attribute
                        );
                    }
                }
                K::ImportAttribute => {}
                // Row 17: a decorator's value escapes into its class's
                // domain.
                K::Decorator => {
                    if let Some(&unknown) = decorator_domains.get(&id) {
                        escape!(field!("expression"), unknown, id);
                    }
                }
                K::ThrowStatement => {
                    if let Some(target) = self.graph.handlers.at(&loc(id))?
                        && let Some(from) = field!("expression")
                    {
                        self.graph
                            .edge(from, target, Some(step(StepName::Throw, place(id))));
                    }
                }
                K::TryStatement => {}
                K::CatchClause => {
                    if let Some(&caught) = header_values.get(&id)
                        && let Some(declaration) = syntax::id(node, "variableDeclaration")
                        && let Some(name) = syntax::id(ast.node(declaration), "name")
                        && ast.node(name).syntax_kind != K::Identifier
                    {
                        // A pattern binds from the caught value.
                        let pattern = pattern!(declaration);
                        self.graph.edge(caught, pattern, None);
                    }
                }
                // Row 8 (V4e-2): `ForIn/OfBodyEvaluation` of a `for … of`
                // iterates its operand through the iteration rule
                // (`Solver::iterate`), and each yield is its head's value: a
                // declaration binds or destructures it, an expression head is
                // assigned or destructured. A `for await` stays a deferral at
                // the statement (interim): its operand escapes and its head
                // receives the unknown. A `for … in` key is `computed`.
                K::ForOfStatement | K::ForInStatement => {
                    let modeled = modeled_for_of(ast, id);
                    let value = if modeled {
                        let operand = field!("expression").ok_or_else(|| {
                            super::super::internal("for…of has no runtime operand")
                        })?;
                        let yielded = self
                            .graph
                            .node(site("expression", None, None, loc(id)), Report::Internal);
                        self.graph.iterations.push(Iteration {
                            operand,
                            yielded,
                            location: loc(id),
                            defaulted: false,
                            optional_iterable: false,
                        });
                        yielded
                    } else if node.syntax_kind == K::ForOfStatement {
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "for…of iteration is deferred: its iterator may run code, so the iterated value escapes here and the values it yields are unknown"
                        );
                        escape!(field!("expression"), unknown, id);
                        unknown
                    } else {
                        let key = self
                            .graph
                            .node(site("computed", None, None, loc(id)), Report::Origin);
                        self.graph
                            .key_classes
                            .insert(key, super::graph::KeyClass::AnyString);
                        self.graph.include(key, key);
                        key
                    };
                    header_values.insert(id, value);
                    if let Some(initializer) = syntax::id(node, "initializer")
                        .filter(|&init| ast.node(init).syntax_kind != K::VariableDeclarationList)
                    {
                        let head = syntax::skip_outer_expressions_ex(ast, initializer, false);
                        if modeled {
                            destructure!(initializer, value, true, id, false);
                        } else if matches!(
                            ast.node(head).syntax_kind,
                            K::ObjectLiteralExpression | K::ArrayLiteralExpression
                        ) {
                            // Row 4: a destructuring head is a pattern whose
                            // deferral its targets receive; the head's value
                            // escapes into it.
                            let unknown = deferral!(
                                head,
                                "unsupported_semantic_form",
                                "destructuring is deferred: its initializer escapes here and the names it binds receive this unknown"
                            );
                            escape!(Some(value), unknown, head);
                            assign_targets!(head, unknown, id);
                        } else {
                            assign_targets!(initializer, value, id);
                        }
                    }
                }
                // Row 2 (V4c): `await e` is PromiseResolve of the operand's
                // values into the `await`'s value (`Solver::resolve`).
                K::AwaitExpression => {
                    let current = slot!(id);
                    // Row 18: `await import(spec)` of a non-literal specifier
                    // awaits the fresh promise the host creates, which no
                    // code sees, so PromiseResolve gives its resolution
                    // (unmodified built-ins): the summary namespace and the
                    // call's own unknown. A literal `import()` is an
                    // `async_result` (row 11), which `await` resolves as any.
                    let call = syntax::id(node, "expression")
                        .map(|operand| syntax::skip_outer_expressions(ast, operand))
                        .filter(|&call| syntax::is_import_call(ast, call));
                    match call.map(|call| (call, import_target(call))) {
                        Some((call, None)) => {
                            let summary = self.summary(loc(call));
                            let unknown = self.graph.boundary(loc(call), NON_LITERAL_IMPORT);
                            self.graph.edge(
                                summary,
                                current,
                                Some(step(StepName::Import, place(call))),
                            );
                            self.graph.edge(
                                unknown,
                                current,
                                Some(step(StepName::Escape, place(call))),
                            );
                            awaited.insert(call);
                        }
                        _ => {
                            if let Some(operand) = field!("expression") {
                                self.graph.resolutions.push(Resolution {
                                    operand,
                                    value: current,
                                    resolve: Resolve::Await,
                                    location: loc(id),
                                });
                            }
                        }
                    }
                }
                // Row 16: a `yield` operand escapes at the `yield`, whose
                // value is its own unknown.
                K::YieldExpression => {
                    let current = slot!(id);
                    let unknown = deferral!(
                        id,
                        "unsupported_semantic_form",
                        "a generator's yield is deferred: its operand escapes here and its value is unknown"
                    );
                    escape!(field!("expression"), unknown, id);
                    self.graph.edge(unknown, current, None);
                }
                K::MetaProperty => {
                    let current = slot!(id);
                    if syntax::is_import_meta_property(node) {
                        import_meta_value!(id, current);
                    } else {
                        new_target_value!(id, current);
                    }
                }
                // Row 6 (V4e): an object spread copies its operand's own
                // properties into the literal.
                K::SpreadAssignment
                    if parents[id.index()].is_some_and(|literal| {
                        ast.node(literal).syntax_kind == K::ObjectLiteralExpression
                            && syntax::assignment_target(ast, |n| parents[n.index()], literal)
                                .is_none()
                    }) =>
                {
                    let literal = slot!(parents[id.index()].expect("spread literal"));
                    object_spread!(literal, field!("expression"), id);
                }
                // Row 1: an element or fragment is the call TypeScript's JSX
                // transform emits for its file (`jsx::element_call`), its
                // factory an ordinary callee; without the transform it is an
                // external construct.
                K::JsxElement | K::JsxSelfClosingElement | K::JsxFragment => {
                    let current = slot!(id);
                    let file_jsx = project.bindings.jsx_file(file);
                    let Some(call) = jsx::element_call(ast, id, &file_jsx.transform) else {
                        // `GetJSXTransformEnabled` is false: a later
                        // toolchain runs the element. Its operands escape at
                        // it, and its value is its unknown.
                        let unknown = self.graph.boundary(
                            loc(id),
                            "JSX without the transform (jsx unset, preserve or react-native) runs in a later toolchain",
                        );
                        for operand in jsx::operands(ast, id) {
                            escape!(value!(operand), unknown, id);
                        }
                        self.graph
                            .edge(unknown, current, Some(step(StepName::Escape, place(id))));
                        continue;
                    };
                    // The opening element or fragment: the factory's
                    // lookup site, and the props object's site without
                    // attributes.
                    let opening = match node.syntax_kind {
                        K::JsxElement => syntax::id(node, "openingElement"),
                        K::JsxFragment => syntax::id(node, "openingFragment"),
                        _ => Some(id),
                    }
                    .ok_or_else(|| super::super::internal("JSX element has no opening"))?;
                    // GetValue of a name the emit reads at the element.
                    macro_rules! jsx_read {
                        ($target:expr, $into:expr) => {{
                            let into: Id = $into;
                            match $target {
                                // Declared in examined files: a read of
                                // each binding, as of an identifier.
                                Some(crate::project::binding::jsx_names::JsxTarget::Symbols(
                                    symbols,
                                )) if symbols
                                    .iter()
                                    .all(|&symbol| !project.bindings.index.sites(symbol).is_empty()) =>
                                {
                                    for symbol in symbols.to_vec() {
                                        let binding = self.binding(project, symbol)?;
                                        self.read(binding, into, loc(id));
                                    }
                                }
                                // The enclosing function's `arguments`.
                                Some(crate::project::binding::jsx_names::JsxTarget::Arguments)
                                    if arguments_value!(id, into) => {}
                                // Declared only outside the examined files
                                // (a runtime package's declarations), or
                                // nowhere, or `arguments` outside a function:
                                // an external read.
                                Some(
                                    crate::project::binding::jsx_names::JsxTarget::Symbols(_)
                                    | crate::project::binding::jsx_names::JsxTarget::Arguments
                                    | crate::project::binding::jsx_names::JsxTarget::External,
                                ) => {
                                    let unknown = self.graph.boundary(
                                        loc(id),
                                        "the JSX factory or runtime the element calls has no examined value; the call runs external code",
                                    );
                                    self.graph
                                        .edge(unknown, into, Some(step(StepName::Escape, place(id))));
                                }
                                Some(
                                    crate::project::binding::jsx_names::JsxTarget::Unsupported(
                                        message,
                                    ),
                                ) => {
                                    return Err(super::super::failure_at_location(
                                        inputs,
                                        &loc(id),
                                        crate::analysis::SemanticFailureReason::UnsupportedSemanticForm,
                                        message.clone(),
                                    ));
                                }
                                None => {
                                    return Err(super::super::internal(
                                        "a JSX name has no retained resolution",
                                    ));
                                }
                            }
                        }};
                    }
                    // Property reads `.member` of `receiver` with a key the
                    // emit writes, the last value and its receiver.
                    macro_rules! jsx_members {
                        ($receiver:expr, $members:expr) => {{
                            let mut value: Id = $receiver;
                            let mut receiver = None;
                            for member in $members {
                                let read = self.graph.node(
                                    site("expression", None, None, loc(id)),
                                    Report::Internal,
                                );
                                self.fixed_names.push(member.clone());
                                pending! { name: id,
                                    spelling: Name::Fixed(self.fixed_names.len() - 1, false),
                                    receiver: value,
                                    value: read,
                                    operation: Operation::Access(Access::Load),
                                    location: loc(id),
                                    name_location: loc(id),
                                };
                                receiver = Some(value);
                                value = read;
                            }
                            (value, receiver)
                        }};
                    }
                    // A classic factory or fragment entity, read at the
                    // element: its head, then each member.
                    // The callee slot of a `super(…)` element (`Head::SuperCall`).
                    let mut super_call: Option<Id> = None;
                    // `callee` when the entity is the call's callee. A bare
                    // `super` callee is completed after the call is
                    // collected (`super_call`).
                    macro_rules! jsx_entity {
                        ($entity:expr, $head:expr, $callee:expr) => {{
                            let entity: &jsx::Entity = $entity;
                            let head = self
                                .graph
                                .node(site("expression", None, None, loc(id)), Report::Internal);
                            let (kind, members) = entity.head_kind($callee);
                            match kind {
                                jsx::Head::Name(_) => jsx_read!($head, head),
                                jsx::Head::This => {
                                    let this = this_value!(id);
                                    self.graph.edge(this, head, None);
                                }
                                jsx::Head::Super => super_value!(id, head, None),
                                jsx::Head::SuperCall => super_call = Some(head),
                                jsx::Head::NewTarget => new_target_value!(id, head),
                                jsx::Head::ImportMeta => import_meta_value!(id, head),
                                jsx::Head::Literal(literal) => {
                                    let value = self
                                        .graph
                                        .node(site("literal", None, None, loc(id)), Report::Origin);
                                    self.origin(value, "literal");
                                    if literal == "null" {
                                        self.graph.nullish_origins.insert(value);
                                    } else {
                                        self.graph
                                            .primitive_kinds
                                            .insert(value, Primitive::Boolean);
                                    }
                                    self.graph.edge(value, head, None);
                                }
                                jsx::Head::Invalid | jsx::Head::Unmodelled(_) => {
                                    return Err(super::super::internal(
                                        "an invalid or unmodelled JSX factory head reached the call",
                                    ));
                                }
                            }
                            jsx_members!(head, members)
                        }};
                    }

                    // An automatic runtime import, read at the element.
                    macro_rules! jsx_runtime {
                        ($name:expr) => {{
                            let value = self
                                .graph
                                .node(site("expression", None, None, loc(id)), Report::Internal);
                            jsx_read!(project.bindings.jsx_runtime_name(file, $name), value);
                            value
                        }};
                    }
                    // The value an attribute, the key or a child passes.
                    macro_rules! jsx_operand {
                        ($operand:expr) => {{
                            match $operand {
                                jsx::Operand::True(at) => {
                                    let value = slot!(at);
                                    self.computed(value, super::graph::KeyClass::Boolean);
                                    value
                                }
                                jsx::Operand::Text(at) => {
                                    let value = slot!(at);
                                    self.computed(value, super::graph::KeyClass::AnyString);
                                    value
                                }
                                jsx::Operand::Expression(at) => value!(at).ok_or_else(|| {
                                    super::super::internal("JSX operand has no runtime slot")
                                })?,
                            }
                        }};
                    }
                    // A child as an argument: a spread's own slot holds what
                    // its iteration yields, as for a call's spread argument.
                    macro_rules! jsx_argument {
                        ($child:expr) => {{
                            match $child {
                                jsx::Child::Value(operand) => Argument {
                                    value: jsx_operand!(operand),
                                    spread: false,
                                },
                                jsx::Child::Spread(operand) => {
                                    let yielded = self.graph.node(
                                        site("expression", None, None, loc(operand)),
                                        Report::Internal,
                                    );
                                    let operand_value = value!(operand).ok_or_else(|| {
                                        super::super::internal(
                                            "JSX spread child has no runtime slot",
                                        )
                                    })?;
                                    self.graph.iterations.push(Iteration {
                                        operand: operand_value,
                                        yielded,
                                        location: loc(operand),
                                        defaulted: false,
                                        optional_iterable: false,
                                    });
                                    Argument {
                                        value: yielded,
                                        spread: true,
                                    }
                                }
                            }
                        }};
                    }
                    // A data property `key` of `object`, defined in order;
                    // `spelled` when `name` spells it in source.
                    macro_rules! jsx_field {
                        ($object:expr, $key:expr, $name:expr, $value:expr, $spelled:expr) => {{
                            self.fixed_names.push($key);
                            pending! { name: $name,
                                spelling: Name::Fixed(self.fixed_names.len() - 1, $spelled),
                                receiver: $object,
                                value: $value,
                                operation: Operation::Define(Definition::Data),
                                location: loc($name),
                                name_location: loc($name),
                            };
                        }};
                    }
                    let heads = match &file_jsx.transform {
                        jsx::Transform::Classic { factory, fragment } => Some((
                            factory,
                            fragment,
                            // Keyed as binding collected the site: its
                            // kind and node span.
                            project.bindings.jsx_factory_heads(
                                file,
                                ast.node(opening).syntax_kind,
                                ast.node(opening).span,
                            ),
                        )),
                        _ => None,
                    };
                    // A bare `eval`, `import` or `return` factory
                    // (`jsx::Head::Unmodelled`, owner ruling `451c350d`): the
                    // element is that construct, with the element's operands
                    // as its arguments. Its sub-expressions keep their rows.
                    if let Some((factory, _, _)) = heads
                        && let jsx::Head::Unmodelled(construct) = factory.head_kind(true).0
                    {
                        let mut operands: Vec<Id> = Vec::new();
                        for operand in jsx::operands(ast, id) {
                            if let Some(value) = value!(operand) {
                                operands.push(value);
                            }
                        }
                        match construct {
                            // Row 19, in the element's lexical environment.
                            jsx::Construct::DirectEval => {
                                let scope = project.bindings.lookup_scope(
                                    file,
                                    ast.node(opening).syntax_kind,
                                    ast.node(opening).span,
                                );
                                direct_eval!(id, scope, operands, current);
                            }
                            // Row 18: a non-literal `import()` whose promise
                            // is the element's value, so the summary escapes
                            // there; its operands are the specifier, which
                            // converts, and the options the host reads.
                            jsx::Construct::DynamicImport => {
                                let unknown = self.graph.boundary(loc(id), NON_LITERAL_IMPORT);
                                for operand in operands {
                                    self.graph.convert(operand, None, loc(id), None);
                                    escape!(Some(operand), unknown, id);
                                }
                                let summary = self.summary(loc(id));
                                escape!(Some(summary), unknown, id);
                                self.graph.edge(
                                    unknown,
                                    current,
                                    Some(step(StepName::Escape, place(id))),
                                );
                            }
                            // `return(…)`: the operands escape at the element,
                            // whose unknown its function returns.
                            jsx::Construct::Return => {
                                let unknown = deferral!(
                                    id,
                                    "unsupported_semantic_form",
                                    "a JSX element whose factory is return returns its last argument from the enclosing function; a deferral here"
                                );
                                for operand in operands {
                                    escape!(Some(operand), unknown, id);
                                }
                                self.graph.edge(unknown, current, None);
                                let mut owner = parents[id.index()];
                                while let Some(node) =
                                    owner.filter(|&node| !functions.contains_key(&node))
                                {
                                    owner = parents[node.index()];
                                }
                                if let Some(&function) =
                                    owner.and_then(|owner| functions.get(&owner))
                                {
                                    returned!(function, unknown, id, id);
                                }
                            }
                        }
                        continue;
                    }
                    // Another reserved-word factory or fragment head
                    // (`jsx::Head::Invalid`): a deferral at the element, its
                    // operands escaping there (row 31).
                    if let Some((factory, fragment, _)) = heads
                        && (matches!(factory.head_kind(true).0, jsx::Head::Invalid)
                            || matches!(call.tag, jsx::Tag::FragmentFactory)
                                && matches!(fragment.head_kind(false).0, jsx::Head::Invalid))
                    {
                        let unknown = deferral!(
                            id,
                            "unsupported_semantic_form",
                            "the JSX factory's head is a reserved word whose emitted code is invalid or bounded by its operands; a deferral here"
                        );
                        for operand in jsx::operands(ast, id) {
                            escape!(value!(operand), unknown, id);
                        }
                        self.graph.edge(unknown, current, None);
                        continue;
                    }
                    let (callee, receiver) = match call.callee {
                        jsx::Callee::Factory => {
                            let (factory, _, targets) = heads.ok_or_else(|| {
                                super::super::internal("a classic JSX call outside a classic file")
                            })?;
                            jsx_entity!(factory, targets.map(|(factory, _)| factory), true)
                        }
                        jsx::Callee::Runtime(name) => (jsx_runtime!(name), None),
                    };
                    let tag = match &call.tag {
                        jsx::Tag::Name(name, at) => {
                            // Row 38 (P38): the string has its exact value.
                            let value = slot!(*at);
                            self.computed(value, super::graph::KeyClass::AnyString);
                            self.graph
                                .exact_keys
                                .insert(value, vec![Key::Text(name.clone())]);
                            value
                        }
                        jsx::Tag::Expression(at) => value!(*at)
                            .ok_or_else(|| super::super::internal("JSX tag has no runtime slot"))?,
                        jsx::Tag::FragmentFactory => {
                            let (_, fragment, targets) = heads.ok_or_else(|| {
                                super::super::internal(
                                    "a classic JSX fragment outside a classic file",
                                )
                            })?;
                            jsx_entity!(fragment, targets.map(|(_, fragment)| fragment), false).0
                        }
                        jsx::Tag::RuntimeFragment => jsx_runtime!(jsx::RuntimeName::Fragment),
                    };
                    // One props origin per element, at its attributes, else
                    // at its opening element or fragment.
                    let attributes = (ast.node(opening).syntax_kind != K::JsxOpeningFragment)
                        .then(|| syntax::id(ast.node(opening), "attributes"))
                        .flatten()
                        .filter(|_| !jsx::attributes(ast, opening).is_empty());
                    let props = match &call.props {
                        jsx::Props::Null => {
                            let value = self
                                .graph
                                .node(site("literal", None, None, loc(opening)), Report::Origin);
                            self.origin(value, "literal");
                            self.graph.nullish_origins.insert(value);
                            value
                        }
                        jsx::Props::Object(parts) => {
                            let object = match attributes {
                                Some(attributes) => slot!(attributes),
                                None => self.graph.node(
                                    site("expression", None, None, loc(opening)),
                                    Report::Internal,
                                ),
                            };
                            self.allocation(object, "object_literal", Allocation::Object);
                            for part in parts {
                                match part {
                                    jsx::Part::Field { key, name, value } => {
                                        let value = jsx_operand!(*value);
                                        jsx_field!(object, key.clone(), *name, value, true);
                                    }
                                    // Row 15: the emitted `{ __proto__: e }`
                                    // sets the props object's prototype links.
                                    jsx::Part::Prototype { name, value } => {
                                        let value = jsx_operand!(*value);
                                        pending! { name: *name,
                                            spelling: Name::PrototypeInitializer,
                                            receiver: object,
                                            value,
                                            operation: Operation::Define(Definition::Data),
                                            location: loc(*name),
                                            name_location: loc(*name),
                                        };
                                    }
                                    jsx::Part::Spread(attribute) => {
                                        object_spread!(
                                            object,
                                            syntax::id(ast.node(*attribute), "expression")
                                                .and_then(|operand| value!(operand)),
                                            *attribute
                                        );
                                    }
                                    jsx::Part::Flattened(literal) => {
                                        // Its properties' rows define onto
                                        // the props object.
                                        flattened.insert(*literal);
                                        slots.insert(*literal, object);
                                    }
                                    jsx::Part::Children(jsx::Children::One(child)) => {
                                        let at = match child {
                                            jsx::Child::Value(
                                                jsx::Operand::Expression(at)
                                                | jsx::Operand::Text(at)
                                                | jsx::Operand::True(at),
                                            )
                                            | jsx::Child::Spread(at) => *at,
                                        };
                                        let value = jsx_argument!(*child).value;
                                        jsx_field!(
                                            object,
                                            "children".to_string(),
                                            at,
                                            value,
                                            false
                                        );
                                    }
                                    jsx::Part::Children(jsx::Children::Many(children)) => {
                                        // One array per element, at its
                                        // children.
                                        // A child's own syntax: its
                                        // expression container, if any.
                                        let at = |child: &jsx::Child| {
                                            let at = match child {
                                                jsx::Child::Value(
                                                    jsx::Operand::Expression(at)
                                                    | jsx::Operand::Text(at)
                                                    | jsx::Operand::True(at),
                                                )
                                                | jsx::Child::Spread(at) => *at,
                                            };
                                            parents[at.index()]
                                                .filter(|&container| {
                                                    ast.node(container).syntax_kind
                                                        == K::JsxExpression
                                                })
                                                .unwrap_or(at)
                                        };
                                        let first = children.first().map(at).ok_or_else(|| {
                                            super::super::internal("JSX children are empty")
                                        })?;
                                        let last = children.last().map(at).unwrap_or(first);
                                        let span = Span {
                                            start: ast.token_span(first).start,
                                            end: ast.token_span(last).end,
                                        };
                                        let array = self.graph.node(
                                            site(
                                                "expression",
                                                None,
                                                None,
                                                location(inputs, file, span),
                                            ),
                                            Report::Internal,
                                        );
                                        self.allocation(array, "array_literal", Allocation::Array);
                                        let elements = self.graph.elements(array);
                                        for child in children {
                                            match child {
                                                jsx::Child::Value(operand) => {
                                                    let value = jsx_operand!(*operand);
                                                    self.graph.edge(
                                                        value,
                                                        elements,
                                                        Some(step(
                                                            StepName::ElementsStore,
                                                            place(at(child)),
                                                        )),
                                                    );
                                                }
                                                jsx::Child::Spread(operand) => {
                                                    // Row 6 (interim): an
                                                    // array spread's deferral.
                                                    let spread = parents[operand.index()]
                                                        .unwrap_or(*operand);
                                                    let unknown = deferral!(
                                                        spread,
                                                        "unsupported_semantic_form",
                                                        "array spread iterates its operand, which escapes here; the elements it adds are unknown"
                                                    );
                                                    escape!(value!(*operand), unknown, spread);
                                                    self.graph.edge(unknown, elements, None);
                                                }
                                            }
                                        }
                                        jsx_field!(
                                            object,
                                            "children".to_string(),
                                            first,
                                            array,
                                            false
                                        );
                                    }
                                }
                            }
                            object
                        }
                    };
                    let mut arguments = vec![
                        Argument {
                            value: tag,
                            spread: false,
                        },
                        Argument {
                            value: props,
                            spread: false,
                        },
                    ];
                    match (call.key, call.development) {
                        (Some(key), _) => arguments.push(Argument {
                            value: jsx_operand!(key),
                            spread: false,
                        }),
                        // `void 0` holds the key's place for `jsxDEV`.
                        (None, true) => arguments.push(Argument {
                            value: self
                                .graph
                                .node(site("expression", None, None, loc(id)), Report::Internal),
                            spread: false,
                        }),
                        (None, false) => {}
                    }
                    if call.development {
                        let static_children = self
                            .graph
                            .node(site("computed", None, None, loc(id)), Report::Origin);
                        self.computed(static_children, super::graph::KeyClass::Boolean);
                        // The source location `{ fileName, lineNumber,
                        // columnNumber }`, a new object per element.
                        let source_location = self
                            .graph
                            .node(site("expression", None, None, loc(id)), Report::Internal);
                        self.allocation(source_location, "object_literal", Allocation::Object);
                        for (key, class) in [
                            ("fileName", super::graph::KeyClass::AnyString),
                            ("lineNumber", super::graph::KeyClass::Numeric),
                            ("columnNumber", super::graph::KeyClass::Numeric),
                        ] {
                            let value = self
                                .graph
                                .node(site("computed", None, None, loc(id)), Report::Origin);
                            self.computed(value, class);
                            jsx_field!(source_location, key.to_string(), id, value, false);
                        }
                        let this = this_value!(id);
                        for value in [static_children, source_location, this] {
                            arguments.push(Argument {
                                value,
                                spread: false,
                            });
                        }
                    }
                    for child in call.children {
                        arguments.push(jsx_argument!(child));
                    }
                    let invoked = self
                        .graph
                        .node(site("invoked", None, None, loc(id)), Report::Destination);
                    self.graph.calls.push(Call {
                        callee,
                        instance: None,
                        receiver,
                        arguments,
                        value: current,
                        invoked,
                        location: loc(id),
                    });
                    // `super(…)`: the base constructor is the callee, and the
                    // collected call becomes the super construction.
                    if let Some(head) = super_call {
                        super_value!(id, head, Some(current));
                    }
                }
                // Pattern syntax inside an assignment target: its owner's row
                // (`destructure`, or `assign_targets` for an interim pattern)
                // assigns it.
                K::SpreadAssignment
                | K::SpreadElement
                | K::OmittedExpression
                | K::ArrayLiteralExpression => {}
                kind if syntax::is_token(kind) && !syntax::is_expression_node(ast, parents, id) => {
                }
                _ => no_row!(id),
            }
        }
        // Only nested functions can capture a local. Ask about the actual
        // evaluated reads and writes, after erasure, using the same lexical
        // boundaries as function bodies and parameter defaults.
        if nested {
            #[allow(
                clippy::disallowed_methods,
                reason = "both inputs are slices of the file’s lexical reads and writes"
            )]
            for (binding, _, at) in self.reads[read_start..]
                .iter()
                .chain(&self.external_writes[write_start..])
            {
                let (file, start, _) = self.graph.nodes.place(*binding);
                if file == display {
                    let owner = self.graph.handlers.function(file, start);
                    if owner != Some(top) && owner != self.graph.handlers.function(file, at.start) {
                        self.graph.captured.insert(*binding);
                    }
                }
            }
        }
        // A public selection is itself a consumer, even if this syntax row
        // contributes no transfer. Keep erasure and last-span-winner semantics.
        if let Some(span) = selected {
            if let Some(&id) = runtime.iter().rev().find(|&&id| ast.token_span(id) == span) {
                slot!(id);
            }
        }
        for id in runtime {
            let key = (file, ast.token_span(id));
            if let Some(&slot) = slots.get(&id) {
                self.expressions.insert(key, slot);
            } else {
                self.expressions.remove(&key);
            }
        }
        Ok(())
    }
    /// ES module / lexical initialization of function and class declarations,
    /// including a named expression's inner binding and anonymous defaults.
    #[allow(
        clippy::too_many_arguments,
        reason = "the walker's location and borrowed step place of one file"
    )]
    fn initialize_callable<'p>(
        &mut self,
        project: &Project,
        file: FileId,
        ast: &Ast<'_>,
        id: NodeId,
        origin: Id,
        loc: &impl Fn(NodeId) -> Location,
        place: &impl Fn(NodeId) -> (&'p str, SourcePosition, SourcePosition),
    ) -> Result<(), AnalysisError> {
        let node = ast.node(id);
        if let Some(name) = syntax::id(node, "name") {
            for target in self.identifier(project, file, ast.token_span(name))? {
                self.graph
                    .edge(origin, target, Some(step(StepName::Initialize, place(id))));
                if matches!(
                    node.syntax_kind,
                    K::FunctionDeclaration | K::ClassDeclaration
                ) {
                    self.callable_bindings.insert(target);
                }
            }
        } else if let Some(&default) = syntax::ids(node, "modifiers")
            .iter()
            .find(|&&m| ast.node(m).syntax_kind == K::DefaultKeyword)
            .filter(|_| syntax::has_modifier(ast, node, K::ExportKeyword))
        {
            self.defaults.push(DefaultExport {
                file,
                anchor: ast.token_span(default),
                location: loc(default),
                origin,
            });
        }
        Ok(())
    }
    fn origin(&mut self, id: Id, kind: &str) {
        self.graph.set_kind(id, kind);
        self.graph.set_report(id, Report::Origin);
        self.graph.include(id, id);
    }
    /// A `computed` origin whose producing operator gives it a key class
    /// narrower than any string (design Part V, "Possible keys").
    fn computed(&mut self, id: Id, class: super::graph::KeyClass) {
        self.origin(id, "computed");
        if class != super::graph::KeyClass::AnyString {
            self.graph.key_classes.insert(id, class);
        }
    }
    /// ECMA-262 InstantiateOrdinaryFunctionObject /
    /// InstantiateOrdinaryFunctionExpression, OrdinaryFunctionCreate and
    /// MakeConstructor. Called only after erasure and ordinary-body admission:
    /// every examined callable is an object; only ordinary declarations and
    /// expressions get a language-created own prototype. Neither arrows nor
    /// object methods/accessors pass MakeConstructor. The two data properties
    /// use normal owned storage, including traversal of the constructor cycle.
    /// ECMA-262 OrdinaryFunctionCreate and, for a function declaration or
    /// expression that is neither async nor a generator, MakeConstructor
    /// (InstantiateOrdinaryFunctionObject; the async and generator
    /// instantiations make no constructor).
    fn function_object(&mut self, origin: Id, kind: K, flags: syntax::FunctionFlags) {
        self.allocation(origin, "function", Allocation::Function);
        self.graph.callables.insert(origin);
        if matches!(kind, K::FunctionDeclaration | K::FunctionExpression)
            && !flags.is_async()
            && !flags.is_generator()
        {
            self.make_constructor(origin);
        }
    }
    /// ECMA-262 MakeConstructor: distinct owned prototype and constructor
    /// back-reference, shared by ordinary functions and base classes.
    fn make_constructor(&mut self, origin: Id) -> Id {
        self.graph.constructors.insert(origin);
        let site = self.graph.owned_site(origin, "prototype", None);
        let location = site.location.clone();
        let prototype = self.graph.node(site, Report::Internal);
        self.allocation(prototype, "prototype", Allocation::Object);
        self.graph.define_intrinsic(
            origin,
            prototype_key(),
            prototype,
            Definition::Data,
            (&location).into(),
        );
        self.graph.define_intrinsic(
            prototype,
            constructor_key(),
            origin,
            Definition::Data,
            (&location).into(),
        );
        prototype
    }
    /// An origin whose property lookup is modeled, by its allocation kind.
    fn allocation(&mut self, id: Id, kind: &str, allocation: Allocation) {
        self.origin(id, kind);
        self.graph.allocations.insert(id, allocation);
    }
}

/// ClassDefinitionEvaluation / EvaluateBody: only callable bodies/parameters
/// and instance initializers require their own call/construction entry. Static
/// initializers, static blocks and computed names retain the surrounding entry.
fn runtime_entry(
    ast: &crate::Ast<'_>,
    parents: &[Option<NodeId>],
    functions: &FastMap<NodeId, usize>,
    slots: &FastMap<NodeId, Id>,
    graph: &Graph,
    id: NodeId,
) -> Option<RuntimeEntry> {
    let mut child = id;
    while let Some(owner) = parents[child.index()] {
        if let Some(&function) = functions.get(&owner)
            && (syntax::id(ast.node(owner), "body") == Some(child)
                || syntax::ids(ast.node(owner), "parameters").contains(&child))
        {
            return Some(RuntimeEntry::Function(function));
        }
        if ast.node(owner).syntax_kind == K::PropertyDeclaration
            && syntax::id(ast.node(owner), "initializer") == Some(child)
            && !syntax::is_static(ast, owner)
            && let Some(class) = parents[owner.index()]
            && let Some(class) = slots.get(&class)
            && let Some(entry) = graph.classes.get(class)
        {
            return Some(RuntimeEntry::Initialization(entry.receiver));
        }
        child = owner;
    }
    None
}

#[cfg(test)]
#[allow(clippy::disallowed_methods, reason = "test assertions build no answer")]
mod tests {

    #[test]
    fn unused_syntax_storage_is_removed_without_replacing_the_retained_map() {
        let mut observations = Vec::new();
        for family in [
            "basics",
            "tagged-templates",
            "private-members",
            "scoped-boundary-stop",
            "auto-accessors-normalized-collisions",
        ] {
            let config = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures/value-flow")
                .join(family)
                .join("tsconfig.json");
            let project = crate::project::Project::load(&config).unwrap();
            let observed = crate::project::semantic::worker(&project, None, |parser, control| {
                let mut rows = Vec::new();
                for eager in [true, false] {
                    let mut source = crate::project::semantic::Source::new(
                        crate::project::semantic::CheckerInputs::from_project(&project, Some(&control)), parser);
                    let mut facts = super::Facts { eager_syntax_slots: eager, ..Default::default() };
                    facts.populate(&project, &mut source, &control, None, false)?;
                    let graph = facts.graph.storage_counts();
                    // Reuse this bounded fixture accounting to include index
                    // growth from solver-created boundaries and late fallback.
                    super::super::solve::solve(&mut facts.graph, &control, &mut None)?;
                    rows.push(serde_json::json!({
                        "graph": graph,
                        "solved_graph": facts.graph.storage_counts(),
                        "expressions": facts.expressions.len(),
                        "expression_capacity": facts.expressions.capacity(),
                        "expression_entry_bytes": std::mem::size_of::<((crate::project::sources::FileId, crate::Span), super::Id)>(),
                        "facts_inline_bytes": std::mem::size_of::<super::Facts>(),
                        "graph_inline_bytes": std::mem::size_of::<super::Graph>(),
                    }));
                }
                Ok(rows)
            }).unwrap();
            let before = &observed[0];
            let after = &observed[1];
            assert!(
                after["expressions"].as_u64().unwrap() < before["expressions"].as_u64().unwrap(),
                "{family}: {observed:?}"
            );
            assert!(
                after["graph"]["collections"]["nodes"].as_u64().unwrap()
                    < before["graph"]["collections"]["nodes"].as_u64().unwrap()
            );
            assert!(
                after["graph"]["dense_vector_capacity_bytes"]
                    .as_u64()
                    .unwrap()
                    <= before["graph"]["dense_vector_capacity_bytes"]
                        .as_u64()
                        .unwrap()
            );
            // All other graph collections are retained, including future
            // calls, effects, unknowns, operation templates and dispatch work.
            for (key, count) in before["graph"]["collections"].as_object().unwrap() {
                if !["nodes", "outgoing", "incoming", "values"].contains(&key.as_str()) {
                    assert_eq!(
                        &after["graph"]["collections"][key], count,
                        "{family}: {key}"
                    );
                }
            }
            observations
                .push(serde_json::json!({"family": family, "eager": before, "on_use": after}));
        }
        // Test-only accounting artifact, never read by production. A unique
        // path preserves earlier observations when this test is repeated.
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".cc/temp/c-v0m/storage");
        std::fs::create_dir_all(&directory).unwrap();
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::fs::write(
            directory.join(format!("{nonce}.json")),
            serde_json::to_vec_pretty(&observations).unwrap(),
        )
        .unwrap();
    }

    use super::{ARRAY_PROTOTYPE, FUNCTION_COMPUTED, FUNCTION_PROTOTYPE, LENGTH, OBJECT_PROTOTYPE};
    use crate::syntax_kind::SyntaxKind as K;
    use std::collections::BTreeSet;

    /// A member of a vendored library interface, by its name's form.
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Declared {
        Named(String),
        /// A computed name, as its source text (`[Symbol.iterator]`).
        Computed(String),
        /// An index signature, which has no name: whether its key
        /// parameter is a `number`.
        Index {
            numeric: bool,
        },
    }

    /// Every member that the vendored TypeScript 7.0.2 libraries in the
    /// `lib.esnext` closure declare on interfaces named `interfaces`. The
    /// closure is the project loader's own, not a second resolution of the
    /// library references.
    fn vendored_members(interfaces: &[&str]) -> BTreeSet<Declared> {
        let root = std::env::temp_dir().join(format!(
            "tsparse-terminus-{}-{}",
            interfaces.join("-"),
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("tsconfig.json"),
            r#"{"compilerOptions":{"lib":["esnext"],"types":[]},"files":["app.ts"]}"#,
        )
        .unwrap();
        std::fs::write(root.join("app.ts"), "export {};\n").unwrap();
        let project = crate::project::Project::load(&root.join("tsconfig.json")).unwrap();
        let mut libraries = BTreeSet::new();
        let mut declarations = 0;
        let mut members = BTreeSet::new();
        for id in project.sources.ids() {
            let source = project.sources.get(id);
            let vendored = super::super::super::CheckerInputs::from_project(&project, None)
                .bindings
                .is_source_file_default_library(id);
            if !vendored {
                continue;
            }
            libraries.insert(source.path.file_name().unwrap().to_owned());
            let text = source.text.as_str();
            let ast = crate::parse(text).unwrap();
            for node in ast.walk() {
                let syntax = ast.node(node);
                if syntax.syntax_kind != K::InterfaceDeclaration
                    || !crate::syntax::id(syntax, "name")
                        .and_then(|name| ast.identifier_name(name))
                        .is_some_and(|name| interfaces.contains(&name))
                {
                    continue;
                }
                declarations += 1;
                for &member in crate::syntax::ids(syntax, "members") {
                    // SymbolConstructor's call signature is Symbol(), an external
                    // call, not a property in the well-known-symbol inventory.
                    if interfaces == ["SymbolConstructor"]
                        && ast.node(member).syntax_kind == K::CallSignature
                    {
                        continue;
                    }
                    let declared = match crate::syntax::id(ast.node(member), "name") {
                        None if ast.node(member).syntax_kind == K::IndexSignature => {
                            let key = crate::syntax::ids(ast.node(member), "parameters")
                                .first()
                                .and_then(|&key| crate::syntax::id(ast.node(key), "type"));
                            Declared::Index {
                                numeric: key
                                    .is_some_and(|key| ast.node(key).syntax_kind == K::NumberKeyword),
                            }
                        }
                        Some(name) if ast.node(name).syntax_kind == K::ComputedPropertyName => {
                            let span = ast.token_span(name);
                            Declared::Computed(text[span.start..span.end].to_owned())
                        }
                        name => Declared::Named(
                            name.and_then(|name| ast.identifier_name(name))
                                .unwrap_or_else(|| {
                                    panic!("a member of {interfaces:?} without an identifier name needs a terminus decision")
                                })
                                .to_owned(),
                        ),
                    };
                    members.insert(declared);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            ["lib.esnext.d.ts", "lib.es5.d.ts"]
                .iter()
                .all(|file| libraries.contains(std::ffi::OsStr::new(file))),
            "{libraries:?}"
        );
        assert!(
            declarations > 0 && !members.is_empty(),
            "no {interfaces:?} interface in {libraries:?}"
        );
        members
    }

    /// Closed lib.esnext inventory: an added declaration must receive a
    /// disposition. Constructors are standard prototype keys but TypeScript
    /// declares them on Object, not each wrapper. Boolean.toString is also
    /// inherited in the library, though it is a standard own prototype key.
    /// No proposal-only member is
    /// declared on these five wrapper interfaces in the pinned closure;
    /// SymbolConstructor.metadata is separately deferred by the symbol guard.
    #[test]
    fn primitive_wrapper_inventory_matches_pinned_library() {
        for (interface, keys, symbols, own) in [
            (
                "String",
                super::STRING_PROTOTYPE,
                &["[Symbol.iterator]"][..],
                true,
            ),
            ("Number", super::NUMBER_PROTOTYPE, &[][..], false),
            ("Boolean", super::BOOLEAN_PROTOTYPE, &[][..], false),
            (
                "BigInt",
                super::BIGINT_PROTOTYPE,
                &["[Symbol.toStringTag]"][..],
                false,
            ),
            (
                "Symbol",
                super::SYMBOL_PROTOTYPE,
                &["[Symbol.toPrimitive]", "[Symbol.toStringTag]"][..],
                false,
            ),
        ] {
            let mut expected: BTreeSet<_> = keys
                .iter()
                .filter(|&&key| {
                    key != "constructor" && !(interface == "Boolean" && key == "toString")
                })
                .map(|key| Declared::Named((*key).to_owned()))
                .chain(
                    symbols
                        .iter()
                        .map(|key| Declared::Computed((*key).to_owned())),
                )
                .collect();
            if own {
                expected.insert(Declared::Named("length".to_owned()));
                expected.insert(Declared::Index { numeric: true });
            }
            assert_eq!(
                vendored_members(&[interface]),
                expected,
                "{interface} inventory changed; reconcile ECMA and proposal keys"
            );
        }
    }

    /// Census only: ECMA-262 2026 (17th edition) §27.2.5–6 and
    /// §22.2.6, §22.2.8 / Annex B.2.4.1, independently enumerated standard keys.
    /// Promise has internal slots but no language-defined own properties;
    /// RegExp instances own lastIndex (RegExpAlloc), not a terminus key.
    /// RegExp consumes the production owner; Promise remains a test-only census
    /// until V4 allocation/resolution support.
    #[test]
    fn promise_and_regexp_census_matches_pinned_library() {
        let regexp_keys: Vec<_> = super::REGEXP_PROTOTYPE
            .iter()
            .map(|(name, _)| *name)
            .collect();
        let regexp_symbols: Vec<_> = super::REGEXP_SYMBOLS
            .iter()
            .map(|name| format!("[Symbol.{name}]"))
            .collect();
        let regexp_symbols: Vec<_> = regexp_symbols.iter().map(String::as_str).collect();
        for (interface, prototype, symbols, own, library_inherited) in [
            (
                "Promise",
                &["catch", "constructor", "finally", "then"][..],
                &["[Symbol.toStringTag]"][..],
                &[][..],
                &["constructor"][..],
            ),
            (
                "RegExp",
                &regexp_keys[..],
                &regexp_symbols[..],
                &[super::REGEXP_LAST_INDEX][..],
                &["constructor", "toString"][..],
            ),
        ] {
            // TS inherits these standard prototype keys from Object. All
            // remaining declarations are exact standard prototype/own keys;
            // no proposal-only or TS-specific members occur on these interfaces.
            let expected: BTreeSet<_> = prototype
                .iter()
                .filter(|key| !library_inherited.contains(key))
                .chain(own.iter())
                .map(|key| Declared::Named((*key).to_owned()))
                .chain(
                    symbols
                        .iter()
                        .map(|key| Declared::Computed((*key).to_owned())),
                )
                .collect();
            assert_eq!(
                vendored_members(&[interface]),
                expected,
                "{interface}: classify added/removed declarations; census is not runtime support"
            );
        }
    }

    #[test]
    fn standard_symbol_inventory_matches_configured_esnext_closure() {
        let names: BTreeSet<_> = vendored_members(&["SymbolConstructor"])
            .into_iter()
            .map(|member| match member {
                Declared::Named(name) => name,
                other => panic!("unclassified SymbolConstructor member: {other:?}"),
            })
            .collect();
        let expected: BTreeSet<_> = super::WELL_KNOWN_SYMBOLS
            .iter()
            .copied()
            .chain(["prototype", "for", "keyFor", "metadata"])
            .map(str::to_owned)
            .collect();
        assert_eq!(names, expected);
        for symbol in ["iterator", "unscopables"] {
            assert!(matches!(
                super::lookup(&super::Key::Symbol(symbol), super::Access::Load, false).1,
                super::Member::Field { terminus: true }
            ));
        }
        assert!(matches!(
            super::lookup(
                &super::Key::Symbol("hasInstance"),
                super::Access::Load,
                false
            )
            .2,
            super::Member::Field { terminus: true }
        ));
        for symbol in super::WELL_KNOWN_SYMBOLS {
            assert!(matches!(
                super::lookup(&super::Key::Symbol(symbol), super::Access::Load, false).0,
                super::Member::Field { terminus: false }
            ));
        }
    }

    /// The design's library guard for the plain-object terminus: every member
    /// declared on the `Object` interface must be a terminus key, so no
    /// built-in member of a plain object reads as an absent key.
    #[test]
    fn every_vendored_object_member_is_an_object_prototype_terminus_key() {
        let missing: Vec<_> = vendored_members(&["Object"])
            .into_iter()
            .filter(|member| {
                !matches!(member, Declared::Named(name) if OBJECT_PROTOTYPE.contains(&name.as_str()))
            })
            .collect();
        assert!(
            missing.is_empty(),
            "Object members outside the terminus table: {missing:?}"
        );
    }

    /// The array guard: every member declared on `Array` or `ReadonlyArray`
    /// must be an `Array.prototype` or `Object.prototype` terminus key, the
    /// arrays' own language-defined `length`, or their numeric index
    /// signature, which is the elements slot. The computed members are
    /// symbol keys, classified separately by typed identity; no string key, `"Symbol.iterator"`
    /// included, is a symbol.
    #[test]
    fn every_vendored_array_member_is_a_terminus_key_its_length_or_its_elements() {
        let mut symbols = Vec::new();
        let missing: Vec<_> = vendored_members(&["Array", "ReadonlyArray"])
            .into_iter()
            .filter(|member| match member {
                Declared::Named(name) => {
                    name != LENGTH
                        && !ARRAY_PROTOTYPE.contains(&name.as_str())
                        && !OBJECT_PROTOTYPE.contains(&name.as_str())
                }
                Declared::Index { numeric } => !numeric,
                Declared::Computed(name) => {
                    symbols.push(name.clone());
                    false
                }
            })
            .collect();
        assert!(
            missing.is_empty(),
            "Array members outside the terminus tables: {missing:?}"
        );
        assert_eq!(symbols, ["[Symbol.iterator]", "[Symbol.unscopables]"]);
        assert!(
            ARRAY_PROTOTYPE
                .iter()
                .chain(&OBJECT_PROTOTYPE)
                .all(|key| !key.starts_with("Symbol.")),
            "a string key names no symbol"
        );
    }

    #[test]
    fn every_vendored_function_member_is_own_terminus_or_a_deferred_symbol() {
        let mut symbols = Vec::new();
        let missing: Vec<_> =
            vendored_members(&["Function", "CallableFunction", "NewableFunction"])
                .into_iter()
                .filter(|member| match member {
                    Declared::Named(name) => {
                        name != "prototype"
                            && !FUNCTION_COMPUTED.contains(&name.as_str())
                            && !FUNCTION_PROTOTYPE.contains(&name.as_str())
                            && !OBJECT_PROTOTYPE.contains(&name.as_str())
                    }
                    Declared::Computed(name) => {
                        symbols.push(name.clone());
                        false
                    }
                    Declared::Index { .. } => true,
                })
                .collect();
        assert!(
            missing.is_empty(),
            "unclassified Function members: {missing:?}"
        );
        assert_eq!(symbols, ["[Symbol.hasInstance]", "[Symbol.metadata]"]);
        assert!(
            FUNCTION_PROTOTYPE
                .iter()
                .all(|key| !key.starts_with("Symbol."))
        );
    }
}
