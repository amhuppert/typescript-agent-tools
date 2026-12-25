//! The import fragment is syntax, so TypeScript decides the exact exported
//! name, local name and type-only markers. Only an unambiguous named group
//! can be extended. Removal identifies one binding before changing a comma.
use super::{
    Operation,
    policy::Opening,
    prepare::Request,
    seam::{self, Seam},
};
use crate::navigation::{Declaration, Kind, SourceRange, Syntax};
use crate::source::SourceText;
use crate::syntax::{flag, id, ids};
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId, Span};

fn text(ast: &Ast<'_>, node: NodeId) -> Result<String, String> {
    crate::navigation::name_key(ast, node).ok_or_else(|| "import names must have exact text".into())
}

#[derive(PartialEq, Eq)]
struct Binding {
    imported: String,
    local: String,
    type_only: bool,
}

fn binding(ast: &Ast<'_>, spec: NodeId) -> Result<Binding, String> {
    let node = ast.node(spec);
    let local = id(node, "name").ok_or("missing local name")?;
    Ok(Binding {
        imported: text(ast, id(node, "propertyName").unwrap_or(local))?,
        local: text(ast, local)?,
        type_only: flag(node, "isTypeOnly"),
    })
}

struct Import {
    statement: NodeId,
    module: String,
    type_only: bool,
    default: Option<NodeId>,
    group: NodeId,
}

fn named(ast: &Ast<'_>, statement: NodeId) -> Result<Option<Import>, String> {
    let node = ast.node(statement);
    if node.syntax_kind != K::ImportDeclaration {
        return Ok(None);
    }
    let Some(clause) = id(node, "importClause").map(|c| ast.node(c)) else {
        return Ok(None);
    };
    let Some(group) =
        id(clause, "namedBindings").filter(|&g| ast.node(g).syntax_kind == K::NamedImports)
    else {
        return Ok(None);
    };
    if !ids(node, "modifiers").is_empty()
        || crate::syntax::number(clause, "phaseModifier") == Some(K::DeferKeyword.number())
    {
        return Err("a named import with modifiers or defer is unsupported".into());
    }
    let module =
        crate::syntax::external_module_name(ast, statement).ok_or("missing module specifier")?;
    Ok(Some(Import {
        statement,
        module: text(ast, module)?,
        type_only: flag(clause, "isTypeOnly"),
        default: id(clause, "name"),
        group,
    }))
}

