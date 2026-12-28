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
use crate::{Ast, NodeId};

fn text(ast: &Ast<'_>, node: NodeId) -> Result<String, String> {
    crate::navigation::name_key(ast, node).ok_or_else(|| "import names must have exact text".into())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) imported: String,
    pub(crate) local: String,
    pub(crate) type_only: bool,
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
            selected = Some((index, position + usize::from(import.default.is_some())));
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
            let index = insertion_index(ast);
            List::editable(fragment, pattern.statement)?;
            let decl = List::read(fragment, pattern.statement, Style::of(ast))?
                .expect("named import")
                .render();
            let decl = decl.as_str();
            let seam = if index > 0 {
                seam::after(ast, statements[index - 1], decl, edit)
            } else {
                seam::first(ast, decl, edit)
            };
            let at = seam.changes().last().expect("an insertion").span;
            (at, stmt(index, false, Some(K::ImportDeclaration)), seam)
        }
        Some((index, position)) => {
            let statement = statements[index];
            List::editable(ast, statement)?;
            let mut list = List::read(ast, statement, Style::of(ast))?.expect("selected import");
            if add {
                list.names.push(Spec {
                    binding: wanted.clone(),
                    form: Form::Named,
                    at: 0,
                });
            } else {
                list.names.remove(position);
            }
            let range = ast.token_span(statement);
            let (expected, replacement) = if list.names.is_empty() {
                (None, String::new())
            } else {
                (Some(K::ImportDeclaration), list.render())
            };
            (
                range,
                stmt(index, true, expected),
                seam::splice(range, replacement, edit),
            )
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
                .last()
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

/// A single request of the project import editor, replayed against the same
/// syntax as first selected. A split can fill one statement slot with several.
pub(super) fn repoint(
    ast: &Ast<'_>,
    source: &SourceText,
    request: &Request<'_>,
) -> Result<(Declaration, Opening, Seam), String> {
    let crate::navigation::Selector::At(anchor) = request.selector else {
        return Err("expected a module reference position".into());
    };
    let at = source
        .offset(anchor)
        .map_err(|_| "reference outside the captured file")?;
    let statements = ids(ast.root(), "statements");
    let statement = statements.iter().position(|&node| {
        ast.token_span(node).start == at
            && matches!(
                ast.node(node).syntax_kind,
                K::ImportDeclaration | K::ExportDeclaration
            )
    });
    let (node, opening) = if let Some(index) = statement {
        (
            statements[index],
            Opening::Imports {
                owner: ast.root_id(),
                index,
            },
        )
    } else {
        let node = ast
            .source_walk()
            .find(|&node| {
                matches!(
                    ast.node(node).syntax_kind,
                    K::StringLiteral
                        | K::NoSubstitutionTemplateLiteral
                        | K::Identifier
                        | K::BindingElement
                ) && ast.token_span(node).start == at
            })
            .ok_or("expected an import or an imported name")?;
        (node, Opening::Text { node })
    };
    let span = ast.token_span(node);
    let seam = if statement.is_some() && request.fragment.is_empty() {
        seam::cut_statement(ast, span, request.edit)
    } else {
        seam::splice(span, request.fragment.to_owned(), request.edit)
    };
    let label = crate::syntax::external_module_name(ast, node)
        .map(|name| text(ast, name))
        .transpose()?
        .unwrap_or_else(|| {
            if statement.is_some() {
                "local names".into()
            } else {
                ast.source()[span.start..span.end].to_owned()
            }
        });
    let site = Declaration {
        label,
        kind: match ast.node(node).syntax_kind {
            K::ExportDeclaration => Kind::Export,
            K::ImportDeclaration => Kind::Import,
            _ => Kind::Statement,
        },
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
    Ok((site, opening, seam))
}

#[derive(Clone, Copy)]
pub(crate) struct Style {
    pub(crate) single: bool,
    pub(crate) semi: bool,
    pub(crate) eol: &'static str,
}

impl Style {
    pub(crate) fn of(ast: &Ast<'_>) -> Self {
        let mut style = Self {
            single: false,
            semi: true,
            eol: seam::eol(ast.source(), 0),
        };
        for &statement in ids(ast.root(), "statements") {
            if let Some(literal) = crate::syntax::external_module_name(ast, statement) {
                style.single = ast.source()[ast.token_span(literal).start..].starts_with('\'');
                style.semi = ast.source()[..ast.node(statement).span.end].ends_with(';');
                break;
            }
            if crate::syntax::is_prologue_directive(ast, statement) {
                style.single = ast.source()[ast.token_span(statement).start..].starts_with('\'');
                style.semi = ast.source()[..ast.node(statement).span.end].ends_with(';');
            } else if matches!(
                ast.node(statement).syntax_kind,
                K::VariableStatement | K::TypeAliasDeclaration
            ) {
                style.semi = ast.source()[..ast.node(statement).span.end].ends_with(';');
            }
        }
        style
    }

    pub(crate) fn quote(self, name: &str) -> String {
        let quoted = serde_json::to_string(name).expect("string");
        if self.single {
            format!(
                "'{}'",
                quoted[1..quoted.len() - 1]
                    .replace("\\\"", "\"")
                    .replace('\'', "\\'")
            )
        } else {
            quoted
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    Named,
    Default,
    Namespace,
}

/// The two names of an import or re-export. The local end of a re-export
/// is the public spelling which its own consumers keep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Spec {
    pub(crate) form: Form,
    pub(crate) binding: Binding,
    pub(crate) at: usize,
}

#[derive(Clone)]
pub(crate) struct List {
    pub(crate) export: bool,
    pub(crate) type_only: bool,
    pub(crate) module: Option<String>,
    pub(crate) names: Vec<Spec>,
    pub(crate) style: Style,
}

impl List {
    pub(crate) fn editable(ast: &Ast<'_>, statement: NodeId) -> Result<(), String> {
        let span = ast.token_span(statement);
        if id(ast.node(statement), "attributes").is_some()
            || crate::lexer::comment_spans(ast.source(), ast.literal_token_spans())
                .any(|c| span.start <= c.start && c.end <= span.end)
        {
            return Err("cannot rewrite an import or export with attributes or comments".into());
        }
        Ok(())
    }

    /// ImportDeclaration and ExportDeclaration have the same two-ended
    /// named specifiers. Side effects and star exports have no list to edit.
    pub(crate) fn read(
        ast: &Ast<'_>,
        statement: NodeId,
        mut style: Style,
    ) -> Result<Option<Self>, String> {
        let node = ast.node(statement);
        let (export, clause, group) = match node.syntax_kind {
            K::ImportDeclaration => {
                let Some(clause) = crate::syntax::child(ast, node, "importClause") else {
                    return Ok(None);
                };
                (false, clause, id(clause, "namedBindings"))
            }
            K::ExportDeclaration => {
                let Some(group) = id(node, "exportClause")
                    .filter(|&g| ast.node(g).syntax_kind == K::NamedExports)
                else {
                    return Ok(None);
                };
                (true, node, Some(group))
            }
            _ => return Ok(None),
        };
        let mut names = Vec::new();
        let plain = |name, form| {
            Ok::<_, String>(Spec {
                at: ast.token_span(name).start,
                form,
                binding: Binding {
                    imported: "default".into(),
                    local: text(ast, name)?,
                    type_only: false,
                },
            })
        };
        if !export && let Some(name) = id(clause, "name") {
            names.push(plain(name, Form::Default)?);
        }
        if let Some(group) = group {
            if ast.node(group).syntax_kind == K::NamespaceImport {
                names.push(plain(
                    id(ast.node(group), "name").ok_or("missing namespace name")?,
                    Form::Namespace,
                )?);
            } else {
                for &element in ids(ast.node(group), "elements") {
                    let local = id(ast.node(element), "name").ok_or("missing name")?;
                    names.push(Spec {
                        form: Form::Named,
                        at: ast.token_span(local).start,
                        binding: binding(ast, element)?,
                    });
                }
            }
        }
        let literal = crate::syntax::external_module_name(ast, statement);
        if let Some(literal) = literal {
            style.single = ast.source()[ast.token_span(literal).start..].starts_with('\'');
        }
        style.semi = ast.source()[..node.span.end].ends_with(';');
        Ok(Some(Self {
            export,
            type_only: flag(clause, "isTypeOnly"),
            module: literal.map(|n| text(ast, n)).transpose()?,
            names,
            style,
        }))
    }

    pub(crate) fn render(&self) -> String {
        let mut parts = Vec::new();
        let mut named = Vec::new();
        let name = |key: &str| {
            if crate::lexer::is_identifier_text(key) {
                key.to_owned()
            } else {
                self.style.quote(key)
            }
        };
        for item in &self.names {
            let Binding {
                imported,
                local,
                type_only,
            } = &item.binding;
            match item.form {
                Form::Default => parts.push(local.clone()),
                Form::Namespace => parts.push(format!("* as {local}")),
                Form::Named => {
                    let mut spec = if *type_only {
                        "type ".to_owned()
                    } else {
                        String::new()
                    };
                    spec.push_str(&name(imported));
                    if imported != local {
                        spec.push_str(&format!(" as {}", name(local)));
                    }
                    named.push(spec);
                }
            }
        }
        if !named.is_empty() {
            parts.push(format!("{{ {} }}", named.join(", ")));
        }
        let keyword = if self.export { "export" } else { "import" };
        let ty = if self.type_only { " type" } else { "" };
        let module = self
            .module
            .as_ref()
            .map_or_else(String::new, |m| format!(" from {}", self.style.quote(m)));
        let semi = if self.style.semi { ";" } else { "" };
        let line = |parts: &[String]| format!("{keyword}{ty} {}{module}{semi}", parts.join(", "));
        let short = line(&parts);
        if named.len() <= 1 || short.chars().count() <= 80 {
            return short;
        }
        let eol = self.style.eol;
        *parts.last_mut().expect("named group") =
            format!("{{{eol}  {},{eol}}}", named.join(&format!(",{eol}  ")));
        line(&parts)
    }
}

pub(crate) fn insertion_index(ast: &Ast<'_>) -> usize {
    let statements = ids(ast.root(), "statements");
    let prologue = statements
        .iter()
        .take_while(|&&s| crate::syntax::is_prologue_directive(ast, s))
        .count();
    prologue
        + statements[prologue..]
            .iter()
            .take_while(|&&s| ast.node(s).syntax_kind == K::ImportDeclaration)
            .count()
}

pub(super) fn insert(
    ast: &Ast<'_>,
    source: &SourceText,
    request: &Request<'_>,
) -> Result<(Declaration, Opening, Seam), String> {
    let index = insertion_index(ast);
    let seam = if index == 0 {
        seam::first(ast, request.fragment, request.edit)
    } else {
        seam::after(
            ast,
            ids(ast.root(), "statements")[index - 1],
            request.fragment,
            request.edit,
        )
    };
    let span = seam.changes().last().expect("insertion").span;
    let anchor = source.position(span.start);
    let site = Declaration {
        label: "dependencies".into(),
        kind: Kind::Import,
        anchor,
        range: SourceRange {
            start: anchor,
            end: anchor,
        },
        key: None,
        selector: None,
        signature: None,
        depth: 1,
    };
    Ok((
        site,
        Opening::Statements {
            owner: ast.root_id(),
            index,
        },
        seam,
    ))
}
