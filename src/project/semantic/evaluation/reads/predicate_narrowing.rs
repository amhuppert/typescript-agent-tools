//! Narrowing by a type predicate and the narrowed type of a reference to a
//! candidate (`internal/checker/flow.go`): `narrowTypeByTypePredicate`,
//! `getNarrowedType` and `getNarrowedTypeWorker`. Predicate calls in
//! conditions and assertion calls narrow through the first; `instanceof`
//! (`instanceof.rs`) and private `#x in` (`in_keyword.rs`) reuse the second
//! with `checkDerived`.

use super::super::super::model::{
    DemandError, NativeCompletion, NativeResult, NativeSequence, Predicate, SpecialName, TypeFlags,
    TypeId,
};
use super::super::super::source::ExpressionRoot;
use super::super::Evaluator;
use super::super::facts::TypeFacts;
use super::super::relations::RelationKind;
use super::ReadState;
use crate::project::binding::NativePropertyKey;
use crate::references::Location;
use std::collections::HashMap;

/// The checker's `narrowedTypes`: `getNarrowedType` results for union inputs,
/// keyed by `(type, candidate, assumeTrue, checkDerived)`, for one request.
#[derive(Default)]
pub(super) struct NarrowedTypes(HashMap<(TypeId, TypeId, bool, bool), NativeCompletion<TypeId>>);

