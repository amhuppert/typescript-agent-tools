//! The names a file's JSX calls read (`program::jsx`), resolved once at link
//! time as the binder resolves the source forms the emit writes: the classic
//! factory's and fragment factory's head identifiers as references at each
//! element's lexical scope, and the automatic runtime's imports as named
//! imports of the runtime module (or, for `createElement`, of the base).

use super::ids::ScopeId;
use super::ids::SymbolId;
use crate::project::program::jsx::RuntimeName;
use crate::project::sources::FileId;
use crate::syntax_kind::SyntaxKind;

/// What one synthesized name denotes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::project) enum JsxTarget {
    /// The symbols the name resolves to, as an occurrence's target lists
    /// them (`index::Target::Symbols`).
    Symbols(Box<[SymbolId]>),
    /// The enclosing function's implicit `arguments` object (row 20).
    Arguments,
    /// No examined declaration: a built-in or ambient value, a module outside
    /// the program, or no declaration at all. The read is external.
    External,
    /// The base of the `createElement` fallback could not be resolved within
    /// this tool's limits (`jsx::Base::Unsupported`).
    Unsupported(String),
}

/// The resolved names of one file.
#[derive(Debug, Default)]
pub(in crate::project) struct JsxNames {
    /// Classic: by lookup scope, sorted, the factory head's and the fragment
    /// factory head's targets.
    pub(super) scopes: Box<[(ScopeId, JsxTarget, JsxTarget)]>,
    /// Automatic: each `RuntimeName::ALL` entry's target, in that order.
    pub(super) runtime: Box<[JsxTarget]>,
}

/// The request of a file's automatic runtime among its `requests`: the
/// import program loading adds for it (`program::jsx::implicit_runtime_import`).
pub(super) fn runtime_request(requests: &[super::ModuleRequest]) -> Option<super::ids::RequestId> {
    requests
        .iter()
        .position(|request| request.implicit == Some(super::ImplicitImport::JsxRuntime))
        .map(super::ids::RequestId::new)
}

impl super::retained::Bindings {
    /// The file's JSX transform and fallback base (`program::jsx`).
    pub(in crate::project) fn jsx_file(
        &self,
        file: FileId,
    ) -> &crate::project::program::jsx::FileJsx {
        super::inputs::BindingFiles::Retained(self).file(file).jsx()
    }

    /// The classic factory's head and the fragment factory's head as read at
    /// the opening element or fragment `(kind, span)`. `None` where the file
    /// is not classic or the site was not collected.
    pub(in crate::project) fn jsx_factory_heads(
        &self,
        file: FileId,
        kind: SyntaxKind,
        span: crate::Span,
    ) -> Option<(&JsxTarget, &JsxTarget)> {
        let facts = super::inputs::BindingFiles::Retained(self).file(file);
        let scope = facts.lookup_scopes().get((kind, span))?;
        let scopes = &self.jsx.get(file.index())?.scopes;
        let at = scopes
            .binary_search_by_key(&scope, |(scope, ..)| *scope)
            .ok()?;
        let (_, factory, fragment) = &scopes[at];
        Some((factory, fragment))
    }

    /// An automatic runtime name of the file. `None` where the file uses no
    /// automatic runtime.
    pub(in crate::project) fn jsx_runtime_name(
        &self,
        file: FileId,
        name: RuntimeName,
    ) -> Option<&JsxTarget> {
        let runtime = &self.jsx.get(file.index())?.runtime;
        let at = RuntimeName::ALL.iter().position(|&each| each == name)?;
        runtime.get(at)
    }
}
