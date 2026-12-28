//! Directed native reference relationships and their complete candidate ledger.
//! Symbol factories remain checker operations; output never supplies identity.

use super::evaluation::{Evaluator, Lazy, ReferenceDeclaration, ReferenceSymbol};
use super::model::DemandError;
use super::reference_imports::{ComingFrom, Continuation, ExportInfo};
use super::selection::references::{ReferenceSelected, ReferenceSelection};
use super::selection::through;
use super::source::{
    DeclarationIdentity, ExpressionRoot, ReferenceExportKind, ReferenceMeaning, ReferenceSite,
};
use crate::analysis::AnalysisError;
use crate::project::binding::{NativeSymbolIdentity, ReferenceToken, SymbolId};
use crate::project::references::members::{self, Member};
use crate::project::sources::FileId;
use crate::project::uses::{self, Seed};
use crate::project::{Project, references};
use crate::references::{
    Location, NamedLocation, Occurrence, ReferenceAnswer, ReferenceBaseline, ReferenceGap,
    ReferenceGroup, ReferenceOperation, ReferenceOutcome, ReferenceQuery, ReferenceRequest,
    ReferenceResult, ReferenceSelection as SelectionDocument, ReferenceSelectionFailure,
    UnsearchedMembers,
};
use crate::syntax_kind::SyntaxKind;
use crate::uses::{CountedUses, UsesAnswer};
use std::collections::HashMap;
mod ledger;
mod misses;
mod module_objects;
mod rows;
use crate::references::metadata::copy_location;
use ledger::Ledger;

/// The uses of what `request` selects, but for the symbols that other answers
/// have `answered`. It starts `evaluator` only for a question about a type.
pub(super) fn search(
    project: &Project,
    request: &ReferenceRequest,
    answered: &[SymbolId],
    evaluator: &mut Evaluator<'_, '_>,
) -> Result<ReferenceAnswer, AnalysisError> {
    let checker = &mut Lazy::of(evaluator);
    searched(project, request, answered, checker, &mut None)
}

/// The same search, with what it finds counted.
pub(super) fn uses(
    project: &Project,
    request: &ReferenceRequest,
    answered: &[SymbolId],
    evaluator: &mut Evaluator<'_, '_>,
) -> Result<UsesAnswer, AnalysisError> {
    let checker = &mut Lazy::of(evaluator);
    let mut seed = None;
    let result = match searched(project, request, answered, checker, &mut seed)? {
        ReferenceAnswer::Selected(result) => result,
        ReferenceAnswer::Unselected(selection) => return Ok(UsesAnswer::Unselected(selection)),
    };
    let seed = seed.ok_or_else(|| super::internal("a finished search has no seed"))?;
    let filters = references::Filters::resolve(project, &request.filters)?;
    let asked = rows::Asked::of(project, checker, &request.query)?;
    let mut symbols = Vec::new();
    for counted in uses::count(project, filters, result.groups, seed) {
        symbols.push(asked.row(project, checker, counted)?);
    }
    Ok(UsesAnswer::Counted(CountedUses {
        project: result.project,
        filters: result.filters,
        coverage: result.coverage,
        symbols,
    }))
}

/// `search`, which says in `searched_for` what it was for.
fn searched(
    project: &Project,
    request: &ReferenceRequest,
    answered: &[SymbolId],
    checker: &mut Lazy<'_, '_, '_>,
    searched_for: &mut Option<Seed>,
) -> Result<ReferenceAnswer, AnalysisError> {
    let query = &request.query;
    let selected = super::selection::references::select(project, checker, query)?;
    // The selection's file fails before the filter's, as selecting it does.
    let selection = references::selection(project, query)?;
    let filters = references::Filters::resolve(project, &request.filters)?;
    let unselected = |selection, outcome| {
        Ok(ReferenceAnswer::Unselected(SelectionDocument {
            operation: ReferenceOperation::References,
            project: project.config.clone(),
            selection,
            filters: filters.echo(project),
            outcome,
        }))
    };
    let mut only_member = None;
    let (seed, alternatives) = match selected {
        ReferenceSelection::One(seed, alternatives) => (seed, alternatives),
        ReferenceSelection::OnlyMember(seed, member) => {
            only_member = Some(member);
            (seed, Vec::new())
        }
        ReferenceSelection::Members(named) => {
            let outcome = of_members(project, checker, query, &named)?;
            return unselected(selection, outcome);
        }
        ReferenceSelection::Absent(member) => {
            let outcome = match query {
                ReferenceQuery::Name { name, .. } => misses::member(name, member),
                ReferenceQuery::At { .. } => misses::position(),
            };
            return unselected(selection, outcome);
        }
        ReferenceSelection::Ambiguous(candidates) => {
            return unselected(
                selection,
                ReferenceSelectionFailure::Ambiguous { candidates },
            );
        }
    };
    let is_lexical = matches!(seed, ReferenceSelected::Lexical(_));
    let mut result = seeded(
        project,
        checker,
        seed,
        filters,
        selection.clone(),
        answered,
        searched_for,
    )?;
    result.alternatives = alternatives;
    result.selected_member = only_member;
    match query {
        // A symbol has a group, even one that the filters empty.
        ReferenceQuery::At { .. } if is_lexical && result.groups.is_empty() => {
            unselected(selection, misses::position())
        }
        ReferenceQuery::Name { name, file }
            if !name.contains('.') && result.selected_member.is_none() =>
        {
            let only = file.as_deref().map(|file| project.searched_file(file));
            let named = members::declared(project, name, only.transpose()?, |symbol| {
                Ok(checker.started()?.merged_symbol_identity(symbol)?)
            })?;
            let mut unsearched = members::unsearched(project, name, &named);
            through::name_shorthands(project, checker, name, &mut unsearched)?;
            result.unsearched_members = unsearched;
            Ok(ReferenceAnswer::Selected(result))
        }
        ReferenceQuery::At { .. } | ReferenceQuery::Name { .. } => {
            Ok(ReferenceAnswer::Selected(result))
        }
    }
}

