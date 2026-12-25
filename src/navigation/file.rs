//! Complete file-only navigation: read one named file, parse it with the
//! shared analysis policy on that policy's thread, project its catalog, and
//! answer; the test view answers from the syntax tree instead, after the
//! same read, classification, and parse (`parsed`). Nothing outside the file
//! is read; the file's project, if any, is irrelevant, and its failures
//! cannot affect the answer.

use super::catalog::{Catalog, Reads};
use super::test_outline;
use super::{FileHits, FileShow, Hit, LineFilter, Outline, Selector, Show, TestOutline};
use crate::Ast;
use crate::analysis::{AnalysisError, InputError, InputErrorKind};
use crate::input::{Case, InputKind};
use crate::source::{self, SourceText};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The complete declaration outline of a TypeScript or JavaScript file.
pub fn outline_file(path: &Path) -> Result<Outline, AnalysisError> {
    navigate(path, std::iter::empty(), |file, catalog| {
        Ok(catalog.outline(None, file.to_owned()))
    })
}

/// The declaration a selector chooses in a TypeScript or JavaScript file, with its exact
/// source, or every candidate when it is ambiguous; a name that selects
/// nothing lists the file's specifiers that spell it and the names close to
/// it.
pub fn show_file(path: &Path, selector: &Selector) -> Result<Show, AnalysisError> {
    show_file_lines(path, selector, &LineFilter::default())
}

/// `show_file` for a reader of the lines that `filter` asks for, which
/// decide whether a selector that selects no one declaration gives source
/// (`Show::sources`).
pub fn show_file_lines(
    path: &Path,
    selector: &Selector,
    filter: &LineFilter,
) -> Result<Show, AnalysisError> {
    navigate(path, std::iter::once(selector), |file, catalog| {
        catalog.show(file, Path::new(file), selector, filter)
    })
}

/// What a request asks of one named file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileQuestion {
    Outline,
    /// `show_file_lines`, or the failure that the hit is not on its line.
    Show(Hit, LineFilter),
}

/// A `FileQuestion`'s answer, of the same kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAnswer {
    /// Boxed, as each is far larger than a pointer.
    Outline(Box<Outline>),
    Show(Box<Show>),
}

/// The answer of each selection of a batch, in request order
/// (`answer_files`).
pub fn show_files(selections: Vec<(PathBuf, Selector)>) -> Vec<FileShow> {
    let questions: Vec<_> = selections
        .iter()
        .map(|(file, selector)| {
            (
                file.clone(),
                FileQuestion::Show(selector.clone().into(), LineFilter::default()),
            )
        })
        .collect();
    selections
        .into_iter()
        .zip(answer_files(&questions))
        .map(|((file, selector), answer)| FileShow {
            file,
            selector,
            result: answer.map(|answer| match answer {
                FileAnswer::Show(show) => *show,
                FileAnswer::Outline(_) => unreachable!("a selection is shown"),
            }),
        })
        .collect()
}

/// Answer in request order, reading and projecting each absolute path
/// once. Group by path so the next file never retains this one's catalog.
/// Read and parse errors affect every question about a file, a bad position
/// only its own selection.
pub fn answer_files(
    questions: &[(PathBuf, FileQuestion)],
) -> Vec<Result<FileAnswer, AnalysisError>> {
    // Path comparison drops trailing separators, but input classification
    // distinguishes "host.ts/" from "host.ts".
    let mut groups = BTreeMap::<OsString, Vec<usize>>::new();
    let mut answers = vec![None; questions.len()];
    for (index, (path, _)) in questions.iter().enumerate() {
        match absolute(path) {
            Ok(file) => groups.entry(file.into_os_string()).or_default().push(index),
            Err(error) => answers[index] = Some(Err(error)),
        }
    }
    for (path, indices) in groups {
        let selectors = indices
            .iter()
            .filter_map(|&index| match &questions[index].1 {
                FileQuestion::Show(hit, _) => Some(&hit.selector),
                FileQuestion::Outline => None,
            });
        let read = navigate(Path::new(&path), selectors, |file, catalog| {
            for &index in &indices {
                answers[index] = Some(match &questions[index].1 {
                    FileQuestion::Outline => Ok(FileAnswer::Outline(Box::new(
                        catalog.outline(None, file.to_owned()),
                    ))),
                    FileQuestion::Show(hit, filter) => catalog
                        .checked(hit, Path::new(file))
                        .and_then(|()| catalog.show(file, Path::new(file), &hit.selector, filter))
                        .map(|show| FileAnswer::Show(Box::new(show))),
                });
            }
            Ok(())
        });
        if let Err(error) = read {
            for index in indices {
                answers[index] = Some(Err(error.clone()));
            }
        }
    }
    answers
        .into_iter()
        .map(|answer| answer.expect("each question is about one file or has a path error"))
        .collect()
}

