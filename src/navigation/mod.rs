//! Declaration navigation: an outline of a file's declaration sites and the
//! exact source of one selected declaration, for one named file
//! (`outline_file`, `show_file`) or a project's searched files
//! (`Project::outline`, `Project::show`, and `ProjectRequest`); and, for one
//! named file only, its test view (`test_outline_file`).
//!
//! ```no_run
//! use std::path::Path;
//! use typescript_parser::navigation::{self, Selector, ShowOutcome};
//!
//! let outline = navigation::outline_file(Path::new("src/host.ts"))?;
//! for entry in &outline.entries {
//!     println!("{} {} {}", entry.depth, entry.kind, entry.label);
//! }
//! let shown = navigation::show_file(
//!     Path::new("src/host.ts"),
//!     &Selector::Name("createRunHost.start".into()),
//! )?;
//! if let ShowOutcome::Found(found) = shown.outcome {
//!     print!("{}", found.source);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Every operation uses one declaration catalog per file: entries are
//! syntax sites, not merged symbols, so overloads, merged interfaces, and two
//! blocks of one namespace are separate entries. Projection (`projection`)
//! owns which syntax is a declaration, its kind, name, containment, ranges, and
//! signature; the catalog (`catalog`) owns selection and pairs its records
//! with the captured source they describe; `file` owns the complete file
//! operation, from reading the file to its parsing policy; `line` owns what
//! a whole line selects; `hit` when several hits of a search are one
//! selection, and whether each is still on its line; `one_line` how a row writes a
//! text with line breaks; `directory` owns which files a directory stands for;
//! `revision` what a file was at a commit, for which the file is read as it is on
//! disk; `git` how git is run for both; `recovery` owns when a read that selects no one
//! declaration gives source all the same. The test view is
//! no declaration catalog: `test_outline` owns which statements are test
//! calls, a question TypeScript does not ask, and answers from the syntax
//! tree. See `docs/navigation.md` for the contract and its differences from
//! TypeScript's document symbols.

mod catalog;
mod directory;
mod file;
mod git;
mod hit;
mod line;
pub(crate) use line::leading_start;
mod names;
mod needle;
mod one_line;
mod projection;
mod recovery;
mod revision;
mod signature;
mod test_outline;

/// Exact navigation identity for edits that bind an import or a property.
pub(crate) fn name_key(ast: &crate::Ast<'_>, name: crate::NodeId) -> Option<String> {
    names::declared(ast, name).key
}

pub(crate) use catalog::{
    Catalog, Index, Reads, SelectedSite, SiteSyntax, Syntax, outcome, shared_words,
};
pub(crate) use directory::path_order;
pub use directory::{Changes, DirectoryFiles, changed_files, directory_files};
pub use file::{
    FileAnswer, FileQuestion, answer_files, hits_in_file, outline_file, outline_file_at, show_file,
    show_file_lines, show_files, test_outline_file,
};
pub(crate) use hit::gone;
pub use hit::{FileHits, Hit, HitRow, HitSelection, LineText};
pub(crate) use names::written;
pub use needle::Needle;
pub use one_line::{on_one_line, push_on_one_line};
pub use recovery::{DeclarationSource, LineFilter, UNSELECTED_LINES};
pub(crate) use recovery::{Listed, sources};
pub use revision::{Revision, is_absent_at_commit};
pub use test_outline::TestPath;
pub(crate) use test_outline::test_call;

use crate::analysis::{InputError, InputErrorKind, QueryError};
use crate::input::{Case, InputKind};
use crate::source::PositionError;
use crate::source::SourcePosition;
use crate::syntax_kind::SyntaxKind;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};

/// The syntax family of a declaration site. Text and JSON output share this
/// one vocabulary; a function-valued variable is still a `Variable`, and a
/// class arrow field or object property is still a `Property`. A statement
/// site, which `--at` selects on a statement's first token when no outline
/// entry is there, is a `Statement`, whatever its syntax.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Function,
    Variable,
    Class,
    Interface,
    Type,
    Enum,
    Namespace,
    /// `declare module "m"` and `declare global`.
    Module,
    Method,
    Accessor,
    Constructor,
    /// Call, construct, and index signatures.
    Signature,
    Property,
    EnumMember,
    Import,
    Export,
    /// A statement site: never an outline entry.
    Statement,
}