/// What a search for the bare name of `query` says where `named`, the members
/// that are declared with it, are none or several.
fn of_members(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    query: &ReferenceQuery,
    named: &[Member],
) -> Result<ReferenceSelectionFailure, AnalysisError> {
    let mut outcome = misses::name(project, checker, query)?;
    let (
        ReferenceQuery::Name { name, .. },
        ReferenceSelectionFailure::NotFound {
            unsearched_members, ..
        },
    ) = (query, &mut outcome)
    else {
        return Ok(outcome);
    };
    // Without a member that a position selects, the shorthand properties are
    // what a miss says of the name.
    if named.iter().all(|member| member.search().is_none()) {
        *unsearched_members = members::unsearched(project, name, named);
        through::name_shorthands(project, checker, name, unsearched_members)?;
        return Ok(outcome);
    }
    let mut candidates = members::candidates(project, name, named);
    through::name_candidates(project, checker, name, &mut candidates)?;
    Ok(ReferenceSelectionFailure::Ambiguous { candidates })
}

/// The search of the one symbol, or of the declarations with one name, that
/// `seed` selects.
fn seeded(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    seed: ReferenceSelected,
    filters: references::Filters,
    selection: ReferenceQuery,
    answered: &[SymbolId],
    searched_for: &mut Option<Seed>,
) -> Result<ReferenceResult, AnalysisError> {
    match seed {
        ReferenceSelected::Lexical(query) => {
            let found = references::lexical(project, query, filters, selection, answered)?;
            with_module_objects(project, checker, found, filters, searched_for)
        }
        ReferenceSelected::Export(exported) => {
            let found = references::exported(project, exported, filters, selection, answered);
            with_module_objects(project, checker, found, filters, searched_for)
        }
        ReferenceSelected::Member { site, symbol } => {
            let (result, declarations) = member_search(
                project,
                checker.started()?,
                site,
                symbol,
                filters,
                selection,
            )?;
            *searched_for = Some(Seed::Member(declarations));
            Ok(result)
        }
    }
}

/// `found` with the uses that are read from a module object, which the binder
/// does not follow.
fn with_module_objects(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    found: references::Lexical,
    filters: references::Filters,
    searched_for: &mut Option<Seed>,
) -> Result<ReferenceResult, AnalysisError> {
    let references::Lexical {
        mut result,
        symbols,
    } = found;
    let coverage = &mut result.coverage;
    for (&symbol, group) in symbols.iter().zip(&mut result.groups) {
        let gaps = module_objects::add(project, checker, symbol, filters, group)?;
        coverage.gaps.extend(gaps);
    }
    if !coverage.gaps.is_empty() {
        coverage.status = ReferenceOutcome::Partial;
        result.outcome = coverage.status;
    }
    *searched_for = Some(Seed::Lexical(symbols));
    Ok(result)
}

