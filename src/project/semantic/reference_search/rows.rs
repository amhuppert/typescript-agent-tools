//! The row of a symbol whose uses are counted (`crate::uses::SymbolUses`): a
//! place that selects it and nothing else, by the name that it has there. The
//! declaration is that place where its position denotes the symbol. That of a
//! parameter property denotes the parameter, that of a shorthand property its
//! value, and a dependency's file is not searched at all, so each place is
//! asked what it stands for (`stands_for`) before a row has it. A row is read
//! back by its place and its name (`selection::references::of_row`).

use super::super::evaluation::Lazy;
use super::super::selection::references::{
    PropertySearch, Searched, has_no_symbol, of_row, replay_offset, stands_for,
};
use super::super::selection::through::{Question, named_through};
use crate::analysis::AnalysisError;
use crate::navigation::is_input_name;
use crate::project::Project;
use crate::project::binding::{OccurrenceTarget, SymbolId, roles};
use crate::project::references::members;
use crate::project::sources::FileId;
use crate::project::uses::Counted;
use crate::references::{Location, NamedLocation, ReferenceAnchor, ReferenceQuery};
use crate::selections::Site;
use crate::uses::{SymbolUses, UnsearchedMember};

/// What a search was asked for.
pub(super) struct Asked<'q> {
    query: &'q ReferenceQuery,
    /// The file that it is in, unless it is a name in any file.
    file: Option<FileId>,
    /// Of a position.
    offset: Option<usize>,
    /// The symbols that it stands for.
    all: Vec<Searched>,
}

/// A place that selects a symbol, and what it is called there.
struct Place {
    file: FileId,
    offset: usize,
    name: String,
}

impl<'q> Asked<'q> {
    pub(super) fn of(
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        query: &'q ReferenceQuery,
    ) -> Result<Self, AnalysisError> {
        let (file, position) = match query {
            ReferenceQuery::At { file, position } => (Some(&**file), Some(*position)),
            ReferenceQuery::Name { file, .. } => (file.as_deref(), None),
        };
        let file = file.map(|file| project.searched_file(file)).transpose()?;
        let offset = file.zip(position).and_then(|(file, position)| {
            let text = &project.sources.get(file).text;
            text.offset(position).ok()
        });
        Ok(Self {
            query,
            file,
            offset,
            all: stands_for(project, checker, query)?,
        })
    }