impl Kind {
    /// The kind of a declaration its syntax alone decides: of every one except
    /// modules, import clauses, and exports. A parameter is the property that
    /// one with a modifier declares.
    pub(crate) fn of_syntax(syntax: SyntaxKind) -> Option<Self> {
        use SyntaxKind::*;
        Some(match syntax {
            FunctionDeclaration | FunctionExpression | ArrowFunction => Self::Function,
            ClassDeclaration | ClassExpression => Self::Class,
            InterfaceDeclaration => Self::Interface,
            EnumDeclaration => Self::Enum,
            EnumMember => Self::EnumMember,
            TypeAliasDeclaration => Self::Type,
            MethodDeclaration | MethodSignature => Self::Method,
            GetAccessor | SetAccessor => Self::Accessor,
            Constructor => Self::Constructor,
            CallSignature | ConstructSignature | IndexSignature => Self::Signature,
            PropertySignature | PropertyDeclaration | PropertyAssignment | Parameter => {
                Self::Property
            }
            VariableDeclaration | BindingElement => Self::Variable,
            ImportEqualsDeclaration => Self::Import,
            _ => return None,
        })
    }

    /// The spelling text and JSON output use.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Variable => "variable",
            Self::Class => "class",
            Self::Interface => "interface",
            Self::Type => "type",
            Self::Enum => "enum",
            Self::Namespace => "namespace",
            Self::Module => "module",
            Self::Method => "method",
            Self::Accessor => "accessor",
            Self::Constructor => "constructor",
            Self::Signature => "signature",
            Self::Property => "property",
            Self::EnumMember => "enum_member",
            Self::Import => "import",
            Self::Export => "export",
            Self::Statement => "statement",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A source range with one-based lines and UTF-16 columns; `end` is exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRange {
    pub start: SourcePosition,
    pub end: SourcePosition,
}

/// One declaration site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declaration {
    /// Presentation: the declared name as written (identifiers decoded,
    /// string names quoted and escaped losslessly), or the label the catalog
    /// gives an unnamed site, such as `default` or `describe('x') callback`.
    /// Never truncated, and never a lookup identity. A statement site has no
    /// name, so its label is its statement's text without a final `;`,
    /// rendered and abbreviated as a signature is, from its start.
    pub label: String,
    /// The exact declared name `--name` matches: a decoded identifier or
    /// private name, an exactly representable string name, or a numeric
    /// name's normalized text; a dotted namespace joins its segments. Absent
    /// for computed names, names with an unpaired surrogate, unnamed sites,
    /// statement sites, a default import's name, and an import or export
    /// specifier that does not rename, which TypeScript's project-wide name
    /// search does not count as declarations; all remain selectable by
    /// position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The qualified name selecting this site by containment: the keys of
    /// its keyed ancestors and its own key, joined with `.`, present exactly
    /// when `--name` can spell it, that is, when every segment is non-empty
    /// and contains no `.`. It may select other sites too, such as
    /// overloads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    pub kind: Kind,
    /// Where `--at` selects this site: its name token, the first segment of a
    /// dotted namespace, or the first token of an unnamed site or of a
    /// statement site.
    pub anchor: SourcePosition,
    /// The declaration's source, from its first token, including decorators
    /// and modifiers, through its last token. A variable binding's range is
    /// its variable statement, and an import or export specifier's range is
    /// its whole import or export declaration.
    pub range: SourceRange,
    /// The written header on one line, without inferred types: whitespace
    /// and comments between tokens collapse to one space, nested bodies and
    /// long text abbreviate with `…`, and tokens are never altered. Absent
    /// where the label says more, such as callbacks, bindings in a pattern,
    /// import or export specifiers, and statement sites.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Containment level: 1 for a declaration with no enclosing declaration.
    pub depth: usize,
}

/// A file's complete declaration hierarchy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outline {
    /// The base of every `file` in a project result: the selected
    /// configuration file, in the canonical form of its directory, as
    /// `ReferenceResult::project` names it. Absent for file navigation.
    pub project: Option<PathBuf>,
    /// The navigated file: in a project, its `/`-separated path relative to
    /// the configuration directory, as `references::Location::file` gives
    /// it; in file navigation, its absolute path.
    pub file: String,
    /// Every declaration in source order; each entry's children follow it
    /// with greater `depth`. Display depth is a presentation choice.
    pub entries: Vec<Declaration>,
    /// Sparse byte ranges in each entry's signature or callback label.
    /// Carried only on outline replies, never in the project index or plans.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    literals: Vec<(usize, Vec<std::ops::Range<usize>>)>,
    /// Each entry's own name in its signature or label, carried as
    /// `literals` are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    names: Vec<Option<std::ops::Range<usize>>>,
    /// Sparse, by entry: what an import or a re-export names after `from`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    modules: Vec<(usize, String)>,
    /// Sparse, by entry: the exact text of its module where the literal in
    /// `modules` escapes some of it, unless the literal stands for it
    /// (`module_name`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    module_names: Vec<(usize, String)>,
    /// Sparse, by entry: its `position` where that is not its anchor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    positions: Vec<(usize, SourcePosition)>,
    /// The entries the file exports, ascending (`exported`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    exports: Vec<usize>,
    /// The entries whose `selector` selects others of the file too, such as
    /// overloads, ascending.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    shared: Vec<usize>,
}

