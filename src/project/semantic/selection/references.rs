//! Q3 selects a reference operation and proves replay using the same token
//! path. Q2 contributes declaration sites, never semantic identity or roles.

use super::super::evaluation::member_paths::Denoted;
use super::super::evaluation::{Evaluator, Lazy, ReferenceDeclaration, ReferenceSymbol};
use super::super::source::{
    DeclarationIdentity, DeclarationKind, ReferenceSite, ReferenceSiteTarget, SelectedSyntax,
};
use super::through::{Question, Through};
use crate::analysis::{
    AnalysisError, InputErrorKind, QueryError, QueryErrorKind, SemanticErrorKind,
};
use crate::project::binding::{
    DEFAULT, NativeSymbolIdentity, ReferenceTokenFacts, ReferenceTokenRole, ReferenceTokenSource,
    SymbolId, roles,
};
use crate::project::references::Exported;
use crate::project::references::members::{self, Member};
use crate::project::sources::FileId;
use crate::project::{Project, references, uses};
use crate::references::{
    Location, MemberSuggestion, MissedMember, ReferenceBaseline, ReferenceCandidate,
    ReferenceQuery, SomeAlternatives,
};
use crate::source::SourcePosition;
use std::collections::HashSet;

pub(in crate::project::semantic) enum ReferenceSelection {
    /// What is searched, and the parts of a dotted name that only some
    /// alternatives of a union have.
    One(ReferenceSelected, Vec<SomeAlternatives>),
    /// The one member with a bare name, which is no lexical one.
    OnlyMember(ReferenceSelected, Box<MemberSuggestion>),
    /// None or several members with a bare name, which is no lexical one.
    Members(Vec<Member>),
    /// Nothing, and for a dotted name what was found of it.
    Absent(Option<Box<MissedMember>>),
    Ambiguous(Vec<ReferenceCandidate>),
}

pub(in crate::project::semantic) enum ReferenceSelected {
    Lexical(ReferenceQuery),
    /// The lexical search of what a dotted name found, which has no position
    /// of its own.
    Export(Exported),
    Member {
        site: ReferenceSite,
        symbol: ReferenceSymbol,
    },
}

/// One of the symbols that a selection stands for, each of which has one answer
/// however it is selected. A member says nothing beside one of another
/// checker.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(in crate::project::semantic) enum Searched {
    Symbol(SymbolId),
    /// What a dependency declares there and no searched file names.
    Unnamed(String, SourcePosition),
    /// The member with these root symbols (`GetRootSymbols`), which one of a
    /// union has several of.
    Member(Vec<NativeSymbolIdentity>),
}

/// What `query` selects. The one owner of the question, for the search, for
/// what a list has already answered (`stands_for`), and for the counts of a
/// summary, which are those of the search.
pub(in crate::project::semantic) fn select(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    query: &ReferenceQuery,
) -> Result<ReferenceSelection, AnalysisError> {
    match query {
        ReferenceQuery::Name { name, file } if !name.contains('.') => {
            let only = file.as_deref().map(|file| project.searched_file(file));
            let only = only.transpose()?;
            let default = only.filter(|_| name == DEFAULT);
            if let Some(selected) = default.and_then(|file| default_export(project, file)) {
                return Ok(ReferenceSelection::One(selected, Vec::new()));
            }
            if !references::selected_symbols(project, query)?.is_empty() {
                let selected = ReferenceSelected::Lexical(query.clone());
                return Ok(ReferenceSelection::One(selected, Vec::new()));
            }
            let named = members::declared(project, name, only, |symbol| {
                Ok(checker.started()?.merged_symbol_identity(symbol)?)
            })?;
            let searched: Vec<_> = named.iter().filter_map(Member::search).collect();
            let ([member], &[(file, offset)]) = (&named[..], &searched[..]) else {
                return Ok(ReferenceSelection::Members(named));
            };
            let selected = at(project, checker, file, offset)?;
            let member = Box::new(members::suggested(project, name, member));
            Ok(ReferenceSelection::OnlyMember(selected, member))
        }
        ReferenceQuery::At { file, position } => {
            let id = project.searched_file(file)?;
            let offset = project
                .sources
                .get(id)
                .text
                .offset(*position)
                .map_err(|error| QueryError::invalid_position(error, file, Some(*position)))?;
            let selected = at(project, checker, id, offset)?;
            Ok(ReferenceSelection::One(selected, Vec::new()))
        }
        ReferenceQuery::Name { name, file } => {
            let only = file
                .as_deref()
                .map(|file| project.searched_file(file))
                .transpose()?;
            let mut selected = contained(project, checker, name, only)?;
            match selected.len() {
                0 => through(project, checker, name, only),
                1 => Ok(ReferenceSelection::One(selected.remove(0).0, Vec::new())),
                _ => {
                    let mut candidates = Vec::new();
                    for (seed, selector) in selected {
                        candidates.push(candidate(project, checker, &seed, selector)?);
                    }
                    Ok(ReferenceSelection::Ambiguous(candidates))
                }
            }
        }
    }
}