    fn name(&self) -> Option<&'q str> {
        match self.query {
            ReferenceQuery::Name { name, .. } => Some(name),
            ReferenceQuery::At { .. } => None,
        }
    }

    /// The row of `counted`, one of the symbols that this stands for.
    pub(super) fn row(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        counted: Counted,
    ) -> Result<SymbolUses, AnalysisError> {
        let Counted {
            symbol,
            declarations,
            found,
            uses,
        } = counted;
        let target = match symbol {
            Some(symbol) => vec![Searched::Symbol(symbol)],
            None => self.all.clone(),
        };
        let first = declarations.first();
        let first = first.ok_or_else(|| super::super::internal("a counted symbol is declared"))?;
        let mut row = SymbolUses {
            location: None,
            name: self.name().unwrap_or(&first.name).to_owned(),
            selectors: Vec::new(),
            re_export_of: None,
            declared_at: None,
            unsearched: None,
            uses,
        };
        let is_here = |declaration: &&NamedLocation| {
            let file = self.file.map(|file| &project.sources.get(file).display);
            file.is_some_and(|file| declaration.location.file == *file)
        };
        let is_declared_here = declarations.iter().any(|declared| is_here(&declared));
        let export = symbol
            .filter(|_| !is_declared_here)
            .and_then(|symbol| self.export(project, symbol));
        // One that exports a type and a value of one name selects both.
        let export = match export {
            Some(place) if place.selects(project, checker, &target)? => Some(place),
            Some(_) | None => None,
        };
        let place = if let Some(place) = export {
            row.re_export_of = Some(first.location.clone());
            Some(place)
        } else if let Some((place, declared_at)) =
            self.declaration(project, checker, &target, &declarations)?
        {
            row.declared_at = declared_at;
            Some(place)
        } else {
            row.declared_at = Some(first.location.clone());
            self.use_of(project, checker, &target, first, &found)?
        };
        let Some(place) = place else {
            // Nothing in a searched file names it, or it has a name with another
            // symbol wherever it has one.
            if self.all == target {
                row.selectors.push(self.echo(project));
            }
            return Ok(row);
        };
        row.selectors = place.selectors(project, checker, &target)?;
        row.location = Some(place.location(project));
        row.name = place.name;
        row.unsearched = self.unsearched(project, checker, symbol, &row, place.file)?;
        Ok(row)
    }

    /// This selection with its file as a `Location` names it.
    fn echo(&self, project: &Project) -> Site {
        let file = self
            .file
            .map(|file| project.sources.get(file).display.clone().into());
        let mut site = Site::from(self.query.clone());
        match (&mut site, file) {
            (Site::Name { file: of, .. }, file) => *of = file,
            (Site::At { file: of, .. }, Some(file)) => *of = file,
            (Site::At { .. }, None) => {}
        }
        site
    }

    /// Where the selected name exports `symbol` without declaring it, and that
    /// name.
    fn export(&self, project: &Project, symbol: SymbolId) -> Option<Place> {
        let file = self.file?;
        let index = &project.bindings.index;
        let mut occurrences = index.occurrences_of(symbol).iter();
        occurrences.find_map(|indexed| {
            let reference = indexed.occurrence;
            if reference.file != file || indexed.roles != roles::EXPORT {
                return None;
            }
            let occurrence = index.occurrence(reference);
            let name = index.text(occurrence.name);
            let is_asked = match (self.offset, self.name()) {
                (Some(offset), _) => (occurrence.span.start..occurrence.span.end).contains(&offset),
                (None, asked) => asked == Some(name),
            };
            is_asked.then(|| Place {
                file,
                offset: index.name_span(reference).start,
                name: name.to_owned(),
            })
        })
    }

    /// The declaration that selects `target`, the one that was asked for if
    /// that does, and where it is declared if the place that selects it is
    /// another: a parameter property is selected at its modifier.
    fn declaration(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        target: &[Searched],
        declarations: &[NamedLocation],
    ) -> Result<Option<(Place, Option<Location>)>, AnalysisError> {
        let mut places: Vec<(FileId, usize, &NamedLocation)> = Vec::new();
        for declaration in declarations {
            let Location { file, start, .. } = &declaration.location;
            let file = super::super::location_file(checker.checker_inputs(), file);
            if can_have_row(project, file)
                && let Ok(offset) = project.sources.get(file).text.offset(*start)
            {
                places.push((file, offset, declaration));
            }
        }
        let is_asked = |file, offset, declaration: &NamedLocation| {
            let text = &project.sources.get(file).text;
            let end = text.offset(declaration.location.end).unwrap_or(offset);
            let is_at = self
                .offset
                .is_some_and(|asked| (offset..end).contains(&asked));
            (self.file != Some(file), !is_at)
        };
        places.sort_by_key(|&(file, offset, declaration)| is_asked(file, offset, declaration));
        for (file, offset, declaration) in places {
            let name = name_of(project, checker, target, file, offset, declaration)?;
            let mut place = Place { file, offset, name };
            if place.selects(project, checker, target)? {
                return Ok(Some((place, None)));
            }
            let member = PropertySearch::Member;
            let start = declaration.location.start;
            if let Some(replay) = replay_offset(project, checker, file, start, member)?
                && replay != offset
            {
                place.offset = replay;
                if place.selects(project, checker, target)? {
                    return Ok(Some((place, Some(declaration.location.clone()))));
                }
            }
        }
        Ok(None)
    }

    /// The first import that selects `target`, which `declared` declares, or
    /// without one its first use, in the file that was asked about if that has
    /// any. A name that a package declares as a type and as a value may have no
    /// place that selects one of them alone.
    fn use_of(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        target: &[Searched],
        declared: &NamedLocation,
        found: &[Location],
    ) -> Result<Option<Place>, AnalysisError> {
        let index = &project.bindings.index;
        let mut places: Vec<(usize, Place)> = Vec::new();
        let mut is_named = false;
        for searched in target {
            let Searched::Symbol(symbol) = searched else {
                continue;
            };
            for indexed in index.occurrences_of(*symbol) {
                let occurrence = index.occurrence(indexed.occurrence);
                is_named = true;
                if occurrence.target != OccurrenceTarget::Symbols(&[*symbol]) {
                    continue;
                }
                let rank = match indexed.roles {
                    of if of & roles::IMPORT != 0 => 0,
                    of if of & roles::EXPORT != 0 => 2,
                    _ => 1,
                };
                let place = Place {
                    file: indexed.occurrence.file,
                    offset: index.name_span(indexed.occurrence).start,
                    name: index.text(occurrence.name).to_owned(),
                };
                places.push((rank, place));
            }
        }
        if !is_named {
            let name = declared.name.as_str();
            for token in project.bindings.reference_tokens(name, None).iter() {
                let facts = project.bindings.reference_token_facts(token);
                if Some(facts.file) == self.file {
                    let offset = facts.occurrence_span.start;
                    places.push((1, Place::new(facts.file, offset, name)));
                }
            }
            for location in found {
                let file = super::super::location_file(checker.checker_inputs(), &location.file);
                if let Ok(offset) = project.sources.get(file).text.offset(location.start) {
                    places.push((2, Place::new(file, offset, name)));
                }
            }
        }
        if let Some((file, offset)) = self.file.zip(self.offset) {
            places.push((3, Place::new(file, offset, &declared.name)));
        }
        places.retain(|(_, place)| can_have_row(project, place.file));
        let asked = self.name();
        places.sort_by_key(|(rank, place)| {
            let is_elsewhere = self.file != Some(place.file);
            let is_other = !is_elsewhere && asked.is_some_and(|asked| asked != place.name);
            (
                is_elsewhere,
                is_other,
                *rank,
                place.file.index(),
                place.offset,
            )
        });
        for (_, place) in places {
            if place.selects(project, checker, target)? {
                return Ok(Some(place));
            }
        }
        Ok(None)
    }

    /// The members with the name that was asked for, or that a row has which a
    /// position selects, none of which this search looked for.
    fn unsearched(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        symbol: Option<SymbolId>,
        row: &SymbolUses,
        file: FileId,
    ) -> Result<Option<UnsearchedMember>, AnalysisError> {
        let (name, only) = match self.name() {
            Some(name) => (name, self.file),
            None => (&*row.name, Some(file)),
        };
        if symbol.is_none() || name.contains('.') {
            return Ok(None);
        }
        let named = members::declared(project, name, only, |symbol| {
            Ok(checker.started()?.merged_symbol_identity(symbol)?)
        })?;
        let Some(member) = named.iter().find(|member| member.search().is_some()) else {
            // Those of objects, which their values are the names of.
            let mut unsearched = members::unsearched(project, name, &named);
            super::through::name_shorthands(project, checker, name, &mut unsearched)?;
            let first = unsearched.selectors.first();
            return Ok(first.map(|first| {
                let mut selectors = unsearched.selectors.iter();
                let named = selectors.find_map(|member| {
                    Some(Site::Name {
                        name: member.named.clone()?,
                        file: Some(member.file.clone().into()),
                    })
                });
                UnsearchedMember {
                    name: name.to_owned(),
                    count: unsearched.count,
                    selectors: named.into_iter().collect(),
                    declared_at: first.anchor.clone(),
                }
            }));
        };
        let suggested = members::suggested(project, name, member);
        let search = suggested.search.expect("a position searches it");
        let id = super::super::location_file(checker.checker_inputs(), &suggested.file);
        let mut selectors = Vec::new();
        if let Some(name) = suggested.selector
            && member.is_all_of(project, &name, id)?
        {
            selectors.push(Site::Name {
                name,
                file: Some(suggested.file.into()),
            });
        }
        selectors.push(Site::At {
            file: search.file.into(),
            position: search.position,
        });
        Ok(Some(UnsearchedMember {
            name: name.to_owned(),
            count: named.len(),
            selectors,
            declared_at: suggested.anchor,
        }))
    }
}

