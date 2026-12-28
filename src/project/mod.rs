//! One configured TypeScript project: an immutable snapshot (`Project`)
//! that answers reference and navigation requests, and a refreshable
//! session (`ProjectSession`) for long-lived callers, both through one
//! request type (`ProjectRequest`). Their failures are
//! `crate::analysis::AnalysisError`s.
//!
//! ```no_run
//! use std::path::Path;
//! use typescript_parser::project::{ProjectRequest, ProjectSession};
//! use typescript_parser::references::ReferenceQuery;
//!
//! let mut session = ProjectSession::new(Path::new("tsconfig.json"))?;
//! let response = session.execute(ProjectRequest::References(ReferenceQuery::Name {
//!     name: "run".into(),
//!     file: None,
//! }))?;
//! println!("{}", serde_json::to_string_pretty(&response)?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod binding;
mod captured;
pub(crate) use binding::{declaration_anchor, declared_name, default_keyword, top_level_names};
pub(crate) use editing::{RepointCheck, verify_refactoring};
pub(crate) use used::BoundFile;
mod editing;
mod name_check;
mod navigation;
mod pattern;
mod program;
mod progress;
mod references;
mod selections;
mod semantic;
mod session;
mod sources;
mod used;
mod uses;

pub use captured::{CapturedFile, CapturedFiles, FilesOf};
pub use program::{MissingTypes, TypesProvider};
pub use progress::Progress;
pub use session::ProjectSession;

#[cfg(debug_assertions)]
thread_local! {
    static BEFORE_FLOW_DROP: std::cell::Cell<Option<Box<dyn FnOnce()>>> = const { std::cell::Cell::new(None) };
}

/// Test seam for the service (a separate crate). Pause the next solved
/// request's destructor on this thread, without exposing any request data.
#[cfg(debug_assertions)]
#[doc(hidden)]
pub fn before_flow_drop(wait: impl FnOnce() + 'static) {
    BEFORE_FLOW_DROP.set(Some(Box::new(wait)));
}

use crate::analysis::{AnalysisError, InputError, InputErrorKind, QueryError, QueryErrorKind};
use crate::call_paths::{CallPathsAnswer, CallPathsRequest};
use crate::constructs::{ConstructsAnswer, ConstructsRequest};
use crate::name_check::{CheckedNames, NameComparison, NamesBefore, NamesRequest, NewNames};
use crate::navigation::{Outline, Show, ShowQuery, ShowRequest};
use crate::references::{
    DefinitionAnswer, ReferenceAnswer, ReferenceQuery, ReferenceRequest, ReferenceResult,
};
use crate::selections::{Choice, Question, SelectionsRequest, Site, Unanswered};
use crate::types::{TypeAnswer, TypeQuery, TypeRequest, TypeTableRequest};
use crate::uses::{FileExports, UsesAnswer};
use crate::value_flow::{ValueFlowAnswer, ValueFlowRequest};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Binding asks the loader's question of whether a module name is relative.
use program::is_relative_name;
use program::{untyped_augmentation_message, untyped_message};

/// An immutable snapshot of one configured project: its captured sources,
/// its completed lexical bindings, their reference index, and the declaration
/// catalogs of its searched files.
///
/// Loading reads each participating file once and resolves the supported
/// declaration and module relationships. Requests perform no filesystem I/O
/// and never refresh: results describe the captured contents, not later
/// edits on disk. Scope tables, aliases, and internal IDs never escape this
/// object.
#[derive(Debug)]
pub struct Project {
    config: PathBuf,
    sources: sources::Sources,
    files: program::FileLookup,
    bindings: binding::Bindings,
    load_check: std::sync::OnceLock<Option<Box<UnresolvedImports>>>,
    navigation: navigation::Navigation,
    semantic: program::SemanticOptions,
    specifier_environment: Result<program::specifier_environment::SpecifierEnvironment, InputError>,
}

/// Definitions, references and load diagnostics can use a generation
/// with unresolved imports, and so can outlines and declarations, which are
/// read from syntax alone. Other requests still see the strict error.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ImportPolicy {
    Strict,
    Navigation,
}

/// Where a load frees the state only loading used (`retained::LoadOnly`).
#[derive(Debug, Clone, Copy)]
enum Release {
    /// Before the load returns: a loaded `Project` holds no more memory than
    /// it retains.
    Inline,
    /// On a thread of its own, while the caller goes on with the published
    /// project; a session validates its inputs meanwhile. A thread that
    /// cannot start frees it inline. Each such free is counted until it
    /// ends (`LoadsFreeing`).
    Background,
}