impl Outline {
    /// Literal byte ranges in this entry's signature, or in its label
    /// when it has no signature. Declared labels are never previews.
    pub fn literal_ranges(&self, index: usize) -> &[std::ops::Range<usize>] {
        match self.literals.binary_search_by_key(&index, |row| row.0) {
            Ok(at) => &self.literals[at].1,
            Err(_) => &[],
        }
    }

    /// The bytes of the declared name in this entry's signature, or in its
    /// label when it has no signature. `None` for an entry whose own syntax
    /// declares no name, such as a callback, a constructor, `export =`, or a
    /// function that only the assignment around it names.
    pub fn name_range(&self, index: usize) -> Option<std::ops::Range<usize>> {
        self.names.get(index).cloned().flatten()
    }

    /// Where every operation finds what this entry declares: its anchor,
    /// except for a parameter property, whose anchor finds the parameter and
    /// whose first modifier finds the member, and for `namespace A.B`, whose
    /// anchor finds `A` and whose last segment finds the entry.
    pub fn position(&self, index: usize) -> SourcePosition {
        match self.positions.binary_search_by_key(&index, |row| row.0) {
            Ok(at) => self.positions[at].1,
            Err(_) => self.entries[index].anchor,
        }
    }

    /// Whether the file itself exports this entry: its declaration has an
    /// `export` modifier, an `export { … }` or `export default` of the module
    /// it is in lists its name, or it is an export itself. Read from syntax
    /// alone, so an assignment to `module.exports` exports nothing, and a
    /// member of an exported declaration is not exported.
    pub fn exported(&self, index: usize) -> bool {
        self.exports.binary_search(&index).is_ok()
    }

    /// The name that selects this entry and no other of the file: its
    /// `selector`, unless another entry's qualified name ends with it too.
    pub fn unique_name(&self, index: usize) -> Option<&str> {
        let name = self.entries[index].selector.as_deref()?;
        self.shared.binary_search(&index).is_err().then_some(name)
    }

    /// The module this entry is imported or re-exported from, as a string
    /// literal in double quotes. `None` for every other entry, such as a
    /// name of `export { … }` without `from`.
    pub fn module(&self, index: usize) -> Option<&str> {
        let at = self.modules.binary_search_by_key(&index, |row| row.0);
        at.ok().map(|at| &*self.modules[at].1)
    }

    /// The exact name of that module. One that is not Unicode has none, and
    /// is given as its literal, quotes included, as a declared name is. So is
    /// one that begins with a quote, which would otherwise read as such a
    /// literal: distinct modules keep distinct names.
    pub fn module_name(&self, index: usize) -> Option<&str> {
        let literal = self.module(index)?;
        let exact = self.module_names.binary_search_by_key(&index, |row| row.0);
        Some(match exact {
            Ok(at) => &self.module_names[at].1,
            Err(_) if literal.contains('\\') => literal,
            Err(_) => &literal[1..literal.len() - 1],
        })
    }
}

/// A test file's test calls, the test view (`test_outline_file`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestOutline {
    /// The file's absolute path, as file navigation names it.
    pub file: String,
    /// Every test call in source order; each entry's children follow it
    /// with greater `depth`.
    pub entries: Vec<TestEntry>,
}

/// One test call: an expression statement calling a hook or a test chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestEntry {
    /// The start of the statement's first token, its root or hook
    /// identifier, where `--at` selects the statement as a statement site.
    pub anchor: SourcePosition,
    /// The hook's name, or the chain's root and each modifier after a `.`,
    /// with `()` after a called modifier, in decoded names: `it.each()`.
    pub call: String,
    /// One lossless step of the hierarchical selector.
    pub segment: String,
    /// A test chain's first argument as written, without line breaks:
    /// `"adds %i"` or `Widget.name`. Absent for a hook and for a call
    /// without arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Containment level: 1 for a test call inside no other test call's
    /// statement.
    pub depth: usize,
}

