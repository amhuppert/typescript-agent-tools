//! Several selections of one request, answered from one snapshot.

use super::binding::SymbolId;
use super::navigation::Catalogs;
use super::semantic::{self, PropertySearch, Superseded};
use super::sources::FileId;
use super::{Progress, Project, ProjectRequest, ProjectResponse, references, uses};
use crate::analysis::{AnalysisError, QueryError, QueryErrorKind};
use crate::call_paths::CallPathsRequest;
use crate::navigation::{Candidate, Hit, Reads, Selector, Show, ShowOutcome, gone};
use crate::selections::{Choice, Question, SelectionsRequest, Site, Unanswered};
use crate::source::SourcePosition;
use crate::types::TypeQuery;
use crate::uses::FileExports;
use std::path::PathBuf;

impl Project {
    /// The answer to each selection, in request order, as it would be alone.
    pub(super) fn selections(
        &self,
        request: SelectionsRequest,
        superseded: Option<&Superseded>,
        progress: &Progress,
    ) -> Vec<Result<ProjectResponse, AnalysisError>> {
        let SelectionsRequest {
            question,
            selections,
            once,
        } = request;
        let catalogs = self.catalogs(reads(&selections));
        if matches!(question, Question::References(_) | Question::Uses(_)) {
            return self.searches(&catalogs, &question, selections, once, superseded, progress);
        }
        selections
            .into_iter()
            .map(|choice| self.selection(&catalogs, &question, choice, superseded))
            .collect()
    }

    /// `selections`, each a search for references, and with `once` each symbol
    /// searched for the first that names it: another is searched for what no
    /// earlier one does (`semantic::answered`). A limit of the caller
    /// may end the process at any time, so the search with the fewest
    /// candidates comes first, and the others lose the fewest answers.
    ///
    /// Each search has its own checker. One for all of them would search in a
    /// fifth of the time, but what a checker resolved before changes what it
    /// answers: of 39 searches in one project four then found one use more.
    fn searches(
        &self,
        catalogs: &Catalogs,
        question: &Question,
        selections: Vec<Choice>,
        once: bool,
        superseded: Option<&Superseded>,
        progress: &Progress,
    ) -> Vec<Result<ProjectResponse, AnalysisError>> {
        let selections = self.with_exports(question, selections);
        progress.begin(selections.len(), once);
        let mut sites: Vec<(usize, Site)> = Vec::new();
        // The answers of the lines that select no one symbol.
        let mut lines: Vec<(usize, Result<ProjectResponse, AnalysisError>)> = Vec::new();
        for (index, choice) in selections.into_iter().enumerate() {
            let choice = match choice {
                Asked::Choice(choice) => choice,
                Asked::File(exports) => {
                    progress.answer(index, Ok(ProjectResponse::Exports(exports)));
                    continue;
                }
            };
            let answer = match self.site(catalogs, search(question), choice, superseded) {
                Ok(Ok(site)) => {
                    progress.selects(index, site.clone());
                    sites.push((index, site));
                    continue;
                }
                Ok(Err(line)) => Ok(ProjectResponse::Show(line)),
                Err(error) => Err(error),
            };
            match lines.iter().find(|(_, other)| once && *other == answer) {
                Some(&(first, _)) => {
                    progress.unanswered(index, Unanswered::SameAs(vec![first]));
                }
                None => {
                    progress.answer(index, answer.clone());
                    lines.push((index, answer));
                }
            }
        }
        let mut answered: Vec<(usize, Vec<SymbolId>)> = Vec::new();
        if once {
            let asked: Vec<&Site> = sites.iter().map(|(_, site)| site).collect();
            let known = semantic::answered(self, &asked, superseded);
            let indexes: Vec<usize> = sites.iter().map(|&(index, _)| index).collect();
            let mut known = known.into_iter();
            sites.retain(|&(index, _)| {
                let known = known.next().expect("an answer for each site");
                let before: Vec<usize> = known.before.into_iter().map(|at| indexes[at]).collect();
                if known.is_whole {
                    progress.unanswered(index, Unanswered::SameAs(before));
                } else if !before.is_empty() {
                    progress.has_rest(index, before);
                    answered.push((index, known.symbols));
                }
                !known.is_whole
            });
        }
        sites.sort_by_cached_key(|(_, site)| self.candidates(site));
        for (index, site) in sites {
            progress.searching(index);
            let of_others = answered.iter().find(|(of, _)| *of == index);
            let of_others = of_others.map_or(&[][..], |(_, symbols)| symbols);
            let answer = self.search(question, site, of_others, superseded);
            progress.answer(index, answer);
        }
        progress.finish()
    }

    /// The answer to `question`, a search for references, about `site`, but for
    /// the symbols that other answers have `answered`.
    fn search(
        &self,
        question: &Question,
        site: Site,
        answered: &[SymbolId],
        superseded: Option<&Superseded>,
    ) -> Result<ProjectResponse, AnalysisError> {
        Ok(match question.request(site) {
            ProjectRequest::ReferenceSearch(request) => ProjectResponse::ReferenceSearch(Box::new(
                semantic::references(self, request, answered, superseded)?,
            )),
            ProjectRequest::Uses(request) => ProjectResponse::Uses(Box::new(semantic::uses(
                self, request, answered, superseded,
            )?)),
            _ => unreachable!("only a search for references is made of a list"),
        })
    }