impl Release {
    fn free<T: Send + 'static>(self, state: T) {
        match self {
            Release::Inline => drop(state),
            Release::Background => free_in_background(state),
        }
    }
}

/// Free `state` on a thread of its own, as a load frees what only loading
/// used (`Release::Background`), counted until it is dropped
/// (`LoadsFreeing`). A thread that cannot start frees it inline.
/// Public for the project service's tests, which free state as a load does.
#[doc(hidden)]
pub fn free_in_background<T: Send + 'static>(state: T) {
    /// The state, then its place among the frees still running: fields
    /// drop in order, so the free ends once the state is gone.
    struct Freed<T> {
        _state: T,
        _running: Freeing,
    }
    let freed = Freed {
        _state: state,
        _running: Freeing::begin(),
    };
    // `spawn` drops the closure, and so the state, when it fails.
    let _ = std::thread::Builder::new()
        .name("tsparse-release".into())
        .spawn(move || drop(freed));
}

/// The background frees of this process (`free_in_background`): how many
/// have begun, each numbered in the order it began, and those still
/// running, with the signal each gives when it ends.
struct Frees {
    begun: u64,
    running: std::collections::BTreeSet<u64>,
}

static FREEING: (std::sync::Mutex<Frees>, std::sync::Condvar) = (
    std::sync::Mutex::new(Frees {
        begun: 0,
        running: std::collections::BTreeSet::new(),
    }),
    std::sync::Condvar::new(),
);

/// One running background free, by its number, until dropped.
struct Freeing(u64);

impl Freeing {
    fn begin() -> Self {
        let mut frees = FREEING.0.lock().unwrap_or_else(|p| p.into_inner());
        frees.begun += 1;
        let number = frees.begun;
        frees.running.insert(number);
        Freeing(number)
    }
}

impl Drop for Freeing {
    fn drop(&mut self) {
        let mut frees = FREEING.0.lock().unwrap_or_else(|p| p.into_inner());
        frees.running.remove(&self.0);
        FREEING.1.notify_all();
    }
}

/// The background frees of what only loading used (`Release::Background`,
/// which a `ProjectSession` uses) that had begun at one moment (`now`):
/// what a caller that gives the allocator's free memory back after a load
/// (`crate::allocator::release_free_memory`) waits for first (`wait`), so
/// that it gives back that state's memory too. On the corpus such a free
/// took 0.24 s and outlasts a short first request
/// (`docs/flow-corpus-checkpoint-linux.md`, N-trim). A later mark covers
/// every free an earlier one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LoadsFreeing(u64);

impl LoadsFreeing {
    /// The frees begun so far.
    pub fn now() -> Self {
        LoadsFreeing(frees_begun())
    }

    /// Wait until every one of these frees has ended. A free that began
    /// later, such as a refresh's, does not hold it up. Each free ends: it
    /// only drops memory.
    pub fn wait(self) {
        wait_until_freed(self.0);
    }
}

/// Wait until every background free numbered up to `through` has ended.
fn wait_until_freed(through: u64) {
    let mut frees = FREEING.0.lock().unwrap_or_else(|p| p.into_inner());
    while frees
        .running
        .first()
        .is_some_and(|&earliest| earliest <= through)
    {
        frees = FREEING.1.wait(frees).unwrap_or_else(|p| p.into_inner());
    }
}

/// How many background frees have begun in this process. The lock is
/// released before this returns.
fn frees_begun() -> u64 {
    let frees = FREEING.0.lock().unwrap_or_else(|p| p.into_inner());
    frees.begun
}

impl Project {
    /// Load the project selected by a `tsconfig.json`-style file. Nothing
    /// searches ancestor directories for another configuration. Parsing runs
    /// on the shared analysis thread (`crate::analysis`), whose deeper syntax
    /// budget than `ParseOptions::default()` fits generated declaration files.
    /// Input failures retain their existing classification. Shared checker
    /// initialization can also interrupt with a semantic failure; its reason
    /// and causes remain intact instead of becoming a tolerated input feature.
    pub fn load(config: &Path) -> Result<Self, AnalysisError> {
        Self::on_loading_thread(config, |parser| {
            Self::load_here(
                config,
                &program::disk::Disk::default(),
                parser,
                Release::Inline,
                ImportPolicy::Strict,
            )
        })
    }

