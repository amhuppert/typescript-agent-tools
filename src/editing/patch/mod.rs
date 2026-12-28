//! Checked patches. Parse the request once, place changes against captured
//! lines, and prepare ordinary batch targets. A move contributes two
//! targets, but is one file in the answer. Plans replay the placed request
//! on the recorded captures, never searching the current filesystem.

mod format;
mod placement;
mod scope;
mod update;

use super::{
    FileAction, PreparedBatch, PreparedFile, PreparedText, diff,
    file::{self, Captured},
};
use crate::analysis::{self, InputErrorKind};
use crate::source::{SourcePosition, SourceText};
pub use format::Patch;
use format::{Action, Section};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedPatch {
    pub(super) request: Patch,
    pub changes: Vec<Row>,
    pub unchecked: usize,
    pub files: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RowAction {
    Add,
    Delete,
    Update,
    Move,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub number: usize,
    pub file: PathBuf,
    pub action: RowAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<PathBuf>,
    pub added: usize,
    pub removed: usize,
    pub checked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<SourcePosition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaration: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Refusal {
    pub total: usize,
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Problem {
    pub file: PathBuf,
    pub change: usize,
    pub message: String,
    pub position: Option<SourcePosition>,
    pub places: Vec<Place>,
    pub closest: Vec<SourceLine>,
    pub io: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub position: SourcePosition,
    pub header: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SourceLine {
    pub line: usize,
    pub text: String,
    pub differs: bool,
}

impl Problem {
    fn new(file: &Path, change: usize, message: impl Into<String>) -> Self {
        Self {
            file: file.to_owned(),
            change,
            message: message.into(),
            position: None,
            places: vec![],
            closest: vec![],
            io: false,
        }
    }
    fn syntax(file: &Path, change: usize, source: &SourceText, error: crate::Diagnostic) -> Self {
        let reason = if crate::parser::exhaustion(&error) {
            "resource limit"
        } else {
            "syntax error"
        };
        let mut problem = Self::new(file, change, format!("{reason}: {}", error.message));
        problem.position = Some(source.position(error.span.start.min(source.as_str().len())));
        problem
    }
}

fn typescript(path: &Path) -> bool {
    use crate::input::{Case, InputKind};
    InputKind::of(path.to_str().expect("exact captured path"), Case::detect())
        == InputKind::TypeScript
}

impl Patch {
    pub fn prepare(mut self) -> std::io::Result<Result<PreparedBatch, Refusal>> {
        let mut grouped: Vec<Section> = Vec::new();
        for mut section in self.sections {
            section.path = std::path::absolute(section.path)?;
            if let Action::Update { to, changes } = &mut section.action {
                if let Some(dest) = to {
                    *dest = std::path::absolute(&*dest)?;
                }
                if let Some(prior) = grouped.iter_mut().find(|s| s.path == section.path)
                    && let Action::Update {
                        to: target,
                        changes: earlier,
                    } = &mut prior.action
                    && (target.is_none() || to.is_none() || target == to)
                {
                    if target.is_none() {
                        *target = to.take();
                    }
                    earlier.append(changes);
                    continue;
                }
            }
            grouped.push(section);
        }
        self.sections = grouped;
        self.build(None)
    }

    /// On replay only these captures are available. The recorded action
    /// must agree with presence, and every recorded name must be used.
    pub(super) fn replay(
        self,
        originals: Vec<Captured>,
    ) -> std::io::Result<Result<PreparedBatch, Refusal>> {
        self.build(Some(originals))
    }

    fn build(
        mut self,
        recorded: Option<Vec<Captured>>,
    ) -> std::io::Result<Result<PreparedBatch, Refusal>> {
        analysis::on_parsing_thread("tsparse-patch", move |parser| {
            let replay = recorded.is_some();
            let mut originals = recorded.map(Vec::into_iter);
            let mut problems = Vec::new();
            let mut files = Vec::new();
            let mut rows = Vec::new();
            let mut unchecked = 0;
            let total = self.sections.iter().map(|s| s.numbers().len()).sum();
            let mut seen = Vec::new();
            let mut capture = |path: &Path, create: bool| {
                let target = match &mut originals {
                    None => file::patch_target(path, create)
                        .map_err(|e| (e.kind == InputErrorKind::Io, e.message))?,
                    Some(iter) => match iter.next() {
                        Some(c)
                            if c.path == path
                                && c.identity.is_none() == create
                                && (!create || c.image().is_empty())
                                && c.aliases.is_empty() =>
                        {
                            c
                        }
                        _ => {
                            return Err((
                                false,
                                "the recorded target does not agree with the patch".into(),
                            ));
                        }
                    },
                };
                if seen.contains(&target.referent) {
                    return Err((false, "conflicting sections name the same file".into()));
                }
                seen.push(target.referent.clone());
                Ok(target)
            };
            for section in &mut self.sections {
                let numbers = section.numbers();
                let mut read = |path: &Path, create| match capture(path, create) {
                    Ok(target) => Some(target),
                    Err((io, message)) => {
                        for &n in &numbers {
                            let mut p = Problem::new(path, n, &message);
                            p.io = io;
                            problems.push(p);
                        }
                        None
                    }
                };
                let Some(original) =
                    read(&section.path, matches!(section.action, Action::Add { .. }))
                else {
                    continue;
                };
                let destination = if let Some(to) = section.destination() {
                    let Some(dest) = read(to, true) else { continue };
                    Some(dest)
                } else {
                    None
                };
                let output = destination.as_ref().unwrap_or(&original);
                let checked = typescript(&output.path);
                if !checked {
                    unchecked += 1;
                }
                let text = match original.text() {
                    Ok(text) => text,
                    Err(error) => {
                        for n in numbers {
                            problems.push(Problem::new(&original.path, n, error.to_string()));
                        }
                        continue;
                    }
                };
                let row = |number, action, added, removed| Row {
                    number,
                    file: original.path.clone(),
                    action,
                    to: None,
                    added,
                    removed,
                    checked,
                    position: None,
                    declaration: None,
                };
                let mut patch_changes = Vec::new();
                let (proposed, action) = match &mut section.action {
                    Action::Add { number, text } => {
                        if checked && let Err(error) = parser.parse(text, output.name()) {
                            problems.push(Problem::syntax(
                                &output.path,
                                *number,
                                &SourceText::new(text.clone()),
                                error,
                            ));
                            continue;
                        }
                        rows.push(row(*number, RowAction::Add, diff::lines(text).len(), 0));
                        (text.clone(), FileAction::Create { mode: None })
                    }
                    Action::Delete { number } => {
                        rows.push(row(*number, RowAction::Delete, 0, diff::lines(text).len()));
                        (String::new(), FileAction::Delete)
                    }
                    Action::Update { changes, .. } => {
                        let result = update::prepare(
                            parser,
                            &original,
                            output,
                            changes,
                            replay,
                            &mut problems,
                        );
                        let Some((proposed, changes)) = result else {
                            continue;
                        };
                        rows.extend(changes);
                        patch_changes = proposed
                            .regions()
                            .iter()
                            .map(|r| (r.change.span, r.change.text.len()))
                            .collect();
                        (proposed.text().to_owned(), FileAction::Replace)
                    }
                };
                if let Some(destination) = destination {
                    let mode = original.identity.map(|i| i.mode);
                    let image = original.image_of(&proposed);
                    files.push(target(
                        original,
                        FileAction::Delete,
                        String::new(),
                        Vec::new(),
                    ));
                    files.push(target(
                        destination,
                        FileAction::Create { mode },
                        proposed,
                        image,
                    ));
                } else {
                    let image = if action == FileAction::Delete {
                        Vec::new()
                    } else {
                        original.image_of(&proposed)
                    };
                    let mut file = target(original, action, proposed, image);
                    file.patch_changes = patch_changes;
                    files.push(file);
                }
            }
            if total == 0 || originals.is_some_and(|mut iter| iter.next().is_some()) {
                problems.push(Problem::new(
                    Path::new("patch"),
                    0,
                    "invalid recorded file set",
                ));
            }
            if !problems.is_empty() {
                problems.sort_by_key(|p| p.change);
                return Err(Refusal { total, problems });
            }
            rows.sort_by_key(|r| r.number);
            let count = self.sections.len();
            Ok(PreparedBatch {
                notices: Vec::new(),
                request: None,
                project: None,
                files,
                patch: Some(PreparedPatch {
                    request: self,
                    changes: rows,
                    unchecked,
                    files: count,
                }),
            })
        })
    }
}

fn target(captured: Captured, action: FileAction, text: String, proposed: Vec<u8>) -> PreparedFile {
    let proposal = PreparedText {
        path: captured.path.clone(),
        display: captured.name().to_owned(),
        original: captured.text().expect("capture is UTF-8").to_owned(),
        proposed: text,
        edits: Vec::new(),
    };
    PreparedFile {
        captured,
        proposal,
        proposed,
        action,
        patch_changes: Vec::new(),
    }
}
