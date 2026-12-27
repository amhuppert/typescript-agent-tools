//! Syntax for `getIntrinsicTagSymbol`. Evaluation owns the `JSX` namespace
//! the tag's file selects and the member it gives the tag.

use super::super::inputs::CheckerInputs;
use super::super::model::DemandError;
use crate::NodeId;
use crate::ast::Ast;
use crate::project::sources::FileId;
use crate::syntax;
use crate::syntax_kind::SyntaxKind as K;

/// An intrinsic tag: `summary` of `<summary>`, `<summary />` or `</summary>`.
pub(in crate::project::semantic) struct IntrinsicTag {
    pub(in crate::project::semantic) name: String,
    pub(in crate::project::semantic) file: FileId,
    /// The kind and node span of the element's opening tag, by which binding
    /// retains its lookup scope. A closing tag is written in the same scope.
    pub(in crate::project::semantic) opening: (K, crate::Span),
}

/// `IsJsxTagName` and `isJsxIntrinsicTagName` of the identifier `id`.
pub(super) fn intrinsic_tag(
    inputs: CheckerInputs<'_>,
    ast: &Ast<'_>,
    parents: &[Option<NodeId>],
    file: FileId,
    id: NodeId,
) -> Result<Option<IntrinsicTag>, DemandError> {
    if !syntax::is_jsx_tag_name(ast, parents, id) {
        return Ok(None);
    }
    let name = super::reference_imports::exact_text(inputs, file, ast, id)?;
    if !crate::project::program::jsx::intrinsic_name(&name) {
        return Ok(None);
    }
    let opening = parents[id.index()]
        .and_then(|tag| match ast.node(tag).syntax_kind {
            K::JsxClosingElement => parents[tag.index()]
                .and_then(|element| syntax::id(ast.node(element), "openingElement")),
            _ => Some(tag),
        })
        .ok_or_else(|| super::super::internal("JSX closing tag lacks its element's opening tag"))?;
    let opening = ast.node(opening);
    Ok(Some(IntrinsicTag {
        name,
        file,
        opening: (opening.syntax_kind, opening.span),
    }))
}