    /// Parse and bind a proposal in isolation, also one with an import that
    /// leads nowhere (`unresolved_import`). This never changes a service
    /// generation, its observations, or the files on disk.
    pub(crate) fn preview(
        config: &Path,
        files: &[crate::editing::PreparedFile],
    ) -> Result<Self, AnalysisError> {
        Self::on_loading_thread(config, |parser| {
            Self::load_here(
                config,
                &program::disk::Disk::for_preview(files)?,
                parser,
                Release::Inline,
                ImportPolicy::Navigation,
            )
        })
    }

    /// Loading parses with the shared analysis policy, on its thread.
    fn on_loading_thread<T: Send>(
        config: &Path,
        load: impl FnOnce(&crate::analysis::Parser) -> Result<T, AnalysisError> + Send,
    ) -> Result<T, AnalysisError> {
        crate::analysis::on_parsing_thread("tsparse-project-load", load).unwrap_or_else(|error| {
            Err(InputError {
                kind: InputErrorKind::Io,
                message: format!("cannot start the loading thread: {error}"),
                path: Some(config.to_path_buf()),
                position: None,
            }
            .into())
        })
    }

    fn load_here(
        config: &Path,
        disk: &program::disk::Disk,
        parser: &crate::analysis::Parser,
        release: Release,
        imports: ImportPolicy,
    ) -> Result<Self, AnalysisError> {
        Self::from_program(
            program::load(config, disk, parser)?,
            parser,
            release,
            imports,
        )
    }

    fn load_reusing(
        config: &Path,
        disk: &program::disk::Disk,
        parser: &crate::analysis::Parser,
        previous: &mut program::Reuse,
        release: Release,
        imports: ImportPolicy,
    ) -> Result<(Self, program::Reuse), AnalysisError> {
        let (program, next) = program::load_reusing(config, disk, parser, previous)?;
        // New captures already share every reusable input they need. Release
        // obsolete inputs before the binding peak, without publishing a cache
        // from an unvalidated generation. A later failure simply retries cold.
        *previous = program::Reuse::default();
        Ok((Self::from_program(program, parser, release, imports)?, next))
    }

    fn from_program(
        mut program: program::Program,
        parser: &crate::analysis::Parser,
        release: Release,
        imports: ImportPolicy,
    ) -> Result<Self, AnalysisError> {
        let files = program.file_lookup();
        let linked = binding::bind(&program, parser, imports)?;
        let navigation = navigation::Navigation::new(
            program
                .files
                .iter_mut()
                .map(|file| file.navigation.take())
                .collect(),
        );
        let (bindings, load_only) = linked.retain_files(program.files);
        let project = Self {
            semantic: program.semantic,
            specifier_environment: program.specifier_environment,
            config: program.config,
            sources: program.sources,
            files,
            bindings,
            load_check: Default::default(),
            navigation,
        };
        release.free(load_only);
        Ok(project)
    }

    /// The failure of the first import that leads nowhere, which a load with
    /// `ImportPolicy::Strict` has.
    fn unresolved_import(&self) -> Option<&InputError> {
        let mut missing = self.bindings.missing.iter();
        missing.find_map(|missing| missing.diagnostic.as_ref())
    }

    /// Answer one request from this snapshot. This is the one dispatch over
    /// the operations, shared by `ProjectSession::execute`; each operation
    /// is also available directly.
    pub fn execute(&self, request: ProjectRequest) -> Result<ProjectResponse, AnalysisError> {
        self.execute_unless(request, None, &mut None, &Progress::default())
    }

