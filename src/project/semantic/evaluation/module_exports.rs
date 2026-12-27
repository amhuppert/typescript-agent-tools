//! Request-owned module links over actual checker symbols. Traversal policy
//! is shared with loading; resolved late-container exports use the same worker
//! without publishing this module cache or its type-only export-star map.
use super::super::model::{
    DemandError, MembersView, NativeCompletion, NativeResult, NativeSequence, TypeFlags, TypeId,
};
use super::reference_symbols::ReferenceSymbolTable;
use super::{Evaluator, ReferenceDeclaration, ReferenceSymbol};
use crate::project::binding::{
    NativePropertyKey, NativeSymbolIdentity, ReferenceModuleSite, module_exports as worker,
};
use crate::references::Location;
use std::collections::HashMap;

#[derive(Clone)]
struct Links {
    exports: ReferenceSymbolTable,
    type_only: HashMap<NativePropertyKey, ReferenceDeclaration>,
    /// The first star export whose module is not resolved, so that a name
    /// which no other has may be one of its own.
    unresolved_star: Option<ReferenceModuleSite>,
}

#[derive(Default)]
pub(super) struct ModuleExports {
    links: HashMap<NativeSymbolIdentity, NativeResult<Links>>,
}

impl Evaluator<'_, '_> {
    /// `getExportsOfModule`: only the completed worker publishes these links.
    /// An allocated empty table is installed too; nil is never its final value.
    pub(super) fn reference_module_exports_worker_completion(
        &mut self,
        symbol: ReferenceSymbol,
        late_worker: bool,
        consumer: &Location,
    ) -> NativeResult<Option<ReferenceSymbolTable>> {
        let identity = self.reference_symbol_identity(symbol, consumer)?;
        if !late_worker {
            if let Some(links) = self.module_exports.links.get(&identity) {
                return links
                    .clone()
                    .map(|links| links.map(|links| Some(links.exports)));
            }
        }
        let mut operations = Symbols {
            checker: self,
            consumer,
            sequence: NativeSequence::new(),
            unresolved_star: None,
        };
        let result = (|| {
            let original = worker::Symbols::module(&mut operations, symbol)?;
            let exports = worker::exports(&mut operations, original)?;
            Ok(Links {
                exports: exports.symbols.into_iter().collect(),
                type_only: exports.type_only,
                unresolved_star: operations.unresolved_star,
            })
        })();
        let result = operations.sequence.finish(result);
        if !late_worker {
            self.module_exports.links.insert(identity, result.clone());
        }
        result.map(|links| links.map(|links| Some(links.exports)))
    }

    /// A recovery where `module` lacks an export `name` that one of its star
    /// exports may have, whose own module is not found. TypeScript passes over
    /// such a star and says that there is no such export.
    pub(super) fn lacks_export_completion(
        &self,
        module: ReferenceSymbol,
        name: &[u8],
        consumer: &Location,
    ) -> NativeResult<()> {
        // A star exports no default.
        if name == b"default" {
            return Ok(NativeCompletion::clean(()));
        }
        self.stars_are_found_completion(module, consumer)
    }

    /// A recovery where `module` has a star export whose own module is not
    /// found, so that a list of its exports may be without some.
    fn stars_are_found_completion(
        &self,
        module: ReferenceSymbol,
        consumer: &Location,
    ) -> NativeResult<()> {
        let identity = self.reference_symbol_identity(module, consumer)?;
        let links = self.module_exports.links.get(&identity);
        let star = links.and_then(|links| links.as_ref().ok()?.value().unresolved_star);
        match star {
            Some(site) => Ok(self
                .external_module_symbol_completion(site, consumer)?
                .map(|_| ())),
            None => Ok(NativeCompletion::clean(())),
        }
    }

    /// Whether `ty` is the type of a module or a namespace and of nothing
    /// that is merged with it: `resolveAnonymousTypeMembers` gives it the
    /// exports as members, no signature and no base type.
    pub(super) fn lists_exports_alone(&self, ty: TypeId) -> Result<bool, DemandError> {
        Ok(self.model.has_type_flags(ty, TypeFlags::OBJECT)
            && self.type_symbol_flags(ty)?.is_some_and(|flags| {
                flags.value_module && !(flags.class || flags.function || flags.method)
            }))
    }

    /// `resolveStructuredTypeMembers` for a question about one member, about the
    /// signatures or whether there is anything at all. What fails for the
    /// members of a module is whether an export that leads nowhere is a value
    /// and so in the list, which says nothing of the others: who asks for that
    /// one finds the failure there.
    pub(super) fn members_to_look_in_completion(
        &mut self,
        ty: TypeId,
        consumer: &Location,
    ) -> NativeResult<Option<MembersView>> {
        let members = self.structured_type_members_completion(ty, consumer)?;
        if members.clean_value().is_none() && self.lists_exports_alone(ty)? {
            return Ok(NativeCompletion::clean(members.value().clone()));
        }
        Ok(members)
    }

    /// The same for a property `name` that `ty`, the type of a module, lacks,
    /// or for the list of its properties without a name.
    pub(super) fn module_type_lacks_completion(
        &self,
        ty: TypeId,
        name: Option<&NativePropertyKey>,
        consumer: &Location,
    ) -> NativeResult<()> {
        let is_module = self.model.has_type_flags(ty, TypeFlags::OBJECT)
            && self
                .type_symbol_flags(ty)?
                .is_some_and(|flags| flags.value_module);
        if !is_module {
            return Ok(NativeCompletion::clean(()));
        }
        // The type of `import * as` may be a copy of the module's own.
        let module = match self.type_export_links(ty)? {
            Some(links) => Some(links.target),
            None => self.declared_symbol_of_type(ty, consumer)?,
        };
        let Some(module) = module else {
            return Ok(NativeCompletion::clean(()));
        };
        match name.map(NativePropertyKey::fixed_bytes) {
            None => self.stars_are_found_completion(module, consumer),
            Some(Some(name)) => self.lacks_export_completion(module, name, consumer),
            // A name that the checker made is no export's.
            Some(None) => Ok(NativeCompletion::clean(())),
        }
    }

