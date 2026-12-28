//! Project-wide reference queries and their results. `Project` answers
//! them from its immutable snapshot (`Project::find_references`), and
//! `ProjectSession` from a fresh generation
//! (`ProjectRequest::References`).
//!
//! ```no_run
//! use std::path::Path;
//! use typescript_parser::project::Project;
//! use typescript_parser::references::ReferenceQuery;
//!
//! let project = Project::load(Path::new("tsconfig.json"))?;
//! let result = project.find_references(ReferenceQuery::Name {
//!     name: "run".into(),
//!     file: None,
//! })?;
//! println!("{}", serde_json::to_string_pretty(&result)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::source::SourcePosition;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Selects reference groups by token position or by exact declared name.
/// A result echoes it as its `selection`, tagged `at` or `name`, with its
/// file named as [`Location::file`] names files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceQuery {
    /// The identifier token containing `position` in `file`.
    At {
        file: PathBuf,
        position: SourcePosition,
    },
    /// Declarations, local imports, and exported aliases spelled `name`.
    /// `file` narrows candidates; references still span the project.
    Name { name: String, file: Option<PathBuf> },
}

/// Reporting filters; selection, loading and declaration origins are unaffected.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceFilters {
    pub calls: bool,
    /// Keep only occurrences that give the selected symbol a value.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub writes: bool,
    /// Leave out the occurrences in `FileClass::Tests`.
    pub exclude_tests: bool,
    /// Leave out those in `FileClass::Stories`. `--no-tests` asks for both
    /// (`FileClass::NO_TESTS`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclude_stories: bool,
    /// Keep only occurrences in this searched file. A request names it as a
    /// query path names a file (`FileLookup::find`), and an absent or
    /// unsearched file fails the query as `OutsideProject`; a result echoes
    /// it as [`Location::file`] names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<PathBuf>,
}

impl ReferenceFilters {
    /// Whether they keep every occurrence.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A reference query with explicit reporting filters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceRequest {
    pub query: ReferenceQuery,
    pub filters: ReferenceFilters,
}

/// A selected search or an absent/ambiguous declaration selector. The flat
/// JSON documents are shared by the direct API, CLI and project service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReferenceAnswer {
    Selected(ReferenceResult),
    Unselected(ReferenceSelection),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceSelection {
    pub operation: ReferenceOperation,
    pub project: PathBuf,
    /// As [`ReferenceResult::selection`] echoes it.
    pub selection: ReferenceQuery,
    /// As [`ReferenceResult::filters`], which did not decide the outcome. A
    /// document has them only where the request gives one.
    #[serde(default, skip_serializing_if = "ReferenceFilters::is_empty")]
    pub filters: ReferenceFilters,
    #[serde(flatten)]
    pub outcome: ReferenceSelectionFailure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "outcome",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ReferenceSelectionFailure {
    /// No symbol is selected: no name is at the position, or no declaration,
    /// member, import or export has the name. It is no search without uses.
    NotFound {
        candidates: Vec<ReferenceCandidate>,
        /// The names in the searched files that are spelled so.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spelled: Option<SpelledNames>,
        /// Whether another searched file than the request's declares the name.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        declared_elsewhere: bool,
        /// The shorthand properties with the name, whose value no searched file
        /// declares: no position on one selects it ([`MemberSuggestion::search`]).
        #[serde(default, skip_serializing_if = "UnsearchedMembers::is_empty")]
        unsearched_members: UnsearchedMembers,
        /// What was found of a dotted name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        member: Option<Box<MissedMember>>,
    },
    /// Several symbols are selected, or declare a member with the name.
    Ambiguous { candidates: Vec<ReferenceCandidate> },
}

/// A dotted name that no declaration contains, and that the type of the part
/// that one does has not either.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissedMember {
    /// The part of the name that a declaration has; absent when none has any
    /// part before the last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<MissedHead>,
    /// The first declarations of a member or another name that is the last
    /// segment, three at most: those in the file of the head, or of the
    /// request, and then those whose container is most like the one asked for.
    /// The `search` of each is the position that selects it in the operation
    /// that was asked, a type query being answered where the member is
    /// declared, and the `named` of one without it a name in its file that does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub declared: Vec<MemberSuggestion>,
    /// How many such declarations there are, in every searched file, each
    /// member being one.
    pub declared_count: usize,
    /// The longest part of the name, or all of it, that another file than the
    /// request's declares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elsewhere: Option<String>,
    /// Whether a search without the request's file is known not to find the
    /// name either, though another declares `elsewhere`. One that fails leaves
    /// this unset, and is what `next` offers.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub elsewhere_lacks: bool,
}

