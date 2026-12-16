//! Each expansion replaces one reference token. The composed tree must
//! contain the same identifier in the same syntactic position. The project
//! check separately verifies that it still binds to the chosen declaration.
use super::{
    policy::Opening,
    prepare::Request,
    seam::{self, Seam},
};
use crate::navigation::{Declaration, Kind, Selector, SourceRange};
use crate::source::SourceText;
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId};

/// Require a plain binding identifier valid in strict mode, including
/// during saved-plan replay (TypeScript checkStrictModeEvalOrArguments).
pub(crate) fn valid_name(name: &str) -> bool {
    use crate::lexer::{IdentifierClass, identifier_class, is_identifier_text};
    is_identifier_text(name)
        && matches!(identifier_class(name), IdentifierClass::Identifier)
        && !matches!(name, "eval" | "arguments")
}

/// Index the selected file once even when it has many references.
#[derive(Default)]
pub(super) struct Tokens {
    names: std::collections::HashMap<usize, NodeId>,
    shorthand: std::collections::HashSet<NodeId>,
}
impl Tokens {
    pub(super) fn collect(ast: &Ast<'_>) -> Self {
        let mut tokens = Self::default();
        for id in ast.source_walk() {
            let node = ast.node(id);
            if node.syntax_kind == K::Identifier {
                tokens.names.insert(ast.token_span(id).start, id);
            }
            if node.syntax_kind == K::ShorthandPropertyAssignment
                && let Some(name) = crate::syntax::id(node, "name")
            {
                tokens.shorthand.insert(name);
            }
            if node.syntax_kind == K::ObjectBindingPattern {
                for &element in crate::syntax::ids(node, "elements") {
                    let member = ast.node(element);
                    if crate::syntax::id(member, "propertyName").is_none()
                        && crate::syntax::id(member, "dotDotDotToken").is_none()
                        && let Some(name) = crate::syntax::id(member, "name")
                    {
                        tokens.shorthand.insert(name);
                    }
                }
            }
        }
        tokens
    }
    pub(super) fn plan(
        &self,
        ast: &Ast<'_>,
        source: &SourceText,
        request: &Request<'_>,
    ) -> Result<(Declaration, Opening, Seam), String> {
        if !valid_name(request.fragment) {
            return Err("give a non-keyword identifier valid in strict mode".into());
        }
        let Selector::At(anchor) = request.selector else {
            return Err("expected a reference position".into());
        };
        let at = source
            .offset(anchor)
            .map_err(|_| "reference outside the captured file")?;
        let identifier = self.names.get(&at).copied();
        if identifier.is_some_and(|id| self.shorthand.contains(&id)) {
            return Err("expand the shorthand property or binding before renaming it".into());
        }
        let node = identifier.ok_or("expected an identifier at the reference")?;
        let span = ast.token_span(node);
        let name = ast
            .identifier_name(node)
            .ok_or("expected a named identifier")?;
        let site = Declaration {
            label: name.into(),
            kind: Kind::Statement,
            key: None,
            selector: None,
            anchor,
            range: SourceRange {
                start: anchor,
                end: source.position(span.end),
            },
            signature: None,
            depth: 1,
        };
        let opening = Opening::Identifier {
            node,
            name: request.fragment.into(),
        };
        Ok((
            site,
            opening,
            seam::splice(span, request.fragment.into(), request.edit),
        ))
    }
}
