//! Which assignments of a file declare a member of a function, as in
//! `f.label = "x"` (`bindDeferredExpandoAssignment`). In a project the evaluator
//! decides it by its symbols; this has the syntax of one file alone, in which
//! the binder finds all of them too.

use super::{Declares, named};
use crate::hash::FastMap;
use crate::syntax::{self, AssignmentDeclarationKind, id};
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, NodeId, Span};

pub(super) struct Assigned<'a, 's> {
    ast: &'a Ast<'s>,
    parents: &'a [Option<NodeId>],
    /// What declares a name for values, by the name and the scope that binds it.
    bound: FastMap<&'a str, FastMap<NodeId, Vec<NodeId>>>,
}

impl<'a, 's> Assigned<'a, 's> {
    pub(super) fn new(ast: &'a Ast<'s>, parents: &'a [Option<NodeId>]) -> Self {
        use SyntaxKind as K;
        let mut bound: FastMap<_, FastMap<_, Vec<_>>> = FastMap::default();
        for declaration in ast.walk() {
            let node = ast.node(declaration);
            if matches!(
                node.syntax_kind,
                K::FunctionDeclaration
                    | K::ClassDeclaration
                    | K::EnumDeclaration
                    | K::ModuleDeclaration
                    | K::VariableDeclaration
                    | K::BindingElement
                    | K::Parameter
            ) && let Some(name) = id(node, "name").and_then(|name| ast.identifier_name(name))
                && let Some(scope) = syntax::binding_scope(ast, parents, declaration)
            {
                let scopes = bound.entry(name).or_default();
                scopes.entry(scope).or_default().push(declaration);
            }
        }
        Self {
            ast,
            parents,
            bound,
        }
    }

    /// The member that `assignment` declares, if it is one that does. A name
    /// that is neither fixed nor late bindable declares nothing.
    pub(super) fn member(&self, assignment: NodeId) -> Option<(Span, Declares)> {
        let ast = self.ast;
        if syntax::assignment_declaration_kind(ast, assignment, false)
            != AssignmentDeclarationKind::Property
        {
            return None;
        }
        let access = id(ast.node(assignment), "left")?;
        let member = match syntax::element_or_property_access_name(ast, access) {
            Some(name) => named(ast, name),
            None if syntax::is_late_bindable_ast(ast, access) => {
                let name = id(ast.node(access), "argumentExpression")?;
                (ast.token_span(name), Declares::Computed)
            }
            None => return None,
        };
        let entity = id(ast.node(access), "expression")?;
        let scopes = syntax::expando_scopes(ast, self.parents, assignment);
        let function = scopes
            .into_iter()
            .flatten()
            .find_map(|scope| self.entity(entity, scope))?;
        let is_function = |&declaration: &NodeId| {
            syntax::expando_function(ast, self.parents, declaration).is_some()
        };
        // Another declaration of the name in a namespace that merges with the
        // function stays the only one.
        let is_other = matches!(&member.1, Declares::Name(name)
            if self.exported(function, name).is_some());
        (function.iter().any(is_function) && !is_other).then_some(member)
    }

    /// `lookupEntity`: the declarations of what `entity` names from `scope`,
    /// of which each part but the last is a function with a namespace.
    fn entity(&self, entity: NodeId, scope: NodeId) -> Option<&[NodeId]> {
        let node = self.ast.node(entity);
        if let Some(name) = self.ast.identifier_name(entity) {
            return self.bound_in(scope, name);
        }
        let of = self.entity(id(node, "expression")?, scope)?;
        of.iter()
            .any(|&of| syntax::expando_function(self.ast, self.parents, of).is_some())
            .then(|| self.exported(of, self.ast.identifier_name(id(node, "name")?)?))?
    }

    /// `lookupName`: what binds `name` in `scope`, or in another block of the
    /// namespace that `scope` is one of.
    fn bound_in(&self, scope: NodeId, name: &str) -> Option<&[NodeId]> {
        let bound = |scope, name: &str| self.bound.get(name)?.get(&scope).map(Vec::as_slice);
        if let Some(bound) = bound(scope, name) {
            return Some(bound);
        }
        let of = id(self.ast.node(scope), "name").and_then(|of| self.ast.identifier_name(of))?;
        let outer = syntax::binding_scope(self.ast, self.parents, scope)?;
        self.exported(bound(outer, of)?, name)
    }

    /// What the namespaces among `declarations` bind as `name`.
    fn exported(&self, declarations: &[NodeId], name: &str) -> Option<&[NodeId]> {
        let scopes = self.bound.get(name)?;
        let mut namespaces = declarations
            .iter()
            .filter(|&&of| self.ast.node(of).syntax_kind == SyntaxKind::ModuleDeclaration);
        namespaces.find_map(|of| scopes.get(of).map(Vec::as_slice))
    }
}