    /// `execute`, whose semantic operations stop at their next check once
    /// `superseded` is set: the answer is then no longer wanted, and the
    /// failure returned instead is for nobody. A list keeps in `progress` what
    /// it has answered.
    fn execute_unless(
        &self,
        request: ProjectRequest,
        superseded: Option<&semantic::Superseded>,
        state: &mut Option<Box<semantic::FlowState>>,
        progress: &Progress,
    ) -> Result<ProjectResponse, AnalysisError> {
        if request.import_policy() == ImportPolicy::Strict
            && let Some(error) = self.unresolved_import()
        {
            return Err(error.clone().into());
        }
        Ok(match request {
            ProjectRequest::CheckLoad => ProjectResponse::CheckLoad(
                self.load_check
                    .get_or_init(|| self.unresolved_imports())
                    .clone(),
            ),
            ProjectRequest::References(query) => {
                ProjectResponse::References(self.find_references(query)?)
            }
            ProjectRequest::ReferenceSearch(request) => ProjectResponse::ReferenceSearch(Box::new(
                self.references_unless(request, superseded)?,
            )),
            ProjectRequest::Uses(request) => {
                ProjectResponse::Uses(Box::new(semantic::uses(self, request, &[], superseded)?))
            }
            ProjectRequest::CheckNames(request) => {
                ProjectResponse::CheckNames(Box::new(self.check_names(request)?))
            }
            ProjectRequest::NamesBefore(files) => {
                ProjectResponse::NamesBefore(Box::new(self.patch_names_before(&files)?))
            }
            ProjectRequest::NewNames(comparison) => {
                ProjectResponse::NewNames(Box::new(self.new_names(&comparison)?))
            }
            ProjectRequest::Outline { file } => ProjectResponse::Outline(self.outline(&file)?),
            ProjectRequest::Files(operands) => self.captured(operands),
            ProjectRequest::Show(request) => {
                ProjectResponse::Show(Box::new(self.show_lines(request)?))
            }
            ProjectRequest::Edit(request) => ProjectResponse::Edit(Box::new(self.edit(request)?)),
            ProjectRequest::CallPaths(request) => match self.located(request, superseded)? {
                Ok(request) => ProjectResponse::CallPaths(Box::new(semantic::call_paths(
                    self, request, superseded, state,
                )?)),
                Err(line) => ProjectResponse::Show(line),
            },
            ProjectRequest::Selections(request) => {
                ProjectResponse::Selections(self.selections(request, superseded, progress))
            }
            ProjectRequest::ValueFlow(request) => ProjectResponse::ValueFlow(Box::new(
                semantic::value_flow(self, request, superseded, state)?,
            )),
            ProjectRequest::Type(request) => {
                ProjectResponse::Type(Box::new(self.type_of_unless(request, superseded)?))
            }
            ProjectRequest::TypeTable(request) => {
                ProjectResponse::Type(Box::new(semantic::type_table(self, request, superseded)?))
            }
            ProjectRequest::Definition(query) => {
                ProjectResponse::Definition(Box::new(self.definition_unless(query, superseded)?))
            }
            ProjectRequest::Constructs(request) => {
                ProjectResponse::Constructs(Box::new(self.constructs_unless(request, superseded)?))
            }
        })
    }

    /// Find the reference groups selected by a source position or an exact
    /// declared name. Relative query paths use the current working directory
    /// and are matched lexically, without reading the filesystem; a path
    /// that is not Unicode names no file (`FileLookup::find`).
    pub fn find_references(&self, query: ReferenceQuery) -> Result<ReferenceResult, AnalysisError> {
        let selection = references::selection(self, &query)?;
        let members = match &query {
            ReferenceQuery::Name { name, file } if !name.contains('.') => {
                let only = file.as_deref().map(|file| self.searched_file(file));
                let only = only.transpose()?;
                // Without a checker, declarations of one symbol in several
                // files stay apart.
                let members = references::members::declared(self, name, only, Ok)?;
                references::members::unsearched(self, name, &members)
            }
            ReferenceQuery::Name { .. } | ReferenceQuery::At { .. } => Default::default(),
        };
        let filters = references::Filters::default();
        let mut result = references::lexical(self, query, filters, selection, &[])?.result;
        result.unsearched_members = members;
        Ok(result)
    }

    /// Find reference groups with explicit occurrence and file filters.
    /// Filters affect occurrences only; selection and origins remain complete.
    pub fn references(&self, request: ReferenceRequest) -> Result<ReferenceAnswer, AnalysisError> {
        self.references_unless(request, None)
    }

    /// `references`, stopping as `execute_unless` describes.
    fn references_unless(
        &self,
        request: ReferenceRequest,
        superseded: Option<&semantic::Superseded>,
    ) -> Result<ReferenceAnswer, AnalysisError> {
        semantic::references(self, request, &[], superseded)
    }

    /// Find the declarations that the identifier at a position, or every
    /// declaration, local import, and exported alias spelled an exact name,
    /// denotes, following import and export aliases to the original
    /// declarations. It selects as `references` does: a member position
    /// answers `member`, naming no declaration, and a selection of nothing
    /// answers `not_found`. A dotted name is an `InvalidRequest`.
    pub fn definition(&self, query: ReferenceQuery) -> Result<DefinitionAnswer, AnalysisError> {
        self.definition_unless(query, None)
    }

    /// `definition`, stopping as `execute_unless` describes.
    fn definition_unless(
        &self,
        query: ReferenceQuery,
        superseded: Option<&semantic::Superseded>,
    ) -> Result<DefinitionAnswer, AnalysisError> {
        semantic::definition(self, query, superseded)
    }

