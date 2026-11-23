//! The lexical environments a direct `eval` can reach (ECMA-262
//! `PerformEval`): the binder's scopes from the scope of the call outward,
//! and the value names each one binds, as the binder bound them. Value flow
//! gives each scope that holds an eval its environment hubs (row 19).

use super::collect::{AliasBind, DeclKind, ScopeKind};
use super::ids::ScopeId;
use super::instances::Instance;
use crate::Span;
use crate::project::sources::FileId;
use crate::syntax_kind::SyntaxKind;

/// The value names one scope binds: each name token, and whether an
/// assignment may change the binding.
type Names = Box<[(Span, bool)]>;

/// One file's scopes, for the environments of its direct evals.
#[derive(Debug)]
pub(in crate::project) struct Environments {
    /// By scope, its parent.
    parents: Box<[Option<ScopeId>]>,
    /// By scope, the span of the node that owns it.
    owners: Box<[Option<Span>]>,
    /// By scope, the name token of each value name bound there, in source
    /// order, and whether an assignment there may change the binding (a
    /// `var`, `let`, function, class or parameter; constness of a `let`
    /// declaration list is the value flow facts' own question). Import
    /// aliases, enums, namespaces and a function or class expression's own
    /// name are read only. A script's top-level names are global bindings,
    /// which every script shares already (R4), and are not listed.
    names: Box<[Names]>,
}

impl Environments {
    pub(in crate::project) fn parent(&self, scope: ScopeId) -> Option<ScopeId> {
        self.parents[scope.index()]
    }
    pub(in crate::project) fn owner(&self, scope: ScopeId) -> Option<Span> {
        self.owners[scope.index()]
    }
    pub(in crate::project) fn names(&self, scope: ScopeId) -> &[(Span, bool)] {
        &self.names[scope.index()]
    }
}

impl super::retained::Bindings {
    /// The scope in which the binder looks up the reference or JSX site
    /// `(kind, span)` of `file` (`lookup_scopes`).
    pub(in crate::project) fn lookup_scope(
        &self,
        file: FileId,
        kind: SyntaxKind,
        span: Span,
    ) -> Option<ScopeId> {
        super::inputs::BindingFiles::Retained(self)
            .file(file)
            .lookup_scopes()
            .get((kind, span))
    }

    /// `file`'s scopes and the value names each binds (`Environments`).
    pub(in crate::project) fn environments(&self, file: FileId) -> Environments {
        let facts = super::inputs::BindingFiles::Retained(self).file(file);
        let scopes = facts.scopes();
        let module = facts.module();
        let mut names: Vec<Vec<(Span, bool)>> = vec![Vec::new(); scopes.len()];
        let listed = |scope: ScopeId| {
            let kind = scopes[scope.index()].kind;
            !(kind == ScopeKind::Root && !module)
        };
        for decl in facts.decls() {
            let Some(scope) = decl.lexical.filter(|&scope| listed(scope)) else {
                continue;
            };
            if decl.ambient {
                continue;
            }
            let assignable = match decl.kind {
                DeclKind::Var
                | DeclKind::Parameter
                | DeclKind::Let
                | DeclKind::Function
                | DeclKind::Class => true,
                DeclKind::Enum { constant: false } => false,
                DeclKind::Namespace { instance } if instance != Instance::NonInstantiated => false,
                _ => continue,
            };
            let assignable = assignable && scopes[scope.index()].kind != ScopeKind::ExpressionName;
            names[scope.index()].push((decl.anchor, assignable));
        }
        for alias in facts.aliases() {
            if alias.type_only {
                continue;
            }
            let scope = match &alias.bind {
                AliasBind::Lexical { scope, .. } | AliasBind::Both { scope, .. } => *scope,
                _ => continue,
            };
            if listed(scope) {
                names[scope.index()].push((alias.span, false));
            }
        }
        for list in &mut names {
            list.sort_by_key(|(span, _)| (span.start, span.end));
        }
        Environments {
            parents: scopes.iter().map(|scope| scope.parent).collect(),
            owners: scopes
                .iter()
                .map(|scope| scope.native_owner.map(|(_, span)| span))
                .collect(),
            names: names.into_iter().map(Vec::into_boxed_slice).collect(),
        }
    }
}
