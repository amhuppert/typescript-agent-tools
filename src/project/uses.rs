//! The places that a reference search finds, counted (`crate::uses`), and what
//! a file exports.

use super::binding::{
    Occurrence as Indexed, OccurrenceTarget, ReferenceTokenRole, ReferenceTokenSource, SymbolId,
};
use super::references::Filters;
use super::sources::FileId;
use super::{Project, binding};
use crate::file_class::FileClass;
use crate::references::{Location, NamedLocation, Occurrence, ReferenceGroup, Role};
use crate::selections::Site;
use crate::uses::{FileExports, Uses};
use std::collections::HashSet;

/// What a search was for, by which its groups are told apart.
pub(super) enum Seed {
    /// One symbol for each group: a name may have several.
    Lexical(Vec<SymbolId>),
    /// The member that these declare. The other groups are members that are
    /// used as it is, such as one that overrides it.
    Member(Vec<NamedLocation>),
}

/// What `file` exports by name: a position that selects each, in the order of
/// the text. The overloads of a function and the parts of a merged declaration
/// are one symbol of one name.
pub(super) fn exports(project: &Project, file: FileId) -> (FileExports, Vec<Site>) {
    let source = project.sources.get(file);
    let exports = project.bindings.file_exports(file);
    let mut starts: Vec<usize> = exports.names.iter().map(|export| export.start).collect();
    starts.sort_unstable();
    starts.dedup();
    let index = &project.bindings.index;
    let mut known = HashSet::new();
    starts.retain(|&start| match index.occurrence_at(file, start) {
        Some(Indexed {
            name,
            target: OccurrenceTarget::Symbols(symbols),
            ..
        }) => known.insert((name, symbols)),
        // One without a name, or whose module is missing.
        Some(_) | None => true,
    });
    let sites: Vec<Site> = starts
        .into_iter()
        .map(|start| Site::At {
            file: source.path.clone(),
            position: source.text.position(start),
        })
        .collect();
    let exports = FileExports {
        file: source.display.clone(),
        count: sites.len(),
        stars: exports.stars,
    };
    (exports, sites)
}

/// One symbol of a search, and what was found of it.
pub(super) struct Counted {
    /// `None` for a member, and for what a dependency declares and no searched
    /// file names.
    pub(super) symbol: Option<SymbolId>,
    pub(super) declarations: Vec<NamedLocation>,
    /// The other places, in their order.
    pub(super) found: Vec<Location>,
    pub(super) uses: Uses,
}

/// What `groups`, the answer to a search for `seed` with `filters`, have of
/// each symbol.
pub(super) fn count(
    project: &Project,
    filters: Filters,
    groups: Vec<ReferenceGroup>,
    seed: Seed,
) -> Vec<Counted> {
    let of = |symbol, declarations: Vec<NamedLocation>, groups: Vec<ReferenceGroup>| {
        let mut uses = nothing(project, filters, &declarations);
        let mut found = Vec::new();
        for group in groups {
            for occurrence in group.occurrences {
                if add(project, &mut uses, &group.declarations, &occurrence) {
                    found.push(occurrence.location);
                }
            }
        }
        Counted {
            symbol,
            declarations,
            found,
            uses,
        }
    };
    match seed {
        Seed::Lexical(ids) => {
            let mut ids = ids.into_iter();
            let groups = groups.into_iter().map(|group| {
                let declarations = group.declarations.clone();
                of(ids.next(), declarations, vec![group])
            });
            groups.collect()
        }
        Seed::Member(declarations) => vec![of(None, declarations, groups)],
    }
}

/// The counts of a search that has found nothing yet: none for what `filters`
/// leave out. With `--file` they look in one file, which is one of the
/// declaring ones or one of its class.
fn nothing(project: &Project, filters: Filters, declarations: &[NamedLocation]) -> Uses {
    let mut uses = Uses::default();
    let declares = |file: FileId| {
        let display = &project.sources.get(file).display;
        let mut declarations = declarations.iter();
        declarations.any(|declaration| declaration.location.file == *display)
    };
    for file in project.sources.ids() {
        if !project.bindings.reference_file_is_searched(file) || !filters.allows_file(project, file)
        {
            continue;
        }
        let class = match declares(file) {
            true => None,
            false => Some(FileClass::of(&project.sources.get(file).display)),
        };
        *uses.of(class) = Some(0);
    }
    // A class that the project has no file of was searched too.
    if !filters.is_one_file() {
        for (class, _) in Uses::default().by_file() {
            if let Some(of) = class
                && filters.allows_class(of)
            {
                uses.of(class).get_or_insert(0);
            }
        }
    }
    if uses.is_searched() && !filters.is_calls() {
        uses.imports = Some(0);
        uses.re_exports = Some(0);
        uses.literals = Some(0);
    }
    uses
}

