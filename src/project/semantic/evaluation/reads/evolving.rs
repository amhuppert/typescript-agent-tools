//! The evolving-array family of `getFlowTypeOfReference` (flow.go): the
//! request-local evolving object of an automatic array, the element types
//! its mutations add, its joins and its finalization into a manifest array.
//! The evolving object never leaves the flow read: every consumer outside
//! this family finalizes it first.

use super::super::super::model::{
    DemandError, NativeCompletion, NativeResult, NativeSequence, SpecialName, TypeFlags, TypeId,
    UnionReduction,
};
use super::super::super::source::{ArrayOperationSyntax, ExpressionRoot};
use super::super::Evaluator;
use super::{ReferenceNode, required};
use crate::project::binding::flow::Site;
use crate::project::sources::FileId;
use crate::references::Location;
use crate::syntax_kind::SyntaxKind;

impl Evaluator<'_, '_> {
    /// `getEvolvingArrayType`: the model interns one evolving object per
    /// element type.
    pub(super) fn evolving_array_type(&mut self, element: TypeId) -> TypeId {
        self.model.evolving_array(element)
    }

    /// `getElementTypeOfEvolvingArrayType`: `never` for any other type.
    fn element_type_of_evolving_array_type(&mut self, ty: TypeId) -> TypeId {
        self.model
            .evolving_array_element(ty)
            .unwrap_or_else(|| self.model.special(SpecialName::Never))
    }

    /// `isEvolvingArrayTypeList`: every member that is not `never` is an
    /// evolving array, and at least one is.
    pub(super) fn is_evolving_array_type_list(&self, types: &[TypeId]) -> bool {
        let mut evolving = false;
        for &ty in types {
            if !self.model.has_type_flags(ty, TypeFlags::NEVER) {
                if !self.model.is_evolving_array(ty) {
                    return false;
                }
                evolving = true;
            }
        }
        evolving
    }

    /// `getUnionOrEvolvingArrayType`'s evolving branch: the evolving array of
    /// the union of the members' element types.
    pub(super) fn evolving_array_union_completion(
        &mut self,
        types: &[TypeId],
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let elements = types
            .iter()
            .map(|&ty| self.element_type_of_evolving_array_type(ty))
            .collect();
        Ok(self
            .union_type_reduced_completion(elements, UnionReduction::Literal, None, None, consumer)?
            .map(|element| self.evolving_array_type(element)))
    }