/// The search of a member, with the declarations of the symbol it is for,
/// whose group is one of several where others are used as it is.
fn member_search(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    selected: ReferenceSite,
    original: ReferenceSymbol,
    filters: references::Filters,
    selection: ReferenceQuery,
) -> Result<(ReferenceResult, Vec<NamedLocation>), AnalysisError> {
    let symbol = evaluator
        .reference_inline_union_symbol(original, &selected.selection)?
        .unwrap_or(original);
    let seed_declarations =
        evaluator.reference_symbol_named_declarations(symbol, &selected.selection)?;
    let declaration_meanings = evaluator
        .reference_symbol_declarations(symbol, &selected.selection)?
        .into_iter()
        .map(|declaration| match declaration {
            ReferenceDeclaration::Captured(declaration) => evaluator
                .source()
                .reference_declaration_meaning(declaration),
            ReferenceDeclaration::Json { .. } => Ok(ReferenceMeaning::VALUE),
        })
        .collect::<Result<Vec<_>, DemandError>>()?;
    let meaning = evaluator
        .source()
        .reference_meaning(&selected)?
        .intersecting_declarations(&declaration_meanings);
    let mut symbols = SearchSymbols::new();
    let seed_identity = evaluator.reference_symbol_identity(symbol, &selected.selection)?;
    let mut seed_group = None;
    for_each_related(
        evaluator,
        symbol,
        &selected,
        &mut |evaluator, sym, root, base| {
            if seed_group.is_none()
                && evaluator.reference_symbol_identity(sym, &selected.selection)? == seed_identity
            {
                seed_group = Some(reference_group_symbol(
                    evaluator,
                    sym,
                    root,
                    &selected.selection,
                )?);
            }
            let base = matching_static_base(evaluator, symbol, base, &selected.selection)?;
            symbols.insert(
                evaluator
                    .reference_symbol_identity(base.or(root).unwrap_or(sym), &selected.selection)?,
            );
            Ok(None)
        },
    )?;
    if symbols.is_empty() {
        symbols.insert(evaluator.reference_symbol_identity(symbol, &selected.selection)?);
    }

    let search = std::rc::Rc::new(Search {
        keys: super::reference_imports::search_keys(
            evaluator,
            symbol,
            &selected.selection,
            Some(&selected.key),
        )?,
        symbols,
        coming_from: ComingFrom::Unknown,
    });
    let scope = symbol_scope(evaluator, symbol, &selected.selection)?;
    let seed_group = seed_group.unwrap_or(symbol);
    let seed_group_identity =
        evaluator.reference_symbol_identity(seed_group, &selected.selection)?;
    let seed_declarations = if seed_group_identity == seed_identity {
        seed_declarations
    } else {
        evaluator.reference_symbol_named_declarations(seed_group, &selected.selection)?
    };
    let mut state = SearchState {
        project,
        filters,
        meaning,
        control: evaluator.checker_inputs().control.cloned(),
        ledger: Ledger::new(evaluator.checker_inputs().control.cloned()),
        searched: HashMap::new(),
        reexports: HashMap::new(),
        imports: super::reference_import_tracker::ImportTracker::new(project),
    };
    let work = if let Some(scope) = scope {
        state.work([Work::Container {
            search,
            file: scope.file,
            span: Some(evaluator.source().reference_container_span(scope)?),
            add: project.bindings.reference_file_is_searched(scope.file),
            require_name: false,
            at: copy_location(&selected.selection),
        }])
    } else {
        state.work(
            project
                .sources
                .ids()
                .filter(|&file| project.bindings.reference_file_is_searched(file))
                .map(|file| Work::Container {
                    search: search.clone(),
                    file,
                    span: None,
                    add: true,
                    require_name: true,
                    at: copy_location(&selected.selection),
                }),
        )
    };
    state.run(evaluator, work)?;
    // Native groups are created by established occurrences. The selected
    // declarations are retained too where no occurrence is: a filter removed
    // it, or nothing uses what a library declares.
    if filters.any() || state.ledger.is_empty() && !seed_declarations.is_empty() {
        state
            .ledger
            .ensure_group(seed_group_identity, seed_declarations.clone());
    }
    let (groups, gaps) = state.ledger.finish();
    let coverage = references::coverage(project, filters, ReferenceBaseline::Member, gaps, &[]);
    let result = ReferenceResult {
        operation: ReferenceOperation::References,
        outcome: coverage.status,
        project: project.config.clone(),
        selection,
        groups,
        filters: filters.echo(project),
        coverage,
        unsearched_members: UnsearchedMembers::default(),
        selected_member: None,
        alternatives: Vec::new(),
    };
    Ok((result, seed_declarations))
}

/// A native refSearch has its own symbol set and text. Import searches
/// use the imported alias only; they do not repopulate related symbols from a
/// discovered occurrence or replace the selected operation's search meaning.
struct Search {
    symbols: SearchSymbols,
    keys: Vec<String>,
    coming_from: ComingFrom,
}

/// The native refSearch symbol set only needs exact membership and a complete
/// visitation list. Iteration marks searched identities without semantic child
/// acquisition; insertion order has no effect on that commutative union.
struct SearchSymbols {
    identities: HashMap<NativeSymbolIdentity, ()>,
    ordered: Vec<NativeSymbolIdentity>,
}
impl SearchSymbols {
    fn new() -> Self {
        Self {
            identities: HashMap::new(),
            ordered: Vec::new(),
        }
    }
    fn insert(&mut self, symbol: NativeSymbolIdentity) {
        if self.identities.insert(symbol, ()).is_none() {
            self.ordered.push(symbol);
        }
    }
    fn is_empty(&self) -> bool {
        self.ordered.is_empty()
    }
    fn contains(&self, symbol: &NativeSymbolIdentity) -> bool {
        self.identities.contains_key(symbol)
    }
}

struct SearchState<'a> {
    project: &'a Project,
    filters: references::Filters,
    meaning: ReferenceMeaning,
    control: Option<crate::resources::Control>,
    ledger: Ledger,
    searched: HashMap<(FileId, NativeSymbolIdentity), ()>,
    reexports: HashMap<ExpressionRoot, ()>,
    imports: super::reference_import_tracker::ImportTracker<'a>,
}

