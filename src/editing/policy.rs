//! Operation policies: which selected sites support each operation, the
//! syntax slot an edit opens there, and what may fill it. Selection has
//! already chosen the site exactly as `show` does; a policy never searches
//! for a different site that would support the operation.

use super::compare::Slot;
use super::seam::{self, Seam};
use crate::navigation::{Kind, SiteSyntax as Site};
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, NodeId, Span, syntax};

/// The slot one edit opens in the original tree.
#[derive(Debug, Clone)]
pub(super) enum Opening {
    Comment {
        node: NodeId,
    },
    Text {
        node: NodeId,
    },
    Identifier {
        node: NodeId,
        name: String,
    },
    Imports {
        owner: NodeId,
        index: usize,
    },

    Declaration {
        owner: NodeId,
        index: usize,
        kind: DeclarationKind,
        name: String,
    },
    /// A callable's `body`. Only an arrow function's body may be an
    /// expression.
    Body {
        callable: NodeId,
        arrow: bool,
    },
    /// New statements in `owner`'s statement list before its item at
    /// `index`.
    Statements {
        owner: NodeId,
        index: usize,
    },
    /// One list edit with a prescribed fill, or no fill for deletion.
    Item {
        owner: NodeId,
        field: &'static str,
        index: usize,
        remove: bool,
        expected: Option<SyntaxKind>,
    },
}

/// A site that does not support an operation, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Unsupported {
    pub(super) reason: String,
    /// For an insertion refused at a function or arrow function
    /// expression, which designates itself: the innermost statement
    /// containing it, when that statement is an item of a statement list.
    /// The refusal names its first token's position as the remedy when
    /// `--at` there selects one site, which designates it
    /// (`prepare::remedy`).
    pub(super) enclosing: Option<NodeId>,
}

impl Unsupported {
    fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            enclosing: None,
        }
    }
}

/// The kinds of syntax with a body a callable's caller runs.
const CALLABLES: [SyntaxKind; 7] = [
    SyntaxKind::FunctionDeclaration,
    SyntaxKind::FunctionExpression,
    SyntaxKind::ArrowFunction,
    SyntaxKind::MethodDeclaration,
    SyntaxKind::Constructor,
    SyntaxKind::GetAccessor,
    SyntaxKind::SetAccessor,
];

pub(super) fn replace_declaration(
    ast: &Ast<'_>,
    site: Site,
    fragment: &str,
    edit: usize,
) -> Result<(Opening, Seam), Unsupported> {
    let statement = site.designation;
    let (owner, index) = statement_list(ast, statement)
        .ok_or_else(|| Unsupported::new("select one statement-list declaration"))?;
    let name = declaration_name(ast, statement).ok_or_else(|| {
        Unsupported::new("select one named declaration, with a single simple binding for variables")
    })?;
    Ok((
        Opening::Declaration {
            owner,
            index,
            kind: DeclarationKind::of(ast, statement),
            name,
        },
        {
            let span = ast.token_span(statement);
            if fragment.strip_prefix("export ") == Some(&ast.source()[span.start..span.end]) {
                // Exporting an existing local changes only the modifier.
                seam::splice(
                    Span {
                        start: span.start,
                        end: span.start,
                    },
                    "export ".into(),
                    edit,
                )
            } else {
                seam::body(ast, statement, fragment, edit)
            }
        },
    ))
}

pub(super) fn replace_body(
    ast: &Ast<'_>,
    site: Site,
    fragment: &str,
    edit: usize,
) -> Result<(Opening, Seam), Unsupported> {
    let callable = callable(ast, site)?;
    let node = ast.node(callable);
    let Some(body) = syntax::id(node, "body") else {
        return Err(Unsupported::new(format!(
            "this {} has no body to replace (an overload, abstract member, or signature)",
            describe(site)
        )));
    };
    if node.flags & crate::compiler::node::AMBIENT != 0 {
        return Err(Unsupported::new(format!(
            "this {} is ambient; ambient declarations have no bodies to replace",
            describe(site)
        )));
    }
    let opening = Opening::Body {
        callable,
        arrow: node.syntax_kind == SyntaxKind::ArrowFunction,
    };
    Ok((opening, seam::body(ast, body, fragment, edit)))
}

