//! What TypeScript's checker asks about a name that `resolveName` did not
//! find, to say why (`onFailedToResolveSymbol`): what the same name is with
//! another meaning, and which name in scope is spelled almost like it.

use super::{
    LexicalLookup, LookupMeaning, Meanings, NameLookup, NameTable, Need, Resolution, Resolver,
    Step, Task, ValueOrigin, flags, target_flags,
};
use crate::project::binding::collect::ScopeKind;
use crate::project::binding::ids::{ScopeId, SymbolId, TableId};
use crate::project::binding::meaning;
use crate::project::binding::store::{AliasRef, Entry};
use crate::project::sources::FileId;
use std::cmp::Ordering;

/// `getPrimitiveTypeAliasSuggestions`: the primitive types that a global
/// object is taken for, which have no declaration.
const PRIMITIVES: [(&str, &str); 6] = [
    ("Number", "number"),
    ("String", "string"),
    ("Boolean", "boolean"),
    ("Object", "object"),
    ("BigInt", "bigint"),
    ("Symbol", "symbol"),
];

/// Where a candidate is first declared (`compareNodes`): the file's index and
/// the offset, and after all others what has no declaration.
type Place = (usize, usize);
const NOWHERE: Place = (usize::MAX, usize::MAX);

impl Resolver<'_> {
    /// `resolveSymbol(resolveName(…))`: the flags of what `name` denotes with
    /// one of the native `meanings`, whatever is type-only on the way.
    pub(in crate::project::binding) fn flags_of_name(
        &self,
        file: FileId,
        scope: ScopeId,
        name: &str,
        meanings: u32,
    ) -> Step<Option<u32>> {
        let meanings = LookupMeaning::Native(meanings);
        self.lookup_name(file, scope, name, meanings, true, false, false, false)
            .map(|found| match found {
                NameLookup::Resolved(found) => match found.resolution {
                    Resolution::Found(found) => Some(
                        found
                            .targets()
                            .symbols()
                            .fold(0, |all, symbol| all | self.symbol(symbol).flags),
                    ),
                    Resolution::Unresolved(failure) if failure.dependency.is_none() => None,
                    other => Some(target_flags(&other)),
                },
                NameLookup::Symbol(_) => unreachable!("no raw symbol is asked for"),
            })
    }

    /// The symbols of the same.
    pub(in crate::project::binding) fn symbols_of_name(
        &self,
        file: FileId,
        scope: ScopeId,
        name: &str,
        meanings: u32,
    ) -> Step<Option<Meanings>> {
        let meanings = LookupMeaning::Native(meanings);
        self.lookup_name(file, scope, name, meanings, true, false, false, false)
            .map(|found| match found {
                NameLookup::Resolved(LexicalLookup {
                    resolution: Resolution::Found(found),
                    ..
                }) => Some(found),
                _ => None,
            })
    }

    /// The alias that `name` is where only its type-only routes keep it from
    /// being a value: what `getTypeOnlyAliasDeclaration` starts from.
    pub(in crate::project::binding) fn type_only_alias(
        &self,
        file: FileId,
        scope: ScopeId,
        name: &str,
    ) -> Step<Option<AliasRef>> {
        self.lookup(file, scope, name, meaning::VALUE, true)
            .map(|found| match (found.resolution, found.value_origin) {
                (Resolution::Unresolved(_), _) => None,
                (_, Some(ValueOrigin::Alias(alias))) => Some(alias),
                _ => None,
            })
    }

    /// The alias a use of `name` refers to: `resolveName` with `isUse` marks
    /// the symbol it finds, and not the alias's target.
    pub(in crate::project::binding) fn used_alias(
        &self,
        file: FileId,
        scope: ScopeId,
        name: &str,
        mask: u8,
    ) -> Step<Option<AliasRef>> {
        self.lookup_name(file, scope, name, mask.into(), true, true, false, true)
            .map(|found| match found {
                NameLookup::Symbol(ValueOrigin::Alias(alias)) => Some(alias),
                NameLookup::Symbol(ValueOrigin::Direct(_)) | NameLookup::Resolved(_) => None,
            })
    }

    /// Whether an alias that leads to `target` has a meaning of `mask`
    /// (`getSymbolFlags`): one that leads nowhere has every meaning.
    pub(in crate::project::binding) fn has_meaning(&self, target: &Resolution, mask: u8) -> bool {
        let wanted = LookupMeaning::Projected(mask).native();
        match target {
            Resolution::Found(found) => {
                let targets = found.targets();
                let mut symbols = targets.symbols();
                symbols.any(|symbol| self.symbol(symbol).flags & wanted != 0)
            }
            other => target_flags(other) & wanted != 0,
        }
    }

    /// `getSuggestedSymbolForNonexistentSymbol`: of the names of the innermost
    /// scope that has one spelled almost like `name`, the nearest.
    pub(in crate::project::binding) fn suggested_name(
        &self,
        file: FileId,
        scope: ScopeId,
        name: &str,
        mask: u8,
    ) -> Step<Option<String>> {
        let wanted = LookupMeaning::Projected(mask).native();
        // `checkIdentifier` asks for the locals of exported values too.
        let exported = if mask == meaning::VALUE {
            flags::EXPORT_VALUE
        } else {
            0
        };
        self.walk_lookup_scopes(file, scope, |plan| {
            // The name of a function or class expression is matched exactly.
            if plan.index.is_some_and(|index| {
                matches!(
                    self.inputs.file(file).scopes()[index.index()].kind,
                    ScopeKind::ExpressionName
                )
            }) {
                return None;
            }
            for recipe in plan.tables {
                let Some(table) = self.projected_name_table(file, recipe) else {
                    continue;
                };
                let meanings = recipe.lookup_meaning(wanted)
                    | if matches!(recipe, NameTable::Locals(_)) {
                        exported
                    } else {
                        0
                    };
                let is_global = matches!(recipe, NameTable::Global);
                match self.nearest_name(&[(table, true)], name, meanings, is_global) {
                    Ok(None) => {}
                    Ok(found) => return Some(Step::Done(found)),
                    Err(need) => return Some(Step::Need(need)),
                }
            }
            None
        })
        .unwrap_or(Step::Done(None))
    }

    /// `getSpellingSuggestionForName` among the entries of `tables` that have
    /// one of the native `meanings`; of a table that is not a module's own,
    /// without the default export.
    pub(in crate::project::binding) fn nearest_name(
        &self,
        tables: &[(TableId, bool)],
        name: &str,
        meanings: u32,
        primitives: bool,
    ) -> Result<Option<String>, Need> {
        let mut candidates: Vec<(&str, Place)> = Vec::new();
        for &(table, own) in tables {
            #[allow(
                clippy::iter_over_hash_type,
                reason = "equally near names are ordered by their places"
            )]
            for (candidate, entry) in self.inputs.store.table(table) {
                if candidate.len().abs_diff(name.len()) > name.len() + 2
                    || candidate.starts_with('"')
                    || &**candidate == "export="
                    || !own && &**candidate == "default"
                    || self.candidate_flags(entry)? & meanings == 0
                {
                    continue;
                }
                candidates.push((candidate, self.first_place(entry)));
            }
            if primitives && meanings & flags::TYPE_ALIAS != 0 {
                let known = PRIMITIVES
                    .into_iter()
                    .filter(|(object, _)| self.inputs.store.entry(table, object).is_some());
                candidates.extend(known.map(|(_, primitive)| (primitive, NOWHERE)));
            }
        }
        let order = |&(name, place): &(&str, Place), other: &(&str, Place)| -> Ordering {
            place.cmp(&other.1).then_with(|| name.cmp(other.0))
        };
        let nearest = crate::spelling::suggestion(
            name,
            candidates
                .iter()
                .map(|candidate| (candidate, candidate.0.to_owned())),
            order,
        );
        Ok(nearest.map(|&(name, _)| name.to_owned()))
    }

    /// The flags that make an entry a candidate: its own, and those of what an
    /// alias resolves to.
    fn candidate_flags(&self, entry: &Entry) -> Result<u32, Need> {
        // The local of an export has no meaning but that of the export's value.
        if let Some(local) = entry.member
            && self.symbol(local).export_symbol.is_some()
        {
            return Ok(self.symbol(local).flags);
        }
        let symbols = entry.slots.symbols().chain(entry.member);
        let mut all = symbols.fold(0, |all, symbol| all | self.symbol(self.find(symbol)).flags);
        if let Some(alias) = entry.alias {
            all |= flags::ALIAS;
            match self.done(Task::Alias(alias)) {
                None => return Err(Need::required(Task::Alias(alias))),
                Some(Resolution::Found(found)) => {
                    let targets = found.targets().symbols();
                    all = targets.fold(all, |all, symbol| all | self.symbol(symbol).flags);
                }
                // `unknownSymbol` is a property.
                Some(Resolution::Unresolved(_)) => all |= flags::PROPERTY,
                Some(other) => all |= target_flags(other),
            }
        }
        Ok(all)
    }

    fn first_place(&self, entry: &Entry) -> Place {
        let declared = |symbol: SymbolId| {
            let site = self.symbol(self.find(symbol)).sites.first()?;
            Some((site.file.index(), site.span.start))
        };
        let alias = entry.alias.map(|alias| {
            let data = &self.inputs.file(alias.file).aliases()[alias.id.index()];
            (alias.file.index(), data.span.start)
        });
        let symbols = entry.slots.symbols().chain(entry.member);
        symbols
            .filter_map(declared)
            .chain(alias)
            .min()
            .unwrap_or(NOWHERE)
    }
}