/// A read-only name selection. Edits still take a plain string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameSelector {
    pub name: String,
    #[serde(flatten)]
    pub filter: NameFilter,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub top_level: bool,
}

impl From<&str> for NameSelector {
    fn from(name: &str) -> Self {
        name.to_owned().into()
    }
}

impl From<String> for NameSelector {
    fn from(name: String) -> Self {
        Self {
            name,
            filter: NameFilter::default(),
        }
    }
}

/// What `show` selects: an exact name, optionally qualified by containment
/// (`a.b.c`), or the anchor or name token at a position, or, where there is
/// none, the statement whose first token is there; or a whole line. A file
/// read also accepts the complete path of a test statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Selector {
    At(SourcePosition),
    /// A file-only selector from the test outline.
    TestPath(TestPath),
    /// A one-based line, as a text search prints one: the smallest
    /// declaration, test or hook of several lines around it, or without one
    /// its own (`line`).
    Line(usize),
    #[serde(untagged)]
    Name(NameSelector),
}

/// What `show` selects in a project: declarations matching a name in every
/// searched file or in one of them, or the declaration named or anchored at
/// a position in one searched file. Relative paths use the current working
/// directory and are matched lexically, as reference queries match them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShowQuery<N = String> {
    /// `Selector::Name` across the searched files, or only in `file`.
    Name { name: N, file: Option<PathBuf> },
    /// `Selector::At` in `file`.
    At {
        file: PathBuf,
        position: SourcePosition,
    },
}

/// A `ShowQuery` and the lines its reader asked for, which decide whether a
/// query that selects no one declaration gives source (`Show::sources`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowRequest {
    pub query: ShowQuery<NameSelector>,
    #[serde(default)]
    pub lines: LineFilter,
}

impl From<ShowQuery<NameSelector>> for ShowRequest {
    fn from(query: ShowQuery<NameSelector>) -> Self {
        Self {
            query,
            lines: LineFilter::default(),
        }
    }
}

/// One file selection in a batch. A failure still identifies the
/// selector and file that produced it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileShow {
    pub file: PathBuf,
    pub selector: Selector,
    pub result: Result<Show, crate::analysis::AnalysisError>,
}

/// A selection result. Ambiguity and absence are outcomes, not errors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Show {
    /// The base of every file in a project result, as in `Outline::project`;
    /// absent for file navigation.
    pub project: Option<PathBuf>,
    /// The file the selection searched, in `Outline::file`'s form, or absent
    /// when a name searched every file of a project.
    pub file: Option<String>,
    pub query: Selector,
    pub outcome: ShowOutcome,
    /// Exact alternative sites for a missed position or line. Never selected
    /// implicitly.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<Candidate>,
    /// The declarations of `file` whose names are close to a missed name, at
    /// most three, the closest kind first. Never selected implicitly.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub close: Vec<CloseName>,
    /// The longest part of a missed dotted name, before its last segment, that
    /// a declaration of the project has, or an import of `file`. The rest may be
    /// a member of its type, which a reference search asks for and this does
    /// not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<String>,
    /// What a reader would be shown next, where that is short
    /// (`UNSELECTED_LINES`): the source of each ambiguous candidate, in
    /// their order, or only that of the declaration that contains a missed
    /// position or line, which is the last of `suggestions`. Empty
    /// otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<DeclarationSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShowOutcome {
    /// Exactly one declaration matched.
    Found(Box<Found>),
    /// Several matched, ordered by file and then source position; none is
    /// chosen.
    Ambiguous(Vec<Candidate>),
    /// None matched. A name that missed one named file lists that file's
    /// import and export specifiers that spell the name without declaring
    /// it, in source order; any other miss lists none.
    NotFound { specifiers: Vec<Specifier> },
}

/// An import or export specifier of the searched file that spells a name
/// without declaring it, which `--name` therefore cannot select: its
/// catalog entry has kind `import` or `export`, no key, and an identifier
/// name decoded exactly to the name, as `import { a } from "m"`, a default
/// import, or `export { a }` has. Matched by syntax alone: what it denotes
/// is a definition's answer at its anchor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Specifier {
    /// `Import` or `Export`, the entry's kind.
    pub kind: Kind,
    /// The exact decoded module specifier, absent on a local export.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<String>,
    /// The start of the specifier's name token, in the searched file.
    pub anchor: SourcePosition,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    /// The declaration's file, in `Outline::file`'s form.
    pub file: String,
    pub declaration: Declaration,
    /// The exact source slice of `declaration.range`.
    pub source: String,
    /// The `selector` of each declaration around it that has one, the nearest
    /// first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enclosing: Vec<String>,
    /// What its text uses, where that was asked for (`LineFilter::uses`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<Used>,
}