/// Count `occurrence` of the symbol that `declarations` declare, and say whether
/// it is none of those.
fn add(
    project: &Project,
    uses: &mut Uses,
    declarations: &[NamedLocation],
    occurrence: &Occurrence,
) -> bool {
    let Occurrence {
        location, roles, ..
    } = occurrence;
    let is = |role| roles.contains(&role);
    let mut declared = declarations.iter();
    let count = if declared.any(|declaration| is_name_in(location, &declaration.location)) {
        uses.declarations += 1;
        return false;
    } else if is(Role::Import)
        && roles
            .iter()
            .all(|role| [Role::Import, Role::Export].contains(role))
    {
        // Of `export import a = b.c` too, whose name is both.
        &mut uses.imports
    } else if roles[..] == [Role::Export] {
        &mut uses.re_exports
    } else if is(Role::Declaration) && gives_a_value(project, location) {
        &mut uses.literals
    } else {
        let mut declarations = declarations.iter();
        let is_own = declarations.any(|declaration| declaration.location.file == location.file);
        uses.of((!is_own).then(|| FileClass::of(&location.file)))
    };
    *count.get_or_insert(0) += 1;
    true
}

/// Whether the occurrence at `location` is the name that is `declared`. The
/// location of a declaration has the quotes and the brackets of its name, which
/// that of an occurrence is inside of (`syntax::reference_occurrence_range`).
fn is_name_in(location: &Location, declared: &Location) -> bool {
    location.file == declared.file
        && (declared.start..=declared.end).contains(&location.start)
        && location.end <= declared.end
}

/// Whether the name at `location`, which declares something, is that of a
/// property of an object literal, and not of a variable that a pattern reads
/// from an object.
fn gives_a_value(project: &Project, location: &Location) -> bool {
    use ReferenceTokenRole as R;
    let file = project
        .sources
        .ids()
        .find(|&file| project.sources.get(file).display == location.file);
    let token = file.and_then(|file| {
        let offset = project.sources.get(file).text.offset(location.start).ok()?;
        project.bindings.reference_token_at(file, offset)
    });
    token.is_some_and(
        |token| match project.bindings.reference_token_facts(token).source {
            ReferenceTokenSource::Json { .. } => true,
            ReferenceTokenSource::Syntax(syntax) => match syntax.role {
                R::MemberName | R::LiteralKey | R::Shorthand | R::ComputedValue => true,
                R::Name
                | R::NamespaceName
                | R::BindingProperty
                | R::ParameterName
                | R::ParameterPropertyModifier
                | R::JsxAttribute
                | R::JsxNamespacedAttribute
                | R::PrivateName => false,
            },
        },
    )
}

/// The default export of `file` that has no name, whose `default` starts at
/// `start`, as an import of it selects it.
pub(super) fn anonymous_default(
    project: &Project,
    file: FileId,
    start: usize,
) -> super::references::Exported {
    let source = project.sources.get(file);
    let end = start + binding::DEFAULT.len();
    let symbols = match project.bindings.module_object(file) {
        Some(module) => module.symbols_of(binding::DEFAULT).collect(),
        None => Vec::new(),
    };
    super::references::Exported {
        symbols,
        declarations: vec![NamedLocation {
            name: binding::DEFAULT.to_owned(),
            location: Location {
                file: source.display.clone(),
                start: source.text.position(start),
                end: source.text.position(end),
            },
        }],
    }
}

/// Where the `default` of `file`'s default export without a name starts, if
/// `offset` is in that word, or where what it exports begins, which is the
/// position that other tools give it.
pub(super) fn anonymous_default_at(
    project: &Project,
    file: FileId,
    offset: usize,
) -> Option<usize> {
    let exports = project.bindings.file_exports(file);
    let default = exports.names.iter().find(|export| export.is_anonymous)?;
    let end = default.start + binding::DEFAULT.len();
    let mut after = crate::lexer::Lexer::new(project.sources.get(file).text.as_str(), end);
    // What comes first in the text is one token, whatever it is.
    let exported = after.next_controlled(None);
    let exported = exported.expect("an uncontrolled scan cannot stop").start;
    let is_there = (default.start..end).contains(&offset) || offset == exported;
    is_there.then_some(default.start)
}

/// The name that `file` exports as its default, or `Err` with the word
/// `default` where that has none.
pub(super) fn default_export(project: &Project, file: FileId) -> Option<Result<usize, usize>> {
    let exports = project.bindings.file_exports(file);
    let default = exports.names.iter().find(|export| export.is_default)?;
    Some(match default.is_anonymous {
        false => Ok(default.start),
        true => Err(default.start),
    })
}
