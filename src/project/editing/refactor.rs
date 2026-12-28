//! Expand one project refactoring against the captured generation. The
//! client validates each file's syntax and rebinds the complete proposal
//! before offering a plan. No project query writes files.
use super::*;
use crate::analysis::{InputError, InputErrorKind};
use crate::editing::OtherBindings;
use crate::editing::{Operation, Rejection, RejectionKind};

use crate::project::binding::{SymbolId, module_namespaces::ExportTarget};
use crate::references::{ReferenceGroup, ReferenceOutcome, ReferenceQuery};
use crate::source::SourcePosition;

pub(super) fn rejection(message: impl Into<String>) -> Rejection {
    Rejection {
        gaps: Vec::new(),
        kind: RejectionKind::UnsupportedSite,
        message: message.into(),
        edit: Some(0),
        file: None,
        position: None,
        proposed: None,
    }
}

impl Project {
    pub(super) fn single_group(
        &self,
        file: FileId,
        position: SourcePosition,
    ) -> Result<Option<(ReferenceGroup, SymbolId)>, AnalysisError> {
        let source = self.sources.get(file);
        let mut result = self.find_references(ReferenceQuery::At {
            file: source.path.clone(),
            position,
        })?;
        if result.outcome != ReferenceOutcome::Complete
            || result.groups.len() != 1
            || result.groups[0].declarations.len() != 1
        {
            return Ok(None);
        }
        let offset = source.text.offset(position).expect("a selected identifier");
        let Some(symbol) = self.bindings.single_symbol(file, offset) else {
            return Ok(None);
        };
        Ok(result.groups.pop().map(|group| (group, symbol)))
    }

    /// A barrel can lose a runtime export or acquire an ambiguous star
    /// export (TS2308) even without an importer. Compare the module
    /// namespace projection already resolved by the linker. A type-only
    /// export has no runtime entry, but a new ambiguity still shows up
    /// as an unresolved entry.
    pub(super) fn other_bindings(&self, name: &str, selected: SymbolId) -> OtherBindings {
        let mut resolved_exports = Vec::new();
        let mut external_exports = Vec::new();
        for file in self.sources.ids() {
            let Some(module) = self.bindings.module_namespace(file) else {
                continue;
            };
            let Ok(i) = module
                .exports
                .binary_search_by(|(key, _)| key.as_ref().cmp(name))
            else {
                continue;
            };
            let exports = match &module.exports[i].1 {
                ExportTarget::Symbols(symbols) if symbols.iter().any(|(id, _)| *id == selected) => {
                    continue;
                }
                ExportTarget::Symbols(_) | ExportTarget::Denoted(_) => &mut resolved_exports,
                ExportTarget::External => &mut external_exports,
            };
            exports.push(self.sources.get(file).display.clone());
        }
        resolved_exports.sort_unstable();
        external_exports.sort_unstable();
        OtherBindings {
            references: self.bindings.other_references(name, selected),
            resolved_exports,
            external_exports,
        }
    }

    pub(super) fn refactor(&self, request: EditRequest) -> Result<Selected, AnalysisError> {
        if request
            .edits
            .iter()
            .any(|e| e.operation == Operation::DeleteDeclaration)
            || request
                .edits
                .iter()
                .all(|e| e.operation == Operation::RemoveReexport)
            || request.edits.iter().all(|e| e.operation.moves())
            || matches!(request.edits.as_slice(),[edit] if edit.operation==Operation::RenameSymbol)
        {
            return self.rewrite(request);
        }
        Ok(Outcome::Rejected(rejection(
            "give one project refactoring in its own batch",
        )))
    }
}

/// Check a refactoring in `proposed`, the project with the text of `batch` that
/// `Project::preview` loaded, or why it did not load; `None` where the batch
/// changes nothing. Never publish this result to a project session or retarget
/// a recorded plan on application.
pub(crate) fn verify_refactoring(
    selection: &Selection,
    batch: &mut crate::editing::PreparedBatch,
    proposed: Option<&Result<Project, AnalysisError>>,
) -> Result<Option<Rejection>, AnalysisError> {
    let Some(check) = &selection.check else {
        if batch
            .files()
            .iter()
            .flat_map(|file| file.edits())
            .any(|e| e.operation.project_only())
        {
            return Ok(Some(invalid(
                "missing reference set for project refactoring",
            )));
        }
        return Ok(None);
    };
    let Some(proposed) = proposed else {
        return Ok(Some(invalid("the refactoring changes no file")));
    };
    let fails =
        |error: &InputError| invalid(&format!("the proposed project would fail to load, {error}"));
    let proposed = match proposed {
        Ok(project) => project,
        Err(AnalysisError::Input(error))
            if matches!(
                error.kind,
                InputErrorKind::Binding | InputErrorKind::Syntax | InputErrorKind::UnresolvedImport
            ) =>
        {
            return Ok(Some(fails(error)));
        }
        Err(error) => return Err(error.clone()),
    };
    if let Some(error) = proposed.unresolved_import() {
        return Ok(Some(fails(error)));
    }
    for file in batch.files() {
        let Some(id) = proposed.files.find(file.path())? else {
            return Ok(Some(invalid(
                "an edited file is no longer in the searched project",
            )));
        };
        if proposed.sources.get(id).text.as_str() != file.proposed_text() {
            return Ok(Some(invalid(
                "the loaded project did not include every proposed change",
            )));
        }
    }
    check.leftovers(proposed, batch)?;
    check.verify(proposed, batch)
}

pub(super) fn invalid(message: &str) -> Rejection {
    Rejection {
        gaps: Vec::new(),
        kind: RejectionKind::Boundary,
        message: message.into(),
        edit: None,
        file: None,
        position: None,
        proposed: None,
    }
}
