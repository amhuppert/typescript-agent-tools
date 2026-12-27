//! What a list of searches has answered while it is still being answered, for
//! a caller that may have to end it: a limit of the process ends all of it at
//! once, and the answers that are finished are true without the others.

use super::ProjectResponse;
use crate::analysis::AnalysisError;
use crate::selections::{Site, Unanswered};
use std::sync::{Mutex, MutexGuard, PoisonError};

type Answer = Result<ProjectResponse, AnalysisError>;

/// The answers of one request so far. Only a list of reference searches keeps
/// any.
#[derive(Debug, Default)]
pub struct Progress(Mutex<State>);

#[derive(Debug, Default)]
struct State {
    /// Whether the project's inputs are known to be those it was loaded from.
    /// Until then no answer may be delivered (`ProjectSession`).
    confirmed: bool,
    selections: Vec<Selection>,
    /// Whether a failure says what its selection selects.
    once: bool,
    /// The one being searched, and whether another search has ended.
    current: Option<usize>,
    has_searched: bool,
}

#[derive(Debug, Default)]
struct Selection {
    /// What it selects by itself.
    site: Option<Site>,
    /// The earlier ones whose answers have some of what it selects.
    same_as: Vec<usize>,
    answer: Option<Answer>,
}

impl Selection {
    fn own(&mut self, answer: Answer, once: bool) -> Answer {
        match answer {
            Err(error) if once && self.site.is_some() => Ok(ProjectResponse::Unanswered {
                site: self.site.take(),
                why: Unanswered::Failed(error),
            }),
            Ok(answer) if !self.same_as.is_empty() => Ok(ProjectResponse::Rest {
                answer: Box::new(answer),
                same_as: std::mem::take(&mut self.same_as),
            }),
            answer => answer,
        }
    }
}

impl Progress {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Forget the answers of a project that is out of date.
    pub(super) fn restart(&self) {
        *self.state() = State::default();
    }

    /// The project is up to date, and so is what it has answered.
    pub(super) fn confirm(&self) {
        self.state().confirmed = true;
    }

    /// Begin a list of `count` selections, searched `once` or each by itself.
    pub(super) fn begin(&self, count: usize, once: bool) {
        let mut state = self.state();
        *state = State {
            confirmed: state.confirmed,
            once,
            ..State::default()
        };
        state.selections.resize_with(count, Selection::default);
    }

    /// The selection at `index` selects `site`.
    pub(super) fn selects(&self, index: usize, site: Site) {
        // `stopped` takes the selections of a list that still runs.
        if let Some(selection) = self.state().selections.get_mut(index) {
            selection.site = Some(site);
        }
    }

    /// Some of what the selection at `index` selects is in the answers to those
    /// at `same_as`.
    pub(super) fn has_rest(&self, index: usize, same_as: Vec<usize>) {
        if let Some(selection) = self.state().selections.get_mut(index) {
            selection.same_as = same_as;
        }
    }

    /// Search the selection at `index` now.
    pub(super) fn searching(&self, index: usize) {
        self.state().current = Some(index);
    }

    pub(super) fn answer(&self, index: usize, answer: Answer) {
        let mut state = self.state();
        if state
            .current
            .take_if(|&mut current| current == index)
            .is_some()
        {
            state.has_searched = true;
        }
        let once = state.once;
        if let Some(selection) = state.selections.get_mut(index) {
            selection.answer = Some(selection.own(answer, once));
        }
    }

    /// Why the selection at `index` has no answer of its own.
    pub(super) fn unanswered(&self, index: usize, why: Unanswered) {
        let mut state = self.state();
        if let Some(selection) = state.selections.get_mut(index) {
            let site = selection.site.take();
            selection.answer = Some(Ok(ProjectResponse::Unanswered { site, why }));
        }
    }

    /// The answers of the whole list, all of which it has.
    pub(super) fn finish(&self) -> Vec<Answer> {
        let selections = std::mem::take(&mut self.state().selections);
        let answers = selections.into_iter().map(|selection| selection.answer);
        answers
            .collect::<Option<_>>()
            .expect("an answer to each selection of a list")
    }

