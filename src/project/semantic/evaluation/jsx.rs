//! The symbols of intrinsic JSX tags (internal/checker/jsx.go). The types of
//! JSX elements and of their attributes stay deferred.

use super::super::model::{NativeResult, NativeSequence, TypeId};
use super::super::source::IntrinsicTag;
use super::{Evaluator, ReferenceSymbol};
use crate::project::binding::{NativeLookupMeaning, NativePropertyKey};
use crate::references::Location;

impl Evaluator<'_, '_> {
    /// `getIntrinsicTagSymbol`: the tag's member of `JSX.IntrinsicElements`,
    /// else the index signature that admits it. `None` is its unknown symbol,
    /// which `getSymbolOfNameOrPropertyAccessExpression` answers with nil.
    pub(super) fn intrinsic_tag_symbol_completion(
        &mut self,
        tag: &IntrinsicTag,
        consumer: &Location,
    ) -> NativeResult<Option<ReferenceSymbol>> {
        let mut sequence = NativeSequence::new();
        let result = (|| {
            let Some(elements) =
                sequence.read(self.jsx_type_completion("IntrinsicElements", tag, consumer))?
            else {
                return Ok(None);
            };
            if self.model.is_error_type(elements) {
                return Ok(None);
            }
            let name = NativePropertyKey::fixed(tag.name.as_bytes());
            if let Some(member) = sequence
                .read(self.reference_property_symbol_by_key_completion(elements, &name, consumer))?
            {
                return Ok(Some(member));
            }
            let key = self.model.string_literal_for_key(&name);
            if let Some(index) =
                sequence.read(self.applicable_index_symbol_completion(elements, key, consumer))?
            {
                return Ok(Some(ReferenceSymbol::from_property(index)));
            }
            // The index signature of an `any` base has no symbol.
            if sequence
                .read(self.applicable_index_info_completion(elements, key, consumer))?
                .is_some()
            {
                return self.reference_symbol_of_type(elements, consumer);
            }
            Ok(None)
        })();
        sequence.finish(result)
    }

    /// `getJsxType`: a type the tag's `JSX` namespace exports, or `None` for
    /// the error type of one it lacks.
    fn jsx_type_completion(
        &mut self,
        name: &str,
        tag: &IntrinsicTag,
        consumer: &Location,
    ) -> NativeResult<Option<TypeId>> {
        let mut sequence = NativeSequence::new();
        let result = (|| {
            let Some(namespace) = sequence.read(self.jsx_namespace_at_completion(tag, consumer))?
            else {
                return Ok(None);
            };
            match sequence.read(self.entity_export_completion(
                namespace,
                name,
                NativeLookupMeaning::TYPE,
                consumer,
            ))? {
                Some(symbol) => sequence
                    .read(self.declared_reference_type_completion(symbol, consumer))
                    .map(Some),
                None => Ok(None),
            }
        })();
        sequence.finish(result)
    }

    /// `getJsxNamespaceAt`: the `JSX` namespace exported by the file's
    /// automatic runtime, else by what `getJsxNamespace` names at the tag,
    /// else the global one.
    fn jsx_namespace_at_completion(
        &mut self,
        tag: &IntrinsicTag,
        consumer: &Location,
    ) -> NativeResult<Option<ReferenceSymbol>> {
        let mut sequence = NativeSequence::new();
        let result = (|| {
            let bindings = self.inputs.bindings;
            // `getJsxNamespaceContainerForImplicitImport`. A runtime the
            // program lacks is the unresolved dependency of its import.
            let container = match bindings.jsx_runtime_site(tag.file) {
                Some(runtime) => Some(self.reference_module_symbol(runtime, consumer)?),
                None => {
                    let name = bindings.jsx_namespace(tag.file).ok_or_else(|| {
                        super::super::internal("a file with a JSX tag retains no JSX namespace")
                    })?;
                    sequence.read(self.reference_name_at_node_completion(
                        tag.file,
                        tag.opening.0,
                        tag.opening.1,
                        name,
                        NativeLookupMeaning::NAMESPACE,
                        consumer,
                    ))?
                }
            };
            if let Some(container) = container
                && let Some(container) =
                    sequence.read(self.resolve_reference_symbol_completion(container, consumer))?
                && let Some(exported) = sequence.read(self.entity_export_completion(
                    container,
                    "JSX",
                    NativeLookupMeaning::NAMESPACE,
                    consumer,
                ))?
                && let Some(namespace) =
                    sequence.read(self.resolve_reference_symbol_completion(exported, consumer))?
                && !self.is_unknown_reference_symbol(namespace)
            {
                return Ok(Some(namespace));
            }
            match sequence.read(self.global_symbol_completion(
                "JSX",
                NativeLookupMeaning::NAMESPACE,
                consumer,
            ))? {
                Some(global) => Ok(sequence
                    .read(self.resolve_reference_symbol_completion(global, consumer))?
                    .filter(|&global| !self.is_unknown_reference_symbol(global))),
                None => Ok(None),
            }
        })();
        sequence.finish(result)
    }
}