    /// `addEvolvingArrayElementType`: the regular object-literal type of the
    /// base literal type of `node`'s context-free type. A subset of the
    /// current element type keeps the same evolving array; otherwise the new
    /// element type is the union without subtype reduction, which is deferred
    /// to `createFinalArrayType`.
    fn add_evolving_array_element_type_completion(
        &mut self,
        evolving: TypeId,
        node: ExpressionRoot,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let ty = sequence.read(self.context_free_expression_type_completion(node))?;
            let ty = sequence.read(self.base_type_of_literal_completion(ty, consumer))?;
            let added = self.regular_object_literal_type(ty, consumer)?;
            let element = self.model.evolving_array_element(evolving).ok_or_else(|| {
                super::super::super::internal("an element was added to a non-evolving type")
            })?;
            if sequence.read(self.type_subset_of_completion(added, element, consumer))? {
                return Ok(evolving);
            }
            let element = sequence.read(self.union_type_reduced_completion(
                vec![element, added],
                UnionReduction::Literal,
                None,
                None,
                consumer,
            ))?;
            Ok(self.evolving_array_type(element))
        })();
        sequence.finish(result)
    }

    /// `getTypeAtFlowArrayMutation` once its receiver matched and its
    /// antecedent is evolving: every call argument in order, or, for
    /// `x[i] = v`, the value only when the context-free type of `i` is
    /// number-like. The context-free question avoids rechecking the left
    /// operand, unlike `isEvolvingArrayOperationTarget`'s ordinary one.
    pub(super) fn evolved_array_mutation_completion(
        &mut self,
        file: FileId,
        mutation: Site,
        evolving: TypeId,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let root = |site| ExpressionRoot { file, site };
            if mutation.kind == SyntaxKind::CallExpression {
                let mut evolved = evolving;
                for argument in self.source.call_arguments(file, mutation)? {
                    evolved = sequence.read(self.add_evolving_array_element_type_completion(
                        evolved,
                        root(argument),
                        consumer,
                    ))?;
                }
                return Ok(evolved);
            }
            let assignment = self.source.flow_syntax(file, mutation)?;
            let access = required(assignment.left, "array element mutation has no left")?;
            let index = required(
                self.source.flow_syntax(file, access)?.argument,
                "array element mutation has no index",
            )?;
            let index = sequence.read(self.context_free_expression_type_completion(root(index)))?;
            if !sequence.read(self.type_assignable_to_kind_completion(
                index,
                TypeFlags::NUMBER_LIKE,
                false,
                consumer,
            ))? {
                return Ok(evolving);
            }
            let value = required(assignment.right, "array element mutation has no value")?;
            sequence.read(self.add_evolving_array_element_type_completion(
                evolving,
                root(value),
                consumer,
            ))
        })();
        sequence.finish(result)
    }

    /// `finalizeEvolvingArrayType` / `getFinalArrayType`: an evolving array
    /// becomes its final array, created once and published only after its
    /// calculation completes; any other type is unchanged.
    pub(super) fn finalize_evolving_array_type_completion(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let Some(element) = self.model.evolving_array_element(ty) else {
            return Ok(NativeCompletion::clean(ty));
        };
        if let Some(completed) = self.model.evolving_final_array(ty) {
            return Ok(completed.clone());
        }
        let completed = self.create_final_array_type_completion(element, consumer)?;
        self.model
            .publish_evolving_final_array(ty, completed.clone())?;
        Ok(completed)
    }

    /// `createFinalArrayType`: no element is `autoArrayType`; a union element
    /// is subtype-reduced before its array is created.
    fn create_final_array_type_completion(
        &mut self,
        element: TypeId,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        if self.model.has_type_flags(element, TypeFlags::NEVER) {
            return Ok(NativeCompletion::clean(
                self.automatic_array_type(consumer)?,
            ));
        }
        if let Some(types) = self.model.union_constituents(element) {
            return self
                .union_type_reduced_completion(
                    types.to_vec(),
                    UnionReduction::Subtype,
                    None,
                    None,
                    consumer,
                )?
                .and_then(|element| self.array_type_completion(element, consumer));
        }
        self.array_type_completion(element, consumer)
    }

    /// `isEmptyArrayAssignment`: a variable declaration initialized with
    /// `[]`, or a node other than a binding element whose parent is a binary
    /// expression with a `[]` right operand (an assignment, or a
    /// destructuring default).
    pub(super) fn is_empty_array_assignment(
        &mut self,
        file: FileId,
        target: Site,
    ) -> Result<bool, DemandError> {
        let syntax = self.source.flow_syntax(file, target)?;
        if target.kind == SyntaxKind::VariableDeclaration
            && let Some(initializer) = syntax.initializer
            && self.source.is_empty_array_literal(file, initializer)?
        {
            return Ok(true);
        }
        let Some(parent) = syntax
            .parent
            .filter(|parent| parent.kind == SyntaxKind::BinaryExpression)
        else {
            return Ok(false);
        };
        if target.kind == SyntaxKind::BindingElement {
            return Ok(false);
        }
        let right = required(
            self.source.flow_syntax(file, parent)?.right,
            "binary expression has no right operand",
        )?;
        Ok(self.source.is_empty_array_literal(file, right)?)
    }

    /// `isEvolvingArrayOperationTarget`: from `getReferenceRoot`, the object
    /// of `.length`, of a called `push` or `unshift`, or of an element
    /// assignment `x[i] = v` (not itself an assignment target) whose index's
    /// ordinary `getTypeOfExpression` is number-like.
    pub(super) fn is_evolving_array_operation_target_completion(
        &mut self,
        reference: ReferenceNode,
        consumer: &Location,
    ) -> NativeResult<bool> {
        let root = self.reference_root(reference)?;
        let Some(parent) = self.reference_syntax(root)?.parent else {
            return Ok(NativeCompletion::clean(false));
        };
        let Some(site) = parent.captured_site() else {
            return Err(super::super::super::internal(
                "a flow reference is the child of a checker-created node",
            )
            .into());
        };
        match self.source.array_operation_syntax(parent.file, site)? {
            ArrayOperationSyntax::LengthPushOrUnshift => Ok(NativeCompletion::clean(true)),
            ArrayOperationSyntax::ElementAssignment { object, argument }
                if root == ReferenceNode::from((parent.file, object)) =>
            {
                self.type_of_expression_completion(parent.file, argument)?
                    .and_then(|index| {
                        self.type_assignable_to_kind_completion(
                            index,
                            TypeFlags::NUMBER_LIKE,
                            false,
                            consumer,
                        )
                    })
            }
            ArrayOperationSyntax::ElementAssignment { .. } | ArrayOperationSyntax::Other => {
                Ok(NativeCompletion::clean(false))
            }
        }
    }
}
