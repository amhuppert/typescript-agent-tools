//! The members that assignments declare on a function, as in `f.label = "x"`.
//!
//! TypeScript binds them as exports of the function
//! (`bindDeferredExpandoAssignment`), and those with a computed key when it
//! resolves these (`getResolvedMembersOrExportsOfSymbol`). The tables here do
//! not have them. So what looks a property up in a function's type, or lists
//! them all, asks for those that it lacks, and fails there: another property
//! that the name finds, such as one that every function inherits, or none,
//! would be a different answer.

use super::super::model::{DemandError, NativeResult, NativeSequence, TypeFlags, TypeId};
use super::super::source::expando::{ExpandoAssignment, ExpandoMember};
use super::super::source::{
    AccessKey, DeclarationIdentity, ReferenceSite, ReferenceSiteTarget, ReferenceSymbolRecipe,
};
use super::contextual::CheckMode;
use super::{Evaluator, ReferenceDeclaration, ReferenceSymbol};
use crate::analysis::{AnalysisError, SemanticFailureReason, SemanticReason};
use crate::project::binding::NativePropertyKey;
use crate::project::sources::FileId;
use crate::references::Location;
use crate::syntax_kind::SyntaxKind;
use crate::types::TypeKey;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const ASSIGNED: SemanticFailureReason = SemanticFailureReason::ExpandoSemanticsRequired;

/// One of them, at the first assignment to it.
#[derive(Clone)]
pub(in crate::project::semantic) struct AssignedMember {
    pub(super) key: NativePropertyKey,
    pub(in crate::project::semantic) name: TypeKey,
    pub(in crate::project::semantic) place: Location,
    annotated: bool,
}

/// What is assigned to one function, in source order.
type Assigned = Vec<ExpandoAssignment>;

#[derive(Default)]
pub(super) struct ExpandoState {
    files: HashMap<FileId, Rc<HashMap<DeclarationIdentity, Assigned>>>,
    functions: HashMap<DeclarationIdentity, Rc<Vec<AssignedMember>>>,
    /// Those whose computed keys are being checked, in which the others are
    /// known already, as the native links have the early symbols first.
    resolving: HashSet<DeclarationIdentity>,
}

