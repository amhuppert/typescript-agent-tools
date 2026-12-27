//! What a type has to list, for the member table of a type
//! (`presentation::table`): the properties and signatures that TypeScript
//! gives it, which alternatives it has, and where a member is declared. The
//! table spells them and gives them their rows.

use super::super::model::{
    DemandError, Index, NativeCompletion, NativeResult, NativeSequence, ObjectFlags, Property,
    Signature, SpecialName, TypeDemand, TypeFlags, TypeId, TypeView,
};
use super::expando::AssignedMember;
use super::{Evaluator, ReferenceDeclaration, ReferenceDisplay, ReferenceSymbol};
use crate::analysis::SemanticFailureReason;
use crate::project::sources::FileId;
use crate::references::Location;
use crate::syntax_kind::SyntaxKind;
use crate::types::TypeKey;

/// What one type, or one alternative of a union, has.
pub(in crate::project::semantic) struct Members {
    pub(in crate::project::semantic) ty: TypeId,
    pub(in crate::project::semantic) call_signatures: Vec<Signature>,
    pub(in crate::project::semantic) construct_signatures: Vec<Signature>,
    pub(in crate::project::semantic) index_signatures: Vec<ListedIndex>,
    pub(in crate::project::semantic) properties: Vec<Property>,
    /// The properties that assignments declare on the functions among what it is
    /// made of, whose types are not known.
    pub(in crate::project::semantic) assigned: Vec<AssignedMember>,
    /// What failed while these were established. TypeScript goes on after such
    /// an error with what it has, so that others may be missing here, but for
    /// those failures that are of the type of one which is listed
    /// (`DemandError::of_missing_members`).
    pub(in crate::project::semantic) failures: Vec<DemandError>,
}

/// An index signature, and why the type of its values is not established.
pub(in crate::project::semantic) struct ListedIndex {
    pub(in crate::project::semantic) index: Index,
    pub(in crate::project::semantic) failure: Option<DemandError>,
}

impl Members {
    fn none(ty: TypeId) -> Self {
        Self {
            ty,
            call_signatures: Vec::new(),
            construct_signatures: Vec::new(),
            index_signatures: Vec::new(),
            properties: Vec::new(),
            assigned: Vec::new(),
            failures: Vec::new(),
        }
    }

    /// A part of these, whose failures are kept beside it: one that fails
    /// altogether is empty, and leaves the others.
    fn part<T: Clone>(&mut self, part: NativeResult<Vec<T>>) -> Result<Vec<T>, DemandError> {
        match part {
            Err(failure) => {
                self.failures.push(recoverable(failure)?);
                Ok(Vec::new())
            }
            established => self.value(established),
        }
    }

    /// What the parts are asked of, whose failures are kept as theirs are.
    fn value<T: Clone>(&mut self, value: NativeResult<T>) -> Result<T, DemandError> {
        let completed = value?;
        let value = completed.value().clone();
        self.failures.extend(completed.admit().err());
        Ok(value)
    }

    pub(in crate::project::semantic) fn is_empty(&self) -> bool {
        self.properties.is_empty()
            && self.call_signatures.is_empty()
            && self.construct_signatures.is_empty()
            && self.index_signatures.is_empty()
    }
}

pub(in crate::project::semantic) struct Listed {
    /// The type alone, or each alternative of a union that has members.
    pub(in crate::project::semantic) alternatives: Vec<Members>,
    pub(in crate::project::semantic) is_union: bool,
    /// Which of `null` and `undefined` the type may be besides these.
    pub(in crate::project::semantic) nullish: Vec<SpecialName>,
}

impl Listed {
    /// What failed while these were established (`Members::failures`).
    pub(in crate::project::semantic) fn failures(&self) -> impl Iterator<Item = &DemandError> {
        self.alternatives.iter().flat_map(|of| &of.failures)
    }
}

/// `failure`, unless it stops the whole question.
fn recoverable(failure: DemandError) -> Result<DemandError, DemandError> {
    match failure.is_whole_operation_failure() {
        true => Err(failure),
        false => Ok(failure),
    }
}