impl Place {
    fn new(file: FileId, offset: usize, name: &str) -> Self {
        Self {
            file,
            offset,
            name: name.to_owned(),
        }
    }

    fn location(&self, project: &Project) -> Location {
        let source = project.sources.get(self.file);
        let position = source.text.position(self.offset);
        Location {
            file: source.display.clone(),
            start: position,
            end: position,
        }
    }

    /// What the row of this place is read as.
    fn query(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
    ) -> Result<ReferenceQuery, AnalysisError> {
        let position = project.sources.get(self.file).text.position(self.offset);
        of_row(project, checker, self.file, position, &self.name)
    }

    /// The symbols that it stands for then.
    fn all(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
    ) -> Result<Vec<Searched>, AnalysisError> {
        let query = self.query(project, checker)?;
        selected(project, checker, &query)
    }

    fn selects(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        target: &[Searched],
    ) -> Result<bool, AnalysisError> {
        Ok(self.all(project, checker)? == target)
    }

    /// What selects `target` from outside this row: the name in the file, where
    /// that has no other, and a position.
    fn selectors(
        &self,
        project: &Project,
        checker: &mut Lazy<'_, '_, '_>,
        target: &[Searched],
    ) -> Result<Vec<Site>, AnalysisError> {
        let source = project.sources.get(self.file);
        let of_name = ReferenceQuery::Name {
            name: self.name.clone(),
            file: Some(source.path.clone()),
        };
        let mut selectors = Vec::new();
        if selected(project, checker, &of_name)? == target {
            selectors.push(Site::Name {
                name: self.name.clone(),
                file: Some(source.display.clone().into()),
            });
        }
        let position = match self.query(project, checker)? {
            ReferenceQuery::At { position, .. } => Some(position),
            // A position there selects the same, unless it is a shorthand
            // property's.
            ReferenceQuery::Name { name, .. } => {
                (!name.contains('.')).then(|| source.text.position(self.offset))
            }
        };
        selectors.extend(position.map(|position| Site::At {
            file: source.display.clone().into(),
            position,
        }));
        Ok(selectors)
    }
}