enum Work {
    Container {
        search: std::rc::Rc<Search>,
        file: FileId,
        span: Option<crate::Span>,
        add: bool,
        require_name: bool,
        at: Location,
    },
    Candidate {
        search: std::rc::Rc<Search>,
        token: ReferenceToken,
        add: bool,
        at: Location,
    },
    DefaultExport {
        search: std::rc::Rc<Search>,
        site: Box<ReferenceSite>,
        add: bool,
    },
    Imported {
        symbol: ReferenceSymbol,
        at: Location,
    },
    ImportExportSpecifier {
        declaration: DeclarationIdentity,
        at: Location,
    },
    ImportedFile {
        symbol: ReferenceSymbol,
        file: FileId,
        at: Location,
    },
    Exported {
        symbol: ReferenceSymbol,
        info: ExportInfo,
        at: Location,
    },
    Single {
        symbol: ReferenceSymbol,
        root: ExpressionRoot,
        at: Location,
    },
    ImportSearch {
        symbol: ReferenceSymbol,
        root: ExpressionRoot,
        at: Location,
    },
    Indirect {
        symbol: ReferenceSymbol,
        info: ExportInfo,
        files: Vec<FileId>,
        at: Location,
    },
}
impl Work {
    fn at(&self) -> &Location {
        match self {
            Self::Container { at, .. }
            | Self::Candidate { at, .. }
            | Self::Imported { at, .. }
            | Self::ImportExportSpecifier { at, .. }
            | Self::ImportedFile { at, .. }
            | Self::Exported { at, .. }
            | Self::Single { at, .. }
            | Self::ImportSearch { at, .. }
            | Self::Indirect { at, .. } => at,
            Self::DefaultExport { site, .. } => &site.selection,
        }
    }
}