/// What the constituents of an intersection have that is not of every array,
/// function or primitive.
#[derive(Default)]
struct Own {
    properties: Vec<TypeKey>,
    /// The types of the keys.
    indexes: Vec<TypeId>,
    /// Whether one of them is such a type.
    is_part: bool,
}

/// A declaration, by the kind of its syntax.
pub(in crate::project::semantic) struct Declared {
    pub(in crate::project::semantic) file: FileId,
    pub(in crate::project::semantic) location: Location,
    pub(in crate::project::semantic) kind: SyntaxKind,
}

impl Evaluator<'_, '_> {
    /// The members of `ty`. A union of which no alternative has any is listed
    /// as a type without members.
    pub(in crate::project::semantic) fn listed_members(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> Result<Listed, DemandError> {
        let alone = |members| Listed {
            alternatives: vec![members],
            is_union: false,
            nullish: Vec::new(),
        };
        let mut members = Members::none(ty);
        let of = self.constraint_or_type_completion(ty, consumer);
        let of = members.value(of)?;
        // An enum and boolean are unions too, which a message prints as one
        // type (`formatUnionTypes`).
        let is_one = self.is_enum_like(of) || self.model.has_type_flags(of, TypeFlags::BOOLEAN);
        let constituents = match is_one {
            true => None,
            false => self.model.union_constituents(of),
        };
        let Some(constituents) = constituents else {
            self.members_of(of, &mut members, consumer)?;
            return Ok(alone(members));
        };
        let mut nullish = Vec::new();
        let mut alternatives = Vec::new();
        let formatted = self.formatted_union_types_completion(&constituents, false, consumer);
        for alternative in members.part(formatted)? {
            if self.model.has_type_flags(alternative, TypeFlags::NULL) {
                nullish.push(SpecialName::Null);
            } else if self.model.has_type_flags(alternative, TypeFlags::UNDEFINED) {
                nullish.push(SpecialName::Undefined);
            } else {
                let mut members = Members::none(alternative);
                let of = self.constraint_or_type_completion(alternative, consumer);
                let listed = members
                    .value(of)
                    .and_then(|of| self.members_of(of, &mut members, consumer));
                // One that fails leaves the members of the others.
                if let Err(failure) = listed {
                    members.failures.push(recoverable(failure)?);
                }
                alternatives.push(members);
            }
        }
        if alternatives.iter().all(Members::is_empty) {
            for mut alternative in alternatives {
                members.failures.append(&mut alternative.failures);
                members.assigned.append(&mut alternative.assigned);
            }
            return Ok(alone(members));
        }
        // What failed for the union itself is said of its first alternative.
        alternatives[0].failures.append(&mut members.failures);
        Ok(Listed {
            is_union: alternatives.len() > 1,
            alternatives,
            nullish,
        })
    }

    /// `getReducedType`, and of a type that depends on a type parameter
    /// `getBaseConstraintOfType`, whose members it has.
    pub(super) fn constraint_or_type_completion(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let mut sequence = NativeSequence::new();
        let result = (|| {
            let ty = sequence.read(self.reduced_type_completion(ty, consumer))?;
            if !self.model.has_type_flags(ty, TypeFlags::INSTANTIABLE) {
                return Ok(ty);
            }
            match sequence.read(self.base_constraint_completion(ty, consumer))? {
                Some(constraint) => {
                    sequence.read(self.reduced_type_completion(constraint, consumer))
                }
                None => Ok(self.model.special(SpecialName::Unknown)),
            }
        })();
        sequence.finish(result)
    }

    /// Give `members` those of its type, whose constraint is `of`: signatures
    /// as `getSignaturesOfType` and `getIndexInfosOfType` give them, and
    /// `getPropertiesOfType`. All three ask for the apparent type of `ty`
    /// themselves, in which `this` is `ty`, so that `of` only says what kind
    /// of type it is. What every array, function and primitive has, by the
    /// global interface of its kind, is not its own.
    fn members_of(
        &mut self,
        of: TypeId,
        members: &mut Members,
        consumer: &Location,
    ) -> Result<(), DemandError> {
        let ty = members.ty;
        let assigned = self.assigned_completion(ty, consumer);
        members.assigned = members.part(assigned)?;
        if self.is_enum_like(of) {
            if let Some(symbol) = self.enum_of_type(of, consumer)? {
                let object = self.value_reference_type(symbol, consumer)?;
                let properties = self.properties_of_type_completion(object, consumer);
                members.properties = members.part(properties)?;
            }
            return Ok(());
        }
        let intersection = self.model.has_type_flags(of, TypeFlags::INTERSECTION);
        if !intersection && !self.has_own_members(of)? {
            return Ok(());
        }
        let properties = self.properties_of_type_completion(ty, consumer);
        members.properties = members.part(properties)?;
        let indexes = self.index_infos_of_type_completion(ty, consumer);
        let mut indexes = members.part(indexes)?;
        let signatures = self.call_signatures_completion(ty, consumer);
        members.call_signatures = members.part(signatures)?;
        let signatures = self.construct_signatures_completion(ty, consumer);
        members.construct_signatures = members.part(signatures)?;
        if intersection {
            // A brand: `string & { mark: 1 }`.
            let mut own = Own::default();
            self.own_members(of, &mut own, members, consumer)?;
            if own.is_part {
                members
                    .properties
                    .retain(|property| own.properties.contains(&property.key));
                let mut kept = Vec::new();
                for index in indexes {
                    let key = self.model.established_type(index.key_type)?;
                    if own.indexes.contains(&key) {
                        kept.push(index);
                    }
                }
                indexes = kept;
            }
        }
        for index in indexes {
            let failure = self.index_failure(&index, consumer)?;
            members
                .index_signatures
                .push(ListedIndex { index, failure });
        }
        // A function or constructor type, which its first line prints whole.
        // An interface or a class is printed by its name.
        let is_named = self
            .model
            .object_flags(of)?
            .intersects(ObjectFlags::CLASS | ObjectFlags::INTERFACE | ObjectFlags::REFERENCE);
        if members.properties.is_empty() && members.index_signatures.is_empty() && !is_named {
            members.call_signatures.clear();
            members.construct_signatures.clear();
        }
        Ok(())
    }

    /// Add to `own` what the constituents of the intersection `ty` have of
    /// their own, and the failures of that to `members`.
    fn own_members(
        &mut self,
        ty: TypeId,
        own: &mut Own,
        members: &mut Members,
        consumer: &Location,
    ) -> Result<(), DemandError> {
        for constituent in self.intersected(ty)? {
            let of = self.constraint_or_type_completion(constituent, consumer);
            let of = members.value(of)?;
            if self.model.has_type_flags(of, TypeFlags::INTERSECTION) {
                self.own_members(of, own, members, consumer)?;
            } else if self.has_own_members(of)? {
                let properties = self.properties_of_type_completion(constituent, consumer);
                let properties = members.part(properties)?;
                let keys = properties.iter().map(|property| property.key.clone());
                own.properties.extend(keys);
                let indexes = self.index_infos_of_type_completion(constituent, consumer);
                for index in members.part(indexes)? {
                    own.indexes
                        .push(self.model.established_type(index.key_type)?);
                }
            } else {
                own.is_part = true;
            }
        }
        Ok(())
    }

    /// Why the type that `index` gives its values is not established: that of
    /// the declaration of it, or of the first that it is made of.
    fn index_failure(
        &mut self,
        index: &Index,
        consumer: &Location,
    ) -> Result<Option<DemandError>, DemandError> {
        let components = index
            .components
            .iter()
            .flat_map(|components| components.iter());
        for &declaration in index.declaration.iter().chain(components) {
            let Some(recipe) = self.source.index_signature_of_declaration(declaration)? else {
                continue;
            };
            let Some(value) = &recipe.value_type else {
                continue;
            };
            let checked = self
                .check_type_completion(value)
                .and_then(NativeCompletion::admit);
            if let Err(failure) = checked {
                return recoverable(failure).map(Some);
            }
        }
        self.established_completion(index.value_type, consumer)
            .and_then(NativeCompletion::admit)
            .err()
            .map(recoverable)
            .transpose()
    }

    pub(super) fn intersected(&self, ty: TypeId) -> Result<Vec<TypeId>, DemandError> {
        Ok(match self.describe(ty)? {
            TypeView::Intersection(constituents) => constituents.to_vec(),
            _ => Vec::new(),
        })
    }

    /// Whether `ty`, which is no composite, is an object that is neither an
    /// array nor a tuple.
    fn has_own_members(&mut self, ty: TypeId) -> Result<bool, DemandError> {
        if !self.model.has_type_flags(ty, TypeFlags::OBJECT) {
            return Ok(false);
        }
        Ok(match self.describe(ty)? {
            TypeView::Reference(_) => self.reference_display(ty)? == ReferenceDisplay::Ordinary,
            _ => true,
        })
    }

    /// The enum whose type `ty` is, unless that is the type of one of its
    /// members (`getBaseTypeOfEnumLikeType`).
    fn enum_of_type(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> Result<Option<ReferenceSymbol>, DemandError> {
        let base = self
            .base_type_of_enum_like_completion(ty, consumer)?
            .admit()?;
        if self.model.regular_literal(base) != self.model.regular_literal(ty) {
            return Ok(None);
        }
        let Some(symbol) = self.reference_symbol_of_type(ty, consumer)? else {
            return Ok(None);
        };
        // The type of an enum with one member is that member's.
        match self.reference_symbol_flags(symbol, consumer)?.enum_member {
            true => self.reference_parent_of_symbol(symbol, consumer),
            false => Ok(Some(symbol)),
        }
    }

    /// The type that `demand` asks for. Recovery from an error is a failure to
    /// answer, not a type.
    pub(in crate::project::semantic) fn established_completion(
        &mut self,
        demand: TypeDemand,
        consumer: &Location,
    ) -> NativeResult<TypeId> {
        let ty = self.demand_completion(demand)?;
        if self.model.is_error_type(*ty.value()) {
            ty.admit()?;
            return Err(super::super::invalid_at_location(
                self.inputs,
                consumer,
                SemanticFailureReason::ErrorType,
                "its type is an error",
            )
            .into());
        }
        Ok(ty)
    }

    /// Whether `ty` is the error type that is written `any`. That of a name
    /// which nothing declares is written as the name.
    pub(in crate::project::semantic) fn is_unnamed_error(&self, ty: TypeId) -> bool {
        ty == self.model.native_error_type()
    }

    /// The declarations of `symbol` (`Symbol.declarations`) in their order.
    pub(in crate::project::semantic) fn declared(
        &mut self,
        symbol: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<Vec<Declared>, DemandError> {
        self.reference_symbol_declarations(symbol, consumer)?
            .into_iter()
            .map(|declaration| {
                let file = match declaration {
                    ReferenceDeclaration::Captured(declaration) => declaration.file,
                    ReferenceDeclaration::Json { file, .. } => file,
                };
                Ok(Declared {
                    file,
                    location: self.reference_declaration_location(declaration)?,
                    kind: self.reference_declaration_kind(declaration)?,
                })
            })
            .collect()
    }

    /// Those of a property. One without a symbol of its own has none.
    pub(in crate::project::semantic) fn property_declared(
        &mut self,
        property: &Property,
        consumer: &Location,
    ) -> Result<Vec<Declared>, DemandError> {
        match property.symbol {
            Some(symbol) => self.declared(ReferenceSymbol::from_property(symbol), consumer),
            None => Ok(Vec::new()),
        }
    }

    /// Where `signature` is declared, unless it is made of others.
    pub(in crate::project::semantic) fn signature_declared(
        &mut self,
        signature: &Signature,
    ) -> Result<Option<(FileId, Location)>, DemandError> {
        Ok(self.signature_declaration_root(signature.id)?.map(|root| {
            let location = super::super::location(self.inputs, root.file, root.span());
            (root.file, location)
        }))
    }

    /// Where `index` is declared, unless it is made of others.
    pub(in crate::project::semantic) fn index_declared(
        &mut self,
        index: &Index,
    ) -> Result<Option<(FileId, Location)>, DemandError> {
        index
            .declaration
            .map(|declaration| {
                let location = self.source.declaration_location(declaration)?;
                Ok((declaration.file, location))
            })
            .transpose()
    }
}
