//! Statement boundaries for TypeScript's getNewStatementsAndRemoveFromOldFile.
//! The project decides what travels together and verifies its bindings.
pub(crate) use super::seam::moved_span;
use super::{
    policy::{Opening, declaration_name},
    seam::{self, Seam},
};
use crate::navigation::{Declaration, SourceRange};
use crate::source::SourceText;
use crate::syntax::{has_modifier, ids};
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId};

pub(crate) fn check(ast: &Ast<'_>, statement: NodeId, shared: bool) -> Result<String, String> {
    let node = ast.node(statement);
    let name = declaration_name(ast, statement).ok_or("move one named declaration")?;
    if has_modifier(ast, node, K::DefaultKeyword) || has_modifier(ast, node, K::DeclareKeyword) {
        return Err(
            "move a named, non-default export with an implementation or type definition".into(),
        );
    }
    if node.syntax_kind == K::VariableStatement
        && !crate::syntax::child(ast, node, "declarationList").is_some_and(|list| {
            crate::syntax::is_var_const_flags(list.flags)
                || list.flags & crate::compiler::node::LET != 0
                    && !shared
                    && !has_modifier(ast, node, K::ExportKeyword)
        })
    {
        return Err("only const bindings can move behind a read-only import".into());
    }
    if node.syntax_kind == K::ModuleDeclaration {
        return Err("a namespace may have separate type and runtime exports".into());
    }
    if crate::project::top_level_names(ast)
        .map_err(|e| e.message)?
        .iter()
        .filter(|n| **n == name)
        .count()
        != 1
    {
        return Err(format!("expected one file binding named {name}"));
    }
    let span = ast.token_span(statement);
    for id in ast.walk() {
        let at = ast.token_span(id);
        if at.start < span.start || at.end > span.end {
            continue;
        }
        if crate::syntax::is_import_call(ast, id)
            && crate::syntax::import_call_specifier(ast, id).is_none()
            || ast.node(id).syntax_kind == K::ImportType
                && crate::syntax::literal_import_type_specifier(ast, ast.node(id)).is_none()
            || crate::syntax::is_require_call(ast, id, false)
            || crate::syntax::is_import_meta_property(ast.node(id))
            || matches!(
                ast.node(id).syntax_kind,
                K::ExternalModuleReference | K::ImportDeclaration | K::ExportDeclaration
            )
        {
            return Err("a declaration with module-relative code cannot be moved safely".into());
        }
    }
    Ok(name)
}

pub(super) fn send(
    ast: &Ast<'_>,
    statement: NodeId,
    bridge: &str,
    edit: usize,
) -> Result<(Opening, Seam), String> {
    check(ast, statement, false)?;
    let index = ids(ast.root(), "statements")
        .iter()
        .position(|&s| s == statement)
        .ok_or("move only a top-level declaration")?;
    let span = moved_span(ast, statement);
    Ok((
        Opening::Imports {
            owner: ast.root_id(),
            index,
        },
        if bridge.is_empty() {
            seam::cut_statement(ast, span, edit)
        } else {
            seam::splice(span, bridge.to_owned(), edit)
        },
    ))
}

pub(super) fn receive(
    ast: &Ast<'_>,
    source: &SourceText,
    fragment: &Ast<'_>,
    edit: usize,
    requests: &[super::prepare::Request<'_>],
) -> Result<(Declaration, Opening, Seam), String> {
    let moved = ids(fragment.root(), "statements");
    let mut names = Vec::new();
    for &statement in moved {
        if crate::syntax::is_prologue_directive(fragment, statement)
            || fragment.node(statement).syntax_kind == K::ImportDeclaration
        {
            continue;
        }
        names.push(check(fragment, statement, false)?);
    }
    if names.is_empty() {
        return Err("expected moved declarations".to_owned());
    }
    let statements = ids(ast.root(), "statements");
    if statements.iter().any(|&s| {
        ast.node(s).syntax_kind == K::ExportAssignment
            && crate::syntax::flag(ast.node(s), "isExportEquals")
    }) {
        return Err("the destination already uses export =".into());
    }
    let seam = match statements.last() {
        Some(&last)
            if requests.iter().any(|request| {
                request.operation == super::Operation::Repoint
                    && request.fragment.is_empty()
                    && matches!(request.selector, crate::navigation::Selector::At(at)
                    if at == source.position(ast.token_span(last).start))
            }) =>
        {
            seam::after_removal(ast, fragment.source(), edit)
        }
        Some(&last) => seam::after(ast, last, fragment.source(), edit),
        None => seam::first(ast, fragment.source(), edit),
    };
    let anchor = source.position(ast.source().len());
    let site = Declaration {
        label: names.join(", "),
        kind: crate::navigation::Kind::Statement,
        key: None,
        selector: None,
        anchor,
        range: SourceRange {
            start: anchor,
            end: anchor,
        },
        signature: None,
        depth: 1,
    };
    Ok((
        site,
        Opening::Statements {
            owner: ast.root_id(),
            index: statements.len(),
        },
        seam,
    ))
}