impl SearchState<'_> {
    // The native find-references continuation owns scheduling.

    fn extend_work(&self, output: &mut Vec<Work>, values: impl IntoIterator<Item = Work>) {
        for value in values {
            output.push(value);
        }
    }
    fn work(&self, values: impl IntoIterator<Item = Work>) -> Vec<Work> {
        let mut work = Vec::new();
        self.extend_work(&mut work, values);
        work
    }

    /// Iterative native depth-first continuation: a matched candidate finishes
    /// its import/export work before the next candidate. File/symbol marks
    /// terminate cycles without using the Rust call stack as a resource limit.
    fn run(
        &mut self,
        evaluator: &mut Evaluator<'_, '_>,
        work: Vec<Work>,
    ) -> Result<(), AnalysisError> {
        let mut stack = Vec::new();
        {
            for item in work.into_iter().rev() {
                stack.push(item);
            }
        }
        loop {
            let work = { stack.pop() };
            let Some(work) = work else {
                break;
            };
            let mut at = copy_location(work.at());
            match self.execute(evaluator, work, &mut at) {
                Ok(children) => {
                    for child in children.into_iter().rev() {
                        stack.push(child);
                    }
                }
                Err(failure) => self.ledger.gap(at, failure)?,
            }
        }
        Ok(())
    }

    fn execute(
        &mut self,
        evaluator: &mut Evaluator<'_, '_>,
        work: Work,
        failure_site: &mut Location,
    ) -> Result<Vec<Work>, DemandError> {
        match work {
            Work::Container {
                search,
                file,
                span,
                add,
                require_name,
                at: _,
            } => {
                let texts: Vec<_> = search
                    .keys
                    .iter()
                    .map(|key| {
                        let bindings = &self.project.bindings;
                        (key, bindings.reference_tokens(key, self.control.as_ref()))
                    })
                    .filter(|(_, tokens)| {
                        !require_name || tokens.iter().any(|token| token.file() == file)
                    })
                    .collect();
                if texts.is_empty() {
                    return Ok(Vec::new());
                }
                let mut fresh = false;
                for &symbol in &search.symbols.ordered {
                    fresh |= self.searched.insert((file, symbol), ()).is_none();
                }
                if !fresh {
                    return Ok(Vec::new());
                }
                let tokens = texts.iter().flat_map(|(_, tokens)| tokens.iter());
                let mut work = self.work(tokens.filter_map(|token| {
                    let facts = self.project.bindings.reference_token_facts(token);
                    if facts.file != file
                        || span.is_some_and(|span| {
                            facts.selection_span.start < span.start
                                || facts.selection_span.start >= span.end
                        })
                    {
                        return None;
                    }
                    let eligible =
                        self.filters
                            .allows(self.project, file, facts.call, facts.write.member());
                    if !eligible && !facts.traversal_header {
                        return None;
                    }
                    Some(Work::Candidate {
                        search: search.clone(),
                        token,
                        add: add && eligible,
                        at: super::location(
                            evaluator.checker_inputs(),
                            file,
                            facts.occurrence_span,
                        ),
                    })
                }));
                if texts.iter().any(|(key, _)| *key == "default") {
                    let add = add && self.filters.allows(self.project, file, false, false);
                    let sites = evaluator.source().reference_default_exports(file, span)?;
                    self.extend_work(
                        &mut work,
                        sites.into_iter().map(|site| Work::DefaultExport {
                            search: search.clone(),
                            site: Box::new(site),
                            add,
                        }),
                    );
                }
                Ok(work)
            }
            Work::Candidate {
                search,
                token,
                add,
                at: _,
            } => {
                let site = evaluator
                    .source()
                    .reference_site(self.project.bindings.reference_token_facts(token))?;
                self.imported_property(evaluator, &search, token, &site)?;
                self.candidate(evaluator, &search, &site, add)
            }
            Work::DefaultExport { search, site, add } => {
                self.candidate(evaluator, &search, &site, add)
            }
            Work::ImportExportSpecifier { declaration, at } => Ok(self.work(
                evaluator
                    .reference_export_specifier_local_target(declaration, &at)?
                    .map(|symbol| Work::Imported { symbol, at }),
            )),
            Work::Imported { symbol, at } => Ok(self.work(
                evaluator
                    .reference_symbol_declarations(symbol, &at)?
                    .into_iter()
                    .map(|declaration| {
                        let file = match declaration {
                            ReferenceDeclaration::Captured(declaration) => declaration.file,
                            ReferenceDeclaration::Json { file, .. } => file,
                        };
                        Work::ImportedFile {
                            symbol,
                            file,
                            at: copy_location(&at),
                        }
                    }),
            )),
            Work::ImportedFile { symbol, file, at } => {
                let search =
                    self.create_search(evaluator, symbol, ComingFrom::Import, None, &at)?;
                Ok(self.work([Work::Container {
                    search,
                    file,
                    span: None,
                    add: self.project.bindings.reference_file_is_searched(file),
                    require_name: false,
                    at,
                }]))
            }
            Work::Exported { symbol, info, at } => {
                let imports =
                    self.imports
                        .searches(evaluator, symbol, info.module, info.kind, &at)?;
                let mut work = Vec::new();
                self.extend_work(
                    &mut work,
                    imports
                        .single_references
                        .into_iter()
                        .map(|root| Work::Single {
                            symbol,
                            root,
                            at: copy_location(&at),
                        }),
                );
                self.extend_work(
                    &mut work,
                    imports
                        .import_searches
                        .into_iter()
                        .map(|import| Work::ImportSearch {
                            symbol: import.symbol,
                            root: import.location,
                            at: copy_location(&at),
                        }),
                );
                if !imports.indirect_users.is_empty() {
                    self.extend_work(
                        &mut work,
                        [Work::Indirect {
                            symbol,
                            info,
                            files: imports.indirect_users,
                            at,
                        }],
                    );
                }
                Ok(work)
            }
            Work::Single {
                symbol,
                root,
                at: _,
            } => {
                let site = self.site(evaluator, root)?;
                // Once the native single-reference site is acquired, failures
                // belong to that candidate, not the export that reached it.
                *failure_site = copy_location(&site.occurrence);
                if self.site_allowed(&site)
                    && evaluator
                        .source()
                        .reference_meaning(&site)?
                        .intersects(self.meaning)
                {
                    self.ledger.reference(evaluator, symbol, &site)?;
                }
                Ok(Vec::new())
            }
            Work::ImportSearch { symbol, root, at } => {
                let search =
                    self.create_search(evaluator, symbol, ComingFrom::Export, None, &at)?;
                Ok(self.work([Work::Container {
                    search,
                    file: root.file,
                    span: None,
                    add: true,
                    require_name: false,
                    at,
                }]))
            }
            Work::Indirect {
                symbol,
                info,
                files,
                at,
            } => {
                let key = match info.kind {
                    ReferenceExportKind::Named => None,
                    ReferenceExportKind::Default => Some("default"),
                    ReferenceExportKind::Equals => return Ok(Vec::new()),
                };
                let search = self.create_search(evaluator, symbol, ComingFrom::Export, key, &at)?;
                Ok(self.work(files.into_iter().map(|file| Work::Container {
                    search: search.clone(),
                    file,
                    span: None,
                    add: true,
                    require_name: true,
                    at: copy_location(&at),
                })))
            }
        }
    }

    fn create_search(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
        symbol: ReferenceSymbol,
        coming_from: ComingFrom,
        key: Option<&str>,
        at: &Location,
    ) -> Result<std::rc::Rc<Search>, DemandError> {
        let keys = match key {
            Some(key) => vec![crate::references::metadata::copy_text(key)],
            None => super::reference_imports::search_keys(evaluator, symbol, at, None)?,
        };
        let mut symbols = SearchSymbols::new();
        symbols.insert(evaluator.reference_symbol_identity(symbol, at)?);

        Ok(std::rc::Rc::new(Search {
            keys,
            coming_from,
            symbols,
        }))
    }

    fn candidate(
        &mut self,
        evaluator: &mut Evaluator<'_, '_>,
        search: &Search,
        site: &ReferenceSite,
        add: bool,
    ) -> Result<Vec<Work>, DemandError> {
        // At a key in quotes of an object pattern TypeScript has the variable beside
        // it or nothing, and does not search there, though the key reads a member.
        let read = evaluator.quoted_key_property(site)?;
        let is_valid = read.is_some() || evaluator.source().reference_position_is_valid(site)?;
        if !is_valid
            || !evaluator
                .source()
                .reference_meaning(site)?
                .intersects(self.meaning)
        {
            return Ok(Vec::new());
        }
        let reference = match read {
            Some(read) => Some(read),
            None => match evaluator.reference_symbol_at_site(site) {
                // Its symbol is not made, but is known to be none that is sought.
                Err(failure) if evaluator.is_assigned_member_at(site, &failure)? => None,
                reference => reference?,
            },
        };
        let Some(reference) = reference else {
            return Ok(Vec::new());
        };
        // `getReferencesAtLocation` passes the actual GetSymbolAtLocation result
        // to relatedness. Combined-member normalization selects the seed only:
        // repeating it here can replace a merged candidate with a raw parent's
        // own member and manufacture a match to a different symbol.
        if evaluator.source().reference_is_import_property(site)? {
            return Ok(Vec::new());
        }
        if let Some(specifier) = evaluator.source().reference_export_specifier(site)? {
            return self.export_specifier(evaluator, search, reference, site, specifier, add);
        }
        let matched = for_each_related(
            evaluator,
            reference,
            site,
            &mut related_to(search, reference, &site.selection),
        )?;
        if let Some(matched) = matched {
            if add {
                self.ledger.reference(evaluator, matched, site)?;
            }
            Ok(self.follow(
                super::reference_imports::continuation(
                    &self.project.bindings,
                    evaluator,
                    site,
                    reference,
                    search.coming_from,
                )?,
                site,
            ))
        } else {
            if let Some((shorthand, declaration)) =
                evaluator.reference_shorthand_fallback(&self.project.bindings, reference, site)?
                && search
                    .symbols
                    .contains(&evaluator.reference_symbol_identity(shorthand, &site.selection)?)
                && self.site_allowed(&declaration)
            {
                self.ledger.reference(evaluator, shorthand, &declaration)?;
            }
            Ok(Vec::new())
        }
    }

    /// Fail where `token` is a name that an import or an export gives to a property
    /// that is searched for, `live` of `import { live } from "./a"` where that has
    /// `export = api`. TypeScript's search follows none, though what is called by
    /// the name needs the property.
    fn imported_property(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
        search: &Search,
        token: ReferenceToken,
        site: &ReferenceSite,
    ) -> Result<(), DemandError> {
        let bindings = &self.project.bindings;
        let facts = bindings.reference_token_facts(token);
        let start = facts.selection_span.start;
        // `run` of `export = API.run` is read from the value here, and is followed.
        if !bindings.index.specifies_no_symbol(facts.file, start)
            || evaluator.source().reference_is_member_site(site)?
        {
            return Ok(());
        }
        let Some(property) = evaluator.reference_imported_property(site)? else {
            return Ok(());
        };
        let related = &mut related_to(search, property, &site.selection);
        if from_root(evaluator, property, site, related)?.is_none() {
            return Ok(());
        }
        Err(super::unsupported_demand_at_location(
            evaluator.checker_inputs(),
            &site.occurrence,
            crate::analysis::SemanticFailureReason::UnsupportedSemanticForm,
            "a module exports this property by `export =`, and the name it gives here is not followed",
        ))
    }

    /// `getReferencesAtExportSpecifier` bypasses general related-symbol
    /// matching and asks its local identity before adding either name role.
    fn export_specifier(
        &mut self,
        evaluator: &mut Evaluator<'_, '_>,
        search: &Search,
        reference: ReferenceSymbol,
        site: &ReferenceSite,
        specifier: super::source::ReferenceExportSpecifier,
        add: bool,
    ) -> Result<Vec<Work>, DemandError> {
        let local = if specifier.at_property || !specifier.renamed && !specifier.has_module {
            evaluator
                .reference_export_specifier_local_target(specifier.declaration, &site.selection)?
                .unwrap_or(reference)
        } else {
            reference
        };
        if !search
            .symbols
            .contains(&evaluator.reference_symbol_identity(local, &site.selection)?)
        {
            return Ok(Vec::new());
        }
        if !specifier.renamed {
            if add {
                self.ledger.reference(evaluator, local, site)?;
            }
        } else if specifier.at_property {
            if add && !specifier.has_module {
                self.ledger.reference(evaluator, local, site)?;
            }
            if add && self.reexports.insert(specifier.name, ()).is_none() {
                let exported = evaluator
                    .reference_raw_symbol_of_declaration(specifier.declaration)?
                    .ok_or_else(|| {
                        super::internal("export specifier lacks its raw declaration symbol")
                    })?;
                let name = self.site(evaluator, specifier.name)?;
                if self.site_allowed(&name) {
                    self.ledger.reference(evaluator, exported, &name)?;
                }
            }
        } else if self.reexports.insert(specifier.name, ()).is_none() && add {
            self.ledger.reference(evaluator, local, site)?;
        }
        let exported = evaluator
            .reference_raw_symbol_of_declaration(specifier.declaration)?
            .ok_or_else(|| super::internal("export specifier lacks its raw declaration symbol"))?;
        let mut work = Vec::new();
        if let Some(info) = super::reference_imports::export_info(
            evaluator,
            exported,
            specifier.kind,
            &site.selection,
        )? {
            self.extend_work(
                &mut work,
                [Work::Exported {
                    symbol: exported,
                    info,
                    at: copy_location(&site.selection),
                }],
            );
        }
        // This lookup occurs after searching the export's imports in native
        // code. Keep it as a continuation so earlier work retains its order.
        if search.coming_from != ComingFrom::Export && specifier.has_module && !specifier.renamed {
            self.extend_work(
                &mut work,
                [Work::ImportExportSpecifier {
                    declaration: specifier.declaration,
                    at: copy_location(&site.selection),
                }],
            );
        }
        Ok(work)
    }

    fn follow(&self, continuation: Option<Continuation>, site: &ReferenceSite) -> Vec<Work> {
        match continuation {
            None => Vec::new(),
            Some(Continuation::Import(symbol)) => self.work([Work::Imported {
                symbol,
                at: copy_location(&site.selection),
            }]),
            Some(Continuation::Export { symbol, info }) => self.work([Work::Exported {
                symbol,
                info,
                at: copy_location(&site.selection),
            }]),
        }
    }

    fn site(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
        root: ExpressionRoot,
    ) -> Result<ReferenceSite, DemandError> {
        Ok(evaluator
            .source()
            .reference_node_site(&self.project.bindings, root)?
            .ok_or_else(|| {
                super::internal("import/export reference lacks a captured inventory role")
            })?)
    }

    fn site_allowed(&self, site: &ReferenceSite) -> bool {
        let file = match site.target {
            super::source::ReferenceSiteTarget::Captured { root, .. } => root.file,
            super::source::ReferenceSiteTarget::Json { object, .. } => object.file,
            super::source::ReferenceSiteTarget::DefaultExport(declaration) => declaration.file,
            super::source::ReferenceSiteTarget::Named => return false,
        };
        self.project.bindings.reference_file_is_searched(file)
            && self
                .filters
                .allows(self.project, file, site.call, site.write)
    }
}

