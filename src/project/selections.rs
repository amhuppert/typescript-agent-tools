//! Several selections of one request, answered from one snapshot.

use super::navigation::Catalogs;
use super::semantic::{self, PropertySearch, Superseded};
use super::sources::FileId;
use super::{Project, ProjectResponse};
use crate::analysis::{AnalysisError, QueryError, QueryErrorKind};
use crate::call_paths::CallPathsRequest;
use crate::navigation::{Candidate, Hit, Reads, Selector, Show, ShowOutcome};
use crate::selections::{Choice, Question, SelectionsRequest, Site};
use crate::source::SourcePosition;
use crate::types::TypeQuery;

impl Project {
    /// The answer to each selection, in request order, as it would be alone.
    pub(super) fn selections(
        &self,
        request: SelectionsRequest,
        superseded: Option<&Superseded>,
    ) -> Vec<Result<ProjectResponse, AnalysisError>> {
        let SelectionsRequest {
            question,
            selections,
        } = request;
        let catalogs = self.catalogs(reads(&selections));
        selections
            .into_iter()
            .map(|choice| self.selection(&catalogs, &question, choice, superseded))
            .collect()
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
            (Question::Show(filter), Choice::Line { file, line, text }) => {
                let selector = Selector::Line(line);
                let hit = Hit { selector, text };
                return catalogs.show_in(&file, &hit, filter).map(shown);
            }
            (Question::Show(filter), Choice::Site(site)) => {
                return catalogs.show(site.into(), filter).map(shown);
            }
            (_, choice) => match self.site(catalogs, search(question), choice, superseded)? {
                Ok(site) => site,
                Err(line) => return Ok(ProjectResponse::Show(line)),
            },
        };
        self.execute_unless(question.request(site), superseded, &mut None)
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
        let (file, line, text) = match choice {
            Choice::Site(site) => return Ok(Ok(site)),
            Choice::Line { file, line, text } => (file, line, text),
            Choice::File(file) => {
                return Err(QueryError {
                    kind: QueryErrorKind::InvalidRequest,
                    message: "a file is no declaration to ask about".into(),
                    path: Some(file),
                    position: None,
                }
                .into());
            }
        };
        let (id, declared) = catalogs.declared(&file, line, text)?;
        let Search::Reference(property) = search else {
            return Ok(declared.map(|position| Site::At { file, position }));
        };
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
        Question::References(_) => Search::Reference(PropertySearch::Member),
        Question::Definition => Search::Reference(PropertySearch::Parameter),
        Question::Show(_) | Question::Type { .. } => Search::Anchor,
    }
}

fn reads(choices: &[Choice]) -> Reads {
    Reads {
        lines: choices
            .iter()
            .any(|choice| matches!(choice, Choice::Line { .. })),
        ..Reads::default()
    }
}
