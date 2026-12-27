//! Expand one project refactoring against the captured generation. The
//! client validates each file's syntax and rebinds the complete proposal
//! before offering a plan. No project query writes files.
use super::*;
use crate::analysis::{InputError, InputErrorKind, SemanticError, SemanticResourceReason};
use crate::editing::{Edit, Operation, Rejection, RejectionKind};
use crate::editing::{OtherBindings, ReferenceCheck};
use crate::navigation::{Found, Kind, ShowOutcome};
use crate::project::binding::inputs::BindingFiles;
use crate::project::binding::{SymbolId, module_namespaces::ExportTarget};
use crate::project::program::{
    specifier_environment::SpecifierInputError,
    specifiers::{ImportingFile, module_specifiers},
};
use crate::references::Role;
use crate::references::{ReferenceGroup, ReferenceOutcome, ReferenceQuery};
use crate::source::SourcePosition;

fn refused<T>(message: impl Into<String>) -> Outcome<T> {
    Outcome::Rejected(Rejection {
        kind: RejectionKind::UnsupportedSite,
        message: message.into(),
        edit: Some(0),
        file: None,
        position: None,
        proposed: None,
    })
}

impl Project {
    fn single_group(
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
    fn other_bindings(&self, name: &str, selected: SymbolId) -> OtherBindings {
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
        let mut edits = request.edits;
        if edits.len() != 1 {
            return Ok(refused("give one project refactoring in its own batch"));
        }
        let Edit {
            operation,
            target,
            fragment,
        } = edits.pop().unwrap();
        let query = match target {
            ShowQuery::At { file, position } => ShowQuery::At { file, position },
            ShowQuery::Name { name, file } => ShowQuery::Name {
                name: name.into(),
                file,
            },
        };
        let show = self.show(query)?;
        let ShowOutcome::Found(found) = show.outcome else {
            return Ok(Outcome::Unselected(Unselected {
                edit: 0,
                file: show.file,
                query: show.query,
                outcome: show.outcome,
            }));
        };
        let file = self
            .sources
            .ids()
            .find(|&f| self.sources.get(f).display == found.file)
            .expect("selected project file");
        let Some((group, id)) = self.single_group(file, found.declaration.anchor)? else {
            return Ok(refused(
                "select one declaration with complete lexical references",
            ));
        };
        let symbol = &group.declarations[0];
        if symbol.location.file != found.file
            || symbol.location.start != found.declaration.anchor
            || found.declaration.key.as_ref() != Some(&symbol.name)
        {
            return Ok(refused(
                "select the original named declaration, not an alias",
            ));
        }
        match operation {
            Operation::RenameSymbol
                if matches!(
                    found.declaration.kind,
                    Kind::Function
                        | Kind::Class
                        | Kind::Interface
                        | Kind::Variable
                        | Kind::Type
                        | Kind::Enum
                        | Kind::Namespace
                ) =>
            {
                self.rename_symbol(id, group, &fragment)
            }
            Operation::RenameSymbol => Ok(refused(
                "select a lexical declaration, members cannot be renamed as local bindings",
            )),
            Operation::MoveDeclaration => self.move_declaration(file, *found, group, id, &fragment),
            _ => Ok(refused("select a public project edit")),
        }
    }

    fn move_declaration(
        &self,
        file: FileId,
        found: Found,
        group: ReferenceGroup,
        symbol: SymbolId,
        to: &str,
    ) -> Result<Selected, AnalysisError> {
        let target = self.searched_file(std::path::Path::new(to))?;
        if file == target {
            return Ok(refused("move to a different project file"));
        }
        let files = BindingFiles::Retained(&self.bindings);
        if files.file_is_declaration(file) || files.file_is_declaration(target) {
            return Ok(refused("a move requires two implementation files"));
        }
        let destination = self.sources.get(target).text.as_str();
        let first =
            crate::lexer::Lexer::new(destination, crate::lexer::shebang_end(destination)).next();
        if !files.file_is_module(target) && first.start != first.end {
            return Ok(refused(
                "choose a module destination, moving here would change script scope",
            ));
        }
        let mode = files.file_module_semantics(file).default_resolution_mode;
        let importer = ImportingFile {
            file_name: crate::input::exact_path(&self.sources.get(file).path)?,
            default_mode: mode,
            imports: &[],
        };
        let names =
            module_specifiers(
                self.specifier_environment(),
                importer,
                crate::input::exact_path(&self.sources.get(target).path)?,
                mode,
                None,
            )
            .map_err(|err| -> AnalysisError {
                match err {
                SpecifierInputError::Input(error) => error.into(),
                SpecifierInputError::NotCaptured { operation, path } => {
                    SemanticError::resource_limit(SemanticResourceReason::InternalFailure,format!(
                        "cannot derive an import, {operation} input was not captured for {path}"
                    )).into()
                }
            }
            })?;
        let Some(module) = names.first() else {
            return Ok(refused("cannot name the destination module"));
        };
        let kind = if matches!(found.declaration.kind, Kind::Interface | Kind::Type) {
            "type "
        } else {
            ""
        };
        let name = &group.declarations[0].name;
        // Only the declaration and uses within it relocate. The import and
        // re-export add exactly two references. Compare by file, spelling
        // and role because both statement lists can move line boundaries.
        let range = found.declaration.range;
        let mut expected = Vec::new();
        for occurrence in group.occurrences {
            let loc = occurrence.location;
            let owner =
                if loc.file == found.file && range.start <= loc.start && loc.end <= range.end {
                    self.sources.get(target).display.clone()
                } else {
                    loc.file
                };
            expected.push((owner, occurrence.name, occurrence.roles));
        }
        for role in [Role::Import, Role::Export] {
            expected.push((found.file.clone(), name.clone(), vec![role]));
        }
        expected.sort_unstable();
        // A local import keeps existing uses in scope. Re-exporting that
        // binding preserves consumers, including barrels and renamed imports.
        let bridge = format!(
            "import {kind}{{ {name} }} from {};\nexport {kind}{{ {name} }};",
            serde_json::to_string(module).expect("string")
        );
        Ok(Outcome::Ready(self.selected(
            vec![
                (
                    file,
                    vec![SelectedEdit {
                        operation: Operation::MoveDeclaration,
                        selector: EditSelector::At(found.declaration.anchor),
                        index: 0,
                        fragment: bridge,
                    }],
                ),
                (
                    target,
                    vec![SelectedEdit {
                        operation: Operation::ReceiveDeclaration,
                        selector: EditSelector::At(SourcePosition { line: 1, column: 1 }),
                        index: 1,
                        fragment: found.source,
                    }],
                ),
            ],
            Some(ReferenceCheck::Move {
                expected,
                others: self.other_bindings(name, symbol),
            }),
        )))
    }
}

/// Check a refactoring in `proposed`, the project with the text of `batch` that
/// `Project::preview` loaded, or why it did not load; `None` where the batch
/// changes nothing. Never publish this result to a project session or retarget
/// a recorded plan on application.
pub(crate) fn verify_refactoring(
    selection: &Selection,
    batch: &crate::editing::PreparedBatch,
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
    let (name, symbol, others) = match check {
        ReferenceCheck::Rename {
            file,
            position,
            expected,
            others,
        } => {
            let id = proposed.searched_file(file)?;
            let Some((group, symbol)) = proposed.single_group(id, *position)? else {
                return Ok(Some(invalid(
                    "the new name must have one complete reference group",
                )));
            };
            if group.occurrences != *expected {
                return Ok(Some(invalid(
                    "the rename would capture or lose references in the proposed project",
                )));
            }
            (group.declarations[0].name.clone(), symbol, others)
        }
        ReferenceCheck::Move { expected, others } => {
            let [_, dest] = batch.files() else {
                return Ok(Some(invalid("a move needs both files")));
            };
            let name = &dest.edits()[0].site.label;
            let id = proposed.searched_file(dest.path())?;
            let Some(anchor) = proposed.bindings.unique_file_export(id, name) else {
                return Ok(Some(invalid(
                    "the moved export must be unique at the top level",
                )));
            };
            let Some((group, symbol)) =
                proposed.single_group(id, proposed.sources.get(id).text.position(anchor))?
            else {
                return Ok(Some(invalid(
                    "the moved export must have one complete reference group",
                )));
            };
            let mut actual: Vec<_> = group
                .occurrences
                .into_iter()
                .map(|o| (o.location.file, o.name, o.roles))
                .collect();
            actual.sort_unstable();
            if group.declarations[0].location.file != dest.display() || actual != *expected {
                return Ok(Some(invalid(
                    "the move would capture or lose references, including the forwarding import",
                )));
            }
            (name.clone(), symbol, others)
        }
    };
    if proposed.other_bindings(&name, symbol) != *others {
        return Ok(Some(invalid(&format!(
            "the refactoring would change other references or exports of `{name}`"
        ))));
    }
    Ok(None)
}

fn invalid(message: &str) -> Rejection {
    Rejection {
        kind: RejectionKind::Boundary,
        message: message.into(),
        edit: None,
        file: None,
        position: None,
        proposed: None,
    }
}

impl Project {
    fn rename_symbol(
        &self,
        symbol: SymbolId,
        mut group: ReferenceGroup,
        new: &str,
    ) -> Result<Selected, AnalysisError> {
        if !crate::editing::valid_rename(new) {
            return Ok(refused(
                "give a non-keyword identifier valid in strict mode",
            ));
        }
        let old = group.declarations[0].name.clone();
        if old == new {
            return Ok(refused("choose a different name"));
        }
        let Some(sites) = self.bindings.rename_sites(symbol, &old, self.sources.ids()) else {
            return Ok(refused("an import or export is shared with another symbol"));
        };
        let mut files: Vec<(FileId, Vec<SelectedEdit>)> = Vec::new();
        let ids: std::collections::HashMap<_, _> = self
            .sources
            .ids()
            .map(|file| (self.sources.get(file).display.as_str(), file))
            .collect();
        let width = new.encode_utf16().count() as isize;
        let mut line = None;
        let mut shift = 0isize;
        let mut definition = None;
        // Occurrences are ordered by file and position. Map even unchanged
        // aliases on the same line through preceding edits, in UTF-16.
        let mut index = 0;
        for occurrence in &mut group.occurrences {
            let loc = &mut occurrence.location;
            if line != Some((&loc.file, loc.start.line)) {
                line = Some((&loc.file, loc.start.line));
                shift = 0;
            }
            let anchor = loc.start;
            loc.start.column = loc
                .start
                .column
                .checked_add_signed(shift)
                .expect("disjoint identifiers");
            let file = ids[loc.file.as_str()];
            if occurrence.name == old
                && sites.contains(&(
                    file,
                    self.sources
                        .get(file)
                        .text
                        .offset(anchor)
                        .expect("a captured occurrence"),
                ))
            {
                if files.last().is_none_or(|(last, _)| *last != file) {
                    files.push((file, Vec::new()));
                }
                files.last_mut().unwrap().1.push(SelectedEdit {
                    index,
                    operation: Operation::RenameSymbol,
                    selector: EditSelector::At(anchor),
                    fragment: new.into(),
                });
                index += 1;
                occurrence.name = new.into();
                shift += width - (loc.end.column - anchor.column) as isize;
                if loc.file == group.declarations[0].location.file
                    && anchor == group.declarations[0].location.start
                {
                    definition = Some((file, loc.start));
                }
            }
            loc.end.column = loc
                .end
                .column
                .checked_add_signed(shift)
                .expect("disjoint identifiers");
        }
        let Some((file, position)) = definition else {
            return Ok(refused(
                "the declaration must lie in a searched project file",
            ));
        };
        let check = ReferenceCheck::Rename {
            file: self.sources.get(file).path.clone(),
            position,
            expected: group.occurrences,
            others: self.other_bindings(new, symbol),
        };
        Ok(Outcome::Ready(self.selected(files, Some(check))))
    }
}