/// What the hits of a search select in one file, each declaration once, and
/// the file's outline. `filter` is as for `show_file_lines`.
pub fn hits_in_file(
    path: &Path,
    hits: &[Hit],
    filter: &LineFilter,
) -> Result<FileHits, AnalysisError> {
    let selectors = hits.iter().map(|hit| &hit.selector);
    navigate(path, selectors, |file, catalog| {
        Ok(FileHits {
            outline: catalog.outline(None, file.to_owned()),
            selections: catalog.hits(file, Path::new(file), hits, filter),
        })
    })
}

/// The test calls of a TypeScript or JavaScript file, its test view, answered from its
/// syntax tree (`test_outline`).
pub fn test_outline_file(path: &Path) -> Result<TestOutline, AnalysisError> {
    parsed(path, |file, ast, source| {
        Ok(TestOutline {
            file: file.to_owned(),
            entries: test_outline::entries(&ast, source),
        })
    })
}

fn failure(kind: InputErrorKind, message: impl Into<String>, path: &Path) -> AnalysisError {
    AnalysisError::Input(InputError {
        kind,
        message: message.into(),
        path: Some(path.to_path_buf()),
        position: None,
    })
}

/// Read, classify, and parse `path`, then answer from its catalog, with the
/// file's absolute name, on the parsing thread. The syntax tree is dropped
/// before answering.
fn navigate<'s, T: Send>(
    path: &Path,
    selectors: impl Iterator<Item = &'s Selector> + Send,
    answer: impl FnOnce(&str, &Catalog) -> Result<T, AnalysisError> + Send,
) -> Result<T, AnalysisError> {
    parsed(path, |file, ast, source| {
        let catalog = Catalog::for_reads(&ast, Arc::clone(source), Reads::of(selectors));
        drop(ast);
        answer(file, &catalog)
    })
}

fn absolute(path: &Path) -> Result<PathBuf, AnalysisError> {
    std::path::absolute(path).map_err(|error| failure(InputErrorKind::Io, error.to_string(), path))
}

/// Read, classify, and parse `path`, then answer from its syntax tree and
/// the source it was parsed from, with the file's absolute name, on the
/// parsing thread: the one input step of file navigation, whose failures
/// every file operation shares.
fn parsed<T: Send>(
    path: &Path,
    answer: impl for<'s> FnOnce(&str, Ast<'s>, &'s Arc<SourceText>) -> Result<T, AnalysisError> + Send,
) -> Result<T, AnalysisError> {
    let file = absolute(path)?;
    let name = crate::input::exact_path(&file)?;
    if !super::is_input_name(name) {
        return Err(match InputKind::of(name, Case::detect()) {
            kind @ InputKind::Json => super::not_navigation_input(kind, &file).into(),
            InputKind::Other | InputKind::TypeScript | InputKind::JavaScript => failure(
                InputErrorKind::Unsupported,
                "navigation input needs a .ts, .tsx, .mts, .cts, .js, .jsx, .mjs, or .cjs extension",
                &file,
            ),
        });
    }
    let work = |parser: &crate::analysis::Parser| {
        let text = source::read_text(&file)
            .map_err(|error| failure(InputErrorKind::Io, error.to_string(), &file))?;
        let source = Arc::new(SourceText::new(text));
        let ast = parser
            .parse(source.as_str(), name)
            .map_err(|error| AnalysisError::Input(InputError::unparsable(error, &source, &file)))?;
        answer(name, ast, &source)
    };
    crate::analysis::on_parsing_thread("tsparse-navigation", work).unwrap_or_else(|error| {
        Err(failure(
            InputErrorKind::Io,
            format!("cannot start the parsing thread: {error}"),
            &file,
        ))
    })
}
