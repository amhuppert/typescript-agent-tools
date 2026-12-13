//! Narrowing by `in` (`internal/checker/flow.go`): the `in` arm of
//! `narrowTypeByBinaryExpression`, `narrowTypeByInKeyword`,
//! `isTypePresencePossible` and `narrowTypeByPrivateIdentifierInInExpression`.
//! A private name's class narrows through the shared `getNarrowedType` with
//! `checkDerived` (`predicate_narrowing.rs`).

use super::super::super::model::{DemandError, NativeResult, NativeSequence, SpecialName, TypeId};
use super::super::super::source::ExpressionRoot;
use super::super::facts::TypeFacts;
use super::super::{Evaluator, ReferenceDeclaration};
use super::{ReadState, required};
use crate::project::binding::NativePropertyKey;
use crate::references::Location;
use crate::syntax_kind::SyntaxKind;

impl Evaluator<'_, '_> {
    /// `narrowTypeByBinaryExpression`'s `in` arm, in the compiler's order: a
    /// private name narrows by its class; otherwise, for a reference to a
    /// possibly missing property whose receiver is the right operand, a key
    /// naming that property removes (true) or keeps only (false) `undefined`;
    /// otherwise a right operand matching the reference narrows by a key
    /// usable as a property name. Each branch matches its reference before
    /// typing the key.
    pub(super) fn narrow_in_condition_completion(
        &mut self,
        state: &ReadState<'_>,
        ty: TypeId,
        expression: ExpressionRoot,
        assume_true: bool,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let syntax = self.source.flow_syntax(expression.file, expression.site)?;
            let child = |site| ExpressionRoot {
                file: expression.file,
                site,
            };
            let left = child(required(syntax.left, "in condition has no left")?);
            let right = child(required(syntax.right, "in condition has no right")?);
            if left.site.kind == SyntaxKind::PrivateIdentifier {
                return sequence.read(self.narrow_type_by_private_identifier_in_completion(
                    state,
                    ty,
                    left,
                    right,
                    assume_true,
                ));
            }
            let target = self.reference_candidate(right)?;
            if self.model.contains_missing_type(ty)
                && matches!(
                    state.reference.kind,
                    SyntaxKind::PropertyAccessExpression | SyntaxKind::ElementAccessExpression
                )
            {
                let receiver = required(
                    self.reference_syntax(state.reference)?.expression,
                    "condition reference access has no receiver",
                )?;
                if sequence.read(self.matching_reference_completion(
                    receiver,
                    target,
                    state.location,
                ))? {
                    let key =
                        sequence.read(self.type_of_expression_completion(left.file, left.site))?;
                    if let Some(key) = self.property_key_from_type(key)?
                        && let Some(name) =
                            sequence.read(self.reference_property_name_completion(
                                state.reference,
                                state.location,
                            ))?
                        && name == key
                    {
                        return sequence.read(self.type_with_facts_completion(
                            ty,
                            if assume_true {
                                TypeFacts::NOT_UNDEFINED
                            } else {
                                TypeFacts::EQUAL_UNDEFINED
                            },
                            state.location,
                        ));
                    }
                }
            }
            if sequence.read(self.matches_reference_completion(state, target))? {
                let key_type =
                    sequence.read(self.type_of_expression_completion(left.file, left.site))?;
                if let Some(key) = self.property_key_from_type(key_type)? {
                    return sequence.read(self.narrow_type_by_in_keyword_completion(
                        ty,
                        key_type,
                        &key,
                        assume_true,
                        state.location,
                    ));
                }
            }
            Ok(ty)
        })();
        sequence.finish(result)
    }

    /// `narrowTypeByInKeyword`: when some constituent may have the named
    /// property, keep the constituents where its presence (true) or absence
    /// (false) is possible; otherwise the true branch intersects with
    /// `Record<name, unknown>` (`getGlobalRecordSymbol`), and without a global
    /// `Record` the type is unchanged.
    fn narrow_type_by_in_keyword_completion(
        &mut self,
        ty: TypeId,
        name_type: TypeId,
        name: &NativePropertyKey,
        assume_true: bool,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            // `someType`: the first constituent where presence is possible.
            let mut known = false;
            let types = self.model.union_constituents(ty);
            for &constituent in types.as_deref().unwrap_or(&[ty]) {
                if sequence.read(self.is_type_presence_possible_completion(
                    constituent,
                    name,
                    true,
                    consumer,
                ))? {
                    known = true;
                    break;
                }
            }
            if known {
                return sequence.read(self.filter_type_completion(ty, |checker, constituent| {
                    checker.is_type_presence_possible_completion(
                        constituent,
                        name,
                        assume_true,
                        consumer,
                    )
                }));
            }
            if assume_true
                && let Some(record) =
                    sequence.read(self.global_record_symbol_completion(consumer))?
            {
                let declared =
                    sequence.read(self.declared_reference_type_completion(record, consumer))?;
                let unknown = self.model.special(SpecialName::Unknown);
                let record = sequence.read(self.type_alias_instantiation_completion(
                    record,
                    declared,
                    vec![name_type, unknown],
                    None,
                    consumer,
                ))?;
                return sequence
                    .read(self.intersection_type_completion(vec![ty, record], consumer));
            }
            Ok(ty)
        })();
        sequence.finish(result)
    }

    /// `isTypePresencePossible`: a property is possibly present when it is
    /// optional or partial, or when the branch is true; without one, an
    /// applicable index signature, or a false branch, makes it possible.
    fn is_type_presence_possible_completion(
        &mut self,
        ty: TypeId,
        name: &NativePropertyKey,
        assume_true: bool,
        consumer: &Location,
    ) -> NativeResult<bool> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<bool, DemandError> {
            if let Some(property) =
                sequence.read(self.property_of_type_by_key_completion(ty, name, consumer))?
            {
                let flags =
                    self.property_symbol_flags(self.property_symbol(&property, consumer)?)?;
                return Ok(flags.optional || flags.partial || assume_true);
            }
            Ok(sequence
                .read(self.applicable_index_info_for_key_completion(ty, name, consumer))?
                .is_some()
                || !assume_true)
        })();
        sequence.finish(result)
    }

    /// `narrowTypeByPrivateIdentifierInInExpression`: a right operand
    /// matching the reference narrows by the private name's lexical symbol
    /// (`getSymbolForPrivateIdentifierExpression`), asked only then: a static
    /// member's class value type, an instance member's class instance type.
    /// An undeclared name leaves the type.
    fn narrow_type_by_private_identifier_in_completion(
        &mut self,
        state: &ReadState<'_>,
        ty: TypeId,
        name: ExpressionRoot,
        right: ExpressionRoot,
        assume_true: bool,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let target = self.reference_candidate(right)?;
            if !sequence.read(self.matches_reference_completion(state, target))? {
                return Ok(ty);
            }
            let Some(symbol) = sequence
                .read(self.private_identifier_expression_symbol_completion(name, state.location))?
            else {
                return Ok(ty);
            };
            let class = self
                .reference_raw_parent_symbol(symbol, state.location)?
                .ok_or_else(|| {
                    super::super::super::internal("a private identifier symbol has no class parent")
                })?;
            let Some(ReferenceDeclaration::Captured(declaration)) =
                self.reference_symbol_value_declaration(symbol, state.location)?
            else {
                return Err(super::super::super::internal(
                    "a private identifier symbol has no captured value declaration",
                )
                .into());
            };
            let target = if self.source.declaration_has_static_modifier(declaration)? {
                sequence.read(self.value_reference_type_completion(class, state.location))?
            } else {
                sequence.read(self.declared_reference_type_completion(class, state.location))?
            };
            sequence.read(self.narrowed_type_completion(
                ty,
                target,
                assume_true,
                true,
                state.location,
            ))
        })();
        sequence.finish(result)
    }
}