    /// `selections`, where `question` asks of a file what it asks of each of
    /// its exports: those come after the file.
    fn with_exports(&self, question: &Question, selections: Vec<Choice>) -> Vec<Asked> {
        let mut asked = Vec::with_capacity(selections.len());
        for choice in selections {
            match (question, &choice) {
                (Question::Uses(_), Choice::File(file))
                    if let Ok(file) = self.searched_file(file) =>
                {
                    let (exports, sites) = uses::exports(self, file);
                    asked.push(Asked::File(exports));
                    asked.extend(sites.into_iter().map(|site| Asked::Choice(site.into())));
                }
                _ => asked.push(Asked::Choice(choice)),
            }
        }
        asked
    }

    /// About how many places a search for `site` asks the checker about: those
    /// with the name of a member, and none for a name that the binder
    /// resolves.
    fn candidates(&self, site: &Site) -> usize {
        let index = &self.bindings.index;
        let name = match site {
            Site::Name { name, .. } => match name.rsplit_once('.') {
                Some((_, member)) => member,
                None if !index.candidates(name).is_empty() => return 0,
                None => name,
            },
            Site::At { file, position } => {
                let Ok(file) = self.searched_file(file) else {
                    return 0;
                };
                let Ok(offset) = self.sources.get(file).text.offset(*position) else {
                    return 0;
                };
                if references::has_lexical_target(self, file, offset) {
                    return 0;
                }
                let token = self.bindings.reference_token_at(file, offset);
                match token.map(|token| self.bindings.reference_token_facts(token).key) {
                    Some(Ok(name)) => name,
                    Some(Err(_)) | None => return 0,
                }
            }
        };
        self.bindings.reference_tokens(name, None).iter().count()
    }

    fn selection(
        &self,
        catalogs: &Catalogs,
        question: &Question,
        choice: Choice,
        superseded: Option<&Superseded>,
    ) -> Result<ProjectResponse, AnalysisError> {
        let shown = |show| ProjectResponse::Show(Box::new(show));
        let site = match (question, choice) {
            (Question::Show(_), Choice::File(file)) => {
                return catalogs.outline(&file).map(ProjectResponse::Outline);
            }
            (
                Question::Show(filter),
                Choice::Line {
                    file, line, text, ..
                },
            ) => {
                let selector = Selector::Line(line);
                let hit = Hit {
                    selector,
                    text,
                    row: None,
                };
                return catalogs.show_in(&file, &hit, filter).map(shown);
            }
            (Question::Show(filter), Choice::Row { file, position, .. }) => {
                let site = Site::At { file, position };
                return catalogs.show(site.into(), filter).map(shown);
            }
            (Question::Show(filter), Choice::Site(site)) => {
                return catalogs.show(site.into(), filter).map(shown);
            }
            (_, choice) => match self.site(catalogs, search(question), choice, superseded)? {
                Ok(site) => site,
                Err(line) => return Ok(ProjectResponse::Show(line)),
            },
        };
        self.execute_unless(
            question.request(site),
            superseded,
            &mut None,
            &Progress::default(),
        )
    }

    /// `request` by name and position alone, or the answer to the first of
    /// its lines that asks about no one declaration: the search has one
    /// answer, so without one of its ends it has none.
    pub(super) fn located(
        &self,
        request: CallPathsRequest<Choice>,
        superseded: Option<&Superseded>,
    ) -> Result<Result<CallPathsRequest, Box<Show>>, AnalysisError> {
        let CallPathsRequest { entries, target } = request;
        let mut choices = entries;
        choices.push(target);
        let catalogs = self.catalogs(reads(&choices));
        let mut queries: Vec<TypeQuery> = Vec::with_capacity(choices.len());
        for choice in choices {
            match self.site(&catalogs, Search::Anchor, choice, superseded)? {
                Ok(site) => queries.push(site.into()),
                Err(line) => return Ok(Err(line)),
            }
        }
        let target = queries.pop().expect("the target is the last of them");
        Ok(Ok(CallPathsRequest {
            entries: queries,
            target,
        }))
    }