    /// Reading `typeOnlyExportStarMap` never resolves exports. A clone's own
    /// links remain distinct from its export-type target and its raw table.
    pub(super) fn reference_module_type_only_export_declaration(
        &mut self,
        module: ReferenceSymbol,
        name: &[u8],
        consumer: &Location,
    ) -> Result<Option<ReferenceDeclaration>, DemandError> {
        let identity = self.reference_symbol_identity(module, consumer)?;
        Ok(match self.module_exports.links.get(&identity) {
            Some(Ok(links)) => links
                .value()
                .type_only
                .get(&NativePropertyKey::fixed(name))
                .copied(),
            Some(Err(_)) | None => None,
        })
    }

    /// Membership-only observation for value-module property inventories.
    pub(super) fn reference_module_type_only_export(
        &self,
        module: ReferenceSymbol,
        name: &[u8],
        consumer: &Location,
    ) -> Result<bool, DemandError> {
        let identity = self.reference_symbol_identity(module, consumer)?;
        if let Some(links) = self.module_exports.links.get(&identity) {
            return match links {
                Ok(links) => Ok(links
                    .value()
                    .type_only
                    .contains_key(&NativePropertyKey::fixed(name))),
                Err(_) => Ok(false),
            };
        }
        Ok(false)
    }
}

struct Symbols<'a, 'p, 's> {
    checker: &'a mut Evaluator<'p, 's>,
    consumer: &'a Location,
    sequence: NativeSequence,
    unresolved_star: Option<ReferenceModuleSite>,
}

impl worker::Symbols for Symbols<'_, '_, '_> {
    type Symbol = ReferenceSymbol;
    type Identity = NativeSymbolIdentity;
    type Declaration = ReferenceDeclaration;
    type Error = DemandError;
    fn module(
        &mut self,
        symbol: ReferenceSymbol,
    ) -> Result<worker::Module<ReferenceSymbol, NativeSymbolIdentity>, DemandError> {
        let identity = self
            .checker
            .reference_symbol_identity(symbol, self.consumer)?;
        let exports = self
            .checker
            .reference_raw_symbol_table(symbol, true)?
            .map(|raw| self.checker.reference_raw_table_entries(raw, self.consumer))
            .transpose()?
            .map(|table| table.iter().cloned().collect());
        Ok(worker::Module { identity, exports })
    }
    fn resolve(
        &mut self,
        symbol: ReferenceSymbol,
    ) -> Result<worker::Resolved<ReferenceSymbol>, DemandError> {
        Ok(
            match self.sequence.read(
                self.checker
                    .resolve_reference_symbol_completion(symbol, self.consumer),
            )? {
                Some(symbol) if self.checker.is_unknown_reference_symbol(symbol) => {
                    worker::Resolved::Unknown
                }
                Some(symbol) => worker::Resolved::Symbol(symbol),
                None => worker::Resolved::Absent,
            },
        )
    }
    fn merged(&mut self, symbol: ReferenceSymbol) -> Result<ReferenceSymbol, DemandError> {
        self.checker
            .get_merged_reference_symbol(symbol, self.consumer)
    }
    fn name(&mut self, symbol: ReferenceSymbol) -> Result<NativePropertyKey, DemandError> {
        self.checker.reference_symbol_key(symbol, self.consumer)
    }
    fn stars(
        &mut self,
        symbol: ReferenceSymbol,
    ) -> Result<Vec<worker::Star<ReferenceDeclaration>>, DemandError> {
        let mut result = Vec::new();
        for declaration in self
            .checker
            .reference_symbol_declarations(symbol, self.consumer)?
        {
            let ReferenceDeclaration::Captured(captured) = declaration else {
                return Err(super::super::internal(
                    "export-star symbol contains a non-syntax declaration",
                )
                .into());
            };
            let (_, span) = self.checker.source.diagnostic_lookup_node(captured)?;
            let (_, type_only) = self
                .checker
                .inputs
                .bindings
                .reference_export_star_recipe(captured.file, span)
                .map_err(|error| self.checker.generic_binding_failure(error, self.consumer))?;
            result.push(worker::Star {
                declaration,
                type_only,
            });
        }
        Ok(result)
    }
    fn star_module(
        &mut self,
        declaration: &ReferenceDeclaration,
    ) -> Result<Option<ReferenceSymbol>, DemandError> {
        let ReferenceDeclaration::Captured(captured) = *declaration else {
            return Err(super::super::internal("export-star request lacks captured syntax").into());
        };
        let (_, span) = self.checker.source.diagnostic_lookup_node(captured)?;
        let (site, _) = self
            .checker
            .inputs
            .bindings
            .reference_export_star_recipe(captured.file, span)
            .map_err(|error| self.checker.generic_binding_failure(error, self.consumer))?;
        let module = self
            .checker
            .reference_module_symbol_ignore_errors(site, self.consumer)?;
        if module.is_none() {
            self.unresolved_star.get_or_insert(site);
        }
        Ok(module)
    }
    fn supplemental_type(&mut self, symbol: ReferenceSymbol) -> Result<bool, DemandError> {
        let flags = self
            .sequence
            .read(self.checker.reference_symbol_flags_ex_completion(
                symbol,
                false,
                false,
                self.consumer,
            ))?;
        Ok(flags.type_or_namespace && !flags.value)
    }
}