    /// Establish the selected type from this captured generation, then present
    /// its bounded description. Display options do not change admission.
    pub fn type_of(&self, request: TypeRequest) -> Result<TypeAnswer, AnalysisError> {
        self.type_of_unless(request, None)
    }

    /// `type_of`, stopping as `execute_unless` describes.
    fn type_of_unless(
        &self,
        request: TypeRequest,
        superseded: Option<&semantic::Superseded>,
    ) -> Result<TypeAnswer, AnalysisError> {
        request.validate()?;
        semantic::type_of(self, request, superseded)
    }

    /// Establish the selected type as `type_of` does, and describe it by a
    /// table of its members (`TypeDescription::table`).
    pub fn type_table(&self, request: TypeTableRequest) -> Result<TypeAnswer, AnalysisError> {
        semantic::type_table(self, request, None)
    }

    /// Find the object literals that construct the selected interface, class
    /// or type alias, and the properties each does not certainly provide.
    pub fn constructs(
        &self,
        request: ConstructsRequest,
    ) -> Result<ConstructsAnswer, AnalysisError> {
        self.constructs_unless(request, None)
    }

    /// `constructs`, stopping as `execute_unless` describes.
    fn constructs_unless(
        &self,
        request: ConstructsRequest,
        superseded: Option<&semantic::Superseded>,
    ) -> Result<ConstructsAnswer, AnalysisError> {
        semantic::constructs(self, request, superseded)
    }

    /// Runtime identity relationships over the searched files of this snapshot.
    pub fn value_flow(&self, request: ValueFlowRequest) -> Result<ValueFlowAnswer, AnalysisError> {
        semantic::value_flow(self, request, None, &mut None)
    }

    /// Effective inputs captured with this generation, resolved only by the
    /// configuration owner (`GetStrictOptionValue`). Semantic evaluation reads
    /// this snapshot rather than reopening or converting configuration.
    pub(crate) fn semantic_options(&self) -> &program::SemanticOptions {
        &self.semantic
    }

    /// Frozen native module-name host facts. Queries consume exact captured
    /// observations and cannot reopen files or extend this environment.
    pub(in crate::project) fn specifier_environment(
        &self,
    ) -> &Result<program::specifier_environment::SpecifierEnvironment, InputError> {
        &self.specifier_environment
    }

    /// The searched file a request names, matched lexically without file
    /// access: every operation's membership rule (`FileLookup::find`).
    fn searched_file(&self, file: &Path) -> Result<sources::FileId, AnalysisError> {
        self.files.find(file)?.ok_or_else(|| {
            QueryError {
                kind: QueryErrorKind::OutsideProject,
                message: "not one of the project's searched files".into(),
                path: Some(file.to_path_buf()),
                position: None,
            }
            .into()
        })
    }
}

/// The doctor's account of the compiler `config`'s project is read for:
/// the TypeScript package installed nearest the configuration, its version,
/// the dialect it selects, the semantic authority, and the standard
/// library's source, as one line. It makes the selection loading makes and
/// reads only the configuration's directory and the compiler manifests on
/// the way; a manifest that names no version is the error loading reports.
pub fn compatibility(config: &Path) -> Result<String, InputError> {
    program::compatibility(config, &program::disk::Disk::default())
}

/// What a load of `config` that failed with `failure` needs, where that is a
/// type definition file, for a caller that says what to do about it.
pub fn missing_types(
    config: &Path,
    failure: &InputError,
) -> Result<Option<MissingTypes>, AnalysisError> {
    Project::on_loading_thread(config, |parser| {
        let disk = program::disk::Disk::default();
        Ok(program::missing_types::of(config, failure, &disk, parser)?)
    })
}

/// The `tsconfig.json` nearest above `file`, as TypeScript finds the one of
/// a directory it runs in, or `None` where there is none: a project to name
/// to a caller who gave none. It is found by name and not read, so it may
/// not include `file`. Nothing here loads a project that is not named.
pub fn nearest_config(file: &Path) -> Result<Option<PathBuf>, InputError> {
    program::nearest_config(file, &program::disk::Disk::default())
}

