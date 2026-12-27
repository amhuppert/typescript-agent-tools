//! Owned type requests and bounded descriptions from one Project generation.
//!
//! Types, symbol identities, parser arenas and checker state stay private.
//! The graph is a finite presentation: its document-local IDs never identify
//! semantic types across requests, and display omissions stay distinct from
//! unsupported semantic details.

use crate::analysis::{QueryError, QueryErrorKind, SemanticFailureReason};
use crate::references::{Location, MissedMember, NamedLocation, ReferenceQuery, SomeAlternatives};
use crate::source::SourcePosition;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

mod row;

pub use row::{CUT, NOT_ESTABLISHED, TypeRowLabel, at_commit, of_commit};

/// A declaration selector or an exact token position in the searched files.
/// A selector names declarations, not an expression path. Relative file
/// operands follow every Project operation's existing file lookup policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeQuery {
    Name {
        name: String,
        file: Option<PathBuf>,
    },
    At {
        file: PathBuf,
        position: SourcePosition,
    },
}

/// One type question with display choices; these never change semantic
/// admission or the parser's policy. Depth counts type edges, including zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeRequest {
    pub query: TypeQuery,
    pub expand: bool,
    pub depth: usize,
}

/// Display policy shared by typed requests, the service and CLI parsing.
pub const MAX_TYPE_DEPTH: usize = 32;

impl TypeRequest {
    pub fn new(query: TypeQuery) -> Self {
        Self {
            query,
            expand: false,
            depth: 3,
        }
    }

    /// Validate operation options before selecting a target or demanding types.
    /// Display depth never changes parser or semantic admission policy.
    pub fn validate(&self) -> Result<(), QueryError> {
        if self.depth > MAX_TYPE_DEPTH {
            return Err(QueryError {
                kind: QueryErrorKind::InvalidRequest,
                message: format!(
                    "type expansion depth must be between 0 and {MAX_TYPE_DEPTH}, got {}",
                    self.depth
                ),
                path: None,
                position: None,
            });
        }
        Ok(())
    }
}

