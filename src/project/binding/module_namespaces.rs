//! The module namespace object of each examined module (ECMA-262
//! `GetModuleNamespace`), resolved once at link time: what an alias to the
//! module object denotes, and each runtime export by name, resolved as a
//! named import of that module resolves it (`resolve_export`). Value flow
//! builds the namespace object from it, for namespace imports, `export * as`,
//! `import = require` and dynamic `import()`.

use super::collect::Host;
use super::ids::{RequestId, SymbolId};
use crate::project::sources::{FileId, Sources};
use crate::syntax_kind::SyntaxKind;
use std::collections::HashMap;

/// What one export name denotes at runtime.
#[derive(Debug, Clone)]
pub(in crate::project) enum ExportTarget {
    /// The value symbols the name resolves to, as an occurrence's target
    /// lists them (`index::Target::Symbols`), each with its first
    /// declaration site. A symbol no occurrence names, such as an anonymous
    /// `export default e` no import reads, has no site in the index; its
    /// declaration still names its binding.
    Symbols(Box<[(SymbolId, Option<super::index::Site>)]>),
    /// What a reference to the name would denote (`ValueDenotation`): a JSON
    /// module's value or one of its properties' values (`export { item }
    /// from "./d.json"`), an `import x = A.b` alias's variable or namespace
    /// field (`export import x = E.A`), a field of one object, or a value
    /// linking does not identify.
    Denoted(super::ValueDenotation),
    /// No examined declaration: a built-in or ambient value, a module outside
    /// the program, or a name that does not resolve. Reads of it are
    /// external.
    External,
}

/// The namespace objects of a project.
#[derive(Debug, Default)]
pub(in crate::project) struct ModuleNamespaces {
    /// By file: each searched one, and those of dependencies whose object
    /// searched code has a name for or takes as a value.
    pub(super) files: Vec<ModuleNamespace>,
    /// Of ambient modules (`declare module "x"`), under the same condition.
    pub(super) ambient: Vec<ModuleNamespace>,
    /// Which of those a request means.
    pub(super) requests: HashMap<(FileId, RequestId), usize>,
}

/// What has exports as an object has properties: a module, or a namespace that
/// the text declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::project) enum ExportingObject {
    Module(FileId),
    /// By its index in `ModuleNamespaces::ambient`.
    Ambient(usize),
    Namespace(SymbolId),
}

/// One module's namespace object.
#[derive(Debug, Default)]
pub(in crate::project) struct ModuleNamespace {
    /// The symbols an alias to the module object resolves to
    /// (`import * as`, `export * as`, `import = require`) when that object
    /// is the namespace; empty for a module with `export =`, whose aliases
    /// denote the exported value itself.
    pub(in crate::project) object: Box<[SymbolId]>,
    /// Each runtime export, by exact name in code-point order: the module's
    /// own exports and those its `export *` declarations reach
    /// (`GetExportedNames`), without type-only ones. A module with
    /// `export =` exports its value as `default`.
    pub(in crate::project) exports: Box<[(Box<str>, ExportTarget)]>,
    /// Whether this is a module of the program (a namespace exists).
    pub(in crate::project) module: bool,
}

impl ModuleNamespace {
    /// The symbols of the export `name`.
    pub(in crate::project) fn symbols_of(&self, name: &str) -> impl Iterator<Item = SymbolId> + '_ {
        let export = self.exports.iter().find(|(of, _)| **of == *name);
        let symbols = match export {
            Some((_, ExportTarget::Symbols(symbols))) => &symbols[..],
            Some((_, ExportTarget::Denoted(_) | ExportTarget::External)) | None => &[],
        };
        symbols.iter().map(|(symbol, _)| *symbol)
    }
}

impl super::retained::Bindings {
    /// The namespace object of module `file`; `None` for a script, a JSON
    /// file or a file outside the searched universe.
    pub(in crate::project) fn module_namespace(&self, file: FileId) -> Option<&ModuleNamespace> {
        self.module_object(file)
            .filter(|_| self.files[file.index()].search)
    }

    /// The same, and that of a dependency's module which searched code has a
    /// name for or takes as a value.
    pub(in crate::project) fn module_object(&self, file: FileId) -> Option<&ModuleNamespace> {
        self.modules
            .files
            .get(file.index())
            .filter(|namespace| namespace.module)
    }

    /// The namespace object that `object` is, unless the text declares it.
    pub(in crate::project) fn namespace_object(
        &self,
        object: ExportingObject,
    ) -> Option<&ModuleNamespace> {
        match object {
            ExportingObject::Module(file) => self.module_object(file),
            ExportingObject::Ambient(index) => self.modules.ambient.get(index),
            ExportingObject::Namespace(_) => None,
        }
    }

    /// Each object that has the value `symbol` as an export, and the name that
    /// it has there.
    pub(in crate::project) fn exported_by(
        &self,
        sources: &Sources,
        symbol: SymbolId,
    ) -> Vec<(ExportingObject, &str)> {
        let mut exports = Vec::new();
        let files = sources.ids().map(ExportingObject::Module);
        let ambient = (0..self.modules.ambient.len()).map(ExportingObject::Ambient);
        for object in files.chain(ambient) {
            let Some(module) = self.namespace_object(object) else {
                continue;
            };
            for (name, target) in &module.exports {
                if let ExportTarget::Symbols(symbols) = target
                    && symbols.iter().any(|(of, _)| *of == symbol)
                {
                    exports.push((object, &**name));
                }
            }
        }
        let namespaces = self.exporting_namespaces(symbol).into_iter();
        exports.extend(namespaces.map(|(of, name)| (ExportingObject::Namespace(of), name)));
        exports
    }

    /// Each namespace that a declaration of the value `symbol` is exported
    /// from, and the name that it has there.
    fn exporting_namespaces(&self, symbol: SymbolId) -> Vec<(SymbolId, &str)> {
        let mut namespaces = Vec::new();
        for site in self.index.sites(symbol) {
            let decls = super::inputs::BindingFiles::Retained(self)
                .file(site.file)
                .decls();
            let of_a_value = decls.iter().filter(|decl| {
                decl.anchor == site.span
                    && !matches!(
                        decl.native_kind,
                        SyntaxKind::InterfaceDeclaration | SyntaxKind::TypeAliasDeclaration
                    )
            });
            for decl in of_a_value {
                if let Some((Host::Namespace(namespace), name)) = decl.export.as_deref() {
                    let anchor = decls[namespace.index()].anchor;
                    let symbols = self.index.symbols_at(site.file, anchor.start);
                    namespaces.extend(symbols.into_iter().map(|symbol| (symbol, name.as_str())));
                }
            }
        }
        namespaces.sort_unstable();
        namespaces.dedup();
        namespaces
    }
}
