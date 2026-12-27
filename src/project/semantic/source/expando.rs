//! The assignments of a file that may declare a member of a function, as in
//! `f.label = "x"` (`bindExpandoPropertyAssignment`), and what each says of
//! itself. The evaluator resolves which function each belongs to.

use super::reference_imports::exact_text;
use super::{DeclarationIdentity, ExpressionRoot, Source};
use crate::NodeId;
use crate::project::binding::flow::Site;
use crate::project::semantic::model::DemandError;
use crate::project::sources::FileId;
use crate::references::Location;
use crate::syntax::{self, id};
use crate::syntax_kind::SyntaxKind;

/// `a.b.member = …` or `a.b[key] = …`.
pub(in crate::project::semantic) struct ExpandoAssignment {
    /// `a`, which the binder looks up by its name.
    pub(in crate::project::semantic) head: ExpressionRoot,
    /// `b`: each an export of what is before it (`lookupEntity`).
    pub(in crate::project::semantic) exports: Vec<String>,
    pub(in crate::project::semantic) member: ExpandoMember,
    /// Where the name of the member is.
    pub(in crate::project::semantic) place: Location,
    /// Whether what is assigned is a function that declares what it returns
    /// (`isExpandoPropertyFunctionWithReturnTypeAnnotation`).
    pub(in crate::project::semantic) annotated: bool,
    /// The scopes in which the binder looks `a` up.
    pub(in crate::project::semantic) scopes: Vec<DeclarationIdentity>,
}

pub(in crate::project::semantic) enum ExpandoMember {
    Named(String),
    /// The element access whose argument is an entity name, which names a member
    /// by its type (`isLateBindableAST`).
    Keyed(DeclarationIdentity),
}

impl Source<'_, '_> {
    /// Every one in `file`. A name that is neither fixed nor late bindable
    /// declares nothing.
    pub(in crate::project::semantic) fn expando_assignments(
        &mut self,
        file: FileId,
    ) -> Result<Vec<ExpandoAssignment>, DemandError> {
        let inputs = self.inputs;
        // A declaration file has no assignment, nor has JSON.
        if inputs.bindings.file_is_declaration(file) || inputs.bindings.file_is_json(file) {
            return Ok(Vec::new());
        }
        let captured = self.syntax(file)?;
        let (ast, parents) = (&captured.ast, &captured.parents);
        let mut assignments = Vec::new();
        for (index, node) in ast.nodes().iter().enumerate() {
            if node.syntax_kind != SyntaxKind::BinaryExpression {
                continue;
            }
            let assignment = NodeId(index);
            if syntax::assignment_declaration_kind(ast, assignment, false)
                != syntax::AssignmentDeclarationKind::Property
            {
                continue;
            }
            let Some(access) = id(node, "left") else {
                continue;
            };
            let (name, member) = match syntax::element_or_property_access_name(ast, access) {
                Some(name) => {
                    let text = exact_text(inputs, file, ast, name)?;
                    (name, ExpandoMember::Named(text))
                }
                None if syntax::is_late_bindable_ast(ast, access) => {
                    let Some(key) = id(ast.node(access), "argumentExpression") else {
                        continue;
                    };
                    let access = DeclarationIdentity::new(file, access);
                    (key, ExpandoMember::Keyed(access))
                }
                None => continue,
            };
            let mut exports = Vec::new();
            let mut head = id(ast.node(access), "expression");
            while let Some(entity) = head
                && ast.node(entity).syntax_kind == SyntaxKind::PropertyAccessExpression
            {
                if let Some(name) = id(ast.node(entity), "name") {
                    exports.push(exact_text(inputs, file, ast, name)?);
                }
                head = id(ast.node(entity), "expression");
            }
            exports.reverse();
            let Some(head) = head else {
                continue;
            };
            let annotated = id(node, "right").is_some_and(|value| {
                let value = ast.node(value);
                syntax::is_function_like_kind(value.syntax_kind) && id(value, "type").is_some()
            });
            let scopes = syntax::expando_scopes(ast, parents, assignment);
            let scopes = scopes.into_iter().flatten();
            assignments.push(ExpandoAssignment {
                head: ExpressionRoot {
                    file,
                    site: Site::new(ast, head),
                },
                exports,
                member,
                place: super::super::location(inputs, file, ast.token_span(name)),
                annotated,
                scopes: scopes
                    .map(|scope| DeclarationIdentity::new(file, scope))
                    .collect(),
            });
        }
        Ok(assignments)
    }

    /// `syntax::expando_function` of `declaration`.
    pub(in crate::project::semantic) fn expando_function(
        &mut self,
        declaration: DeclarationIdentity,
    ) -> Result<Option<DeclarationIdentity>, DemandError> {
        let captured = self.syntax(declaration.file)?;
        let function = syntax::expando_function(&captured.ast, &captured.parents, declaration.node);
        Ok(function.map(|function| DeclarationIdentity::new(declaration.file, function)))
    }

    /// The scope that has the name of `declaration`.
    pub(in crate::project::semantic) fn declaration_scope(
        &mut self,
        declaration: DeclarationIdentity,
    ) -> Result<Option<DeclarationIdentity>, DemandError> {
        let captured = self.syntax(declaration.file)?;
        let scope = syntax::binding_scope(&captured.ast, &captured.parents, declaration.node);
        Ok(scope.map(|scope| DeclarationIdentity::new(declaration.file, scope)))
    }
}