/// What `FILE:default` selects: what `file` exports by that name, unless the
/// name is in the text, where it is searched for as any other.
fn default_export(project: &Project, file: FileId) -> Option<ReferenceSelected> {
    let mut named = project.bindings.index.candidates(DEFAULT).iter();
    if named.any(|candidate| candidate.file == file) {
        return None;
    }
    let source = project.sources.get(file);
    Some(match uses::default_export(project, file)? {
        Ok(name) => ReferenceSelected::Lexical(ReferenceQuery::At {
            file: source.path.clone(),
            position: source.text.position(name),
        }),
        Err(word) => ReferenceSelected::Export(uses::anonymous_default(project, file, word)),
    })
}

/// The symbols that `query` stands for, each of which its answer has a group
/// of: none where it selects nothing, or several things of which a search takes
/// one.
pub(in crate::project::semantic) fn stands_for(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    query: &ReferenceQuery,
) -> Result<Vec<Searched>, AnalysisError> {
    match select(project, checker, query)? {
        ReferenceSelection::One(selected, _) | ReferenceSelection::OnlyMember(selected, _) => {
            searched(project, checker, &selected)
        }
        ReferenceSelection::Members(_)
        | ReferenceSelection::Absent(_)
        | ReferenceSelection::Ambiguous(_) => Ok(Vec::new()),
    }
}

/// What the declarations that contain `name` are searched by, in `only` or in
/// every searched file, each symbol once with the selector of its first.
fn contained(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    only: Option<FileId>,
) -> Result<Vec<(ReferenceSelected, Option<String>)>, AnalysisError> {
    let mut selected = Vec::new();
    let mut identities = HashSet::new();
    for declaration in project.declaration_name_sites(name, only)? {
        let candidate = declaration.candidate();
        let anchor = replay_offset(
            project,
            checker,
            declaration.file,
            candidate.anchor,
            PropertySearch::Member,
        )?
        .ok_or_else(|| unsearchable(project, declaration.file, candidate.anchor))?;
        let seed = at(project, checker, declaration.file, anchor)?;
        let identity = searched(project, checker, &seed)?;
        if identities.insert(identity) {
            selected.push((seed, candidate.selector));
        }
    }
    match selected.len() {
        0 | 1 => Ok(selected),
        _ => united(project, checker, selected),
    }
}