    /// The declaration that a selection asks about, as a name or a position
    /// selects it, or the answer to a line that asks about no one
    /// declaration. A line selects what its declaration's own name does,
    /// which the declaration's anchor need not.
    fn site(
        &self,
        catalogs: &Catalogs,
        search: Search,
        choice: Choice,
        superseded: Option<&Superseded>,
    ) -> Result<Result<Site, Box<Show>>, AnalysisError> {
        let (file, line, text, column) = match choice {
            Choice::Site(site) => return Ok(Ok(site)),
            Choice::Line {
                file,
                line,
                text,
                column,
            } => (file, line, text, column),
            Choice::Row {
                file,
                position,
                name,
            } => {
                let site = self.row_site(search, file, position, name, superseded)?;
                return Ok(Ok(site));
            }
            Choice::File(file) => {
                self.searched_file(&file)?;
                return Err(QueryError {
                    kind: QueryErrorKind::InvalidRequest,
                    message: "a file is no declaration to ask about".into(),
                    path: Some(file),
                    position: None,
                }
                .into());
            }
        };
        let named = |id: FileId| {
            let source = &self.sources.get(id).text;
            let offset = match (&text, column) {
                (Some(text), _) => text.place(source, line),
                (None, Some(column)) => source.offset(SourcePosition { line, column }).ok(),
                (None, None) => None,
            }?;
            let offset = match self.bindings.reference_token_at(id, offset) {
                Some(_) => offset,
                None => uses::anonymous_default_at(self, id, offset)?,
            };
            Some(source.position(offset))
        };
        let (id, declared) = catalogs.declared(&file, line, text.clone())?;
        let Search::Reference(property) = search else {
            return Ok(declared.map(|position| Site::At { file, position }));
        };
        if let Some(position) = named(id) {
            return Ok(Ok(Site::At { file, position }));
        }
        let positions =
            |anchors: &[_]| semantic::search_positions(self, id, anchors, property, superseded);
        let mut show = match declared {
            Ok(anchor) => {
                let position = match positions(&[anchor])?.into_iter().next().flatten() {
                    Some(position) => position,
                    None => self.unnamed(id, anchor, property)?,
                };
                return Ok(Ok(Site::At { file, position }));
            }
            Err(show) => show,
        };
        // A listed position selects what it is listed for, so a declaration
        // that no reference can name is not listed.
        let searchable = |listed: &mut Vec<Candidate>| -> Result<(), AnalysisError> {
            let anchors: Vec<_> = listed.iter().map(|candidate| candidate.anchor).collect();
            let mut found = positions(&anchors)?.into_iter();
            listed.retain_mut(|candidate| match found.next().flatten() {
                Some(position) => {
                    candidate.anchor = position;
                    true
                }
                None => false,
            });
            Ok(())
        };
        searchable(&mut show.suggestions)?;
        if let ShowOutcome::Ambiguous(candidates) = &mut show.outcome {
            let first = candidates.first().map(|candidate| candidate.anchor);
            searchable(candidates)?;
            let only = match (&candidates[..], first) {
                ([only], _) => Some(only.anchor),
                ([], Some(first)) => Some(self.unnamed(id, first, property)?),
                _ => None,
            };
            if let Some(position) = only {
                return Ok(Ok(Site::At { file, position }));
            }
        }
        Ok(Err(show))
    }

    /// What selects the declaration that a row has at `position`, which the
    /// file may no longer have.
    fn row_site(
        &self,
        search: Search,
        file: PathBuf,
        position: SourcePosition,
        name: Option<String>,
        superseded: Option<&Superseded>,
    ) -> Result<Site, AnalysisError> {
        let Search::Reference(property) = search else {
            return Ok(Site::At { file, position });
        };
        let id = self.searched_file(&file)?;
        if self.sources.get(id).text.offset(position).is_err() {
            return Err(gone(position.line, &file).into());
        }
        if let Some(name) = name {
            return semantic::row_site(self, id, position, &name, superseded);
        }
        let found = semantic::search_positions(self, id, &[position], property, superseded)?;
        let position = match found.into_iter().next().flatten() {
            Some(position) => position,
            None => self.unnamed(id, position, property)?,
        };
        Ok(Site::At { file, position })
    }

    /// The position to ask about for a declaration that no reference can
    /// name. A definition says so of any position in no identifier; a
    /// reference search would find nothing there and call that complete.
    fn unnamed(
        &self,
        file: FileId,
        anchor: SourcePosition,
        property: PropertySearch,
    ) -> Result<SourcePosition, AnalysisError> {
        match property {
            PropertySearch::Parameter => Ok(anchor),
            PropertySearch::Member => Err(semantic::unsearchable(self, file, anchor).into()),
        }
    }
}

/// One of the answers that a list has.
enum Asked {
    Choice(Choice),
    /// Of a file, whose exports are asked about after it.
    File(FileExports),
}

/// How an operation finds a declaration by its name.
#[derive(Clone, Copy)]
enum Search {
    /// At the anchor that the catalog gives it.
    Anchor,
    /// Where the reference selection finds it (`semantic::search_positions`).
    Reference(PropertySearch),
}

fn search(question: &Question) -> Search {
    match question {
        Question::References(_) | Question::Uses(_) => Search::Reference(PropertySearch::Member),
        Question::Definition => Search::Reference(PropertySearch::Parameter),
        Question::Show(_) | Question::Type { .. } | Question::TypeTable { .. } => Search::Anchor,
    }
}

fn reads(choices: &[Choice]) -> Reads {
    let is_declared = |choice: &Choice| matches!(choice, Choice::Line { text: Some(text), .. } if text.is_declared());
    Reads {
        lines: choices
            .iter()
            .any(|choice| matches!(choice, Choice::Line { .. })),
        members: choices.iter().any(is_declared),
        ..Reads::default()
    }
}