/// The declaration whose type was asked for the rest of a dotted name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MissedHead {
    pub name: String,
    /// The first declaration that has the most of the rest.
    pub anchor: ReferenceAnchor,
    /// How many declarations have the name, each a symbol of its own. None of
    /// them has the member.
    pub count: usize,
    /// The name as far as it was found: `name`, or `name` and members of it.
    pub found: String,
    /// The segment after that, which its type does not have.
    pub missing: String,
    /// The type of `found` when that is `any`, `unknown` or `never`, which has
    /// no members to find.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_members: Option<String>,
    /// Whether the type of `found` has an index signature that a use of the
    /// member would read.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub indexed: bool,
    /// What a type query (`TypeQuery`) selects the type of `found` by; absent
    /// where nothing does, as of a namespace, which has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<ReferenceQuery>,
    /// Whether `found` is a namespace, which lacks `missing` itself and not by
    /// a type.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub namespace: bool,
    /// Where a searched file declares that namespace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration: Option<ReferenceAnchor>,
}

/// The names that no declaration of the project gives, such as those of a
/// library's members: in the request's file if it has one with them, and
/// otherwise in every searched file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpelledNames {
    /// The request's file, when the names counted are those in it, named as
    /// [`Location::file`] names files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub count: usize,
    /// The first position whose reference query (`ReferenceQuery::At`) finds a
    /// symbol of that name; absent when none does. It is never on a shorthand
    /// property, whose query searches the value instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<ReferenceAnchor>,
    /// How many of the places were asked for a symbol, the first ones that are
    /// no shorthand property, where none of those has one and others were left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tried: Option<usize>,
}

/// The anchor replays this same symbol and reference operation. It may differ
/// from Q2's display anchor, notably for parameter-property modifiers. A
/// shorthand property has none, as [`MemberSuggestion::search`] says, and is where
/// its declaration is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceCandidate {
    pub selector: Option<String>,
    pub file: String,
    pub question: ReferenceBaseline,
    pub declarations: Vec<NamedLocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<ReferenceAnchor>,
    /// The name in a file that selects all that this candidate stands for and
    /// no more, where no position on a declaration does: a position on a name
    /// that is a type and a value selects one of the two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named: Option<ReferenceQuery>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceResult {
    pub operation: ReferenceOperation,
    pub outcome: ReferenceOutcome,
    /// The selected configuration file, in the canonical form of its
    /// directory, which every `Location::file` is relative to.
    pub project: PathBuf,
    /// The request's selection, its file named as `Location::file` names
    /// files, so the echo is the same from any working directory.
    pub selection: ReferenceQuery,
    /// Separate symbols, ordered by their earliest declaration.
    pub groups: Vec<ReferenceGroup>,
    pub filters: ReferenceFilters,
    pub coverage: ReferenceCoverage,
    /// The members with the name, which a lexical search does not look for.
    pub unsearched_members: UnsearchedMembers,
    /// The member that was searched for a name that no declaration, import or
    /// export has, since no other member has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_member: Option<Box<MemberSuggestion>>,
    /// The parts of a dotted name that only some alternatives of a union have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<SomeAlternatives>,
}

/// A member, as `Shape.radius`, that `count` of the `total` alternatives of a
/// union have, and that a use has once it is narrowed to them. `null` and
/// `undefined` are no alternatives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SomeAlternatives {
    /// The name up to and with the member.
    pub name: String,
    pub count: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceOperation {
    References,
}

/// The declarations a selection denotes, following import and export
/// aliases (`Project::definition`), or why nothing was selected. The flat
/// JSON documents are shared by the direct API, CLI and project service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DefinitionAnswer {
    Selected(DefinitionResult),
    Unselected(DefinitionSelection),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionResult {
    pub operation: DefinitionOperation,
    pub outcome: DefinitionOutcome,
    /// As [`ReferenceResult::project`] names it.
    pub project: PathBuf,
    /// As [`ReferenceResult::selection`] echoes it.
    pub selection: ReferenceQuery,
    /// One group per selected symbol, ordered by its first declaration.
    pub groups: Vec<DefinitionGroup>,
}

/// One selected symbol's declarations, as its reference group lists them
/// ([`ReferenceGroup::declarations`]): in location order, including merged
/// declarations outside the searched files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionGroup {
    pub declarations: Vec<NamedLocation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefinitionOperation {
    Definition,
}