/// `selected` with the lexical ones of one symbol as one, since the index has a
/// symbol for each meaning: a name asks for all that it names, the type and
/// the value, and a position for one.
fn united(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    selected: Vec<(ReferenceSelected, Option<String>)>,
) -> Result<Vec<(ReferenceSelected, Option<String>)>, AnalysisError> {
    let mut all: Vec<(ReferenceSelected, Option<String>)> = Vec::new();
    let mut declared: Vec<(NativeSymbolIdentity, usize)> = Vec::new();
    for (seed, selector) in selected {
        let Some((symbol, at)) = declared_symbol(project, checker, &seed)? else {
            all.push((seed, selector));
            continue;
        };
        let symbol_identity = checker.started()?.reference_symbol_identity(symbol, &at)?;
        let same = declared.iter().find(|(other, _)| *other == symbol_identity);
        let Some(&(_, index)) = same else {
            declared.push((symbol_identity, all.len()));
            all.push((seed, selector));
            continue;
        };
        let mut symbols = Vec::new();
        for one in [&all[index].0, &seed] {
            let of_one = searched(project, checker, one)?.into_iter();
            symbols.extend(of_one.filter_map(|searched| match searched {
                Searched::Symbol(symbol) => Some(symbol),
                Searched::Unnamed(..) | Searched::Member(_) => None,
            }));
        }
        symbols.sort();
        symbols.dedup();
        all[index].0 = ReferenceSelected::Export(Exported {
            symbols,
            declarations: checker
                .started()?
                .reference_symbol_named_declarations(symbol, &at)?,
        });
    }
    Ok(all)
}

