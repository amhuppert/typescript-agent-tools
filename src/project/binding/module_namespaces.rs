//! The module namespace object of each examined module (ECMA-262
//! `GetModuleNamespace`), resolved once at link time: what an alias to the
//! module object denotes, and each runtime export by name, resolved as a
//! named import of that module resolves it (`resolve_export`). Value flow
//! builds the namespace object from it, for namespace imports, `export * as`,
//! `import = require` and dynamic `import()`.

use super::ids::SymbolId;
use crate::project::sources::FileId;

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

impl super::retained::Bindings {
    /// The namespace object of module `file`; `None` for a script, a JSON
    /// file or a file outside the searched universe.
    pub(in crate::project) fn module_namespace(&self, file: FileId) -> Option<&ModuleNamespace> {
        self.modules
            .get(file.index())
            .filter(|namespace| namespace.module)
    }
}