/// One operation on a project, as `Project::execute` and
/// `ProjectSession::execute` take it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectRequest {
    /// Load and bind without selecting a symbol, retaining blocked paths.
    CheckLoad,
    References(ReferenceQuery),
    ReferenceSearch(ReferenceRequest),
    /// The same search, with the places that it finds counted.
    Uses(ReferenceRequest),
    /// Whether the names of changed files, and of those that import from them,
    /// still resolve (`Project::check_names`).
    CheckNames(NamesRequest),
    /// Before and after an edit, with the same coverage as CheckNames even
    /// if some imports lead nowhere. No write crosses the service boundary.
    NamesBefore(Vec<PathBuf>),
    NewNames(Box<NameComparison>),
    Type(TypeRequest),
    /// The type with a row for each of its members (`Project::type_table`).
    TypeTable(TypeTableRequest),
    /// A line among its selections is the declaration it names, or without
    /// one the answer is that line's (`ProjectResponse::Show`).
    CallPaths(CallPathsRequest<Choice>),
    ValueFlow(ValueFlowRequest),
    /// The declarations a selection denotes (`Project::definition`).
    Definition(ReferenceQuery),
    Constructs(ConstructsRequest),
    /// One question of several selections, all answered from this snapshot.
    Selections(SelectionsRequest),
    /// The outline of one searched file (`Project::outline`).
    Outline {
        file: PathBuf,
    },
    /// The text of searched files, for a caller that outlines each itself
    /// (`CapturedFile::outline`).
    Files(Vec<FilesOf>),
    /// The declaration a query selects (`Project::show_lines`).
    Show(ShowRequest),
    /// Select edits in the searched files (`Project::edit`), which
    /// `crate::editing::bind` prepares. Selecting reads and writes no file.
    Edit(crate::editing::EditRequest),
}

impl ProjectRequest {
    fn import_policy(&self) -> ImportPolicy {
        match self {
            Self::Selections(request) => match request.question {
                Question::References(_)
                | Question::Uses(_)
                | Question::Definition
                | Question::Show(_)
                | Question::Type { .. }
                | Question::TypeTable { .. } => ImportPolicy::Navigation,
            },
            Self::CheckLoad
            | Self::References(_)
            | Self::ReferenceSearch(_)
            | Self::Uses(_)
            | Self::CheckNames(_)
            | Self::NamesBefore(_)
            | Self::NewNames(_)
            | Self::CallPaths(_)
            | Self::Definition(_)
            | Self::Outline { .. }
            | Self::Files(_)
            | Self::Show(_)
            | Self::Type(_)
            | Self::TypeTable(_)
            | Self::Constructs(_) => ImportPolicy::Navigation,
            // A missing module can be a gap in the requested references.
            // Let reference search locate it before the proposal check.
            Self::Edit(r)
                if r.edits.iter().any(|e| {
                    matches!(
                        e.operation,
                        crate::editing::Operation::DeleteDeclaration
                            | crate::editing::Operation::RenameSymbol
                    )
                }) =>
            {
                ImportPolicy::Navigation
            }
            Self::ValueFlow(_) | Self::Edit(_) => ImportPolicy::Strict,
        }
    }

    /// Make the request's file operands absolute against the working
    /// directory (`FileLookup::absolute`), so that a process with another
    /// working directory, such as the project's service, answers it as this
    /// one would; and return the operands as spelled, for the diagnostics
    /// that name them (`SpelledOperand::restore`). This is every
    /// operation's rule, for direct and service answers alike.
    pub fn make_absolute(&mut self) -> Result<SpelledOperand, AnalysisError> {
        let mut spelled = Vec::new();
        if let Self::Edit(request) = self {
            for edit in &mut request.edits {
                if edit.operation.moves() {
                    let to = PathBuf::from(&edit.fragment);
                    let absolute = program::FileLookup::absolute(&to)?;
                    edit.fragment = crate::input::exact_path(&absolute)?.to_owned();
                    spelled.push((absolute, to));
                }
            }
        }
        for file in self.operands() {
            let absolute = program::FileLookup::absolute(file)?;
            spelled.push((absolute.clone(), std::mem::replace(file, absolute)));
        }
        let selections = match self {
            Self::Selections(request) => {
                let mut own = spelled.iter();
                request
                    .selections
                    .iter_mut()
                    .map(|choice| choice.file_mut().and_then(|_| own.next().cloned()))
                    .collect()
            }
            Self::Files(_) => spelled.iter().cloned().map(Some).collect(),
            _ => Vec::new(),
        };
        Ok(SpelledOperand {
            spelled,
            selections,
        })
    }

