//! A move leaves a forwarding import and export at the original site and
//! appends exactly one declaration to the destination. Refuse free-name
//! hazards before binding the proposal, including destination captures.
use super::{
    policy::{Opening, declaration_name},
    seam::{self, Seam},
};
use crate::navigation::{Declaration, SourceRange};
use crate::source::SourceText;
use crate::syntax::{has_modifier, ids};
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId};

fn check(ast: &Ast<'_>, statement: NodeId) -> Result<String, String> {
    let node = ast.node(statement);
    let name = declaration_name(ast, statement).ok_or("move one named declaration")?;
    if !has_modifier(ast, node, K::ExportKeyword)
        || has_modifier(ast, node, K::DefaultKeyword)
        || has_modifier(ast, node, K::DeclareKeyword)
    {
        return Err(
            "move a named, non-default export with an implementation or type definition".into(),
        );
    }
    if node.syntax_kind == K::VariableStatement
        && !crate::syntax::child(ast, node, "declarationList")
            .is_some_and(|list| crate::syntax::is_var_const_flags(list.flags))
    {
        return Err("only const bindings can move behind a read-only import".into());
    }
    if node.syntax_kind == K::ModuleDeclaration {
        return Err("a namespace may have separate type and runtime exports".into());
    }
    Ok(name)
}

fn check_names(
    ast: &Ast<'_>,
    statement: NodeId,
    existing: &Ast<'_>,
    name: &str,
    source: bool,
) -> Result<(), String> {
    let locals = crate::project::top_level_names(existing).map_err(|error| error.message)?;
    if locals.iter().filter(|local| *local == name).count() != usize::from(source) {
        return Err(format!(
            "the move requires exactly one source binding and no destination binding for {name}"
        ));
    }
    let bindings = locals
        .into_iter()
        .filter(|local| local != name)
        .collect::<std::collections::HashSet<_>>();
    let span = ast.token_span(statement);
    for id in ast.walk() {
        let at = ast.token_span(id);
        if at.start < span.start || at.end > span.end {
            continue;
        }
        if source
            && (crate::syntax::is_import_call(ast, id)
                || crate::syntax::is_require_call(ast, id, false)
                || crate::syntax::is_import_meta_property(ast.node(id))
                || matches!(
                    ast.node(id).syntax_kind,
                    K::ImportType
                        | K::ExternalModuleReference
                        | K::ImportDeclaration
                        | K::ExportDeclaration
                ))
        {
            return Err("a declaration with module-relative code cannot be moved safely".into());
        }
        if let Some(key) = ast.identifier_name(id)
            && bindings.contains(key)
        {
            return Err(format!(
                "the declaration may depend on a local binding or capture {key}"
            ));
        }
    }
    Ok(())
}

pub(super) fn send(
    ast: &Ast<'_>,
    statement: NodeId,
    bridge: &str,
    edit: usize,
) -> Result<(Opening, Seam), String> {
    let name = check(ast, statement)?;
    let index = ids(ast.root(), "statements")
        .iter()
        .position(|&s| s == statement)
        .ok_or("move only a top-level declaration")?;
    check_names(ast, statement, ast, &name, true)?;
    Ok((
        Opening::Bridge {
            owner: ast.root_id(),
            index,
        },
        seam::body(ast, statement, bridge, edit),
    ))
}

pub(super) fn receive(
    ast: &Ast<'_>,
    source: &SourceText,
    fragment: &Ast<'_>,
    edit: usize,
) -> Result<(Declaration, Opening, Seam), String> {
    let [statement] = ids(fragment.root(), "statements") else {
        return Err("expected one moved declaration".into());
    };
    let name = check(fragment, *statement)?;
    check_names(fragment, *statement, ast, &name, false)?;
    let statements = ids(ast.root(), "statements");
    if statements.iter().any(|&s| {
        ast.node(s).syntax_kind == K::ExportAssignment
            && crate::syntax::flag(ast.node(s), "isExportEquals")
    }) {
        return Err("the destination already uses export =".into());
    }
    let seam = match statements.last() {
        Some(&last) => seam::after(ast, last, fragment.source(), edit),
        None => seam::first(ast, fragment.source(), edit),
    };
    let anchor = source.position(ast.source().len());
    let site = Declaration {
        label: name,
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
        Opening::Item {
            owner: ast.root_id(),
            field: "statements",
            index: statements.len(),
            remove: false,
            expected: Some(fragment.node(*statement).syntax_kind),
        },
        seam,
    ))
}