/// The checker's symbol of the declaration that `seed` selects lexically, and
/// where that is, if it has one.
fn declared_symbol(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    seed: &ReferenceSelected,
) -> Result<Option<(ReferenceSymbol, Location)>, AnalysisError> {
    let ReferenceSelected::Lexical(ReferenceQuery::At { file, position }) = seed else {
        return Ok(None);
    };
    let file = project.searched_file(file)?;
    let offset = project.sources.get(file).text.offset(*position);
    let offset = offset.map_err(|_| super::super::internal("a selected declaration has moved"))?;
    let Some(site) = site(project, checker, file, offset)? else {
        return Ok(None);
    };
    match symbol(project, checker, file, &site) {
        Ok(symbol) => Ok(Some((symbol, site.selection))),
        Err(error) if has_no_symbol(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// `name` in `file`, if that selects what `symbols` are and nothing else.
pub(super) fn named_in(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    file: FileId,
    symbols: &[SymbolId],
) -> Result<Option<ReferenceQuery>, AnalysisError> {
    let source = project.sources.get(file);
    let query = |file: std::path::PathBuf| ReferenceQuery::Name {
        name: name.to_owned(),
        file: Some(file),
    };
    let selects = if name.contains('.') {
        match &contained(project, checker, name, Some(file))?[..] {
            [(one, _)] => searched(project, checker, one)?,
            _ => return Ok(None),
        }
    } else {
        let symbols = references::lexical_symbols(project, &query(source.path.clone()))?;
        symbols.into_iter().map(Searched::Symbol).collect()
    };
    let is_same = selects
        .into_iter()
        .eq(symbols.iter().copied().map(Searched::Symbol));
    Ok(is_same.then(|| query(source.display.clone().into())))
}

/// The members that `name` selects through the type of its head.
fn through(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    only: Option<FileId>,
) -> Result<ReferenceSelection, AnalysisError> {
    let question = Question::Member;
    let found = match super::through::find(project, checker.started()?, name, only, question)? {
        Through::Found(found) => found,
        Through::Missed(missed) => return Ok(ReferenceSelection::Absent(Some(missed))),
    };
    if let [found] = &found[..] {
        let selected = found.selected(project, checker.started()?, name)?;
        let alternatives = found.alternatives.clone();
        return Ok(ReferenceSelection::One(selected, alternatives));
    }
    let mut candidates = Vec::new();
    for found in &found {
        let (anchor, named) = found.selecting(project, checker.started()?, name, only, question)?;
        candidates.push(ReferenceCandidate {
            selector: None,
            file: found.place(checker.started()?)?.file,
            question: match found.member.declaration {
                true => ReferenceBaseline::Lexical,
                false => ReferenceBaseline::Member,
            },
            declarations: found.declarations(checker.started()?)?,
            anchor,
            named,
        });
    }
    Ok(ReferenceSelection::Ambiguous(candidates))
}

/// A declaration that a catalog lists and no reference can name.
pub(in crate::project) fn unsearchable(
    project: &Project,
    file: FileId,
    anchor: crate::source::SourcePosition,
) -> QueryError {
    QueryError {
        kind: QueryErrorKind::UnsupportedTarget,
        message: "the selected declaration has no reference token role".into(),
        path: Some(project.sources.get(file).path.clone()),
        position: Some(anchor),
    }
}

/// Which of the two symbols that a parameter property declares its
/// declaration is searched for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::project) enum PropertySearch {
    /// The member, which its dotted name selects.
    Member,
    /// The parameter, which its name alone denotes, for a question that
    /// follows no member.
    Parameter,
}

/// The offset whose position selection (`at`) searches the catalog
/// declaration anchored at `anchor` in `file`, as a selector naming it does,
/// or `None` when its name has no reference token. The one owner of that
/// mapping, for dotted selectors, for a line, and for the members a bare name
/// leaves unsearched, which it answers for every suggested member. The token
/// inventory recorded the answer when it captured them: a name selects
/// itself, and a parameter property's name selects the modifier token
/// captured for it (`parameter_property_reference_anchor`), so they need no
/// syntax capture per request. A namespace, whose record denotes its innermost
/// name, is answered from its syntax (`reference_selector_anchor`).
pub(in crate::project::semantic) fn replay_offset(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    anchor: crate::source::SourcePosition,
    property: PropertySearch,
) -> Result<Option<usize>, AnalysisError> {
    let offset = project.sources.get(file).text.offset(anchor).map_err(|_| {
        super::super::internal("captured reference selector anchor no longer addresses its source")
    })?;
    let Some(token) = project.bindings.reference_token_at(file, offset) else {
        // A bracket of a computed name selects the member itself, and a default
        // export without a name is selected by the word `default`.
        return Ok(match computed_name(checker, file, offset)? {
            Some(_) => Some(offset),
            None => uses::anonymous_default_at(project, file, offset),
        });
    };
    let facts = project.bindings.reference_token_facts(token);
    let role = match facts.source {
        ReferenceTokenSource::Syntax(syntax) => Some(syntax.role),
        ReferenceTokenSource::Json { .. } => None,
    };
    let captured = match (role, property) {
        (Some(ReferenceTokenRole::ParameterName), PropertySearch::Member) => {
            captured_modifier(project, checker.checker_inputs().control, &facts)
        }
        (Some(ReferenceTokenRole::NamespaceName), _) => None,
        _ => Some(facts.selection_span.start),
    };
    Ok(Some(match captured {
        Some(offset) => offset,
        None => checker.source().reference_selector_anchor(facts)?,
    }))
}

/// What the row of a symbol that is called `name` at `position` of `file`
/// selects (`crate::uses::SymbolUses`). It is what is at the position, unless
/// that denotes something else than the member of a dotted name: the parameter
/// of a parameter property, or the value of a shorthand property, which only
/// the name through its object selects (K8 in `docs/references.md`). A name
/// that selects the same as the position is asked for as a name, whose answer
/// says which members have it.
pub(in crate::project::semantic) fn of_row(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    position: SourcePosition,
    name: &str,
) -> Result<ReferenceQuery, AnalysisError> {
    let source = project.sources.get(file);
    let at = |position| ReferenceQuery::At {
        file: source.path.clone(),
        position,
    };
    let named = ReferenceQuery::Name {
        name: name.to_owned(),
        file: Some(source.path.clone()),
    };
    let Ok(offset) = source.text.offset(position) else {
        return Ok(at(position));
    };
    if !name.contains('.') {
        let here = references::lexical_symbols_at(project, file, offset);
        let is_same = match here {
            Ok(here) if !here.is_empty() => references::selected_symbols(project, &named)? == here,
            Ok(_) => false,
            Err(error) if has_no_symbol(&error) => false,
            Err(error) => return Err(error),
        };
        return Ok(if is_same { named } else { at(position) });
    }
    let token = project.bindings.reference_token_at(file, offset);
    let role = token.and_then(
        |token| match project.bindings.reference_token_facts(token).source {
            ReferenceTokenSource::Syntax(syntax) => Some(syntax.role),
            ReferenceTokenSource::Json { .. } => None,
        },
    );
    Ok(match role {
        Some(ReferenceTokenRole::Shorthand) => named,
        Some(ReferenceTokenRole::ParameterName) => {
            let member = PropertySearch::Member;
            let modifier = replay_offset(project, checker, file, position, member)?;
            at(modifier.map_or(position, |offset| source.text.position(offset)))
        }
        Some(_) | None => at(position),
    })
}

/// The modifier token the inventory captured for the parameter property
/// whose name is `name`: keyed by that name, in its file, with that name as
/// its occurrence. `None` leaves the question to the property's syntax.
fn captured_modifier(
    project: &Project,
    control: Option<&crate::resources::Control>,
    name: &ReferenceTokenFacts<'_>,
) -> Option<usize> {
    let Ok(key) = name.key else {
        return None;
    };
    project
        .bindings
        .reference_tokens(key, control)
        .iter()
        .map(|token| project.bindings.reference_token_facts(token))
        .find(|modifier| {
            modifier.file == name.file
                && matches!(
                    modifier.source,
                    ReferenceTokenSource::Syntax(syntax)
                        if syntax.role == ReferenceTokenRole::ParameterPropertyModifier
                            && syntax.occurrence_span == name.selection_span
                )
        })
        .map(|modifier| modifier.selection_span.start)
}

pub(in crate::project::semantic) fn at(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    offset: usize,
) -> Result<ReferenceSelected, AnalysisError> {
    let input = project.sources.get(file);
    let lexical = || {
        ReferenceSelected::Lexical(ReferenceQuery::At {
            file: input.path.clone(),
            position: input.text.position(offset),
        })
    };
    let Some(site) = site(project, checker, file, offset)? else {
        if let Some(member) = computed(project, checker, file, offset)? {
            return Ok(member);
        }
        if let Some(word) = uses::anonymous_default_at(project, file, offset) {
            let exported = uses::anonymous_default(project, file, word);
            return Ok(ReferenceSelected::Export(exported));
        }
        // Preserve the lexical operation's empty result for trivia positions.
        return Ok(lexical());
    };
    if references::has_lexical_target(project, file, offset)
        || !checker.source().reference_is_member_site(&site)?
    {
        return Ok(lexical());
    }
    // At a key in quotes TypeScript has the variable beside it or nothing, and at
    // one of an assignment pattern a property of the pattern. The search finds
    // what the key reads.
    let is_quoted_key = checker.source().quoted_key_pattern(&site)?.is_some();
    let read = if is_quoted_key {
        checker.started()?.quoted_key_property(&site)?
    } else if (checker.source().reference_destructuring_pattern(&site)?).is_some() {
        checker.started()?.reference_destructuring_property(&site)?
    } else {
        None
    };
    let is_beside = is_quoted_key && read.is_none();
    let symbol = match read {
        Some(read) => read,
        None => symbol(project, checker, file, &site)?,
    };
    let roots = checker
        .started()?
        .reference_root_symbols(symbol, &site.selection)?;
    if !is_beside
        && let Some(exported) = exported(project, checker.started()?, &roots, &site.selection)?
    {
        return Ok(ReferenceSelected::Export(exported));
    }
    // A property that a generic, a mapped or a spread type makes of one member
    // is that member.
    let symbol = match roots[..] {
        [root] => root,
        _ => symbol,
    };
    let symbol = checker
        .started()?
        .combined_reference_symbol(symbol, &site)?;
    Ok(ReferenceSelected::Member { site, symbol })
}

/// The export of a module or a namespace that `roots`, what a name is that is
/// read from a value, are: the same symbols as the binder has for a name that
/// it follows to the export itself. `None` for any other member.
fn exported(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    roots: &[ReferenceSymbol],
    at: &Location,
) -> Result<Option<Exported>, AnalysisError> {
    let mut symbols = Vec::new();
    let mut declarations = Vec::new();
    for &root in roots {
        let mut denoted = evaluator.denoted(root, at)?;
        if !denoted.declaration {
            return Ok(None);
        }
        denoted.export = Some(root);
        symbols.extend(lexical_symbols(project, evaluator, denoted, at)?);
        declarations.extend(evaluator.reference_symbol_named_declarations(denoted.symbol, at)?);
    }
    // An object has the value of what it exports, and not a type of the name.
    let is_exported = |symbol| {
        let objects = project.bindings.exported_by(&project.sources, symbol);
        !objects.is_empty()
    };
    symbols.sort();
    symbols.dedup();
    symbols.retain(|&symbol| is_exported(symbol));
    Ok((!symbols.is_empty()).then_some(Exported {
        symbols,
        declarations,
    }))
}

/// The member whose computed name has a bracket at `offset`, as `--type`
/// selects it: a bracket is no token that the inventory holds, and what is
/// between them is one of its own.
fn computed(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    offset: usize,
) -> Result<Option<ReferenceSelected>, AnalysisError> {
    let Some((name, declaration)) = computed_name(checker, file, offset)? else {
        return Ok(None);
    };
    let completed = checker
        .started()?
        .computed_name_symbol_completion(declaration)?;
    let Some(symbol) = completed.admit()? else {
        return Ok(None);
    };
    let place = super::super::location(checker.checker_inputs(), file, name);
    if checker.started()?.is_keyed_by_a_symbol(symbol, &place)? {
        return Err(QueryError {
            kind: QueryErrorKind::UnsupportedTarget,
            message: "a member whose key is a symbol has no name to search for; a position inside its brackets searches the symbol".into(),
            path: Some(project.sources.get(file).path.clone()),
            position: Some(place.start),
        }
        .into());
    }
    let site = ReferenceSite {
        key: checker
            .started()?
            .reference_symbol_display_name(symbol, &place)?,
        selection: place.clone(),
        occurrence: place,
        roles: roles::DECLARATION,
        call: false,
        write: false,
        target: ReferenceSiteTarget::Named,
    };
    let symbol = checker
        .started()?
        .combined_reference_symbol(symbol, &site)?;
    Ok(Some(ReferenceSelected::Member { site, symbol }))
}

/// The computed name of a member with a bracket at `offset`, and the member's
/// declaration. A JSON file computes none, and has no syntax to select in.
fn computed_name(
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    offset: usize,
) -> Result<Option<(crate::Span, DeclarationIdentity)>, AnalysisError> {
    if checker.checker_inputs().bindings.file_is_json(file) {
        return Ok(None);
    }
    Ok(match checker.source().select(file, offset)? {
        Some(
            SelectedSyntax::ComputedName { name, declaration }
            | SelectedSyntax::Declaration {
                kind: DeclarationKind::EnumMember,
                anchor: name,
                declaration,
            },
        ) => Some((name, declaration)),
        _ => None,
    })
}

/// What `at` selects on a use of `member`, which `site` names: the lexical
/// search that an import of it alone starts, where the use is qualified by a
/// module or a namespace, whose export the declaration is, and otherwise the
/// search of the member.
pub(super) fn of_member(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    member: Denoted,
    site: ReferenceSite,
) -> Result<ReferenceSelected, AnalysisError> {
    let symbol = member.symbol;
    if !member.declaration {
        let symbol = evaluator.combined_reference_symbol(symbol, &site)?;
        return Ok(ReferenceSelected::Member { site, symbol });
    }
    let at = &site.selection;
    Ok(ReferenceSelected::Export(Exported {
        symbols: lexical_symbols(project, evaluator, member, at)?,
        declarations: evaluator.reference_symbol_named_declarations(symbol, at)?,
    }))
}

/// The lexical symbols of `member`, a declaration, in every meaning that it
/// has, sorted: those that the binder gave a use of the export that it is, and
/// for one that no searched file names those of its own declarations.
pub(super) fn lexical_symbols(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    member: Denoted,
    at: &Location,
) -> Result<Vec<SymbolId>, AnalysisError> {
    if let Some(export) = member.export {
        let exported = exported_symbols(project, evaluator, export, at)?;
        if !exported.is_empty() {
            return Ok(exported);
        }
    }
    let mut starts = HashSet::new();
    for declaration in evaluator.reference_symbol_declarations(member.symbol, at)? {
        let file = match declaration {
            ReferenceDeclaration::Captured(declaration) => declaration.file,
            ReferenceDeclaration::Json { file, .. } => file,
        };
        let start = evaluator.reference_declaration_location(declaration)?.start;
        let start = project.sources.get(file).text.offset(start);
        let start =
            start.map_err(|_| super::super::internal("a declaration is outside its source"))?;
        // No name has the symbol of a default export without one.
        if uses::anonymous_default_at(project, file, start) == Some(start) {
            return Ok(uses::anonymous_default(project, file, start).symbols);
        }
        starts.insert((file, start));
    }
    Ok(references::declared_symbols(project, &starts))
}

/// The lexical symbols that the binder gave the names which declare `export`,
/// in searched files: `x` and `y` of `export { x as y }` have those of what it
/// exports, as every use has. Empty for one that no searched file names, and
/// a failure for one of a module that is missing.
pub(super) fn exported_symbols(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    export: ReferenceSymbol,
    at: &Location,
) -> Result<Vec<SymbolId>, AnalysisError> {
    let mut symbols = Vec::new();
    for declaration in evaluator.reference_symbol_declarations(export, at)? {
        let ReferenceDeclaration::Captured(declaration) = declaration else {
            continue;
        };
        let file = declaration.file;
        if !project.bindings.reference_file_is_searched(file) {
            continue;
        }
        let offset = evaluator.source().exported_name(declaration)?;
        symbols.extend_from_slice(references::exported_at(project, file, offset)?);
    }
    symbols.sort();
    symbols.dedup();
    Ok(symbols)
}

/// The name at `offset` of `file`, unless that is in none.
pub(super) fn site(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    offset: usize,
) -> Result<Option<ReferenceSite>, AnalysisError> {
    let Some(token) = project.bindings.reference_token_at(file, offset) else {
        return Ok(None);
    };
    let facts = project.bindings.reference_token_facts(token);
    Ok(Some(checker.source().reference_site(facts)?))
}

/// The symbol of the name at `site` in `file` (`getSymbolAtLocation`).
pub(super) fn symbol(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    file: FileId,
    site: &ReferenceSite,
) -> Result<ReferenceSymbol, AnalysisError> {
    let symbol = checker.started()?.reference_symbol_at_site(site)?;
    Ok(symbol.ok_or_else(|| QueryError {
        kind: QueryErrorKind::UnresolvedTarget,
        message: format!("`{}` has no reference symbol at this site", site.key),
        path: Some(project.sources.get(file).path.clone()),
        position: Some(site.selection.start),
    })?)
}

/// Whether `error` says that a name selects no symbol that can be searched,
/// rather than that the question could not be asked.
pub(in crate::project::semantic) fn has_no_symbol(error: &AnalysisError) -> bool {
    match error {
        AnalysisError::Query(error) => matches!(
            error.kind,
            QueryErrorKind::UnsupportedTarget | QueryErrorKind::UnresolvedTarget
        ),
        AnalysisError::Input(error) => error.kind == InputErrorKind::UnresolvedImport,
        AnalysisError::Semantic(error) => matches!(
            error.kind,
            SemanticErrorKind::UnsupportedSemantic | SemanticErrorKind::InvalidSemantic
        ),
    }
}

/// The symbols that a search of `selected` is for.
fn searched(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    selected: &ReferenceSelected,
) -> Result<Vec<Searched>, AnalysisError> {
    let symbols = match selected {
        ReferenceSelected::Lexical(query) => references::selected_symbols(project, query)?,
        ReferenceSelected::Export(exported) if exported.symbols.is_empty() => {
            let declared = exported.declarations.iter().map(|declared| {
                let Location { file, start, .. } = &declared.location;
                Searched::Unnamed(file.clone(), *start)
            });
            return Ok(declared.take(1).collect());
        }
        ReferenceSelected::Export(exported) => exported.symbols.clone(),
        ReferenceSelected::Member { symbol, site } => {
            let at = &site.selection;
            let evaluator = checker.started()?;
            let roots = evaluator.reference_root_symbols(*symbol, at)?.into_iter();
            let roots = roots.map(|root| evaluator.reference_symbol_identity(root, at));
            return Ok(vec![Searched::Member(roots.collect::<Result<_, _>>()?)]);
        }
    };
    Ok(symbols.into_iter().map(Searched::Symbol).collect())
}

fn candidate(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    selected: &ReferenceSelected,
    selector: Option<String>,
) -> Result<ReferenceCandidate, AnalysisError> {
    let (file, position, question, declarations) = match selected {
        ReferenceSelected::Lexical(query @ ReferenceQuery::At { file, position }) => {
            let id = project.searched_file(file)?;
            let selection = references::selection(project, query)?;
            let result =
                references::lexical(project, query.clone(), Default::default(), selection, &[])?
                    .result;
            (
                id,
                *position,
                ReferenceBaseline::Lexical,
                result
                    .groups
                    .into_iter()
                    .flat_map(|group| group.declarations)
                    .collect(),
            )
        }
        ReferenceSelected::Lexical(ReferenceQuery::Name { .. }) => {
            return Err(super::super::internal(
                "only a declaration is an ambiguity candidate",
            ));
        }
        // A type and a value, of which a position selects one.
        ReferenceSelected::Export(exported) => {
            let declared = exported.declarations.first();
            let file = declared.map(|declared| declared.location.file.clone());
            let file =
                file.ok_or_else(|| super::super::internal("a selected symbol is declared"))?;
            let id = super::super::location_file(checker.checker_inputs(), &file);
            let named = match &selector {
                Some(name) => named_in(project, checker, name, id, &exported.symbols)?,
                None => None,
            };
            return Ok(ReferenceCandidate {
                selector,
                file,
                question: ReferenceBaseline::Lexical,
                declarations: exported.declarations.clone(),
                anchor: None,
                named,
            });
        }
        ReferenceSelected::Member { site, symbol } => {
            let file = project
                .sources
                .ids()
                .find(|&file| project.sources.get(file).display == site.selection.file)
                .ok_or_else(|| {
                    super::super::internal("reference selection lacks a captured file")
                })?;
            let declarations = checker
                .started()?
                .reference_symbol_named_declarations(*symbol, &site.selection)?;
            (
                file,
                site.selection.start,
                ReferenceBaseline::Member,
                declarations,
            )
        }
    };
    let offset = project
        .sources
        .get(file)
        .text
        .offset(position)
        .map_err(|_| super::super::internal("reference replay anchor lacks its captured offset"))?;
    let replay = at(project, checker, file, offset)?;
    if searched(project, checker, &replay)? != searched(project, checker, selected)? {
        return Err(super::super::internal(
            "reference candidate does not replay its own symbol and operation",
        ));
    }
    let file = project.sources.get(file).display.clone();
    Ok(ReferenceCandidate {
        selector,
        file: file.clone(),
        question,
        declarations,
        anchor: Some(crate::references::ReferenceAnchor { file, position }),
        named: None,
    })
}