pub(super) fn plan(
    syntax: &Syntax<'_, '_>,
    source: &SourceText,
    request: &Request<'_>,
    fragment: &Ast<'_>,
) -> Result<(Declaration, Opening, Seam), String> {
    let [statement] = ids(fragment.root(), "statements") else {
        return Err("give one named import declaration".into());
    };
    let pattern = named(fragment, *statement)?
        .ok_or("give a named import such as import { a as b } from './lib'")?;
    let [one] = ids(fragment.node(pattern.group), "elements") else {
        return Err("give one named import binding".into());
    };
    if pattern.default.is_some() || id(fragment.node(*statement), "attributes").is_some() {
        return Err("give only the named binding with no default or import attributes".into());
    }
    let wanted = binding(fragment, *one)?;
    if pattern.type_only && wanted.type_only {
        return Err("give type on the declaration or the specifier once".into());
    }
    let ast = syntax.ast();
    let statements = ids(ast.root(), "statements");
    let add = request.operation == Operation::AddImport;
    let mut selected = None;
    for (index, &statement) in statements.iter().enumerate() {
        let Some(import) = named(ast, statement)? else {
            continue;
        };
        if import.module != pattern.module || import.type_only != pattern.type_only {
            continue;
        }
        let elements = ids(ast.node(import.group), "elements");
        let mut select = |position| {
            if selected.is_some() {
                return Err("several named imports match this request");
            }
            selected = Some((index, import.group, import.default, position));
            Ok(())
        };
        if add {
            select(elements.len())?;
        } else {
            for (position, &element) in elements.iter().enumerate() {
                if binding(ast, element)? == wanted {
                    select(position)?;
                }
            }
        }
    }
    let edit = request.edit;
    let stmt = |index, remove, expected| Opening::Item {
        owner: ast.root_id(),
        field: "statements",
        index,
        remove,
        expected,
    };
    let (range, opening, seam) = match selected {
        None if !add => {
            return Err("no exact named import matches the module, type marker and alias".into());
        }
        None => {
            let prologue = statements
                .iter()
                .take_while(|&&s| crate::syntax::is_prologue_directive(ast, s))
                .count();
            let index = prologue
                + statements[prologue..]
                    .iter()
                    .take_while(|&&s| ast.node(s).syntax_kind == K::ImportDeclaration)
                    .count();
            let decl = &fragment.source()[fragment.token_span(pattern.statement).start
                ..fragment.node(pattern.statement).span.end];
            let seam = if index > 0 {
                seam::after(ast, statements[index - 1], decl, edit)
            } else {
                seam::first(ast, decl, edit)
            };
            let at = seam.changes().last().expect("an insertion").span;
            (at, stmt(index, false, Some(K::ImportDeclaration)), seam)
        }
        Some((index, group, default, position)) => {
            let range = ast.token_span(statements[index]);
            let elements = ids(ast.node(group), "elements");
            let slot = Opening::Item {
                owner: group,
                field: "elements",
                index: position,
                remove: !add,
                expected: add.then_some(K::ImportSpecifier),
            };
            if id(ast.node(statements[index]), "attributes").is_some() {
                return Err("an import with attributes cannot be edited here".into());
            }
            if add {
                let spec = fragment.token_span(*one);
                let new = &fragment.source()[spec.start..spec.end];
                let (at, separator) = match elements.last() {
                    Some(&last) => (ast.node(last).span.end, ", "),
                    None => (ast.token_span(group).start + 1, ""),
                };
                (
                    range,
                    slot,
                    seam::splice(
                        Span { start: at, end: at },
                        format!("{separator}{new}"),
                        edit,
                    ),
                )
            } else if elements.len() > 1 {
                (
                    range,
                    slot,
                    seam::remove_item(ast, elements, position, edit)?,
                )
            } else if let Some(default) = default {
                let cut = ast.node(default).span.end..ast.node(group).span.end;
                let separator = &ast.source()[cut.start..ast.token_span(group).start];
                if separator.trim_matches(crate::lexer::whitespace) != "," {
                    return Err("cannot remove a group across the default import's comments".into());
                }
                let tail = &ast.source()[cut.end..range.end];
                let space = if tail.starts_with("from") { " " } else { "" };
                let replacement = format!("{}{space}{tail}", &ast.source()[range.start..cut.start]);
                (
                    range,
                    stmt(index, true, Some(K::ImportDeclaration)),
                    seam::splice(range, replacement, edit),
                )
            } else {
                (
                    range,
                    stmt(index, true, None),
                    seam::splice(range, String::new(), edit),
                )
            }
        }
    };
    let start = source.position(range.start);
    let site = Declaration {
        label: format!("{} from {:?}", wanted.local, pattern.module),
        kind: Kind::Import,
        key: None,
        selector: None,
        anchor: start,
        range: SourceRange {
            start,
            end: source.position(range.end),
        },
        signature: None,
        depth: 1,
    };
    Ok((site, opening, seam))
}

/// Check the final file, including other edits in this batch.
pub(super) fn check_bindings(
    ast: &Ast<'_>,
    new: impl Iterator<Item = NodeId>,
) -> Result<(), String> {
    use std::collections::BTreeMap;
    let mut counts = BTreeMap::<String, usize>::new();
    for node in new {
        let element = match named(ast, node)? {
            Some(i) => *ids(ast.node(i.group), "elements")
                .first()
                .ok_or("the new import has no binding")?,
            None => node,
        };
        counts.insert(binding(ast, element)?.local, 0);
    }
    if counts.is_empty() {
        return Ok(());
    }
    for name in crate::project::top_level_names(ast).map_err(|error| error.message)? {
        if let Some(n) = counts.get_mut(&name) {
            *n += 1;
        }
    }
    for (name, count) in counts {
        if count != 1 {
            return Err(format!(
                "expected one local binding named {name}, found {count}"
            ));
        }
    }
    Ok(())
}
