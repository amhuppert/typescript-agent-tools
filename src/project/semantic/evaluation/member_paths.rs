//! The members that a declaration has through its type, one segment of a
//! dotted name at a time. Selection owns the name and its declarations
//! (`selection::through`); this asks the checker about each step.

use super::super::model::{DemandError, NativeCompletion, SpecialName, TypeFlags, TypeId};
use super::{Evaluator, ReferenceSymbol};
use crate::analysis::SemanticFailureReason;
use crate::project::binding::{NativePropertyKey, NativePropertyKeyKind};
use crate::references::Location;
use crate::syntax_kind::SyntaxKind;

/// What the next segment of a name is asked of.
#[derive(Clone, Copy)]
pub(in crate::project::semantic) struct Denoted {
    pub(in crate::project::semantic) symbol: ReferenceSymbol,
    /// The symbol is a declaration, and so may name a type, or a module, whose
    /// members are its exports, besides having a value. A member has a value
    /// alone.
    pub(in crate::project::semantic) declaration: bool,
    /// What the module or namespace that it was found in exports by its name,
    /// which may be an alias of the symbol.
    pub(in crate::project::semantic) export: Option<ReferenceSymbol>,
    /// What has the type of its value, where that is not the symbol.
    valued: Option<ReferenceSymbol>,
    /// What declares its type, where that is not the symbol: what `import type`
    /// names, beside a value with that name.
    typed: Option<ReferenceSymbol>,
    type_: bool,
    value: bool,
    module: bool,
}

/// One of the things that a name may be at once, each with members of its own:
/// `type User` and `const User`, or a class and a namespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::project::semantic) enum Side {
    /// The type that it declares.
    Type,
    /// The module or namespace, whose exports are its members.
    Exports,
    /// Its value.
    Value,
}

impl Denoted {
    /// The sides that it has, in the order in which a name is asked of them.
    pub(in crate::project::semantic) fn sides(self) -> impl Iterator<Item = Side> {
        let all = [
            (Side::Type, self.type_),
            (Side::Exports, self.module),
            (Side::Value, self.value),
        ];
        all.into_iter()
            .filter(|(_, has)| *has)
            .map(|(side, _)| side)
    }

    pub(in crate::project::semantic) fn is_module(self) -> bool {
        self.module
    }

    /// The side of which the name itself has a type: the first that has one. A
    /// namespace may have none.
    pub(in crate::project::semantic) fn typed(self) -> Option<Side> {
        self.sides().find(|&side| side != Side::Exports)
    }
}

/// What one side of a name has by the next segment.
pub(in crate::project::semantic) struct Members {
    pub(in crate::project::semantic) symbols: Vec<Denoted>,
    /// How many alternatives of a union have the member, and of how many, where
    /// the union itself has no such property.
    pub(in crate::project::semantic) alternatives: Option<(usize, usize)>,
}

/// Why it has nothing by that.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::project::semantic) enum Lacking {
    /// Its type has no such property.
    Property,
    /// Nor has it, but it has an index signature that a use of one reads.
    Indexed,
    /// It is a type without members to find.
    Special(SpecialName),
}