    /// The files a request names, to spell them otherwise.
    pub fn operands(&mut self) -> Vec<&mut PathBuf> {
        fn show<N>(query: &mut ShowQuery<N>) -> Option<&mut PathBuf> {
            match query {
                ShowQuery::At { file, .. }
                | ShowQuery::Name {
                    file: Some(file), ..
                } => Some(file),
                ShowQuery::Name { file: None, .. } => None,
            }
        }
        match self {
            Self::References(
                ReferenceQuery::At { file, .. }
                | ReferenceQuery::Name {
                    file: Some(file), ..
                },
            )
            | Self::Definition(
                ReferenceQuery::At { file, .. }
                | ReferenceQuery::Name {
                    file: Some(file), ..
                },
            )
            | Self::Outline { file } => vec![file],
            Self::CheckLoad
            | Self::References(ReferenceQuery::Name { file: None, .. })
            | Self::Definition(ReferenceQuery::Name { file: None, .. }) => vec![],
            Self::ReferenceSearch(request) | Self::Uses(request) => match &mut request.query {
                ReferenceQuery::At { file, .. }
                | ReferenceQuery::Name {
                    file: Some(file), ..
                } => Some(file),
                ReferenceQuery::Name { file: None, .. } => None,
            }
            .into_iter()
            .chain(request.filters.file.as_mut())
            .collect(),
            Self::CallPaths(request) => request
                .entries
                .iter_mut()
                .chain(std::iter::once(&mut request.target))
                .filter_map(Choice::file_mut)
                .collect(),
            Self::Selections(request) => {
                let filter = match &mut request.question {
                    Question::References(filters) | Question::Uses(filters) => {
                        filters.file.as_mut()
                    }
                    Question::Show(_)
                    | Question::Definition
                    | Question::Type { .. }
                    | Question::TypeTable { .. } => None,
                };
                request
                    .selections
                    .iter_mut()
                    .filter_map(Choice::file_mut)
                    .chain(filter)
                    .collect()
            }
            Self::ValueFlow(ValueFlowRequest { query, .. })
            | Self::Type(TypeRequest { query, .. })
            | Self::TypeTable(TypeTableRequest { query, .. }) => match query {
                TypeQuery::At { file, .. }
                | TypeQuery::Name {
                    file: Some(file), ..
                } => vec![file],
                TypeQuery::Name { file: None, .. } => vec![],
            },
            Self::Constructs(request) => match &mut request.query {
                TypeQuery::At { file, .. }
                | TypeQuery::Name {
                    file: Some(file), ..
                } => Some(file),
                TypeQuery::Name { file: None, .. } => None,
            }
            .into_iter()
            .chain(request.filters.file.as_mut())
            .collect(),
            Self::Show(request) => show(&mut request.query).into_iter().collect(),
            Self::NamesBefore(files) => files.iter_mut().collect(),
            Self::NewNames(comparison) => comparison.files.iter_mut().collect(),
            Self::CheckNames(request) => {
                request.files.iter_mut().chain(&mut request.gone).collect()
            }
            Self::Files(operands) => operands.iter_mut().map(FilesOf::path_mut).collect(),
            Self::Edit(request) => request
                .edits
                .iter_mut()
                .filter_map(|edit| show(&mut edit.target))
                .collect(),
        }
    }
}

/// A request's file operands as made absolute and as their caller spelled
/// them, before `ProjectRequest::make_absolute`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpelledOperand {
    spelled: Vec<(PathBuf, PathBuf)>,
    /// The file of each selection of a `ProjectRequest::Selections`, or
    /// operand of a `ProjectRequest::Files`: two may spell one file
    /// differently, and each failure repeats its own.
    selections: Vec<Option<(PathBuf, PathBuf)>>,
}

impl SpelledOperand {
    /// Name an operand as spelled in each failure of `answer` that names the
    /// request's file: `OutsideProject`, `InvalidPosition` and `LineMismatch`
    /// (`QueryError::path`). Other failures name captured files by their
    /// canonical paths.
    pub fn restore(&self, answer: &mut Result<ProjectResponse, AnalysisError>) {
        match answer {
            Ok(ProjectResponse::Selections(answers)) => {
                for (answer, own) in answers.iter_mut().zip(&self.selections) {
                    if let Err(error)
                    | Ok(ProjectResponse::Unanswered {
                        why: Unanswered::Failed(error),
                        ..
                    }) = answer
                    {
                        respell(error, own.iter().chain(&self.spelled));
                    }
                }
            }
            Ok(ProjectResponse::Files(files)) => {
                for (answer, own) in files.operands.iter_mut().zip(&self.selections) {
                    if let Err(error) = answer {
                        respell(error, own);
                    }
                }
            }
            Ok(_) => {}
            Err(error) => respell(error, self.spelled.iter()),
        }
    }
}

