//! The captured text of searched files, which a caller projects itself, one
//! file at a time: the outlines of a directory are far larger than its text,
//! and a project answers one request at a time, so it hands over the text of
//! one snapshot and is free again while the caller lays out and writes the
//! rows. Every file's outline is what `Project::outline` gives, because both
//! project the same text under the same name (`navigation::catalog`).

use super::navigation::{self, Captured};
use super::sources::FileId;
use super::{Project, ProjectResponse};
use crate::analysis::AnalysisError;
use crate::navigation::{FileHits, Hit, Index, LineFilter, Outline, Reads, path_order};
use crate::source::SourceText;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Which searched files a request asks for, as its caller names them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilesOf {
    /// One file.
    File(PathBuf),
    /// Each navigation input in a directory, at any depth.
    Directory(PathBuf),
}

impl FilesOf {
    pub(super) fn path_mut(&mut self) -> &mut PathBuf {
        match self {
            Self::File(path) | Self::Directory(path) => path,
        }
    }
}

/// The files that a request asks for, all captured by one snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedFiles {
    /// The configuration, as `Outline::project` names it.
    pub project: PathBuf,
    /// The files of each `FilesOf`, in request order, or why it names none.
    /// Those of a directory are in path order, and may be none.
    pub operands: Vec<Result<Vec<CapturedFile>, AnalysisError>>,
}

/// One searched file and its captured text.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedFile {
    /// Its name, as `Outline::file` gives it.
    pub file: String,
    /// The canonical path it was parsed under.
    path: PathBuf,
    #[serde(with = "text")]
    source: Arc<SourceText>,
}

impl PartialEq for CapturedFile {
    fn eq(&self, other: &Self) -> bool {
        self.file == other.file
            && self.path == other.path
            && self.source.as_str() == other.source.as_str()
    }
}

impl Eq for CapturedFile {}

impl CapturedFile {
    /// `Project::outline` of this file, from its captured text alone.
    /// `project` is `CapturedFiles::project`.
    pub fn outline(&self, project: &Path) -> Result<Outline, AnalysisError> {
        let catalog = navigation::catalog(&self.path, &self.source, Reads::default())?;
        Ok(catalog.outline(Some(project.to_path_buf()), self.file.clone()))
    }

    /// `navigation::hits_in_file` of this file, from its captured text
    /// alone, with the answers that the project gives to the same selectors.
    /// `named` is how the request spells the file, which failures about a
    /// place in it repeat.
    pub fn hits(
        &self,
        project: &Path,
        named: &Path,
        hits: &[Hit],
        filter: &LineFilter,
    ) -> Result<FileHits, AnalysisError> {
        let reads = Reads::of(hits.iter().map(|hit| &hit.selector));
        let catalog = navigation::catalog(&self.path, &self.source, reads)?;
        let mut selections = catalog.hits(&self.file, &self.path, hits, filter);
        for selection in &mut selections {
            match &mut selection.answer {
                Ok(show) => show.project = Some(project.to_path_buf()),
                Err(AnalysisError::Query(error)) => error.path = Some(named.to_path_buf()),
                Err(AnalysisError::Input(_) | AnalysisError::Semantic(_)) => {}
            }
        }
        Ok(FileHits {
            outline: catalog.outline(Some(project.to_path_buf()), self.file.clone()),
            selections,
        })
    }
}

/// A source as its text, which is all that a reader needs to index it again.
mod text {
    use super::{Arc, SourceText};
    use serde::{Deserialize, Deserializer, Serializer};

    pub(super) fn serialize<S: Serializer>(
        source: &Arc<SourceText>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(source.as_str())
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Arc<SourceText>, D::Error> {
        String::deserialize(deserializer).map(|text| Arc::new(SourceText::new(text)))
    }
}

impl Project {
    /// The files that each of `operands` names, with their captured text.
    pub(super) fn captured(&self, operands: Vec<FilesOf>) -> ProjectResponse {
        let captured = |id: FileId, index: &Index| {
            let source = self.sources.get(id);
            CapturedFile {
                file: source.display.clone(),
                path: source.path.clone(),
                source: Arc::clone(index.source()),
            }
        };
        ProjectResponse::Files(CapturedFiles {
            project: self.config.clone(),
            operands: operands
                .into_iter()
                .map(|operand| match operand {
                    FilesOf::File(file) => {
                        let id = self.searched_file(&file)?;
                        Ok(vec![captured(id, self.index(id)?)])
                    }
                    FilesOf::Directory(directory) => {
                        let ids = self.files.within(&directory)?;
                        let inputs = ids.into_iter().filter_map(|id| {
                            match &self.navigation.files[id.index()] {
                                Some(Captured::Index(index)) => Some(captured(id, index)),
                                // No navigation input.
                                Some(Captured::Json) | None => None,
                            }
                        });
                        let mut files: Vec<CapturedFile> = inputs.collect();
                        files.sort_unstable_by(|a, b| path_order(&a.path, &b.path));
                        Ok(files)
                    }
                })
                .collect(),
        })
    }
}