/// `getRelatedSymbol` groups ordinary transient/instantiated symbols by their
/// root, while synthetic union/intersection symbols retain their own group.
/// The product's retained seed group uses the same decision as occurrences.
fn reference_group_symbol(
    evaluator: &mut Evaluator<'_, '_>,
    symbol: ReferenceSymbol,
    root: Option<ReferenceSymbol>,
    consumer: &Location,
) -> Result<ReferenceSymbol, DemandError> {
    if let Some(root) = root
        && !evaluator
            .reference_symbol_flags(symbol, consumer)?
            .synthetic
    {
        return Ok(root);
    }
    Ok(symbol)
}

/// Whether a symbol that is related to `reference`, what a name at `at` is, is
/// one that `search` is for, and the group that it is in.
fn related_to<'s>(
    search: &'s Search,
    reference: ReferenceSymbol,
    at: &'s Location,
) -> impl FnMut(
    &mut Evaluator<'_, '_>,
    ReferenceSymbol,
    Option<ReferenceSymbol>,
    Option<ReferenceSymbol>,
) -> Result<Option<ReferenceSymbol>, DemandError>
+ 's {
    move |evaluator, symbol, root, base| {
        let base = matching_static_base(evaluator, reference, base, at)?;
        let identity = base.or(root).unwrap_or(symbol);
        let identity = evaluator.reference_symbol_identity(identity, at)?;
        if !search.symbols.contains(&identity) {
            return Ok(None);
        }
        reference_group_symbol(evaluator, symbol, root, at).map(Some)
    }
}