impl Evaluator<'_, '_> {
    /// Those of the function that `ty` is the type of, which another
    /// declaration of the name in a namespace is not among.
    pub(in crate::project::semantic) fn assigned_members(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> Result<Rc<Vec<AssignedMember>>, DemandError> {
        if !self.model.has_type_flags(ty, TypeFlags::OBJECT)
            || !self
                .type_symbol_flags(ty)?
                .is_some_and(|flags| flags.function)
        {
            return Ok(Rc::default());
        }
        let Some(symbol) = self.declared_symbol_of_type(ty, consumer)? else {
            return Ok(Rc::default());
        };
        let Some(ReferenceDeclaration::Captured(function)) =
            self.reference_symbol_value_declaration(symbol, consumer)?
        else {
            return Ok(Rc::default());
        };
        if let Some(known) = self.expandos.functions.get(&function) {
            return Ok(known.clone());
        }
        let file = self.expandos_of_file(function.file, consumer)?;
        let Some(assigned) = file.get(&function) else {
            return Ok(Rc::default());
        };
        let is_first = self.expandos.resolving.insert(function);
        let members = self.members_of_assignments(symbol, assigned, is_first, consumer);
        if !is_first {
            return members.map(Rc::new);
        }
        self.expandos.resolving.remove(&function);
        let members = Rc::new(members?);
        self.expandos.functions.insert(function, members.clone());
        Ok(members)
    }

    /// What is assigned to the function that `ty` is the type of, or to each
    /// among the types that it is a union or an intersection of.
    pub(super) fn assigned_completion(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> NativeResult<Vec<AssignedMember>> {
        let mut sequence = NativeSequence::new();
        let assigned = self.collect_assigned(ty, &mut sequence, consumer);
        sequence.finish(assigned)
    }

    fn collect_assigned(
        &mut self,
        ty: TypeId,
        sequence: &mut NativeSequence,
        consumer: &Location,
    ) -> Result<Vec<AssignedMember>, DemandError> {
        let mut assigned = Vec::new();
        for part in sequence.read(self.parts_of_type_completion(ty, consumer))? {
            assigned.extend(self.assigned_members(part, consumer)?.iter().cloned());
        }
        Ok(assigned)
    }

    /// The types that `ty` is made of, in order: those of a union, of an
    /// intersection and of a constraint, or itself.
    pub(super) fn parts_of_type_completion(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> NativeResult<Vec<TypeId>> {
        let mut sequence = NativeSequence::new();
        let parts = self.collect_parts(ty, &mut sequence, consumer);
        sequence.finish(parts)
    }

    fn collect_parts(
        &mut self,
        ty: TypeId,
        sequence: &mut NativeSequence,
        consumer: &Location,
    ) -> Result<Vec<TypeId>, DemandError> {
        let mut parts = Vec::new();
        let mut rest = vec![ty];
        while let Some(ty) = rest.pop() {
            let ty = sequence.read(self.constraint_or_type_completion(ty, consumer))?;
            if let Some(constituents) = self.model.union_constituents(ty) {
                rest.extend(constituents.iter().rev());
            } else if self.model.has_type_flags(ty, TypeFlags::INTERSECTION) {
                rest.extend(self.intersected(ty)?.into_iter().rev());
            } else {
                parts.push(ty);
            }
        }
        Ok(parts)
    }

    /// Fail where an assignment declares `key` of the function that `ty` is the
    /// type of.
    pub(super) fn fail_for_assigned_member(
        &mut self,
        ty: TypeId,
        key: &NativePropertyKey,
        consumer: &Location,
    ) -> Result<(), DemandError> {
        let assigned = self.assigned_members(ty, consumer)?;
        match assigned.iter().find(|member| member.key == *key) {
            Some(member) => Err(self.assigned_member_failure(member)),
            None => Ok(()),
        }
    }

    /// Whether an assignment declares `name` of the function that `ty` is the
    /// type of, and says nothing of its type (`getExplicitTypeOfSymbol`).
    pub(super) fn is_assigned_without_annotation(
        &mut self,
        ty: TypeId,
        name: &str,
        consumer: &Location,
    ) -> Result<bool, DemandError> {
        let key = NativePropertyKey::fixed(name.as_bytes());
        let assigned = self.assigned_members(ty, consumer)?;
        let member = assigned.iter().find(|member| member.key == key);
        Ok(member.is_some_and(|member| !member.annotated))
    }

    /// Whether `site` failed with `failure` as `name` in `f.name` or
    /// `f["name"]`, where an assignment declares it of the function `f`. That
    /// member has a symbol of its own, which relates to no other
    /// (`forEachRelatedSymbol`).
    pub(in crate::project::semantic) fn is_assigned_member_at(
        &mut self,
        site: &ReferenceSite,
        failure: &DemandError,
    ) -> Result<bool, DemandError> {
        let AnalysisError::Semantic(error) = failure.error() else {
            return Ok(false);
        };
        let ReferenceSiteTarget::Captured { root, .. } = site.target else {
            return Ok(false);
        };
        if error.reason != SemanticReason::Failure(ASSIGNED) {
            return Ok(false);
        }
        let (object, name) = match self.source.reference_symbol_recipe(root)? {
            ReferenceSymbolRecipe::ExpressionProperty { object, name } => (object, name),
            ReferenceSymbolRecipe::Access { root, .. } => {
                let recipe = self.source.access_recipe(root)?;
                match recipe.key {
                    AccessKey::Name { name, private, .. } if !private => (recipe.receiver, name),
                    AccessKey::Name { .. } | AccessKey::Element(_) => return Ok(false),
                }
            }
            _ => return Ok(false),
        };
        let ty = self
            .check_expression_cached_ex_completion(&object, CheckMode::NORMAL)?
            .admit()?;
        let ty = self
            .non_nullable_type_if_needed_completion(ty, &site.selection)?
            .admit()?;
        let key = NativePropertyKey::fixed(name.as_bytes());
        let assigned = self.assigned_members(ty, &site.selection)?;
        Ok(assigned.iter().any(|member| member.key == key))
    }

    /// Why the type of `member` is not known.
    pub(in crate::project::semantic) fn assigned_member_failure(
        &self,
        member: &AssignedMember,
    ) -> DemandError {
        super::super::failure_at_location(
            self.inputs,
            &member.place,
            ASSIGNED,
            "a member that an assignment to a function declares is not supported",
        )
        .into()
    }

    fn members_of_assignments(
        &mut self,
        function: ReferenceSymbol,
        assigned: &Assigned,
        with_keyed: bool,
        consumer: &Location,
    ) -> Result<Vec<AssignedMember>, DemandError> {
        let mut members: Vec<AssignedMember> = Vec::new();
        for assignment in assigned {
            let place = &assignment.place;
            let key = match &assignment.member {
                ExpandoMember::Named(name) => NativePropertyKey::fixed(name.as_bytes()),
                ExpandoMember::Keyed(_) if !with_keyed => continue,
                ExpandoMember::Keyed(access) => {
                    // `isLateBindableAST`, then `isTypeUsableAsPropertyName`.
                    let access = self.source.late_bindable_name_expression(*access)?;
                    let Some((key, _)) = access else {
                        continue;
                    };
                    let checked = self.check_expression_cached_completion(key.file, key.site)?;
                    let Some(key) = self.property_key_from_type(checked.admit()?)? else {
                        continue;
                    };
                    key
                }
            };
            // It declares nothing where a namespace that merges with the
            // function has the name.
            let raw = self.reference_raw_symbol_table(function, true)?;
            let declared = match raw {
                Some(raw) => self.reference_raw_table_lookup(raw, &key, consumer)?,
                None => None,
            };
            if declared.is_none() && members.iter().all(|other| other.key != key) {
                members.push(AssignedMember {
                    name: self.project_property_key(&key, None, &[], place)?,
                    key,
                    place: place.clone(),
                    annotated: assignment.annotated,
                });
            }
        }
        Ok(members)
    }

    /// What is assigned in `file`, by the function of each.
    fn expandos_of_file(
        &mut self,
        file: FileId,
        consumer: &Location,
    ) -> Result<Rc<HashMap<DeclarationIdentity, Assigned>>, DemandError> {
        if let Some(known) = self.expandos.files.get(&file) {
            return Ok(known.clone());
        }
        let mut functions: HashMap<DeclarationIdentity, Assigned> = HashMap::new();
        for assignment in self.source.expando_assignments(file)? {
            // `resolveName` looks in more scopes than the binder does here
            // (`lookupName`), so that the scope of what it finds decides.
            let head = *self
                .reference_resolved_identifier_symbol_completion(assignment.head, consumer)?
                .value();
            let head = self.reference_export_symbol_of_value_if_exported(head, consumer)?;
            let mut function = None;
            if let Some((declaration, scope)) = self.function_and_scope(head, consumer)? {
                for &from in &assignment.scopes {
                    if scope == from || self.are_one_namespace(scope, from, consumer)? {
                        function = Some(declaration);
                    }
                }
            }
            for export in &assignment.exports {
                let Some(within) = function else {
                    break;
                };
                let within = self.reference_raw_symbol_of_declaration(within)?;
                let within = match within {
                    Some(symbol) => self.reference_own_module_export(symbol, export, consumer)?,
                    None => None,
                };
                let found = match within {
                    Some(symbol) => self.function_and_scope(symbol, consumer)?,
                    None => None,
                };
                function = found.map(|(function, _)| function);
            }
            if let Some(function) = function {
                functions.entry(function).or_default().push(assignment);
            }
        }
        let functions = Rc::new(functions);
        self.expandos.files.insert(file, functions.clone());
        Ok(functions)
    }

    /// The function that takes what is assigned to the name of `symbol`, and
    /// the scope that has that name.
    fn function_and_scope(
        &mut self,
        symbol: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<Option<(DeclarationIdentity, DeclarationIdentity)>, DemandError> {
        let Some(ReferenceDeclaration::Captured(declaration)) =
            self.reference_symbol_value_declaration(symbol, consumer)?
        else {
            return Ok(None);
        };
        let Some(function) = self.source.expando_function(declaration)? else {
            return Ok(None);
        };
        let scope = self.source.declaration_scope(declaration)?;
        Ok(scope.map(|scope| (function, scope)))
    }

    /// Whether two scopes are blocks of one namespace, whose exports each has.
    fn are_one_namespace(
        &mut self,
        one: DeclarationIdentity,
        other: DeclarationIdentity,
        consumer: &Location,
    ) -> Result<bool, DemandError> {
        let mut symbols = Vec::new();
        for scope in [one, other] {
            if self.source.declaration_kind(scope)? != SyntaxKind::ModuleDeclaration {
                return Ok(false);
            }
            let symbol = self.reference_raw_symbol_of_declaration(scope)?;
            let identity = symbol.map(|symbol| self.reference_symbol_identity(symbol, consumer));
            symbols.push(identity.transpose()?);
        }
        Ok(symbols[0].is_some() && symbols[0] == symbols[1])
    }
}
