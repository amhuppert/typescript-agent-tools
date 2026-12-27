//! The names in scope that the text of a file uses, and which declaration
//! each denotes: what `getSymbolAtLocation` gives for an identifier that is
//! resolved by its scope, read back from the completed bindings. A name after
//! a `.`, a label, a member's own name and the key of an object is no such
//! name.

use super::collect::{AliasKind, DeclKind, RefBase};
use super::index::OccurrenceRef;
use super::javascript::JsUnsupported;
use super::module_namespaces::ModuleNamespace;
use super::retained::{Bindings, File};
use super::{Occurrence, OccurrenceTarget, SymbolId, ValueDenotation};
use crate::Span;
use crate::project::sources::FileId;

/// One name of a file that its text uses.
#[derive(Debug, Clone, Copy)]
pub(in crate::project) struct UsedName {
    pub(in crate::project) span: Span,
    occurrence: OccurrenceRef,
    /// The meanings that its place asks for, or every one for an export list.
    meaning: u8,
}

impl UsedName {
    /// Whether `unread` may declare it, where the bindings have no declaration
    /// of it.
    pub(in crate::project) fn may_be_of(&self, unread: &JsUnsupported) -> bool {
        unread.declares() & self.meaning != 0
    }
}

/// Where the declaration that a name denotes is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::project) struct UsedSite {
    pub(in crate::project) file: FileId,
    pub(in crate::project) start: usize,
    /// Whether it has a meaning that the place of the name asks for: a type and
    /// a value of one name are two declarations.
    pub(in crate::project) is_meant: bool,
}

/// What a name denotes.
#[derive(Debug)]
pub(in crate::project) enum UsedTarget {
    /// All its declarations, in the order of the binder: none for a module
    /// object, or what a dependency exports without declaring it.
    Declared(Vec<UsedSite>),
    /// Something with no declaration that navigation lists, such as
    /// `undefined`, `arguments`, or the value of a JSON module.
    BuiltIn,
    /// Nothing: no declaration of the name is in scope, or its module or the
    /// export of that is missing.
    Unresolved,
}

impl Bindings {
    /// The names that the text of `file` uses, in its order.
    pub(in crate::project) fn used_names(&self, file: FileId) -> Vec<UsedName> {
        let facts: &File = &self.files[file.index()];
        let references = facts.refs.iter().filter_map(|reference| {
            let RefBase::Lexical(_) = reference.base else {
                return None;
            };
            let occurrence = OccurrenceRef {
                file,
                id: reference.source,
            };
            Some((
                self.index.occurrence(occurrence),
                occurrence,
                reference.meaning,
            ))
        });
        // `export { name }` names what is in scope, which has no reference of
        // its own.
        let exports = facts.aliases.iter().filter_map(|alias| {
            let AliasKind::Lexical { .. } = alias.kind else {
                return None;
            };
            let (_, name) = alias.target_name?;
            let (occurrence, found) = self.index.occurrence_from(file, name.start)?;
            Some((found, occurrence, super::meaning::ALL))
        });
        let mut names: Vec<UsedName> = references
            .chain(exports)
            .filter(|(found, ..)| found.span.start < found.span.end)
            .map(|(found, occurrence, meaning)| UsedName {
                span: found.span,
                occurrence,
                meaning,
            })
            .collect();
        names.sort_by_key(|name| name.span.start);
        names
    }

    /// The decoded text of a name.
    pub(in crate::project) fn used_text(&self, name: &UsedName) -> &str {
        self.index.text(self.index.occurrence(name.occurrence).name)
    }

    pub(in crate::project) fn used_target(&self, name: &UsedName) -> UsedTarget {
        let site = |file: FileId, start: usize| {
            let mut declarations = self.files[file.index()].decls.iter();
            UsedSite {
                file,
                start,
                is_meant: declarations.any(|declaration| {
                    declaration.anchor.start == start
                        && declaration.kind.meanings() & name.meaning != 0
                }),
            }
        };
        match self.index.occurrence(name.occurrence).target {
            OccurrenceTarget::Symbols(symbols) => {
                let sites = symbols
                    .iter()
                    .filter(|&&symbol| !self.is_module_object(symbol))
                    .flat_map(|&symbol| self.index.sites(symbol))
                    .map(|declared| site(declared.file, declared.span.start));
                UsedTarget::Declared(sites.collect())
            }
            OccurrenceTarget::NotReference(_) => {
                match self.value_denotation(name.occurrence.file, name.span.start) {
                    Some(ValueDenotation::Field {
                        owner,
                        name: member,
                        ..
                    }) => {
                        let sites = self.index.sites(*owner).iter().flat_map(|owner| {
                            self.enum_members(owner.file, owner.span.start, member)
                        });
                        UsedTarget::Declared(sites.map(|(file, start)| site(file, start)).collect())
                    }
                    Some(_) | None => UsedTarget::BuiltIn,
                }
            }
            OccurrenceTarget::Unresolved(_) | OccurrenceTarget::Missing(_) => {
                UsedTarget::Unresolved
            }
            OccurrenceTarget::Unsearched => {
                unreachable!("only a searched file is read, whose names are bound")
            }
        }
    }

    /// Whether an alias to a module denotes `symbol`, which the module as a
    /// whole declares.
    fn is_module_object(&self, symbol: SymbolId) -> bool {
        let is_it = |module: &ModuleNamespace| module.object.contains(&symbol);
        let mut files = self.index.sites(symbol).iter().map(|site| site.file);
        files.any(|file| self.module_object(file).is_some_and(is_it))
            || self.modules.ambient.iter().any(is_it)
    }

    /// Where the enum that is declared at `owner` of `file` declares `member`.
    fn enum_members<'a>(
        &'a self,
        file: FileId,
        owner: usize,
        member: &'a str,
    ) -> impl Iterator<Item = (FileId, usize)> + 'a {
        let declarations = &self.files[file.index()].decls;
        let members = declarations.iter().filter(move |declaration| {
            declaration.kind == DeclKind::EnumMember
                && *declaration.name == *member
                && declaration.member.as_ref().is_some_and(|binding| {
                    declarations[binding.owner.index()].anchor.start == owner
                })
        });
        members.map(move |declaration| (file, declaration.anchor.start))
    }

    /// Where the import is that gives `name` its meaning in its file, if one
    /// does: the one of that name there which denotes what it does, or more
    /// where what is imported has meanings that the place of `name` does not
    /// ask for.
    pub(in crate::project) fn used_import(&self, name: &UsedName) -> Option<usize> {
        let Occurrence { target, .. } = self.index.occurrence(name.occurrence);
        let gives = |import: &Occurrence<'_>| match (import.target, target) {
            (OccurrenceTarget::Symbols(imported), OccurrenceTarget::Symbols(used)) => {
                used.iter().all(|symbol| imported.contains(symbol))
            }
            (imported, used) => imported == used,
        };
        self.index
            .imports(name.occurrence.file, self.used_text(name))
            .find(gives)
            .map(|import| import.span.start)
    }
}