/// Native `forEachRelatedSymbol`: callback order and early exit are observable
/// when a later semantic dependency fails. This is not an equivalence closure.
fn for_each_related(
    evaluator: &mut Evaluator<'_, '_>,
    symbol: ReferenceSymbol,
    site: &ReferenceSite,
    callback: &mut impl FnMut(
        &mut Evaluator<'_, '_>,
        ReferenceSymbol,
        Option<ReferenceSymbol>,
        Option<ReferenceSymbol>,
    ) -> Result<Option<ReferenceSymbol>, DemandError>,
) -> Result<Option<ReferenceSymbol>, DemandError> {
    // The native shorthand query precedes contextual acquisition, although its
    // callback follows both contextual and destructuring property callbacks.
    let shorthand = evaluator.reference_shorthand_value(site)?;
    for contextual in evaluator.reference_contextual_properties(site)? {
        if let Some(found) = from_root(evaluator, contextual, site, callback)? {
            return Ok(Some(found));
        }
    }
    // TypeScript passes the property itself here, and misses that of an object
    // literal, whose widened type has a copy of it.
    if let Some(property) = evaluator.reference_destructuring_property(site)? {
        if let Some(found) = from_root(evaluator, property, site, callback)? {
            return Ok(Some(found));
        }
    }
    if let Some(shorthand) = shorthand {
        if let Some(found) = callback(evaluator, shorthand, None, None)? {
            return Ok(Some(found));
        }
    }
    if let Some(alias) = evaluator.reference_umd_alias(symbol, site)? {
        if let Some(found) = callback(evaluator, alias, None, None)? {
            return Ok(Some(found));
        }
    }
    if let Some(found) = from_root(evaluator, symbol, site, callback)? {
        return Ok(Some(found));
    }
    if let Some(other) = evaluator.reference_parameter_property_other(symbol, &site.selection)? {
        return from_root(evaluator, other, site, callback);
    }
    if let Some(local) = evaluator.reference_export_specifier_target(symbol, &site.selection)? {
        if let Some(found) = callback(evaluator, local, None, None)? {
            return Ok(Some(found));
        }
    }
    if let Some(property) = evaluator.reference_binding_element_property(site)? {
        return from_root(evaluator, property, site, callback);
    }
    Ok(None)
}