/// What the text of a declaration uses that is declared outside it, by the
/// names that it reads. What it reads of a value after a `.` needs types and
/// is none of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Used {
    /// Each once, in the order of its first use.
    pub declarations: Vec<UsedDeclaration>,
    /// The names that nothing declares, in the order of their first uses:
    /// nothing in the file, or in a project nothing at all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub undeclared: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsedDeclaration {
    /// The part of the outline of its file that its row is made of: its entry
    /// is the last, below those of the declarations around it.
    pub outline: Outline,
    /// Whether it is an import that leads nowhere in the project.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unresolved: bool,
}

impl Show {
    /// Add what each declaration whose source it gives uses, where `filter` asks
    /// for that: `used` finds it for the one at an index, that of its candidate
    /// or 0, by its range and its source.
    pub(crate) fn with_used(
        mut self,
        filter: &LineFilter,
        mut used: impl FnMut(usize, SourceRange, &str) -> Result<Used, crate::analysis::AnalysisError>,
    ) -> Result<Self, crate::analysis::AnalysisError> {
        if !filter.uses {
            return Ok(self);
        }
        if let ShowOutcome::Found(found) = &mut self.outcome {
            found.used = Some(used(0, found.declaration.range, &found.source)?);
        }
        for (index, listed) in self.sources.iter_mut().enumerate() {
            listed.used = Some(used(index, listed.range, &listed.source)?);
        }
        Ok(self)
    }
}

impl Found {
    /// Original file numbers and byte ranges into this declaration's
    /// source, excluding the line breaks.
    pub fn line_ranges(&self) -> impl Iterator<Item = (usize, std::ops::Range<usize>)> {
        let first = self.declaration.range.start.line;
        crate::source::line_ranges(&self.source)
            .enumerate()
            .map(move |(index, range)| (first + index, range))
    }

    /// The source split at ECMAScript line breaks, each part with its original
    /// one-based line number and without its line break.
    pub fn lines(&self) -> impl Iterator<Item = (usize, &str)> {
        self.line_ranges()
            .map(|(line, range)| (line, &self.source[range]))
    }
}

/// An ambiguous match, with an anchor that selects it with `--at` in its
/// file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    /// The candidate's file, in `Outline::file`'s form.
    pub file: String,
    pub label: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    pub anchor: SourcePosition,
}

/// A declaration whose name is close to one that its file does not declare.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseName {
    pub candidate: Candidate,
    /// Whether the candidate's selector selects it alone in its file. Its
    /// anchor always does.
    pub unique: bool,
}

/// Whether navigation reads a file of this name: one with a TypeScript or
/// JavaScript extension, under the file system's case policy.
pub fn is_input_name(name: &str) -> bool {
    match InputKind::of(name, Case::detect()) {
        InputKind::TypeScript | InputKind::JavaScript => true,
        InputKind::Json | InputKind::Other => false,
    }
}

/// The failure of a path that cannot be read.
fn unreadable(path: &Path, message: &str) -> InputError {
    InputError {
        kind: InputErrorKind::Io,
        message: message.to_owned(),
        path: Some(path.to_path_buf()),
        position: None,
    }
}

/// The failure for navigating a program input that is not TypeScript, such
/// as a JSON module, whether a file or a project names it.
pub(crate) fn not_navigation_input(kind: InputKind, path: &Path) -> InputError {
    InputError {
        kind: InputErrorKind::Unsupported,
        message: format!("{} files are not navigation input", kind.label()),
        path: Some(path.to_path_buf()),
        position: None,
    }
}

/// The failure for a selector's position that addresses no position in
/// `file`, named as the request named it.
pub(crate) fn invalid_position(
    error: PositionError,
    file: &Path,
    selector: &Selector,
) -> QueryError {
    let position = match selector {
        Selector::At(position) => Some(*position),
        Selector::Line(line) => Some(SourcePosition {
            line: *line,
            column: 1,
        }),
        Selector::Name(_) | Selector::TestPath(_) => None,
    };
    QueryError::invalid_position(error, file, position)
}
