//! Lexical rename follows a symbol's spelling only through transparent
//! aliases. The reference index follows the underlying symbol even across
//! explicit renames and default imports, whose local names are independent.

use super::collect::{AliasBind, AliasKind, Host, RefBase};
use super::index::OccurrenceRef;
use super::inputs::BindingFiles;
use super::reference_tokens::ReferenceTokenEntry;
use super::resolution::RefRef;
use super::{Bindings, ModuleResolution, OccurrenceTarget, SymbolId};
use crate::project::sources::FileId;
use crate::syntax_kind::SyntaxKind;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Name {
    Local(FileId),
    Export(FileId),
    /// Qualified names follow their receiver, never a local alias of
    /// the same spelling in the file containing the access.
    Qualified,
}

impl Bindings {
    /// resolveName for the head of a JSDoc link. Of the enclosing lexical
    /// bindings, only the nearest can supply its spelling. An explicit
    /// alias owns its own spelling even when it names the same symbol.
    pub(in crate::project) fn link_follows_rename(
        &self,
        file: FileId,
        at: usize,
        name: &str,
        sites: &HashSet<(FileId, usize)>,
    ) -> bool {
        let facts = BindingFiles::Retained(self).file(file);
        let declarations = facts
            .decls()
            .iter()
            .filter(|d| d.name.as_ref() == name)
            .filter_map(|d| Some((d.lexical?, d.anchor.start)));
        let imports = facts
            .aliases()
            .iter()
            .filter_map(|alias| match &alias.bind {
                AliasBind::Lexical { scope, name: local }
                | AliasBind::Both {
                    scope, name: local, ..
                } if local == name => Some((*scope, alias.span.start)),
                _ => None,
            });
        declarations
            .chain(imports)
            .filter_map(|(scope, start)| {
                let owner = &facts.scopes()[scope.index()];
                if matches!(owner.kind, super::collect::ScopeKind::Root) {
                    return Some((usize::MAX, start));
                }
                let (_, span) = owner.native_owner?;
                (span.start..span.end)
                    .contains(&at)
                    .then_some((span.end - span.start, start))
            })
            .min()
            .is_some_and(|(_, start)| sites.contains(&(file, start)))
    }

    /// The binder's declareModuleMember records the exporting host.
    /// Navigation's top-level outline also includes properties and locals
    /// inside blocks, neither of which introduces a file export.
    pub(in crate::project) fn unique_file_export(&self, file: FileId, name: &str) -> Option<usize> {
        let facts = &self.files[file.index()];
        if facts.aliases.iter().any(|a| {
            matches!(&a.bind,
                AliasBind::Export { host: Host::File, name: other }
                | AliasBind::Both { host: Host::File, name: other, .. } if other == name
            )
        }) {
            return None;
        }
        let mut declarations = facts.decls.iter().filter(
            |d| matches!(d.export.as_deref(), Some((Host::File, exported)) if exported == name),
        );
        let declaration = declarations.next()?;
        declarations
            .next()
            .is_none()
            .then_some(declaration.anchor.start)
    }

    pub(in crate::project) fn single_symbol(
        &self,
        file: FileId,
        offset: usize,
    ) -> Option<SymbolId> {
        match self.index.occurrence_at(file, offset)?.target {
            OccurrenceTarget::Symbols([one]) => Some(*one),
            _ => None,
        }
    }

    /// A different symbol exported through the same barrel may lose
    /// consumers when a star export becomes ambiguous. The selected group
    /// alone cannot observe this loss.
    pub(in crate::project) fn other_references(&self, name: &str, selected: SymbolId) -> usize {
        let mut seen = HashSet::new();
        let mut count = 0;
        // Declaration candidates exclude the imported end of an
        // explicit alias and names supplied by dependencies. Include
        // their uses through the decoded reference-token inventory.
        for token in self.reference_tokens(name, None).iter() {
            let ReferenceTokenEntry::Syntax(id) = token.entry else {
                continue;
            };
            let occurrence = self.index.occurrence(OccurrenceRef {
                file: token.file,
                id,
            });
            if let OccurrenceTarget::Symbols(symbols) = occurrence.target {
                for &symbol in symbols {
                    if symbol != selected && seen.insert(symbol) {
                        count += self.index.occurrences_of(symbol).len();
                    }
                }
            }
        }
        count
    }