fn from_root(
    evaluator: &mut Evaluator<'_, '_>,
    symbol: ReferenceSymbol,
    site: &ReferenceSite,
    callback: &mut impl FnMut(
        &mut Evaluator<'_, '_>,
        ReferenceSymbol,
        Option<ReferenceSymbol>,
        Option<ReferenceSymbol>,
    ) -> Result<Option<ReferenceSymbol>, DemandError>,
) -> Result<Option<ReferenceSymbol>, DemandError> {
    for root in evaluator.reference_root_symbols(symbol, &site.selection)? {
        if let Some(found) = callback(evaluator, symbol, Some(root), None)? {
            return Ok(Some(found));
        }
        if let Some(parent) = evaluator.reference_symbol_parent(root, &site.selection)? {
            if evaluator.reference_parent_is_class_or_interface(parent)? {
                let name = evaluator.reference_symbol_key(root, &site.selection)?;
                // Search.parents is populated only for implementation search,
                // which this product operation does not perform.
                if let Some(found) = evaluator.reference_base_properties(
                    parent,
                    &name,
                    &site.selection,
                    &mut |evaluator, base| callback(evaluator, symbol, Some(root), Some(base)),
                )? {
                    return Ok(Some(found));
                }
            }
        }
    }
    Ok(None)
}

fn matching_static_base(
    evaluator: &mut Evaluator<'_, '_>,
    symbol: ReferenceSymbol,
    base: Option<ReferenceSymbol>,
    consumer: &Location,
) -> Result<Option<ReferenceSymbol>, DemandError> {
    if let Some(base) = base {
        if is_static(evaluator, symbol, consumer)? != is_static(evaluator, base, consumer)? {
            return Ok(None);
        }
    }
    Ok(base)
}

/// Native `isStaticSymbol` inspects the ValueDeclaration's own modifier.
fn is_static(
    evaluator: &mut Evaluator<'_, '_>,
    symbol: ReferenceSymbol,
    consumer: &Location,
) -> Result<bool, DemandError> {
    match evaluator.reference_symbol_value_declaration(symbol, consumer)? {
        Some(ReferenceDeclaration::Captured(declaration)) => evaluator
            .source()
            .declaration_has_modifier(declaration, SyntaxKind::StaticKeyword),
        Some(ReferenceDeclaration::Json { .. }) | None => Ok(false),
    }
}

/// Native `getSymbolScope`: its declaration-container question is independent
/// of the decoded-key index and precedes all candidate semantic work.
fn symbol_scope(
    evaluator: &mut Evaluator<'_, '_>,
    symbol: ReferenceSymbol,
    consumer: &Location,
) -> Result<Option<DeclarationIdentity>, DemandError> {
    if let Some(ReferenceDeclaration::Captured(value)) =
        evaluator.reference_symbol_value_declaration(symbol, consumer)?
    {
        if matches!(
            evaluator.source().declaration_kind(value)?,
            SyntaxKind::FunctionExpression | SyntaxKind::ClassExpression
        ) {
            return Ok(Some(value));
        }
    }
    let declarations = evaluator.reference_symbol_declarations(symbol, consumer)?;
    if declarations.is_empty() {
        return Ok(None);
    }
    let flags = evaluator.reference_symbol_flags(symbol, consumer)?;
    if flags.property || flags.method {
        for declaration in declarations {
            if let ReferenceDeclaration::Captured(declaration) = declaration {
                if evaluator
                    .source()
                    .declaration_is_private_reference_member(declaration)?
                {
                    return evaluator.source().reference_private_scope(declaration);
                }
            }
        }
        return Ok(None);
    }
    for declaration in &declarations {
        if let ReferenceDeclaration::Captured(declaration) = declaration {
            if evaluator
                .source()
                .reference_is_object_binding_without_property(*declaration)?
            {
                return Ok(None);
            }
        }
    }
    let parent = evaluator.reference_symbol_parent(symbol, consumer)?;
    let exposed = parent.is_some() && !flags.type_parameter;
    if exposed
        && !evaluator
            .reference_parent_limits_scope(parent.expect("parent presence checked"), consumer)?
    {
        return Ok(None);
    }
    let mut scope = None;
    for declaration in declarations {
        let ReferenceDeclaration::Captured(declaration) = declaration else {
            return Ok(None);
        };
        let Some(container) = evaluator.source().reference_container(declaration)? else {
            return Ok(None);
        };
        if scope.is_some_and(|scope| scope != container)
            || evaluator.source().declaration_kind(container)? == SyntaxKind::SourceFile
                && !evaluator.reference_file_is_external_or_commonjs(container.file)
        {
            return Ok(None);
        }
        scope = Some(container);
    }
    if exposed {
        scope
            .map(|scope| evaluator.source().reference_source_file(scope))
            .transpose()
    } else {
        Ok(scope)
    }
}