pub(super) fn insert_after(
    ast: &Ast<'_>,
    site: Site,
    fragment: &str,
    edit: usize,
) -> Result<(Opening, Seam), Unsupported> {
    let statement = site.designation;
    let Some((owner, index)) = statement_list(ast, statement) else {
        let reason = match ast.node(statement).syntax_kind {
                    SyntaxKind::VariableDeclarationList => {
                        "this binding is declared in a loop header, which has no statement list to insert into".into()
                    }
                    SyntaxKind::VariableDeclaration => {
                        "this binding is a catch clause variable, which has no statement list to insert into".into()
                    }
                    _ => format!(
                        "this {} is not a statement in a statement list (statements can be inserted only after a statement of a file, block, module block, or case clause)",
                        describe(site)
                    ),
                };
        // Only a function or arrow expression's refusal may name a
        // remedy, and only its innermost statement (design, "The
        // callback refusal's remedy").
        let enclosing = matches!(
            ast.node(site.node).syntax_kind,
            SyntaxKind::FunctionExpression | SyntaxKind::ArrowFunction
        )
        .then(|| innermost_statement(ast, site.node))
        .filter(|&statement| statement_list(ast, statement).is_some());
        return Err(Unsupported { reason, enclosing });
    };
    Ok((
        Opening::Statements {
            owner,
            index: index + 1,
        },
        seam::after(ast, statement, fragment, edit),
    ))
}

pub(super) fn delete_declaration(
    ast: &Ast<'_>,
    site: Site,
    fragment: &str,
    edit: usize,
) -> Result<(Opening, Seam), Unsupported> {
    let statement = site.designation;
    let (owner, index) = statement_list(ast, statement)
        .ok_or_else(|| Unsupported::new("select a declaration or statement in a statement list"))?;
    if matches!(
        ast.node(statement).syntax_kind,
        SyntaxKind::ImportDeclaration | SyntaxKind::ExportDeclaration
    ) || syntax::flag(ast.node(statement), "isExportEquals")
    {
        return Err(Unsupported::new(
            "use remove_import or remove_reexport for a module specifier",
        ));
    }
    let span = seam::moved_span(ast, statement);
    let seam = if fragment.is_empty() {
        seam::cut_statement(ast, span, edit)
    } else {
        seam::splice(span, fragment.into(), edit)
    };
    Ok((Opening::Imports { owner, index }, seam))
}

pub(super) fn move_declaration(
    ast: &Ast<'_>,
    site: Site,
    fragment: &str,
    edit: usize,
) -> Result<(Opening, Seam), Unsupported> {
    super::transfer::send(ast, site.designation, fragment, edit).map_err(Unsupported::new)
}

/// The parser uses ModuleDeclaration for three distinct kinds of target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DeclarationKind {
    StringModule,
    GlobalAugmentation,
    Syntax(SyntaxKind),
}

impl DeclarationKind {
    fn of(ast: &Ast<'_>, statement: NodeId) -> Self {
        if syntax::is_module_with_string_literal_name(ast, statement) {
            Self::StringModule
        } else if syntax::is_ambient_module(ast, statement) {
            Self::GlobalAugmentation
        } else {
            Self::Syntax(ast.node(statement).syntax_kind)
        }
    }
}

pub(super) fn declaration_name(ast: &Ast<'_>, statement: NodeId) -> Option<String> {
    let node = ast.node(statement);
    let declaration = match node.syntax_kind {
        SyntaxKind::VariableStatement => {
            let list = syntax::child(ast, node, "declarationList")?;
            let [one] = syntax::ids(list, "declarations") else {
                return None;
            };
            ast.node(*one)
        }
        SyntaxKind::FunctionDeclaration
        | SyntaxKind::ClassDeclaration
        | SyntaxKind::InterfaceDeclaration
        | SyntaxKind::TypeAliasDeclaration
        | SyntaxKind::EnumDeclaration => node,
        SyntaxKind::ModuleDeclaration => {
            let (names, _) = syntax::module_chain(ast, statement);
            let parts = names
                .into_iter()
                .map(|id| crate::navigation::name_key(ast, id))
                .collect::<Option<Vec<_>>>()?;
            return (!parts.is_empty()).then(|| parts.join("."));
        }
        _ => return None,
    };
    crate::navigation::name_key(ast, syntax::id(declaration, "name")?)
}

