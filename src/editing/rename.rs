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
pub(crate) struct Tokens {
    links: std::collections::BTreeMap<usize, usize>,
    names: std::collections::HashMap<usize, NodeId>,
    shorthand: std::collections::HashSet<NodeId>,
}
impl Tokens {
    pub(crate) fn collect(ast: &Ast<'_>) -> Self {
        let mut tokens = Self::default();
        let source = ast.source();
        if source.contains("{@link") {
            for span in crate::lexer::comment_spans(source, ast.literal_token_spans()) {
                let comment = &source[span.start..span.end];
                if comment.starts_with("/**") {
                    for (offset, name) in crate::lexer::jsdoc::linked_names(comment) {
                        let start = span.start + offset;
                        tokens.links.insert(start, start + name.len());
                    }
                }
            }
        }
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
    pub(crate) fn links(&self) -> impl Iterator<Item = crate::Span> + '_ {
        self.links
            .iter()
            .map(|(&start, &end)| crate::Span { start, end })
    }

    pub(crate) fn identifier(&self, at: usize) -> Result<NodeId, String> {
        let node = self
            .names
            .get(&at)
            .copied()
            .ok_or("expected an identifier at the reference")?;
        if self.shorthand.contains(&node) {
            return Err("expand the shorthand property or binding before renaming it".into());
        }
        Ok(node)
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
        let (span, name, opening) = if let Some(&end) = self.links.get(&at) {
            (
                crate::Span { start: at, end },
                &ast.source()[at..end],
                Opening::Comment {
                    node: ast.root_id(),
                },
            )
        } else {
            let node = self.identifier(at)?;
            let name = ast
                .identifier_name(node)
                .ok_or("expected a named identifier")?;
            (
                ast.token_span(node),
                name,
                Opening::Identifier {
                    node,
                    name: request.fragment.into(),
                },
            )
        };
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
        Ok((
            site,
            opening,
            seam::splice(span, request.fragment.into(), request.edit),
        ))
    }
}
