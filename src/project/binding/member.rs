//! Native early member declaration roles and key domains. Table resolution
//! owns these identities; source locations only attach actual declarations.

use super::ids::DeclId;
use crate::ast::NodeText;
use crate::syntax;
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, Node, NodeId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::project) enum MemberKind {
    Property,
    AutoAccessor,
    Method,
    Getter,
    Setter,
    ParameterProperty,
    Call,
    Construct,
    Index,
    Constructor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum ReservedMember {
    Call,
    New,
    Index,
    Constructor,
}

/// Native internal/private names have a different key domain from exact
/// user strings. Rust cannot represent the native invalid-UTF8 prefix, so a
/// typed partition prevents it from colliding with a legal quoted key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum MemberKey {
    Text(std::sync::Arc<str>),
    NonScalar(Vec<u8>),
    Private(String),
    Reserved(ReservedMember),
    Dynamic,
}

#[derive(Debug)]
pub(super) struct MemberBinding {
    pub(super) owner: DeclId,
    /// `GetContainingClass` for a private name, distinct from the immediate
    /// member-table owner and retained before checker merges.
    pub(super) private_class: Option<DeclId>,
    pub(super) static_member: bool,
    pub(super) key: MemberKey,
    pub(super) optional: bool,
}

/// `getDeclarationName` / `HasDynamicName`: this early binder question keeps
/// signed numeric '+' and '-' spellings. The narrower property-name question
/// which removes unary '+' is a different operation, not this key owner.
pub(super) fn declaration_key(ast: &Ast<'_>, node: &Node<'_>) -> MemberKey {
    let Some(name) = syntax::id(node, "name") else {
        return MemberKey::Reserved(match node.syntax_kind {
            SyntaxKind::Constructor => ReservedMember::Constructor,
            SyntaxKind::CallSignature | SyntaxKind::FunctionType => ReservedMember::Call,
            SyntaxKind::ConstructSignature | SyntaxKind::ConstructorType => ReservedMember::New,
            SyntaxKind::IndexSignature => ReservedMember::Index,
            _ => unreachable!("captured native member has a name or signature role"),
        });
    };
    let name = ast.node(name);
    if name.syntax_kind == SyntaxKind::PrivateIdentifier {
        return MemberKey::Private(
            super::text::exact_text(ast, name)
                .expect("parser private identifiers retain exact scalar text")
                .to_owned(),
        );
    }
    if name.syntax_kind != SyntaxKind::ComputedPropertyName {
        return literal_key(ast, name);
    }
    let expression_id =
        syntax::id(name, "expression").expect("accepted computed property has its expression");
    let expression = ast.node(expression_id);
    if matches!(
        expression.syntax_kind,
        SyntaxKind::StringLiteral
            | SyntaxKind::NoSubstitutionTemplateLiteral
            | SyntaxKind::NumericLiteral
    ) {
        return literal_key(ast, expression);
    }
    if syntax::is_signed_numeric_literal(ast, expression_id)
        && let Some(operand) = syntax::child(ast, expression, "operand")
        && let Some(operator) = syntax::number(expression, "operator")
    {
        let text = super::text::exact_text(ast, operand)
            .expect("numeric literal payload has exact scalar text");
        return MemberKey::Text(
            format!(
                "{}{text}",
                if operator == SyntaxKind::PlusToken.number() {
                    "+"
                } else {
                    "-"
                }
            )
            .into(),
        );
    }
    MemberKey::Dynamic
}

pub(super) fn literal_key(ast: &Ast<'_>, node: &Node<'_>) -> MemberKey {
    if let Some(bytes) = ast.cooked_literal(node) {
        return match std::str::from_utf8(bytes) {
            Ok(text) => MemberKey::Text(text.into()),
            Err(_) => MemberKey::NonScalar(bytes.to_vec()),
        };
    }
    match node.text() {
        Some(NodeText::Text(text)) => MemberKey::Text(text.into()),
        _ => unreachable!("accepted literal member key has its parsed exact payload"),
    }
}

/// The declaration's actual member-name token, the keyword of a default
/// export without a name, or its reserved role token.
/// Computed declarations retain the whole own name span for AST attachment;
/// Q3 key occurrence projection owns its separate literal-token question.
pub(crate) fn declaration_anchor(ast: &Ast<'_>, id: NodeId) -> crate::Span {
    declaration_anchor_worker(ast, id, None).expect("uncontrolled declaration anchor cannot stop")
}

pub(in crate::project) fn declaration_anchor_controlled(
    ast: &Ast<'_>,
    id: NodeId,
    control: &crate::resources::Control,
) -> Result<crate::Span, crate::resources::Stop> {
    declaration_anchor_worker(ast, id, Some(control))
}

fn declaration_anchor_worker(
    ast: &Ast<'_>,
    id: NodeId,
    control: Option<&crate::resources::Control>,
) -> Result<crate::Span, crate::resources::Stop> {
    let node = ast.node(id);
    match (syntax::id(node, "name"), control) {
        (None, _) if exports_without_name(ast, node) => default_keyword_worker(ast, node, control),
        (Some(name), Some(control)) => ast.token_span_controlled(name, control),
        (None, Some(control)) => ast.first_token_span_controlled(id, control),
        (Some(name), None) => Ok(ast.token_span(name)),
        (None, None) => Ok(ast.first_token_span(id)),
    }
}

/// Whether the binder names a declaration without a name `default` or
/// `export=`: an export assignment (`bindExportAssignment`), or a function or
/// class with the `default` modifier (`declareSymbolEx`).
fn exports_without_name<'s>(ast: &Ast<'s>, node: &Node<'s>) -> bool {
    node.syntax_kind == SyntaxKind::ExportAssignment
        || syntax::has_modifier(ast, node, SyntaxKind::DefaultKeyword)
}

/// The anchor of an anonymous export: the `default` keyword, or the `=` of
/// `export =`.
pub(crate) fn default_keyword<'s>(ast: &Ast<'s>, node: &Node<'s>) -> crate::Span {
    default_keyword_worker(ast, node, None).expect("uncontrolled default keyword cannot stop")
}

fn default_keyword_worker<'s>(
    ast: &Ast<'s>,
    node: &Node<'s>,
    control: Option<&crate::resources::Control>,
) -> Result<crate::Span, crate::resources::Stop> {
    if let Some(&modifier) = syntax::ids(node, "modifiers")
        .iter()
        .find(|&&id| ast.node(id).syntax_kind == SyntaxKind::DefaultKeyword)
    {
        return match control {
            Some(control) => ast.token_span_controlled(modifier, control),
            None => Ok(ast.token_span(modifier)),
        };
    }
    let mut lexer = crate::lexer::Lexer::new(ast.source(), node.span.start);
    let mut token = lexer.next_controlled(control)?;
    while token.raw != "export" && token.end < node.span.end {
        token = lexer.next_controlled(control)?;
    }
    let token = lexer.next_controlled(control)?;
    Ok(crate::Span {
        start: token.start,
        end: token.end,
    })
}