impl Opening {
    /// Where the comparison has to visit to check this edit.
    pub(super) fn node(&self) -> NodeId {
        match *self {
            Self::Comment { node } | Self::Text { node } | Self::Identifier { node, .. } => node,
            Self::Body { callable, .. } => callable,
            Self::Imports { owner, .. }
            | Self::Declaration { owner, .. }
            | Self::Statements { owner, .. }
            | Self::Item { owner, .. } => owner,
        }
    }

    /// The slot this opening gives the comparison, whose fill lies within
    /// `region` of the composed text.
    pub(super) fn slot(&self, region: Span) -> Slot {
        match *self {
            Self::Comment { .. } => Slot::Comment,
            Self::Text { node } => Slot::Declaration { node, region },
            Self::Identifier { node, .. } => Slot::Identifier { node, region },
            Self::Imports { owner, index } | Self::Declaration { owner, index, .. } => Slot::Gap {
                node: owner,
                field: "statements",
                index,
                remove: true,
                region,
            },
            Self::Body { callable, .. } => Slot::Field {
                node: callable,
                field: "body",
                region,
            },
            Self::Item {
                owner,
                field,
                index,
                remove,
                ..
            } => Slot::Gap {
                node: owner,
                field,
                index,
                remove,
                region,
            },
            Self::Statements { owner, index } => Slot::Gap {
                node: owner,
                field: "statements",
                index,
                remove: false,
                region,
            },
        }
    }

    /// Whether `fill`, the composed syntax filling this opening's slot, is
    /// what the operation allows there: a callable's body is a block,
    /// except an arrow function's, which may be an expression; inserted
    /// statements are at least one statement.
    pub(super) fn accepts(&self, composed: &Ast<'_>, fill: &[NodeId]) -> Result<(), String> {
        match self {
            Self::Comment { .. } | Self::Text { .. } => Ok(()),
            Self::Identifier { name, .. } => match fill {
                [one] if composed.identifier_name(*one) == Some(name.as_str()) => Ok(()),
                _ => Err("the replacement must remain a single identifier".into()),
            },
            Self::Imports { .. } => {
                if fill.iter().all(|&node| {
                    matches!(
                        composed.node(node).syntax_kind,
                        SyntaxKind::ImportDeclaration | SyntaxKind::ExportDeclaration
                    )
                }) {
                    Ok(())
                } else {
                    Err("expected only import and export declarations".into())
                }
            }
            Self::Declaration { kind, name, .. } => match fill {
                [one]
                    if DeclarationKind::of(composed, *one) == *kind
                        && declaration_name(composed, *one).as_ref() == Some(name) =>
                {
                    Ok(())
                }
                _ => Err(format!(
                    "give exactly one declaration of the same kind and name as {name}"
                )),
            },
            Self::Body { arrow, .. } => match fill {
                [body] if *arrow || composed.node(*body).syntax_kind == SyntaxKind::Block => Ok(()),
                [body] => Err(format!(
                    "the new body is {}, but only an arrow function's body may be an expression; supply a block {{ ... }}",
                    composed.node(*body).kind
                )),
                _ => Err("the fragment does not form one body".into()),
            },
            Self::Item { expected, .. } => match (expected, fill) {
                (None, []) => Ok(()),
                (Some(kind), [one]) if composed.node(*one).syntax_kind == *kind => Ok(()),
                _ => Err("the edit must form exactly the requested list item or deletion".into()),
            },
            Self::Statements { .. } if fill.is_empty() => {
                Err("the fragment contains no statement".into())
            }
            Self::Statements { .. } => Ok(()),
        }
    }
}