impl Evaluator<'_, '_> {
    /// What `symbol`, the symbol of a declaration or an import of one, denotes
    /// (`resolveAlias`). An alias of nothing is a failure.
    pub(in crate::project::semantic) fn denoted(
        &mut self,
        symbol: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<Denoted, DemandError> {
        let mut target = symbol;
        let mut valued = None;
        if let Some(module) = self.namespace_import_module(symbol, consumer)? {
            target = module;
            valued = Some(symbol);
        } else if self.reference_symbol_flags(symbol, consumer)?.alias {
            target = self.aliased(symbol, consumer)?;
        }
        let flags = self.reference_symbol_flags(target, consumer)?;
        // A module's exports include the static members of a class that it
        // merges with, and the members of an enum. The binder has the value of
        // `export default` as a property too (`bindExportAssignment`).
        let is_property = flags.property && !self.is_export_assignment(target, consumer)?;
        // An import merges with a value of its name, and stays the alias of a
        // type (`getDeclaredTypeOfAlias`).
        let typed = match flags.alias && !flags.type_ {
            true => Some(self.aliased(target, consumer)?),
            false => None,
        };
        let is_type = match typed {
            Some(typed) => self.reference_symbol_flags(typed, consumer)?.type_,
            None => flags.type_,
        };
        let is_member = is_property || flags.method || flags.accessor || flags.enum_member;
        Ok(match is_member {
            true => Self::member(target),
            false => Denoted {
                symbol: target,
                declaration: true,
                export: None,
                valued,
                typed: typed.filter(|_| is_type),
                type_: is_type,
                value: flags.value,
                module: flags.module,
            },
        })
    }

    /// What the alias `symbol` is one of. One of nothing is a failure.
    fn aliased(
        &mut self,
        symbol: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<ReferenceSymbol, DemandError> {
        self.resolve_alias_target_completion(symbol, consumer)?
            .admit()?
            .filter(|&target| !self.is_unknown_reference_symbol(target))
            .ok_or_else(|| {
                DemandError::from(super::super::invalid_at_location(
                    self.inputs,
                    consumer,
                    SemanticFailureReason::UnresolvedSymbol,
                    "the import names nothing",
                ))
            })
    }

    /// A member, which has a value alone.
    fn member(symbol: ReferenceSymbol) -> Denoted {
        Denoted {
            symbol,
            declaration: false,
            export: None,
            valued: None,
            typed: None,
            type_: false,
            value: true,
            module: false,
        }
    }

    fn is_export_assignment(
        &mut self,
        symbol: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<bool, DemandError> {
        let declarations = self.reference_symbol_declarations(symbol, consumer)?;
        let Some(&first) = declarations.first() else {
            return Ok(false);
        };
        Ok(self.reference_declaration_kind(first)? == SyntaxKind::ExportAssignment)
    }

    /// What the module or namespace that `of` is exports as `name`, which may
    /// be an alias (`getExportOfModule`). Where it has none, a star export of a
    /// module that is not resolved may have it, which is a failure.
    pub(in crate::project::semantic) fn export_named(
        &mut self,
        of: Denoted,
        name: &str,
        consumer: &Location,
    ) -> Result<Option<ReferenceSymbol>, DemandError> {
        let export = self
            .reference_module_export_symbol_completion(of.symbol, name, consumer)?
            .admit()?;
        if export.is_none() {
            self.lacks_export_completion(of.symbol, name.as_bytes(), consumer)?
                .admit()?;
        }
        Ok(export)
    }

    /// What `export`, one of those, denotes.
    pub(in crate::project::semantic) fn denoted_export(
        &mut self,
        export: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<Members, DemandError> {
        let denoted = Denoted {
            export: Some(export),
            ..self.denoted(export, consumer)?
        };
        Ok(Members {
            symbols: vec![denoted],
            alternatives: None,
        })
    }

    /// The properties named `name` (`getPropertyOfType`) of `ty`, the type of a
    /// side, without null and undefined, as `of?.name` reads it. Two classes
    /// may each declare a private name of one type, so there can be several.
    /// Where a union has no such property and some of its alternatives do, it
    /// is the property of these.
    pub(in crate::project::semantic) fn members_named(
        &mut self,
        ty: TypeId,
        name: &str,
        consumer: &Location,
    ) -> Result<Result<Members, Lacking>, DemandError> {
        let found = self.properties_named(ty, name, consumer)?;
        Ok(found.map(|(symbols, alternatives)| Members {
            symbols: symbols.into_iter().map(Self::member).collect(),
            alternatives,
        }))
    }

    /// The type of the value of `of`, or the one that it declares. Recovery
    /// from an error is a failure to answer, not a type.
    pub(in crate::project::semantic) fn denoted_type(
        &mut self,
        of: Denoted,
        side: Side,
        consumer: &Location,
    ) -> Result<TypeId, DemandError> {
        let ty = match side {
            Side::Type => self.declared_reference_type(of.typed.unwrap_or(of.symbol), consumer)?,
            Side::Exports | Side::Value => {
                self.value_reference_type(of.valued.unwrap_or(of.symbol), consumer)?
            }
        };
        if self.model.is_error_type(ty) {
            return Err(super::super::invalid_at_location(
                self.inputs,
                consumer,
                SemanticFailureReason::ErrorType,
                "the type of this declaration is an error",
            )
            .into());
        }
        Ok(ty)
    }

    /// `symbol`, a member that a class or an interface declares, as a use of
    /// it through that type has it: `this` is the type there
    /// (`resolveObjectTypeMembers`). Another symbol is itself.
    pub(in crate::project::semantic) fn member_of_its_type(
        &mut self,
        symbol: ReferenceSymbol,
        consumer: &Location,
    ) -> Result<ReferenceSymbol, DemandError> {
        let Some(parent) = self.reference_parent_of_symbol(symbol, consumer)? else {
            return Ok(symbol);
        };
        let flags = self
            .reference_symbol_native_flags(parent, consumer)?
            .type_flags();
        if !(flags.class || flags.interface) {
            return Ok(symbol);
        }
        let ty = self.declared_reference_type(parent, consumer)?;
        let key = self.reference_symbol_key(symbol, consumer)?.clone();
        // What else fails in the type, such as a base, is not of this member,
        // which has its declared type then.
        let property =
            match self.property_of_type_by_key_flags_completion(ty, &key, false, false, consumer) {
                Ok(completed) => completed.value().clone(),
                Err(failure) if failure.is_whole_operation_failure() => return Err(failure),
                Err(_) => None,
            };
        let Some(property) = property else {
            return Ok(symbol);
        };
        let member = ReferenceSymbol::from_property(self.property_symbol(&property, consumer)?);
        // A static member may have the name of another.
        let declarations = self.reference_symbol_declarations(symbol, consumer)?;
        let is_it = self.reference_symbol_declarations(member, consumer)? == declarations;
        Ok(if is_it { member } else { symbol })
    }

    /// The type that a member has through what it was found in, of the side
    /// that a name is asked for first.
    pub(in crate::project::semantic) fn member_type(
        &mut self,
        member: Denoted,
        consumer: &Location,
    ) -> Result<TypeId, DemandError> {
        match member.typed() {
            Some(Side::Type) => {
                self.declared_reference_type(member.typed.unwrap_or(member.symbol), consumer)
            }
            Some(_) => self.value_reference_type(member.symbol, consumer),
            None => Err(super::super::failure_at_location(
                self.inputs,
                consumer,
                SemanticFailureReason::UnsupportedSemanticForm,
                "the selected member has no declared or value type",
            )
            .into()),
        }
    }

    #[allow(clippy::type_complexity)]
    fn properties_named(
        &mut self,
        ty: TypeId,
        name: &str,
        consumer: &Location,
    ) -> Result<Result<(Vec<ReferenceSymbol>, Option<(usize, usize)>), Lacking>, DemandError> {
        let specials = [
            (TypeFlags::ANY, SpecialName::Any),
            (TypeFlags::UNKNOWN, SpecialName::Unknown),
            (TypeFlags::NEVER, SpecialName::Never),
            (TypeFlags::VOID, SpecialName::Void),
            (TypeFlags::UNDEFINED, SpecialName::Undefined),
            (TypeFlags::NULL, SpecialName::Null),
        ];
        for (flag, name) in specials {
            if self.model.has_type_flags(ty, flag) {
                return Ok(Err(Lacking::Special(name)));
            }
        }
        let ty = self.non_nullable_type(ty, consumer)?;
        if name.starts_with('#') {
            // The key of a private name has its class in it, which a use of
            // it takes from the classes around (`lookupSymbolForPrivateIdentifierDeclaration`).
            let mut found = Vec::new();
            for property in self.properties_of_type_completion(ty, consumer)?.admit()? {
                let symbol =
                    ReferenceSymbol::from_property(self.property_symbol(&property, consumer)?);
                let key = self.reference_symbol_key(symbol, consumer)?;
                if let NativePropertyKeyKind::Private { description, .. } = key.kind()
                    && description == name.as_bytes()
                {
                    found.push(symbol);
                }
            }
            if !found.is_empty() {
                return Ok(Ok((found, None)));
            }
        }
        let apparent = self.apparent_type(ty, consumer)?;
        let key = NativePropertyKey::fixed(name.as_bytes());
        if let Some(property) = self.property_keyed(apparent, &key, consumer)? {
            return Ok(Ok((vec![property], None)));
        }
        if let Some((property, alternatives)) =
            self.property_of_alternatives(apparent, &key, consumer)?
        {
            return Ok(Ok((vec![property], Some(alternatives))));
        }
        let index = self.applicable_index_info_for_key(apparent, &key, consumer)?;
        Ok(Err(match index {
            Some(_) => Lacking::Indexed,
            None => Lacking::Property,
        }))
    }

    fn property_keyed(
        &mut self,
        ty: TypeId,
        key: &NativePropertyKey,
        consumer: &Location,
    ) -> Result<Option<ReferenceSymbol>, DemandError> {
        let of_const_enum = self.is_const_enum_object_type(ty, consumer)?;
        let property = self
            .property_of_type_by_key_flags_completion(ty, key, of_const_enum, false, consumer)?
            .admit()?;
        let Some(property) = property else {
            return Ok(None);
        };
        let symbol = self.property_symbol(&property, consumer)?;
        Ok(Some(ReferenceSymbol::from_property(symbol)))
    }

    /// The property `key` of the alternatives of the union `ty` that have it,
    /// as a use has it that is narrowed to them (`filterType`), and how many
    /// they are of those that a message lists (`formatUnionTypes`).
    #[allow(clippy::type_complexity)]
    fn property_of_alternatives(
        &mut self,
        ty: TypeId,
        key: &NativePropertyKey,
        consumer: &Location,
    ) -> Result<Option<(ReferenceSymbol, (usize, usize))>, DemandError> {
        let Some(constituents) = self.model.union_constituents(ty) else {
            return Ok(None);
        };
        let listed = self
            .formatted_union_types_completion(&constituents, false, consumer)?
            .admit()?;
        let mut count = 0;
        for &alternative in &listed {
            let alternative = self.apparent_type(alternative, consumer)?;
            count += usize::from(self.property_keyed(alternative, key, consumer)?.is_some());
        }
        if count == 0 {
            return Ok(None);
        }
        let having = self
            .filter_type_completion(ty, |evaluator, alternative| {
                let alternative = evaluator.apparent_type(alternative, consumer)?;
                let property = evaluator.property_keyed(alternative, key, consumer)?;
                Ok(NativeCompletion::clean(property.is_some()))
            })?
            .admit()?;
        let having = self.apparent_type(having, consumer)?;
        let property = self.property_keyed(having, key, consumer)?;
        Ok(property.map(|property| (property, (count, listed.len()))))
    }
}