/// A definition result lists every selected symbol's declarations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefinitionOutcome {
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefinitionSelection {
    pub operation: DefinitionOperation,
    pub project: PathBuf,
    /// As [`ReferenceResult::selection`] echoes it.
    pub selection: ReferenceQuery,
    #[serde(flatten)]
    pub outcome: DefinitionSelectionFailure,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum DefinitionSelectionFailure {
    /// The position is in no identifier and no member site, or no
    /// declaration, local import, or exported alias is spelled the name.
    NotFound,
    /// The position is a member site, whose member the reference selection
    /// selected: a reference query at the same position (`ReferenceQuery::At`)
    /// searches it and names its declarations. `name` is its decoded name.
    Member { name: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceOutcome {
    Complete,
    Partial,
}

/// The question whose candidate accounting the result describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceBaseline {
    Lexical,
    Member,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceCoverage {
    pub baseline: ReferenceBaseline,
    pub status: ReferenceOutcome,
    pub gaps: Vec<ReferenceGap>,
}

/// A missing module that may hide references, or a candidate whose semantic
/// dependencies could not establish a reference.
/// Resource and internal failures abort a query; they are never coverage gaps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceGap {
    pub reason: ReferenceGapReason,
    pub location: Location,
    pub message: String,
    /// The missing module, of a gap that is an import of one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<MissingModule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub causes: Vec<ReferenceCause>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omitted_causes: Option<usize>,
}

/// What an import looks for and does not find, which imports of the same
/// missing module share, whatever each calls it. Two modules are never one, but
/// some that one file would satisfy are two.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissingModule {
    /// A file, named as [`Location::file`] names files, without an extension
    /// that stands for the others of a TypeScript file.
    Path(String),
    /// A package that is not installed, or what an installed one lacks,
    /// `PACKAGE/SUBPATH`; and a name that is looked for nowhere else, such as
    /// `node:fs`.
    Package(String),
}

impl MissingModule {
    /// The module as an answer in text names it, quoted: `package "NAME"`, or
    /// the file `"PATH"` as `file` names it, and one without a directory as a
    /// relative name.
    pub fn named(&self, file: impl FnOnce(&str) -> String) -> String {
        let quoted = |name: &str| serde_json::to_string(name).expect("text is a JSON string");
        match self {
            Self::Package(name) => format!("package {}", quoted(name)),
            Self::Path(path) => match file(path) {
                path if path.contains('/') => quoted(&path),
                path => quoted(&format!("./{path}")),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceCause {
    pub reason: ReferenceGapReason,
    /// Compiler global dependencies can have no declaration site. The gap's
    /// candidate location must not be substituted for an absent cause site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    pub message: String,
}

/// The shared unsupported/invalid vocabulary. A lexical query has no semantic
/// gaps but those of module objects, whose names only the checker resolves
/// (`ModuleObject`), and `Project::find_references` runs no checker at all.
pub use crate::analysis::SemanticFailureReason as ReferenceGapReason;

/// The members that the searched files declare with one name, as TypeScript's
/// symbols: overloads are one, a static and an instance method two.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnsearchedMembers {
    pub count: usize,
    /// One for each selector of a file, the first member that has it, and one
    /// for each member without a selector.
    pub selectors: Vec<MemberSuggestion>,
}

impl UnsearchedMembers {
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberSuggestion {
    pub file: String,
    /// Absent for a declaration that no outline lists, as one in a type alias,
    /// and when the selector language cannot spell an ancestor's key.
    pub selector: Option<String>,
    /// The member's first declaration, as an outline anchors it.
    pub anchor: ReferenceAnchor,
    /// The position whose reference query (`ReferenceQuery::At`) searches
    /// this member, as a dotted selector naming it alone would: its name, or a
    /// parameter property's first property-producing modifier, since the name
    /// there is its parameter's. Absent for a shorthand property, `{ launch }`:
    /// its name is a use of the value, and only `named` or a position on a use
    /// of the property, as in `api.launch`, searches it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<ReferenceAnchor>,
    /// The dotted name that selects a shorthand property in `file`, through
    /// the type of the object it is in, for the first three without `search`
    /// whose object has a name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceAnchor {
    pub file: String,
    #[serde(flatten)]
    pub position: SourcePosition,
}

/// Every searched occurrence of one underlying symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceGroup {
    /// The symbol's declarations, including merged declarations outside the
    /// searched files.
    pub declarations: Vec<NamedLocation>,
    /// Declarations, uses, and import/export names in the searched files.
    pub occurrences: Vec<Occurrence>,
}

/// A source range in one of the project's files: `file` uses `/`
/// separators relative to the configuration directory; `end` is exclusive.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Location {
    pub file: String,
    pub start: SourcePosition,
    pub end: SourcePosition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedLocation {
    pub name: String,
    pub location: Location,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Occurrence {
    pub name: String,
    pub location: Location,
    pub roles: Vec<Role>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Declaration,
    Use,
    Import,
    Export,
}

pub(crate) mod metadata;
