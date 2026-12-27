//! Where the syntax of a file declares names and the members of types: what
//! verifies that a row of an answer still names what is at its position, be it
//! of a member table (`crate::types::TypeRowLabel`) or one that calls its place
//! a declaration (`crate::navigation::LineText::declared`). A catalog lists the
//! declarations of outlines, of which a parameter or a member of a type alias is
//! none.
//!
//! The positions are those of the rows: of a member's row that of the semantic
//! declaration, a name, or for a declaration without one its first token
//! (`declaration_anchor`), of a row of counts where the declared name begins, and of
//! an occurrence where it does within the quotes (`declared_name`).

mod assigned;

use crate::ast::NodeText;
use crate::navigation::{HitRow, LineText};
use crate::project::{declaration_anchor, declared_name, default_keyword};
use crate::syntax;
use crate::syntax_kind::SyntaxKind;
use crate::types::TypeRowLabel;
use crate::{Ast, NodeId, Span, printer};

#[derive(Debug)]
pub(super) struct Members {
    /// The tokens that declare members, in source order.
    members: Vec<(Span, Declares)>,
    /// Every name that is declared, in source order.
    names: Vec<Name>,
}

#[derive(Debug)]
struct Name {
    /// Where the row of its declaration begins, at its quote or bracket.
    written: usize,
    /// Where an occurrence of it begins, within the quotes.
    occurrence: usize,
    name: String,
}

#[derive(Debug)]
enum Declares {
    /// A member whose name is the token.
    Name(String),
    /// One whose name an expression in brackets computes, or one that is no
    /// Unicode text: only its type says what the name is, which a project has
    /// and the syntax has not. So a row of a member whose name was computed there
    /// is taken for the present one after another key took its place: to refuse
    /// each such row would lose those that are right.
    Computed,
    Call,
    Construct,
    Index,
    /// A type parameter, whose constraint may be an alternative.
    Parameter,
}

impl Declares {
    /// Whether a member table may give what this declares the row of `label`.
    fn has(&self, label: &TypeRowLabel) -> bool {
        use TypeRowLabel as Row;
        match (self, label) {
            (Self::Name(declared), Row::Named { name, .. }) => {
                // A private name is printed as it is.
                name == declared && name.starts_with('#')
                    || printer::is_property_name(name, declared)
            }
            (Self::Computed, Row::Named { .. })
            | (Self::Call, Row::Call)
            | (Self::Construct, Row::Construct)
            | (Self::Index, Row::Index { .. })
            | (Self::Parameter, Row::Alternative) => true,
            _ => false,
        }
    }
}

impl Members {
    pub(super) fn new(ast: &Ast<'_>) -> Self {
        let mut parents = vec![None; ast.nodes().len()];
        for id in ast.walk() {
            for child in ast.children(id) {
                parents[child.index()] = Some(id);
            }
        }
        let assigned = assigned::Assigned::new(ast, &parents);
        let mut members = Vec::new();
        let mut names = Vec::new();
        for id in ast.walk() {
            let mut add = |span, declares| members.push((span, declares));
            of_node(ast, id, &mut add);
            if let Some((span, declares)) = assigned.member(id) {
                add(span, declares);
            }
            if let Some(declared) = declared_name(ast, &parents, id) {
                names.push(Name {
                    written: declared.written.start,
                    occurrence: declared.occurrence.start,
                    name: declared.name.into_owned(),
                });
            }
            let node = ast.node(id);
            if node.syntax_kind == SyntaxKind::ExportAssignment
                || syntax::has_modifier(ast, node, SyntaxKind::DefaultKeyword)
            {
                let start = default_keyword(ast, node).start;
                names.push(Name {
                    written: start,
                    occurrence: start,
                    name: "default".into(),
                });
            }
        }
        members.sort_by_key(|(span, _)| span.start);
        names.sort_by_key(|name| name.occurrence);
        Self { members, names }
    }

    /// The members that are declared at exactly `offset`.
    fn at(&self, offset: usize) -> impl Iterator<Item = &Declares> {
        let first = self
            .members
            .partition_point(|(span, _)| span.start < offset);
        let at = self.members[first..].iter();
        at.take_while(move |(span, _)| span.start == offset)
            .map(|(_, declares)| declares)
    }