/// Name the request's file in `error` as the first of `spelled` that is that
/// file does.
fn respell<'a>(
    error: &mut AnalysisError,
    spelled: impl IntoIterator<Item = &'a (PathBuf, PathBuf)>,
) {
    if let AnalysisError::Query(error) = error
        && matches!(
            error.kind,
            QueryErrorKind::OutsideProject
                | QueryErrorKind::InvalidPosition
                | QueryErrorKind::LineMismatch
        )
        && let Some((_, spelled)) = spelled
            .into_iter()
            .find(|(absolute, _)| error.path.as_ref() == Some(absolute))
    {
        error.path = Some(spelled.clone());
    }
}

/// Number of unresolved requests affecting the project and a path to the
/// first one. The last file on the path contains the module specifier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnresolvedImports {
    pub count: usize,
    pub location: crate::references::Location,
    pub path: Vec<String>,
    pub specifier: String,
}

/// The result of a `ProjectRequest`, of the same operation, or of a file
/// operation no project answers (`TestOutline`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectResponse {
    /// None when no import blocks loading or navigation.
    CheckLoad(Option<Box<UnresolvedImports>>),
    References(ReferenceResult),
    ReferenceSearch(Box<ReferenceAnswer>),
    Uses(Box<UsesAnswer>),
    CheckNames(Box<CheckedNames>),
    NamesBefore(Box<NamesBefore>),
    NewNames(Box<NewNames>),
    Type(Box<TypeAnswer>),
    CallPaths(Box<CallPathsAnswer>),
    ValueFlow(Box<ValueFlowAnswer>),
    Definition(Box<DefinitionAnswer>),
    Constructs(Box<ConstructsAnswer>),
    /// Each selection's answer, in request order.
    Selections(Vec<Result<ProjectResponse, AnalysisError>>),
    /// Among those, why one has none of its own, and what it selects by itself
    /// where that is one symbol.
    Unanswered {
        site: Option<Site>,
        why: Unanswered,
    },
    /// Among those, the answer for what a selection selects that no earlier one
    /// does. The rest is in the answers to these.
    Rest {
        answer: Box<ProjectResponse>,
        same_as: Vec<usize>,
    },
    /// Among the answers to `Question::Uses`, that a selection is a file: the
    /// answers to its exports come after it.
    Exports(FileExports),
    Outline(Outline),
    Files(CapturedFiles),
    /// Boxed: a found declaration is far larger than the other responses.
    Show(Box<Show>),
    /// A selection, which `crate::editing::bind` prepares.
    Edit(Box<crate::editing::Selected>),
    /// A file's test view, which no `ProjectRequest` produces: file
    /// navigation answers it, and file answers reach delivery as responses.
    TestOutline(crate::navigation::TestOutline),
    /// Like a test view, answered by file navigation alone.
    ShowBatch(Vec<crate::navigation::FileShow>),
}

#[cfg(test)]
mod release_tests {
    use super::{LoadsFreeing, Release};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    /// State whose drop takes `.0`, as a corpus load's does, then sets `.1`.
    struct Slow(Duration, &'static AtomicBool);

    impl Drop for Slow {
        fn drop(&mut self) {
            std::thread::sleep(self.0);
            self.1.store(true, Ordering::SeqCst);
        }
    }

    /// A wait for the loads' background frees returns only once the state
    /// each frees has been dropped; with none running it returns at once.
    #[test]
    fn waiting_for_loads_freed_outlasts_a_background_free() {
        static DROPPED: AtomicBool = AtomicBool::new(false);
        Release::Background.free(Slow(Duration::from_millis(300), &DROPPED));
        LoadsFreeing::now().wait();
        assert!(
            DROPPED.load(Ordering::SeqCst),
            "the state was still being freed"
        );
        LoadsFreeing::now().wait();
    }

    /// A wait covers the frees that had begun when its mark was taken, and
    /// a free that begins later, as a refresh's would, does not hold it up:
    /// the wait ends when the first free does, while the later one is
    /// still running.
    #[test]
    fn a_later_free_does_not_hold_up_a_wait_for_an_earlier_one() {
        static FIRST: AtomicBool = AtomicBool::new(false);
        static LATER: AtomicBool = AtomicBool::new(false);
        Release::Background.free(Slow(Duration::from_millis(300), &FIRST));
        let first = LoadsFreeing::now();
        Release::Background.free(Slow(Duration::from_secs(5), &LATER));
        assert!(LoadsFreeing::now() > first);
        first.wait();
        assert!(FIRST.load(Ordering::SeqCst), "the first free was running");
        assert!(
            !LATER.load(Ordering::SeqCst),
            "the wait lasted until the later free ended"
        );
    }
}