impl Evaluator<'_, '_> {
    /// `narrowTypeByTypePredicate`: an `any` reference is not narrowed to the
    /// global `Object` or `Function` type. The predicate argument
    /// (`getTypePredicateArgument`) that matches the reference narrows it by
    /// `getNarrowedType`; otherwise, under `strictNullChecks`, an optional
    /// chain containing the reference whose predicate excludes `undefined`
    /// (or, when false, admits only nullable types) removes nullability, and
    /// a discriminant access of the reference narrows by its property.
    pub(super) fn narrow_type_by_type_predicate_completion(
        &mut self,
        state: &ReadState<'_>,
        ty: TypeId,
        predicate: &Predicate,
        call: ExpressionRoot,
        assume_true: bool,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let Some(candidate) = predicate.value_type else {
                return Ok(ty);
            };
            let candidate = sequence.read(self.demand_completion(candidate))?;
            if self.model.has_type_flags(ty, TypeFlags::ANY)
                && sequence
                    .read(self.is_global_object_or_function_completion(candidate, state.location))?
            {
                return Ok(ty);
            }
            let Some(argument) =
                self.source
                    .type_predicate_argument(call.file, call.site, predicate.subject)?
            else {
                return Ok(ty);
            };
            let argument = ExpressionRoot {
                file: call.file,
                site: argument,
            };
            if sequence.read(self.matches_reference_completion(state, argument))? {
                return sequence.read(self.narrowed_type_completion(
                    ty,
                    candidate,
                    assume_true,
                    false,
                    state.location,
                ));
            }
            let mut ty = ty;
            if self.inputs.semantic_options().strict_null_checks
                && sequence.read(self.optional_chain_contains_completion(state, argument))?
                && if assume_true {
                    !sequence
                        .read(self.type_facts_completion(
                            candidate,
                            TypeFacts::EQUAL_UNDEFINED,
                            state.location,
                        ))?
                        .contains(TypeFacts::EQUAL_UNDEFINED)
                } else {
                    sequence.read(self.every_type_nullable_completion(candidate, state.location))?
                }
            {
                ty = sequence.read(self.adjusted_type_with_facts_completion(
                    ty,
                    TypeFacts::NOT_NULLABLE,
                    state.location,
                ))?;
            }
            let Some(access) =
                sequence.read(self.discriminant_property_access_completion(state, ty, argument))?
            else {
                return Ok(ty);
            };
            sequence.read(self.narrow_discriminant_completion(
                state,
                ty,
                access,
                |checker, property| {
                    checker.narrowed_type_completion(
                        property,
                        candidate,
                        assume_true,
                        false,
                        state.location,
                    )
                },
            ))
        })();
        sequence.finish(result)
    }

    /// Whether `ty` is the checker's `globalObjectType` or
    /// `globalFunctionType` identity.
    pub(super) fn is_global_object_or_function_completion(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> NativeResult<bool> {
        let mut sequence = NativeSequence::new();
        let result = (|| {
            Ok(ty
                == sequence
                    .read(self.global_object_identity_named_completion("Object", consumer))?
                || ty
                    == sequence
                        .read(self.global_object_identity_named_completion("Function", consumer))?)
        })();
        sequence.finish(result)
    }

    /// `getNarrowedType`: only a union input is cached, and only a completed
    /// worker result (a recovered one included) is published, as the
    /// compiler publishes after its worker returns. An interruption installs
    /// nothing.
    pub(super) fn narrowed_type_completion(
        &mut self,
        ty: TypeId,
        candidate: TypeId,
        assume_true: bool,
        check_derived: bool,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        if !self.model.has_type_flags(ty, TypeFlags::UNION) {
            return self.narrowed_type_worker_completion(
                ty,
                candidate,
                assume_true,
                check_derived,
                consumer,
            );
        }
        let key = (ty, candidate, assume_true, check_derived);
        if let Some(result) = self.reads.narrowed_types.0.get(&key) {
            return Ok(result.clone());
        }
        let result = self.narrowed_type_worker_completion(
            ty,
            candidate,
            assume_true,
            check_derived,
            consumer,
        )?;
        self.reads.narrowed_types.0.insert(key, result.clone());
        Ok(result)
    }

    /// `getNarrowedTypeWorker`. False: the candidate itself is `never`; a
    /// derived check removes the constituents derived from the candidate;
    /// otherwise the constituents outside the true narrowing remain, with
    /// `unknown` as its union and recombined. True: `any`/`unknown` and the
    /// candidate itself give the candidate; each candidate constituent picks
    /// the related constituents of the reference (through the key-property
    /// map when one exists), else intersections with generic constituents
    /// related by constraint; when none relates, subtype, then assignability
    /// either way, then the intersection.
    fn narrowed_type_worker_completion(
        &mut self,
        ty: TypeId,
        candidate: TypeId,
        assume_true: bool,
        check_derived: bool,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            if !assume_true {
                if ty == candidate {
                    return Ok(self.model.special(SpecialName::Never));
                }
                if check_derived {
                    return sequence.read(self.filter_type_completion(ty, |checker, subject| {
                        Ok(checker
                            .is_type_derived_from_completion(subject, candidate, consumer)?
                            .map(|derived| !derived))
                    }));
                }
                let ty = if self.model.has_type_flags(ty, TypeFlags::UNKNOWN) {
                    self.model.unknown_union()
                } else {
                    ty
                };
                let true_type = sequence
                    .read(self.narrowed_type_completion(ty, candidate, true, false, consumer))?;
                let filtered =
                    sequence.read(self.filter_type_completion(ty, |checker, subject| {
                        Ok(checker
                            .type_subset_of_completion(subject, true_type, consumer)?
                            .map(|subset| !subset))
                    }))?;
                return Ok(self.model.recombine_unknown(filtered));
            }
            if self
                .model
                .has_type_flags(ty, TypeFlags::ANY | TypeFlags::UNKNOWN)
                || ty == candidate
            {
                return Ok(candidate);
            }
            let key = if self.model.has_type_flags(ty, TypeFlags::UNION) {
                sequence.read(self.union_key_property_name_completion(ty, consumer))?
            } else {
                None
            };
            let narrowed =
                sequence.read(self.map_type_completion(candidate, consumer, |checker, n| {
                    checker.narrowed_candidate_completion(
                        ty,
                        n,
                        key.as_ref(),
                        check_derived,
                        consumer,
                    )
                }))?;
            if !self.model.has_type_flags(narrowed, TypeFlags::NEVER) {
                return Ok(narrowed);
            }
            if sequence.read(self.type_related_completion(
                candidate,
                ty,
                RelationKind::Subtype,
                consumer,
            ))? {
                return Ok(candidate);
            }
            if sequence.read(self.type_related_completion(
                ty,
                candidate,
                RelationKind::Assignable,
                consumer,
            ))? {
                return Ok(ty);
            }
            if sequence.read(self.type_related_completion(
                candidate,
                ty,
                RelationKind::Assignable,
                consumer,
            ))? {
                return Ok(candidate);
            }
            sequence.read(self.intersection_type_completion(vec![ty, candidate], consumer))
        })();
        sequence.finish(result)
    }

    /// `getNarrowedTypeWorker`'s mapping of one candidate constituent `n`.
    fn narrowed_candidate_completion(
        &mut self,
        ty: TypeId,
        n: TypeId,
        key: Option<&NativePropertyKey>,
        check_derived: bool,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            let mut matching = ty;
            if let Some(key) = key
                && let Some(discriminant) = sequence
                    .read(self.type_of_property_of_type_by_key_completion(n, key, consumer))?
                && let Some(constituent) = self.union_constituent_for_key(ty, discriminant)?
            {
                matching = constituent;
            }
            // Of directly related types, the more specific one: the candidate
            // for predicates when both relate, the reference's constituent for
            // derived checks (generics are not reflected in prototypes).
            let related = sequence.read(self.map_type_completion(
                matching,
                consumer,
                |checker, subject| {
                    checker.directly_related_completion(subject, n, check_derived, consumer)
                },
            ))?;
            if !self.model.has_type_flags(related, TypeFlags::NEVER) {
                return Ok(related);
            }
            sequence.read(self.map_type_completion(ty, consumer, |checker, subject| {
                if !checker
                    .model
                    .maybe_type_of_kind(subject, TypeFlags::INSTANTIABLE)
                {
                    return Ok(NativeCompletion::clean(
                        checker.model.special(SpecialName::Never),
                    ));
                }
                let mut sequence = NativeSequence::new();
                let result = (|| -> Result<TypeId, DemandError> {
                    let constraint =
                        sequence.read(checker.base_constraint_completion(subject, consumer))?;
                    let related = match constraint {
                        None => true,
                        Some(constraint) if check_derived => sequence.read(
                            checker.is_type_derived_from_completion(n, constraint, consumer),
                        )?,
                        Some(constraint) => sequence.read(checker.type_related_completion(
                            n,
                            constraint,
                            RelationKind::Subtype,
                            consumer,
                        ))?,
                    };
                    if related {
                        sequence
                            .read(checker.intersection_type_completion(vec![subject, n], consumer))
                    } else {
                        Ok(checker.model.special(SpecialName::Never))
                    }
                })();
                sequence.finish(result)
            }))
        })();
        sequence.finish(result)
    }

    /// `getNarrowedTypeWorker`'s direct relation of a reference constituent
    /// `t` and a candidate constituent `n`: derivation either way, or strict
    /// subtype then subtype either way; `never` when unrelated.
    fn directly_related_completion(
        &mut self,
        t: TypeId,
        n: TypeId,
        check_derived: bool,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| -> Result<TypeId, DemandError> {
            if check_derived {
                if sequence.read(self.is_type_derived_from_completion(t, n, consumer))? {
                    return Ok(t);
                }
                if sequence.read(self.is_type_derived_from_completion(n, t, consumer))? {
                    return Ok(n);
                }
                return Ok(self.model.special(SpecialName::Never));
            }
            for relation in [RelationKind::StrictSubtype, RelationKind::Subtype] {
                if sequence.read(self.type_related_completion(t, n, relation, consumer))? {
                    return Ok(t);
                }
                if sequence.read(self.type_related_completion(n, t, relation, consumer))? {
                    return Ok(n);
                }
            }
            Ok(self.model.special(SpecialName::Never))
        })();
        sequence.finish(result)
    }
}