/// Whether a line of an answer may begin with `file`: a search reads it, and
/// it is named as a selector names files, which one of JSON is not.
fn can_have_row(project: &Project, file: FileId) -> bool {
    project.bindings.reference_file_is_searched(file)
        && is_input_name(&project.sources.get(file).display)
}

/// The symbols that `query` stands for, none where it selects nothing that can
/// be searched.
fn selected(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    query: &ReferenceQuery,
) -> Result<Vec<Searched>, AnalysisError> {
    match stands_for(project, checker, query) {
        Err(error) if has_no_symbol(&error) => Ok(Vec::new()),
        selected => selected,
    }
}

/// What a selector calls `target`, which `declaration` at `offset` of `file`
/// declares: a member after what it is in, also where no outline lists it.
fn name_of(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    target: &[Searched],
    file: FileId,
    offset: usize,
    declaration: &NamedLocation,
) -> Result<String, AnalysisError> {
    let name = &declaration.name;
    let selector = project.declared_selector(file, offset);
    if let [Searched::Member(_)] = target {
        return Ok(match selector {
            Some(selector) => selector,
            None => {
                let declared = ReferenceAnchor {
                    file: declaration.location.file.clone(),
                    position: declaration.location.start,
                };
                let checker = checker.started()?;
                let dotted = named_through(project, checker, name, &declared, Question::Member)?;
                dotted.unwrap_or_else(|| name.clone())
            }
        });
    }
    let Some(selector) = selector.filter(|selector| selector.contains('.')) else {
        return Ok(name.clone());
    };
    // That of a parameter property is the name of the property, and not of the
    // parameter that is declared there too.
    let query = ReferenceQuery::Name {
        name: selector.clone(),
        file: Some(project.sources.get(file).path.clone()),
    };
    let all = selected(project, checker, &query)?;
    let is_its_own = target.iter().all(|one| all.contains(one));
    Ok(if is_its_own { selector } else { name.clone() })
}
