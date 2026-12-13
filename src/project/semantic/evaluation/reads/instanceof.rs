//! Narrowing by `instanceof` (`internal/checker/flow.go`):
//! `narrowTypeByInstanceof` and `getInstanceType`. The narrowed type is the
//! shared `getNarrowedType` with `checkDerived` (`predicate_narrowing.rs`).
//! Checking the expression itself (`resolveInstanceofExpression`,
//! `calls/instanceof.rs`) is a separate question.

use super::super::super::model::{DemandError, NativeResult, NativeSequence, TypeFlags, TypeId};
use super::super::super::source::ExpressionRoot;
use super::super::Evaluator;
use super::super::facts::TypeFacts;
use super::{ReadState, required};
use crate::references::Location;
use crate::types::{TypePredicateKind, TypePredicateSubject};

impl Evaluator<'_, '_> {
    /// `narrowTypeByInstanceof`: the reference candidate of the left operand
    /// is matched before the right operand is typed; an optional chain
    /// containing the reference only removes nullability in the true branch
    /// under `strictNullChecks`. A right operand derived from the global
    /// `Object` whose `[Symbol.hasInstance]` method (the binary
    /// `getEffectsSignature`) has an `x is T` predicate on its first
    /// parameter narrows by `T`; otherwise one derived from the global
    /// `Function` narrows by its instance type, except that `any` is not
    /// narrowed to `Object` or `Function` and the false branch narrows only by
    /// a non-empty object type.
    pub(super) fn narrow_type_by_instanceof_completion(
        &mut self,
        state: &ReadState<'_>,
        ty: TypeId,
        expression: ExpressionRoot,
        assume_true: bool,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let syntax = self.source.flow_syntax(expression.file, expression.site)?;
            let left = self.reference_candidate(ExpressionRoot {
                file: expression.file,
                site: required(syntax.left, "instanceof condition has no left")?,
            })?;
            if !sequence.read(self.matches_reference_completion(state, left))? {
                if assume_true
                    && self.inputs.semantic_options().strict_null_checks
                    && sequence.read(self.optional_chain_contains_completion(state, left))?
                {
                    return sequence.read(self.adjusted_type_with_facts_completion(
                        ty,
                        TypeFacts::NOT_NULLABLE,
                        state.location,
                    ));
                }
                return Ok(ty);
            }
            let right = required(syntax.right, "instanceof condition has no right")?;
            let right_type =
                sequence.read(self.type_of_expression_completion(expression.file, right))?;
            let object = sequence
                .read(self.global_object_identity_named_completion("Object", state.location))?;
            if !sequence.read(self.is_type_derived_from_completion(
                right_type,
                object,
                state.location,
            ))? {
                return Ok(ty);
            }
            if let Some(signature) = sequence
                .read(self.effects_signature_completion(expression.file, expression.site))?
                && let Some(predicate) = sequence
                    .read(self.type_predicate_of_signature_completion(&signature, state.location))?
                && predicate.kind == TypePredicateKind::Is
                && predicate.subject == TypePredicateSubject::ParameterIndex(0)
            {
                let candidate = predicate.value_type.ok_or_else(|| {
                    super::super::super::internal("an identifier type predicate has no type")
                })?;
                let candidate = sequence.read(self.demand_completion(candidate))?;
                return sequence.read(self.narrowed_type_completion(
                    ty,
                    candidate,
                    assume_true,
                    true,
                    state.location,
                ));
            }
            let function = sequence
                .read(self.global_object_identity_named_completion("Function", state.location))?;
            if !sequence.read(self.is_type_derived_from_completion(
                right_type,
                function,
                state.location,
            ))? {
                return Ok(ty);
            }
            let instance = sequence.read(self.map_type_completion(
                right_type,
                state.location,
                |checker, constructor| {
                    checker.instance_type_completion(constructor, state.location)
                },
            ))?;
            if self.model.has_type_flags(ty, TypeFlags::ANY)
                && sequence
                    .read(self.is_global_object_or_function_completion(instance, state.location))?
                || !assume_true
                    && !(self.model.has_type_flags(instance, TypeFlags::OBJECT)
                        && !sequence.read(
                            self.is_empty_anonymous_object_type_completion(
                                instance,
                                state.location,
                            ),
                        )?)
            {
                return Ok(ty);
            }
            sequence.read(self.narrowed_type_completion(
                ty,
                instance,
                assume_true,
                true,
                state.location,
            ))
        })();
        sequence.finish(result)
    }

    /// `getInstanceType`: a constructor's non-`any` `prototype` property type,
    /// else the union of its erased construct signatures' return types, else
    /// the empty object type (objects it creates are unknown).
    fn instance_type_completion(
        &mut self,
        constructor: TypeId,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            if let Some(prototype) = sequence.read(self.type_of_property_of_type_completion(
                constructor,
                "prototype",
                consumer,
            ))? && !self.model.has_type_flags(prototype, TypeFlags::ANY)
            {
                return Ok(prototype);
            }
            let signatures =
                sequence.read(self.signatures_of_type_completion(constructor, true, consumer))?;
            if signatures.is_empty() {
                return Ok(self.model.empty_object_type());
            }
            let mut returns = Vec::with_capacity(signatures.len());
            for signature in signatures.iter() {
                let erased =
                    sequence.read(self.erased_signature_completion(signature, consumer))?;
                returns.push(
                    sequence
                        .read(self.get_return_type_of_signature_completion(&erased, consumer))?,
                );
            }
            sequence.read(self.union_type_ex_completion(returns, None, None, consumer))
        })();
        sequence.finish(result)
    }
}