/// A selected type or honest absence/ambiguity. JSON is the corresponding
/// flat operation document, shared by direct, CLI and service presentation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TypeAnswer {
    Selected(TypeResult),
    Unselected(TypeSelection),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeOperation {
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeSelection {
    pub operation: TypeOperation,
    pub project: PathBuf,
    pub selection: TypeQuery,
    #[serde(flatten)]
    pub outcome: SelectionFailure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum SelectionFailure {
    NotFound {
        candidates: Vec<TypeCandidate>,
        /// What was found of a dotted name, in a question about its type.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        member: Option<Box<MissedMember>>,
    },
    Ambiguous {
        candidates: Vec<TypeCandidate>,
    },
}

/// A semantic candidate, distinct from Q2's display candidate. Its own anchor
/// must replay the same role and question through this operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeCandidate {
    pub selector: Option<String>,
    pub file: String,
    pub question: TypeQuestion,
    pub declarations: Vec<NamedLocation>,
    /// Absent for a member that no position on a declaration gives this type:
    /// `named` or a use of it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<TypeAnchor>,
    /// As [`ReferenceCandidate::named`](crate::references::ReferenceCandidate).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named: Option<ReferenceQuery>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeAnchor {
    pub file: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeQuestion {
    Declared,
    Value,
    Expression,
    Type,
}

/// What was asked for. In a document, `location` is absent for a member that
/// nothing declares, which has `member` and `head` instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "TargetDocument", into = "TargetDocument")]
pub struct TypeTarget {
    /// Where it is: for a member that nothing declares, what its name begins
    /// with, which is the place of messages about it and no place of its own.
    pub location: Location,
    pub kind: TypeQuestion,
    /// The name of a member that nothing declares, such as a key of `Record`.
    pub undeclared: Option<String>,
}

impl TypeTarget {
    pub(crate) fn at(location: Location, kind: TypeQuestion) -> Self {
        Self {
            location,
            kind,
            undeclared: None,
        }
    }
}

/// `TypeTarget` as a document has it.
#[derive(Serialize, Deserialize)]
struct TargetDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    location: Option<Location>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    member: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    head: Option<Location>,
    kind: TypeQuestion,
}

impl From<TypeTarget> for TargetDocument {
    fn from(target: TypeTarget) -> Self {
        let (location, head) = match target.undeclared {
            None => (Some(target.location), None),
            Some(_) => (None, Some(target.location)),
        };
        Self {
            location,
            member: target.undeclared,
            head,
            kind: target.kind,
        }
    }
}

impl TryFrom<TargetDocument> for TypeTarget {
    type Error = &'static str;

    fn try_from(document: TargetDocument) -> Result<Self, Self::Error> {
        let (location, undeclared) = match (document.location, document.head, document.member) {
            (Some(location), None, None) => (location, None),
            (None, Some(head), Some(member)) => (head, Some(member)),
            _ => return Err("a target has a location, or a member and its head"),
        };
        Ok(Self {
            location,
            kind: document.kind,
            undeclared,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeOutcome {
    Found,
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeResult {
    pub operation: TypeOperation,
    pub outcome: TypeOutcome,
    pub project: PathBuf,
    pub target: TypeTarget,
    /// The parts of a dotted name that only some alternatives of a union have,
    /// of which this is the type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<SomeAlternatives>,
    #[serde(rename = "type")]
    pub description: TypeDescription,
    pub issues: Vec<TypeIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeDescription {
    pub summary: String,
    pub summary_truncated: bool,
    pub expansion: Option<TypeExpansion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table: Option<Box<TypeTable>>,
}

/// The members of a type, one row each, whole: what a display shows of them is
/// its own decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeTable {
    /// The selection itself.
    pub heading: TypeRow,
    /// Which of `null` and `undefined` the type may be besides what the rows
    /// list.
    pub nullish: Vec<String>,
    pub rows: Vec<TypeRow>,
    /// Why the type may have members that no row lists.
    pub missing: Vec<TypeIssue>,
}

/// One line of a member table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeRow {
    /// The position that selects its declaration, unless that is in no
    /// searched file or there is none.
    pub anchor: Option<TypeAnchor>,
    /// What stands before the type: `property readonly tag?:`, `call`.
    pub label: TypeRowLabel,
    /// The type as TypeScript spells it, or why it could not be established.
    pub spelled: Result<String, TypeIssue>,
    /// Why `spelled` lacks parts of the type, each marked by `CUT` there.
    pub cuts: TypeCuts,
    /// Of a shorthand property, which `anchor` does not select.
    pub shorthand: Option<TypeShorthand>,
}

/// How many bytes the spelling of one type has at most, unless
/// `TypeTableRequest::whole`: a type may be wider than anyone reads.
pub const TYPE_BYTES: usize = 65_536;

/// How many types around one another a spelling has at most, unless
/// `TypeTableRequest::whole`.
pub const TYPE_NESTING: usize = 32;

/// The same for a whole spelling: as deep as a source may nest what it
/// spells.
pub const WHOLE_TYPE_NESTING: usize = crate::ParseOptions::DEEP_MAX_DEPTH;

/// Everything that left a part out of the spelling of a type.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeCuts {
    /// How much is spelled of one type, unless `TypeTableRequest::whole`.
    pub size: bool,
    /// More types are around one another than `TYPE_NESTING`, or in a whole
    /// spelling than `WHOLE_TYPE_NESTING`.
    pub nesting: bool,
    /// The type contains itself without a name: no request spells more.
    pub recursion: bool,
}

impl TypeCuts {
    pub const NONE: Self = Self {
        size: false,
        nesting: false,
        recursion: false,
    };
    pub const SIZE: Self = Self {
        size: true,
        ..Self::NONE
    };
    pub const NESTING: Self = Self {
        nesting: true,
        ..Self::NONE
    };
    pub const RECURSION: Self = Self {
        recursion: true,
        ..Self::NONE
    };

    pub fn any(self) -> bool {
        self != Self::NONE
    }
}

impl std::ops::BitOrAssign for TypeCuts {
    fn bitor_assign(&mut self, other: Self) {
        self.size |= other.size;
        self.nesting |= other.nesting;
        self.recursion |= other.recursion;
    }
}

/// The type that a query selects, by a table of its members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeTableRequest {
    pub query: TypeQuery,
    /// Whether every type is spelled whole, whatever its size.
    pub whole: bool,
}

/// A shorthand property, `{ launch }`, whose name is a use of its value, so that
/// no position on it selects the member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeShorthand {
    pub name: String,
    /// The dotted name that selects it in its file. Only the first few of a
    /// table are asked for theirs.
    pub named: Option<String>,
}

impl TypeDescription {
    /// Whether the presentation limits left out any part of the type, from
    /// its summary or from its expansion.
    pub fn is_truncated(&self) -> bool {
        self.summary_truncated || self.expansion.as_ref().is_some_and(|graph| graph.truncated)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeIssue {
    /// Unsupported reasons only, but for a row of a member table; elsewhere
    /// invalid recovery fails the whole operation.
    pub reason: SemanticFailureReason,
    pub location: Location,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeExpansion {
    pub root: String,
    pub nodes: Vec<TypeNode>,
    /// Display elision only. Cycles/shared identities do not set this flag.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeNode {
    pub id: String,
    pub summary: String,
    pub summary_truncated: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<TypeAlias>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_arguments: Option<Vec<TypeRef>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted_type_arguments: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted: Option<TypeFieldsOmitted>,
    #[serde(flatten)]
    pub data: TypeNodeData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeAlias {
    pub name: String,
    pub origins: Vec<Location>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeKind {
    Any,
    Unknown,
    Never,
    Void,
    Undefined,
    Null,
    Primitive,
    Literal,
    UniqueSymbol,
    Enum,
    TypeParameter,
    Object,
    Function,
    Array,
    Tuple,
    Union,
    Intersection,
    Operator,
    Unsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrimitiveName {
    String,
    Number,
    Boolean,
    Bigint,
    Symbol,
    Object,
}

/// Exact literal payload. Ordinary scalar values keep their JSON string form;
/// native byte strings and generated identities use ordered, lossless parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TypeLiteralValue {
    Text(String),
    Symbolic { parts: Vec<TypeLiteralPart> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TypeLiteralPart {
    Text {
        value: String,
    },
    /// Lowercase hexadecimal encoding of the exact native bytes.
    Bytes {
        value: String,
    },
    /// A presentation-local reference; declaration origins are metadata only.
    Symbol {
        r#ref: String,
        origins: Vec<Location>,
    },
}

impl TypeLiteralValue {
    /// Returns scalar text only when the exact value has that representation.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Symbolic { .. } => None,
        }
    }
}

impl From<String> for TypeLiteralValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}
impl From<&str> for TypeLiteralValue {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}
impl PartialEq<str> for TypeLiteralValue {
    fn eq(&self, other: &str) -> bool {
        matches!(self, Self::Text(value) if value == other)
    }
}
impl PartialEq<&str> for TypeLiteralValue {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TypeNodeData {
    Any,
    Unknown,
    Never,
    Void,
    Undefined,
    Null,
    Primitive {
        name: PrimitiveName,
    },
    Literal {
        base: PrimitiveName,
        value: TypeLiteralValue,
    },
    UniqueSymbol {
        origins: Vec<Location>,
    },
    Enum {
        origins: Vec<Location>,
    },
    TypeParameter {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        constraint: Option<TypeRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<TypeRef>,
    },
    Object {
        #[serde(flatten)]
        members: TypeMembers,
    },
    Function {
        #[serde(flatten)]
        members: TypeMembers,
    },
    Array {
        element: TypeRef,
        readonly: bool,
        #[serde(flatten)]
        members: TypeMembers,
    },
    Tuple {
        elements: Vec<TupleElement>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "omittedElements"
        )]
        omitted_elements: Option<usize>,
        readonly: bool,
        #[serde(flatten)]
        members: TypeMembers,
    },
    Union {
        alternatives: Vec<TypeRef>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "omittedAlternatives"
        )]
        omitted_alternatives: Option<usize>,
    },
    Intersection {
        alternatives: Vec<TypeRef>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "omittedAlternatives"
        )]
        omitted_alternatives: Option<usize>,
    },
    Operator {
        operator: TypeOperator,
        operands: Vec<TypeRef>,
        parameters: Vec<TypeParameter>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "omittedOperands"
        )]
        omitted_operands: Option<usize>,
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            rename = "omittedParameters"
        )]
        omitted_parameters: Option<usize>,
    },
    Unsupported {
        reason: SemanticFailureReason,
        location: Location,
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TypeRef {
    Ref {
        r#ref: String,
    },
    Omitted {
        omitted: TypeOmissionReason,
        kind: TypeKind,
        summary: String,
        #[serde(rename = "summaryTruncated")]
        summary_truncated: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeOmissionReason {
    Depth,
    Nodes,
    Bytes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeFieldsOmitted {
    pub reason: TypeOmissionReason,
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeMembers {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub properties: Option<Vec<TypeProperty>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call_signatures: Option<Vec<TypeSignature>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub construct_signatures: Option<Vec<TypeSignature>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_signatures: Option<Vec<TypeIndex>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked_collections: Option<Vec<TypeBlockedCollection>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted_properties: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted_call_signatures: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted_construct_signatures: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted_index_signatures: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeBlockedCollection {
    pub field: TypeCollection,
    pub issue: TypeIssue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TypeCollection {
    Properties,
    CallSignatures,
    ConstructSignatures,
    IndexSignatures,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeProperty {
    pub key: TypeKey,
    pub kind: TypePropertyKind,
    #[serde(rename = "type")]
    pub read_type: TypeRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_type: Option<TypeRef>,
    pub optional: bool,
    pub readonly: bool,
    pub accessibility: TypeAccessibility,
    pub origins: Vec<Location>,
    /// The position that selects its declaration, unless that is in no
    /// searched file or there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<TypeAnchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TypeKey {
    String {
        name: String,
    },
    Private {
        name: String,
        origins: Vec<Location>,
    },
    Symbol {
        name: String,
        origins: Vec<Location>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypePropertyKind {
    Property,
    Method,
    Accessor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeAccessibility {
    Public,
    Protected,
    Private,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeSignature {
    pub type_parameters: Vec<TypeParameter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub this_parameter: Option<TypeParameterValue>,
    pub parameters: Vec<TypeParameterValue>,
    pub return_type: TypeRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predicate: Option<TypePredicate>,
    pub origins: Vec<Location>,
    /// The position that selects its declaration, unless that is in no
    /// searched file or there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<TypeAnchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeParameter {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraint: Option<TypeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<TypeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variance: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeParameterValue {
    pub name: String,
    #[serde(rename = "type")]
    pub value_type: TypeRef,
    pub optional: bool,
    pub rest: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypePredicate {
    pub kind: TypePredicateKind,
    pub subject: TypePredicateSubject,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub value_type: Option<TypeRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypePredicateKind {
    Is,
    AssertsIs,
    Asserts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TypePredicateSubject {
    This(TypeThis),
    ParameterIndex(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeThis {
    This,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeIndex {
    pub key_type: TypeRef,
    pub value_type: TypeRef,
    pub readonly: bool,
    /// The position that selects its declaration, unless that is in no
    /// searched file or there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<TypeAnchor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TupleElement {
    #[serde(rename = "type")]
    pub value_type: TypeRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub optional: bool,
    pub rest: bool,
    pub variadic: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeOperator {
    Keyof,
    IndexedAccess,
    Conditional,
    Mapped,
    TemplateLiteral,
    StringMapping,
    Substitution,
}
