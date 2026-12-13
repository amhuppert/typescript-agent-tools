//! The compiler's distinct optional-chain syntax questions share exact kinds,
//! flags and parent roles. Flow consumers do not reconstruct these decisions.

use super::id;
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, NodeId};

/// TypeScript `IsOptionalChain`: the flag alone does not establish a chain.
pub(crate) fn is_optional_chain(ast: &Ast<'_>, node: NodeId) -> bool {
    let node = ast.node(node);
    node.flags & crate::compiler::node::OPTIONAL_CHAIN != 0
        && matches!(
            node.syntax_kind,
            SyntaxKind::PropertyAccessExpression
                | SyntaxKind::ElementAccessExpression
                | SyntaxKind::CallExpression
                | SyntaxKind::NonNullExpression
        )
}

/// TypeScript `checkGrammarTaggedTemplateChain` (TS1358): a tagged template
/// after `?.` or inside an optional chain, which JavaScript cannot parse.
/// Unlike `IsOptionalChain`, the flag alone decides here.
pub(crate) fn is_tagged_template_chain(ast: &Ast<'_>, node: NodeId) -> bool {
    let tagged = ast.node(node);
    tagged.syntax_kind == SyntaxKind::TaggedTemplateExpression
        && (id(tagged, "questionDotToken").is_some()
            || tagged.flags & crate::compiler::node::OPTIONAL_CHAIN != 0)
}

/// TypeScript `IsOptionalChainRoot`: a NonNull chain is never a root.
pub(crate) fn is_optional_chain_root(ast: &Ast<'_>, node: NodeId) -> bool {
    is_optional_chain(ast, node)
        && ast.node(node).syntax_kind != SyntaxKind::NonNullExpression
        && id(ast.node(node), "questionDotToken").is_some()
}

/// TypeScript `IsOutermostOptionalChain`: new roots, non-chain parents and
/// arguments end the current expression; ordinary receiver continuation does not.
pub(crate) fn is_outermost_optional_chain(
    ast: &Ast<'_>,
    node: NodeId,
    parent: Option<NodeId>,
) -> bool {
    parent.is_none_or(|parent| {
        !is_optional_chain(ast, parent)
            || is_optional_chain_root(ast, parent)
            || id(ast.node(parent), "expression") != Some(node)
    })
}

/// TypeScript `IsExpressionOfOptionalChainRoot` asks about the receiver of a
/// root, rather than whether the receiver itself is an optional-chain root.
pub(crate) fn is_expression_of_optional_chain_root(
    ast: &Ast<'_>,
    node: NodeId,
    parent: Option<NodeId>,
) -> bool {
    parent.is_some_and(|parent| {
        is_optional_chain_root(ast, parent) && id(ast.node(parent), "expression") == Some(node)
    })
}

/// ECMA-262 ChainEvaluation / TypeScript IsOptionalChainRoot: the receivers
/// guarded by ?. on this chain, not on a parenthesized receiver's separate
/// chain. NonNull chain wrappers preserve continuation; parentheses stop it.
pub(crate) fn optional_chain_guards(ast: &Ast<'_>, mut node: NodeId) -> Vec<NodeId> {
    let mut guards = Vec::new();
    while is_optional_chain(ast, node) {
        let Some(receiver) = id(ast.node(node), "expression") else {
            break;
        };
        if is_optional_chain_root(ast, node) {
            guards.push(receiver);
        }
        node = receiver;
    }
    guards
}
