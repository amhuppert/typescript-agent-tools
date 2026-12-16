//! Select one literal under the named owner, then one key inside it.
//! Never search descendants for a matching shape. Two literals in a call
//! or a computed key would make that choice depend on runtime values.
use super::{
    Operation, RejectionKind,
    policy::Opening,
    seam::{self, Seam},
};
use crate::analysis::Parser;
use crate::navigation::{SiteSyntax, name_key};
use crate::syntax::{id, ids, skip_outer_expressions};
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId};
use std::collections::BTreeMap;

type Failure = (RejectionKind, String);
fn unsupported(reason: &str) -> Failure {
    (RejectionKind::UnsupportedSite, reason.to_owned())
}

fn owner(ast: &Ast<'_>, node: NodeId) -> Option<(NodeId, &'static str)> {
    let declaration = ast.node(node);
    match declaration.syntax_kind {
        K::InterfaceDeclaration => Some((node, "members")),
        K::TypeAliasDeclaration => {
            let target = id(declaration, "type")?;
            (ast.node(target).syntax_kind == K::TypeLiteral).then_some((target, "members"))
        }
        _ => {
            let init = skip_outer_expressions(ast, id(declaration, "initializer")?);
            let literal = match ast.node(init).syntax_kind {
                K::ObjectLiteralExpression => init,
                K::CallExpression => {
                    let mut candidates = ids(ast.node(init), "arguments")
                        .iter()
                        .map(|&arg| skip_outer_expressions(ast, arg))
                        .filter(|&arg| ast.node(arg).syntax_kind == K::ObjectLiteralExpression);
                    let only = candidates.next()?;
                    if candidates.next().is_some() {
                        return None;
                    }
                    only
                }
                _ => return None,
            };
            Some((literal, "properties"))
        }
    }
}

fn key(ast: &Ast<'_>, item: NodeId) -> Result<String, Failure> {
    id(ast.node(item), "name")
        .and_then(|name| name_key(ast, name))
        .ok_or_else(|| {
            unsupported("member names must be static and exact, with no spreads or computed keys")
        })
}

struct Member {
    key: String,
    kind: K,
    end: usize,
}

fn member(
    parser: &Parser,
    file: &str,
    fragment: &str,
    object: bool,
    flags: u32,
) -> Result<Member, Failure> {
    // Inherit the enclosing await/yield grammar for object values. The
    // final file parse still decides whether a member fits its actual site.
    use crate::compiler::node::{AWAIT_CONTEXT, YIELD_CONTEXT};
    let (prefix, suffix) = if object {
        let asynchronous = if flags & AWAIT_CONTEXT != 0 {
            "async "
        } else {
            ""
        };
        let generator = if flags & YIELD_CONTEXT != 0 { "*" } else { "" };
        (
            format!("{asynchronous}function{generator} f(){{const o={{\n"),
            "\n};}",
        )
    } else {
        ("interface T {\n".to_owned(), "\n}")
    };
    let wrapper = format!("{prefix}{fragment}{suffix}");
    let ast = parser.parse(&wrapper, file).map_err(|error| {
        (
            if crate::parser::exhaustion(&error) {
                RejectionKind::ResourceLimit
            } else {
                RejectionKind::Syntax
            },
            format!("invalid member: {error}"),
        )
    })?;
    let invalid = || unsupported("give one complete named member");
    let [statement] = ids(ast.root(), "statements") else {
        return Err(invalid());
    };
    let declaration = if object {
        let body = id(ast.node(*statement), "body").ok_or_else(invalid)?;
        let [variable] = ids(ast.node(body), "statements") else {
            return Err(invalid());
        };
        let list = id(ast.node(*variable), "declarationList").ok_or_else(invalid)?;
        let [var] = ids(ast.node(list), "declarations") else {
            return Err(invalid());
        };
        *var
    } else {
        *statement
    };
    let (container, field) = owner(&ast, declaration).ok_or_else(invalid)?;
    let [item] = ids(ast.node(container), field) else {
        return Err(invalid());
    };
    let end = ast
        .node(*item)
        .span
        .end
        .checked_sub(prefix.len())
        .filter(|&end| end <= fragment.len())
        .ok_or_else(invalid)?;
    Ok(Member {
        key: key(&ast, *item)?,
        kind: ast.node(*item).syntax_kind,
        end,
    })
}

pub(super) fn plan(
    parser: &Parser,
    ast: &Ast<'_>,
    site: SiteSyntax,
    file: &str,
    request: &super::prepare::Request<'_>,
) -> Result<(Opening, Seam), Failure> {
    let (operation, fragment, edit) = (request.operation, request.fragment, request.edit);
    let (container,field)=owner(ast,site.node).ok_or_else(||{
        unsupported("select an object literal binding, a call with one object literal, an interface or an object type alias")
    })?;
    let object = field == "properties";
    let items = ids(ast.node(container), field);
    let mut keys = BTreeMap::new();
    for (index, &item) in items.iter().enumerate() {
        if keys.insert(key(ast, item)?, index).is_some() {
            return Err(unsupported("the owner has duplicate keys"));
        }
    }
    let parsed = if operation == Operation::DeleteMember {
        None
    } else {
        Some(member(
            parser,
            file,
            fragment,
            object,
            ast.node(container).flags,
        )?)
    };
    let name = parsed.as_ref().map_or(fragment, |item| item.key.as_str());
    let expected = parsed.as_ref().map(|item| item.kind);
    let insert = operation == Operation::InsertMember;
    let index = match (keys.get(name), insert) {
        (Some(_), true) => return Err(unsupported("the owner already has this key")),
        (None, false) => return Err(unsupported("the owner has no such key")),
        (Some(&index), false) => index,
        (None, true) => items.len(),
    };
    let slot = Opening::Item {
        owner: container,
        field,
        index,
        remove: !insert,
        expected,
    };
    let seam = if let Some(item) = parsed {
        let at = if insert {
            items
                .last()
                .map_or(ast.node(container).span.end - 1, |&last| {
                    ast.node(last).span.end
                })
        } else {
            ast.token_span(items[index]).start
        };
        let text = seam::member_text(ast.source(), at, fragment, item.end, object, !insert)
            .map_err(|reason| unsupported(&reason))?;
        if insert {
            let separator = if items.is_empty() {
                ""
            } else if object {
                ", "
            } else if ast.source()[..at].ends_with([';', ',']) {
                " "
            } else {
                "; "
            };
            seam::append_item(items.last().copied(), at, separator, &text, edit)
        } else {
            seam::splice(ast.token_span(items[index]), text, edit)
        }
    } else if object && items.len() > 1 {
        seam::remove_item(ast, items, index, edit).map_err(|reason| unsupported(&reason))?
    } else {
        let mut span = ast.token_span(items[index]);
        if object {
            let comma = crate::lexer::Lexer::new(ast.source(), span.end).next();
            if &ast.source()[comma.start..comma.end] == "," {
                if !ast.source()[span.end..comma.start]
                    .trim_matches(crate::lexer::whitespace)
                    .is_empty()
                {
                    return Err(unsupported("cannot remove the last comma across comments"));
                }
                span.end = comma.end;
            }
        }
        seam::splice(span, String::new(), edit)
    };
    Ok((slot, seam))
}