/// The callable whose body a site's body replacement replaces: the site's
/// own callable, or a variable's, property's, or binding's initializer that
/// is directly a function or arrow function, inside any parentheses
/// (`syntax::skip_parentheses`). Nothing else is unwrapped, so a call,
/// condition, or assertion around a function does not make the binding
/// eligible; such a function is selected by its own anchor. A statement
/// site designates its statement, never a callable, even when the statement
/// is a function declaration, whose name selects the function.
fn callable(ast: &Ast<'_>, site: Site) -> Result<NodeId, Unsupported> {
    if site.kind == Kind::Statement {
        return Err(Unsupported::new(
            "a statement site has no body to replace; select the function, method, or arrow function by its name or anchor",
        ));
    }
    let node = ast.node(site.node);
    if CALLABLES.contains(&node.syntax_kind) {
        return Ok(site.node);
    }
    if !matches!(site.kind, Kind::Variable | Kind::Property) {
        // A declaration whose content is a member list says so and names
        // the remedy, a declaration with a body. It never names inserting
        // after, which inserts after the whole declaration (design, step 5,
        // "Refusal wording").
        let remedy = match site.kind {
            Kind::Class | Kind::Interface | Kind::Enum => {
                "; body replacement does not edit a member list; select a declaration with a body"
            }
            Kind::Function
            | Kind::Variable
            | Kind::Type
            | Kind::Namespace
            | Kind::Module
            | Kind::Method
            | Kind::Accessor
            | Kind::Constructor
            | Kind::Signature
            | Kind::Property
            | Kind::EnumMember
            | Kind::Import
            | Kind::Export
            | Kind::Statement => "",
        };
        return Err(Unsupported::new(format!(
            "this {} has no body to replace{remedy}",
            describe(site)
        )));
    }
    let Some(initializer) = syntax::id(node, "initializer") else {
        return Err(Unsupported::new(format!(
            "this {} has no initializer whose body could be replaced",
            describe(site)
        )));
    };
    let inner = syntax::skip_parentheses(ast, initializer);
    match ast.node(inner).syntax_kind {
        SyntaxKind::FunctionExpression | SyntaxKind::ArrowFunction => Ok(inner),
        _ => Err(Unsupported::new(format!(
            "this {}'s initializer is {}, not directly a function or arrow function; select a function inside it by its own position",
            describe(site),
            ast.node(inner).kind
        ))),
    }
}

/// The statement list holding `statement` directly, as its owner and the
/// statement's index: the statements of a source file, block, module
/// block, or case or default clause. A statement elsewhere, such as an
/// unbraced `if` body or a labeled statement's, has none.
fn statement_list(ast: &Ast<'_>, statement: NodeId) -> Option<(NodeId, usize)> {
    let target = ast.node(statement).span;
    let mut current = ast.root_id();
    loop {
        if let Some(index) = syntax::ids(ast.node(current), "statements")
            .iter()
            .position(|&item| item == statement)
        {
            return Some((current, index));
        }
        current = ast.children(current).find(|&child| {
            let span = ast.node(child).span;
            child != statement && span.start <= target.start && target.end <= span.end
        })?;
    }
}

/// The innermost statement containing `node`: its nearest ancestor that
/// `syntax::is_statement` accepts, which a function body or a `try`,
/// `catch`, or `finally` block never is. The descent from the root, through
/// the child whose span contains `node`, records each ancestor's parent,
/// which `is_statement` reads for a block.
fn innermost_statement(ast: &Ast<'_>, node: NodeId) -> NodeId {
    let target = ast.node(node).span;
    let mut parents = vec![None; ast.nodes().len()];
    let mut innermost = None;
    let mut current = ast.root_id();
    while current != node {
        if syntax::is_statement(ast, &parents, current) {
            innermost = Some(current);
        }
        let child = ast
            .children(current)
            .find(|&child| {
                let span = ast.node(child).span;
                child == node || (span.start <= target.start && target.end <= span.end)
            })
            .expect("a site's node lies in its tree");
        parents[child.index()] = Some(current);
        current = child;
    }
    innermost.expect("an expression lies in a statement")
}

/// A site's kind of syntax, for messages: its navigation kind.
fn describe(site: Site) -> String {
    site.kind.as_str().replace('_', " ")
}