    /// The answers of a list that `limit` ends before it has all of them, or
    /// `None` where that leaves nothing to tell but the limit. The search that
    /// was running fails with it if it was the first. After another it had only
    /// the rest of the time and of the memory, and may still end by itself, so
    /// it is one of those that were not reached.
    pub fn stopped(&self, limit: &AnalysisError) -> Option<Vec<Answer>> {
        let mut state = self.state();
        let current = state.current;
        let has_begun = current.is_some() || state.has_searched;
        if !(state.confirmed && has_begun) || state.selections.len() < 2 {
            return None;
        }
        let is_failed = !state.has_searched;
        let once = state.once;
        let selections = std::mem::take(&mut state.selections);
        let answers = selections.into_iter().enumerate();
        Some(
            answers
                .map(|(index, mut selection)| match selection.answer.take() {
                    Some(answer) => answer,
                    None if Some(index) == current && is_failed => {
                        selection.own(Err(limit.clone()), once)
                    }
                    None => Ok(ProjectResponse::Unanswered {
                        site: selection.site,
                        why: Unanswered::Unreached(limit.clone()),
                    }),
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{SemanticError, SemanticResourceReason};

    fn time() -> AnalysisError {
        SemanticError::resource_limit(SemanticResourceReason::SemanticDeadline, "time").into()
    }

    fn memory() -> AnalysisError {
        SemanticError::resource_limit(SemanticResourceReason::SemanticMemoryLimit, "memory").into()
    }

    fn site(name: &str) -> Site {
        Site::Name {
            name: name.into(),
            file: None,
        }
    }

    /// A list of three, whose second is being searched, after the third if
    /// `has_searched`.
    fn list(has_searched: bool) -> Progress {
        let progress = Progress::default();
        progress.confirm();
        progress.begin(3, true);
        for (index, name) in ["a", "b", "c"].iter().enumerate() {
            progress.selects(index, site(name));
        }
        if has_searched {
            progress.searching(2);
            progress.answer(2, Err(memory()));
        }
        progress.searching(1);
        progress
    }

    fn told(progress: &Progress, limit: &AnalysisError) -> Vec<Answer> {
        progress.stopped(limit).expect("the answers so far")
    }

    fn unanswered(name: &str, why: Unanswered) -> Answer {
        Ok(ProjectResponse::Unanswered {
            site: Some(site(name)),
            why,
        })
    }

    /// A search after another had only what that one left of either limit.
    #[test]
    fn only_a_search_that_had_all_of_a_limit_fails_with_it() {
        for limit in [memory(), time()] {
            for has_searched in [false, true] {
                let unreached = || Unanswered::Unreached(limit.clone());
                let (second, third) = match has_searched {
                    false => (Unanswered::Failed(limit.clone()), unreached()),
                    true => (unreached(), Unanswered::Failed(memory())),
                };
                assert_eq!(
                    told(&list(has_searched), &limit),
                    [
                        unanswered("a", unreached()),
                        unanswered("b", second),
                        unanswered("c", third),
                    ]
                );
            }
        }
    }

    /// Before the project's files are confirmed no answer is true, and before
    /// the first search, or for one selection, the limit is all there is.
    #[test]
    fn a_limit_says_all_where_no_answer_can_be_kept() {
        let progress = Progress::default();
        assert_eq!(progress.stopped(&time()), None);
        progress.begin(2, true);
        progress.searching(0);
        progress.answer(0, Err(memory()));
        assert_eq!(progress.stopped(&time()), None);
        progress.confirm();
        assert_eq!(told(&progress, &time()).len(), 2);

        let progress = Progress::default();
        progress.confirm();
        progress.begin(2, true);
        progress.selects(0, site("a"));
        assert_eq!(progress.stopped(&memory()), None);
        progress.begin(1, true);
        progress.searching(0);
        assert_eq!(progress.stopped(&memory()), None);
    }
}