    /// Only spellings in the selected group participate. An import/export
    /// specifier has two ends. In "import {x as x}", only the first x
    /// follows the remote declaration. Unrenamed exports and imports carry
    /// an independent spelling on to their consumers, even through cycles.
    pub(in crate::project) fn rename_sites(
        &self,
        symbol: SymbolId,
        old: &str,
        files: impl Iterator<Item = FileId>,
    ) -> Option<HashSet<(FileId, usize)>> {
        let mut sites = HashSet::new();
        for occurrence in self.index.occurrences_of(symbol) {
            let file = occurrence.occurrence.file;
            let token = self.index.occurrence(occurrence.occurrence);
            if self.index.text(token.name) == old {
                if self.single_symbol(file, token.span.start) != Some(symbol) {
                    return None;
                }
                sites.insert((file, token.span.start));
            }
        }
        let mut independent = HashSet::new();
        let mut forward: HashMap<Name, Vec<Name>> = HashMap::new();
        let mut tokens = HashMap::new();
        let affected = sites.iter().map(|s| s.0).collect::<HashSet<_>>();
        for &file in &affected {
            let facts = &self.files[file.index()];
            for alias in &facts.aliases {
                let local = (file, alias.span.start);
                let Some((_, target)) = alias.target_name else {
                    continue;
                };
                let source = (file, target.start);
                if !sites.contains(&local) && !sites.contains(&source) {
                    continue;
                }
                let origin = match &alias.kind {
                    AliasKind::Import { request, name } if name == old => {
                        match facts.modules[request.index()] {
                            ModuleResolution::File(from) => Some(Name::Export(from)),
                            _ => None,
                        }
                    }
                    AliasKind::Lexical { name, .. } if name == old => Some(Name::Local(file)),
                    _ => None,
                };
                if let Some(origin) = origin {
                    tokens.insert(source, origin);
                }
                if !sites.contains(&local) {
                    continue;
                }
                // The expression in an export assignment uses its local
                // name. The default or export= slot has a different key.
                let bound = match &alias.bind {
                    AliasBind::Lexical { name, .. } if name == old => Name::Local(file),
                    AliasBind::Export { name, .. } if name == old => Name::Export(file),
                    AliasBind::Both { name, .. } if name == old => {
                        independent.insert(Name::Export(file));
                        Name::Local(file)
                    }
                    _ => continue,
                };
                tokens.insert(local, bound);
                if source != local
                    || matches!(
                        alias.native_kind,
                        SyntaxKind::ImportClause
                            | SyntaxKind::NamespaceImport
                            | SyntaxKind::NamespaceExport
                            | SyntaxKind::ImportEqualsDeclaration
                    )
                {
                    independent.insert(bound);
                } else if let Some(origin) = origin {
                    forward.entry(origin).or_default().push(bound);
                }
            }
        }
        if independent.is_empty() {
            return Some(sites);
        }
        for file in files {
            let facts = &self.files[file.index()];
            for star in &facts.stars {
                if let ModuleResolution::File(from) = facts.modules[star.request.index()] {
                    forward
                        .entry(Name::Export(from))
                        .or_default()
                        .push(Name::Export(file));
                }
            }
        }
        let mut pending: Vec<_> = independent.iter().copied().collect();
        while let Some(bound) = pending.pop() {
            for next in forward.remove(&bound).into_iter().flatten() {
                if independent.insert(next) {
                    pending.push(next);
                }
            }
        }
        self.qualified_origins(&affected, &sites, &independent, &mut tokens);
        sites
            .retain(|site| !independent.contains(tokens.get(site).unwrap_or(&Name::Local(site.0))));
        Some(sites)
    }

    fn qualified_origins(
        &self,
        affected: &HashSet<FileId>,
        sites: &HashSet<(FileId, usize)>,
        independent: &HashSet<Name>,
        tokens: &mut HashMap<(FileId, usize), Name>,
    ) {
        // For ns.x and import("m").x, follow the module exporting x.
        // A plain reference to x in this file can be independent even
        // when ns.x still names the declaration being renamed.
        let mut namespaces = HashMap::new();
        for &name in independent {
            if let Name::Export(file) = name
                && let Some(ns) = self.module_namespace(file)
            {
                for &id in &ns.object {
                    namespaces.insert(id, name);
                }
            }
        }
        let inputs = BindingFiles::Retained(self);
        for &file in affected {
            for reference in inputs.references(file) {
                let site = (file, reference.span.start);
                if !sites.contains(&site) {
                    continue;
                }
                let origin = match reference.base {
                    RefBase::Lexical(_) => continue,
                    RefBase::Member(id) => {
                        let parent = inputs.reference(RefRef { file, id });
                        self.single_symbol(file, parent.span.start)
                            .and_then(|id| namespaces.get(&id).copied())
                            .unwrap_or(Name::Qualified)
                    }
                    RefBase::Module(request) => {
                        match self.files[file.index()].modules[request.index()] {
                            ModuleResolution::File(from) => Name::Export(from),
                            _ => Name::Qualified,
                        }
                    }
                };
                tokens.insert(site, origin);
            }
        }
    }
}