    /// Whether what `row` says is declared at exactly `offset`.
    pub(super) fn is_row_at(&self, offset: usize, row: &HitRow) -> bool {
        // A selector names a member after what it is in.
        let is_last = |name: &str, declared: &str| {
            let container = name.strip_suffix(declared);
            container.is_some_and(|before| before.is_empty() || before.ends_with('.'))
        };
        let name = row.name.as_ref();
        row.member
            .as_ref()
            .is_some_and(|member| self.is_at(offset, member))
            || name.is_some_and(|name| {
                let mut declared = self.names_at(offset, |name| name.written);
                declared.any(|declared| is_last(name, declared))
            })
    }

    /// Whether what `label` names is declared at exactly `offset`.
    fn is_at(&self, offset: usize, label: &TypeRowLabel) -> bool {
        self.at(offset).any(|declares| declares.has(label))
            || label
                .other_name()
                .is_some_and(|name| self.occurrences_at(offset).any(|declared| declared == name))
    }

    /// The names that are declared where `start` of them is `offset`: both starts
    /// have the order of the text.
    fn names_at(&self, offset: usize, start: fn(&Name) -> usize) -> impl Iterator<Item = &str> {
        let first = self.names.partition_point(|name| start(name) < offset);
        let at = self.names[first..].iter();
        at.take_while(move |name| start(name) == offset)
            .map(|name| &*name.name)
    }

    /// The names that are declared where an occurrence of them begins at
    /// `offset`.
    fn occurrences_at(&self, offset: usize) -> impl Iterator<Item = &str> {
        self.names_at(offset, |name| name.occurrence)
    }

    /// Whether the name that `row` says is declared at exactly `offset`. The
    /// row of a name that is computed there begins at its bracket.
    pub(super) fn is_declared(&self, offset: usize, row: &LineText) -> bool {
        self.occurrences_at(offset).any(|name| row.declares(name))
            || self
                .at(offset)
                .any(|declares| matches!(declares, Declares::Computed))
    }
}

/// What `id` declares, given to `add` with the token that a row begins with.
fn of_node(ast: &Ast<'_>, id: NodeId, add: &mut dyn FnMut(Span, Declares)) {
    use SyntaxKind as K;
    let node = ast.node(id);
    match node.syntax_kind {
        K::CallSignature
        | K::FunctionType
        | K::FunctionDeclaration
        | K::FunctionExpression
        | K::ArrowFunction
        | K::MethodDeclaration
        | K::MethodSignature => add(ast.token_span(id), Declares::Call),
        K::ConstructSignature | K::ConstructorType | K::Constructor => {
            add(ast.token_span(id), Declares::Construct);
        }
        K::IndexSignature => add(declaration_anchor(ast, id), Declares::Index),
        K::TypeParameter => add(declaration_anchor(ast, id), Declares::Parameter),
        K::ExportAssignment => {
            add(
                declaration_anchor(ast, id),
                Declares::Name("default".into()),
            );
        }
        _ => {}
    }
    if matches!(
        node.syntax_kind,
        K::PropertySignature
            | K::PropertyDeclaration
            | K::PropertyAssignment
            | K::ShorthandPropertyAssignment
            | K::MethodSignature
            | K::MethodDeclaration
            | K::GetAccessor
            | K::SetAccessor
            | K::EnumMember
    ) && let Some(name) = syntax::id(node, "name")
    {
        let (span, declares) = named(ast, name);
        add(span, declares);
    }
}

/// The name of a member at its own token: of a computed one, its bracket.
fn named(ast: &Ast<'_>, name: NodeId) -> (Span, Declares) {
    use SyntaxKind as K;
    let node = ast.node(name);
    let literal = syntax::id(node, "expression").filter(|&expression| {
        node.syntax_kind == K::ComputedPropertyName
            && matches!(
                ast.node(expression).syntax_kind,
                K::StringLiteral | K::NoSubstitutionTemplateLiteral | K::NumericLiteral
            )
    });
    let text = match literal {
        Some(literal) => match ast.node(literal).text() {
            Some(NodeText::Text(text)) => Some(text.into()),
            Some(NodeText::Utf16(_)) | None => None,
        },
        None if node.syntax_kind == K::ComputedPropertyName => None,
        None => super::super::name_key(ast, name),
    };
    let declares = text.map_or(Declares::Computed, Declares::Name);
    (ast.token_span(name), declares)
}
