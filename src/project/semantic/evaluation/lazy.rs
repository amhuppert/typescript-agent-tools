//! A checker that starts with the first question that needs one.

use super::super::inputs::CheckerInputs;
use super::super::model::DemandError;
use super::super::source::Source;
use super::Evaluator;

/// The checker of a request that may need none. Making the global symbols
/// (`initializeChecker`) takes most of the time of a search that the binder
/// answers, so what such a search calls takes this, which gives the text and
/// its syntax at once and the checker only by `started`.
pub(in crate::project::semantic) struct Lazy<'e, 'p, 'w> {
    evaluator: &'e mut Evaluator<'p, 'w>,
}

impl<'e, 'p, 'w> Lazy<'e, 'p, 'w> {
    /// `evaluator`, started or not.
    pub(in crate::project::semantic) fn of(evaluator: &'e mut Evaluator<'p, 'w>) -> Self {
        Self { evaluator }
    }

    pub(in crate::project::semantic) fn checker_inputs(&self) -> CheckerInputs<'p> {
        self.evaluator.checker_inputs()
    }

    pub(in crate::project::semantic) fn source(&mut self) -> &mut Source<'p, 'w> {
        self.evaluator.source()
    }

    /// The checker, for a question about a type or a member.
    pub(in crate::project::semantic) fn started(
        &mut self,
    ) -> Result<&mut Evaluator<'p, 'w>, DemandError> {
        self.evaluator.ensure_initialized()?;
        Ok(self.evaluator)
    }
}
