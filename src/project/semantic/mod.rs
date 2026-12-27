//! Native semantic requests over one captured generation. Binding identity,
//! source access, inference and finite presentation have separate owners.

mod constants;
mod constructs;
mod definition;
mod evaluation;
mod gaps;
mod inputs;
mod model;
mod presentation;
mod reference_import_tracker;
mod reference_imports;
mod reference_search;
mod selection;
mod source;
mod value_flow;
pub(in crate::project) use evaluation::is_library_global;
pub(super) use selection::references::{PropertySearch, unsearchable};
use source::Source;
pub(super) use value_flow::State as FlowState;

pub(in crate::project) use evaluation::initialization::{
    Observer as InitializationObserver, Step as InitializationStep,
};

/// Loading borrows the actual checker only through completed projection steps
/// and final lexical admission. All semantic arenas drop before publication.
pub(in crate::project) fn initialize_loading(
    program: &super::program::Program,
    raw: &super::binding::raw::RawBindingSnapshot,
    parser: &Parser,
    state: &mut super::binding::LinkState,
) -> Result<super::binding::NativeLinkOutput, AnalysisError> {
    let inputs = CheckerInputs::during_loading(program, raw);
    let mut evaluator = evaluation::Evaluator::new(inputs, parser);
    evaluator.initialize_with_observer(&mut super::binding::ProjectionObserver {
        program,
        raw,
        state,
    })?;
    state.finish_with_native_facts(program, raw, &evaluator.current_native_facts(), parser)
}

use super::Project;
use super::sources::FileId;
use crate::Span;
use crate::analysis::{
    AnalysisError, InputError, InputErrorKind, Parser, SemanticError, SemanticErrorKind,
    SemanticFailureReason, SemanticResourceReason,
};
use crate::project::binding::SymbolId;
use crate::references::Location;
use crate::references::{DefinitionAnswer, ReferenceAnswer, ReferenceQuery, ReferenceRequest};
use crate::selections::Site;
use crate::source::SourcePosition;
use crate::types::{
    SelectionFailure, TypeAnswer, TypeOperation, TypeOutcome, TypeQuery, TypeRequest, TypeResult,
    TypeSelection, TypeTableRequest,
};
use crate::uses::UsesAnswer;
use inputs::CheckerInputs;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// The uses of what `request` selects, without the symbols that other answers
/// of a list have `answered`.
pub(super) fn references(
    project: &Project,
    request: ReferenceRequest,
    answered: &[SymbolId],
    superseded: Option<&Superseded>,
) -> Result<ReferenceAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut evaluator = evaluation::Evaluator::new(
            CheckerInputs::from_project(project, Some(&control)),
            parser,
        );
        reference_search::search(project, &request, answered, &mut evaluator)
    })
}

/// The places that the same search finds, counted.
pub(super) fn uses(
    project: &Project,
    request: ReferenceRequest,
    answered: &[SymbolId],
    superseded: Option<&Superseded>,
) -> Result<UsesAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut evaluator = evaluation::Evaluator::new(
            CheckerInputs::from_project(project, Some(&control)),
            parser,
        );
        reference_search::uses(project, &request, answered, &mut evaluator)
    })
}

/// The declarations a selection denotes, selected in the worker and with
/// the checker `references` uses, by the same selection owner.
pub(super) fn definition(
    project: &Project,
    query: ReferenceQuery,
    superseded: Option<&Superseded>,
) -> Result<DefinitionAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut evaluator = evaluation::Evaluator::new(
            CheckerInputs::from_project(project, Some(&control)),
            parser,
        );
        definition::definition(project, &query, &mut evaluator)
    })
}

/// The position from which a search by position finds each declaration that
/// the catalog of `file` anchors at one of `anchors`, as a search for its name
/// does (`selection::references::replay_offset`), or `None` for one that no
/// reference can name. It reads tokens and syntax and checks nothing.
pub(super) fn search_positions(
    project: &Project,
    file: FileId,
    anchors: &[SourcePosition],
    property: PropertySearch,
    superseded: Option<&Superseded>,
) -> Result<Vec<Option<SourcePosition>>, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut evaluator = evaluation::Evaluator::new(
            CheckerInputs::from_project(project, Some(&control)),
            parser,
        );
        let checker = &mut evaluation::Lazy::of(&mut evaluator);
        let text = &project.sources.get(file).text;
        anchors
            .iter()
            .map(|&anchor| {
                let offset =
                    selection::references::replay_offset(project, checker, file, anchor, property)?;
                Ok(offset.map(|offset| text.position(offset)))
            })
            .collect()
    })
}

/// What the row of a symbol that is called `name` at `position` of `file`
/// selects (`selection::references::of_row`).
pub(super) fn row_site(
    project: &Project,
    file: FileId,
    position: SourcePosition,
    name: &str,
    superseded: Option<&Superseded>,
) -> Result<Site, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let inputs = CheckerInputs::from_project(project, Some(&control));
        let mut evaluator = evaluation::Evaluator::new(inputs, parser);
        let checker = &mut evaluation::Lazy::of(&mut evaluator);
        let query = selection::references::of_row(project, checker, file, position, name)?;
        Ok(query.into())
    })
}

/// Which answers of a list have what a selection of it stands for.
#[derive(Debug, Default)]
pub(super) struct Answered {
    /// The earlier selections whose answers have some of it.
    pub(super) before: Vec<usize>,
    /// Whether they have all of it.
    pub(super) is_whole: bool,
    /// The symbols among it that they have, where that is not all.
    pub(super) symbols: Vec<SymbolId>,
}

/// For each of `sites` which of the others before it have what it stands for:
/// a symbol belongs to the answer of the first that selects it. One that
/// stands for nothing, or fails, which the search for it says, has the answer
/// of an equal one alone.
pub(super) fn answered(
    project: &Project,
    sites: &[&Site],
    superseded: Option<&Superseded>,
) -> Vec<Answered> {
    use selection::references::Searched;
    let mut all: Vec<Answered> = Vec::with_capacity(sites.len());
    let mut first_of = std::collections::HashMap::new();
    // A failure may leave a checker stopped, so the next has another, whose
    // members are not to be compared with those of the first.
    let mut checker = 0;
    let of_equal = |at: usize| {
        let equal = sites[..at].iter().position(|site| *site == sites[at]);
        Answered {
            before: equal.into_iter().collect(),
            is_whole: equal.is_some(),
            symbols: Vec::new(),
        }
    };
    while all.len() < sites.len() {
        checker += 1;
        let failed = worker(project, superseded, |parser, control| {
            let inputs = CheckerInputs::from_project(project, Some(&control));
            let mut evaluator = evaluation::Evaluator::new(inputs, parser);
            let evaluator = &mut evaluation::Lazy::of(&mut evaluator);
            while let Some(&site) = sites.get(all.len()) {
                let at = all.len();
                let query = ReferenceQuery::from(site.clone());
                let stands_for = match selection::references::stands_for(project, evaluator, &query)
                {
                    Err(error) if !is_stopped(&error) => Vec::new(),
                    stands_for => stands_for?,
                };
                if stands_for.is_empty() {
                    all.push(of_equal(at));
                    continue;
                }
                let mut answered = Answered {
                    is_whole: true,
                    ..Answered::default()
                };
                for searched in stands_for {
                    let of_checker = match searched {
                        Searched::Member(_) => checker,
                        Searched::Symbol(_) | Searched::Unnamed(..) => 0,
                    };
                    let symbol = match searched {
                        Searched::Symbol(symbol) => Some(symbol),
                        Searched::Unnamed(..) | Searched::Member(_) => None,
                    };
                    let first = *first_of.entry((of_checker, searched)).or_insert(at);
                    if first == at {
                        answered.is_whole = false;
                        continue;
                    }
                    answered.symbols.extend(symbol);
                    answered.before.push(first);
                }
                answered.before.sort_unstable();
                answered.before.dedup();
                all.push(answered);
            }
            Ok(())
        });
        if failed.is_err() && all.len() < sites.len() {
            all.push(of_equal(all.len()));
        }
    }
    all
}

/// Whether `error` may leave its checker stopped, and is not only that it
/// cannot answer the question.
fn is_stopped(error: &AnalysisError) -> bool {
    match error {
        AnalysisError::Query(_) => false,
        AnalysisError::Input(error) => error.kind != InputErrorKind::UnresolvedImport,
        AnalysisError::Semantic(error) => !matches!(
            error.kind,
            SemanticErrorKind::UnsupportedSemantic | SemanticErrorKind::InvalidSemantic
        ),
    }
}

/// One semantic worker owns its request-local checker and parser authority.
/// Ordinary panics become internal failures inside the worker; this does not
/// promise recovery from stack overflow or close the resource calibration gate.
pub(super) fn type_of(
    project: &Project,
    request: TypeRequest,
    superseded: Option<&Superseded>,
) -> Result<TypeAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        type_of_here(project, &request, parser, control)
    })
}

/// The type a query selects, by a table of its members.
pub(super) fn type_table(
    project: &Project,
    request: TypeTableRequest,
    superseded: Option<&Superseded>,
) -> Result<TypeAnswer, AnalysisError> {
    let TypeTableRequest { query, whole } = request;
    worker(project, superseded, |parser, control| {
        described_type(project, &query, Described::Table { whole }, parser, control)
    })
}

/// Q5: the construction sites of a declared type, in the same worker.
pub(super) fn constructs(
    project: &Project,
    request: crate::constructs::ConstructsRequest,
    superseded: Option<&Superseded>,
) -> Result<crate::constructs::ConstructsAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut evaluator = evaluation::Evaluator::new(
            CheckerInputs::from_project(project, Some(&control)),
            parser,
        );
        evaluator.ensure_initialized()?;
        constructs::search(project, &request, &mut evaluator)
    })
}

/// A flag another thread sets when a request's answer is no longer wanted
/// (`Project::execute_unless`).
pub(super) type Superseded = std::sync::Arc<std::sync::atomic::AtomicBool>;

/// Shared request execution boundary. Type operations create their checker
/// here; runtime value flow needs only a request-local Source and parser.
fn worker<T: Send>(
    project: &Project,
    superseded: Option<&Superseded>,
    work: impl FnOnce(&Parser, crate::resources::Control) -> Result<T, AnalysisError> + Send,
) -> Result<T, AnalysisError> {
    worker_until(
        project,
        crate::resources::Limits::default(),
        superseded.cloned(),
        work,
    )
}

#[cfg(test)]
fn worker_with_limits<T: Send>(
    project: &Project,
    limits: crate::resources::Limits,
    work: impl FnOnce(&Parser, crate::resources::Control) -> Result<T, AnalysisError> + Send,
) -> Result<T, AnalysisError> {
    worker_until(project, limits, None, work)
}

fn worker_until<T: Send>(
    project: &Project,
    limits: crate::resources::Limits,
    superseded: Option<Superseded>,
    work: impl FnOnce(&Parser, crate::resources::Control) -> Result<T, AnalysisError> + Send,
) -> Result<T, AnalysisError> {
    crate::analysis::on_parsing_thread("tsparse-semantic", |parser| {
        let control = crate::resources::Control::new(limits, superseded);
        catch_unwind(AssertUnwindSafe(|| {
            control.check().map_err(resource_failure)?;
            let value = work(parser, control.clone())?;
            // Once an operation has failed, preserve that failure. This final
            // deadline observation guards only successful completion, after
            // the request-local evaluator and source captures were dropped.
            control.check().map_err(resource_failure)?;
            Ok(value)
        }))
        .unwrap_or_else(|payload| {
            Err(
                match crate::resources::request_interruption(payload.as_ref()) {
                    Some(stop) => resource_failure(stop),
                    None => internal("native semantic worker panicked"),
                },
            )
        })
    })
    .map_err(|error| InputError {
        kind: InputErrorKind::Io,
        message: format!("cannot start the semantic thread: {error}"),
        path: Some(project.config.clone()),
        position: None,
    })?
}

fn type_of_here(
    project: &Project,
    request: &TypeRequest,
    parser: &Parser,
    control: crate::resources::Control,
) -> Result<TypeAnswer, AnalysisError> {
    described_type(
        project,
        &request.query,
        Described::Graph(request),
        parser,
        control,
    )
}

/// How a type is described.
enum Described<'r> {
    /// As a request asks.
    Graph(&'r TypeRequest),
    /// By a table of its members (`TypeTableRequest`).
    Table { whole: bool },
}

/// The type that `query` selects, as it is `described`.
fn described_type(
    project: &Project,
    query: &TypeQuery,
    described: Described,
    parser: &Parser,
    control: crate::resources::Control,
) -> Result<TypeAnswer, AnalysisError> {
    let mut evaluator =
        evaluation::Evaluator::new(CheckerInputs::from_project(project, Some(&control)), parser);
    evaluator.ensure_initialized()?;
    let mut selection = selection::select(project, &mut evaluator, query)?;
    let mut missed = None;
    let mut alternatives = Vec::new();
    if matches!(selection, selection::Selection::Absent) {
        match selection::through(project, &mut evaluator, query)? {
            Ok((through, some)) => {
                selection = through;
                alternatives = some;
            }
            Err(member) => missed = Some(member),
        }
    }
    let selected = match selection {
        selection::Selection::One(selected) => selected,
        selection::Selection::Absent => {
            return Ok(TypeAnswer::Unselected(TypeSelection {
                operation: TypeOperation::Type,
                project: project.config.clone(),
                selection: query.clone(),
                outcome: SelectionFailure::NotFound {
                    candidates: Vec::new(),
                    member: missed,
                },
            }));
        }
        selection::Selection::Ambiguous(candidates) => {
            return Ok(TypeAnswer::Unselected(TypeSelection {
                operation: TypeOperation::Type,
                project: project.config.clone(),
                selection: query.clone(),
                outcome: SelectionFailure::Ambiguous { candidates },
            }));
        }
    };
    let presented = match described {
        Described::Table { whole } => {
            let root = evaluator.establish_completion(&selected)?;
            presentation::table::present(project, &mut evaluator, root, &selected, whole)
        }
        Described::Graph(request) => {
            let root = evaluator.establish(&selected)?;
            let location = &selected.target.location;
            presentation::present(project, &mut evaluator, root, request, location)
        }
    };
    let presented = presented.map_err(|failure| {
        observe_recovery(
            evaluator.checker_inputs(),
            failure.into(),
            &selected.target.location,
        )
    })?;
    Ok(TypeAnswer::Selected(TypeResult {
        operation: TypeOperation::Type,
        outcome: if presented.issues.is_empty() {
            TypeOutcome::Found
        } else {
            TypeOutcome::Partial
        },
        project: project.config.clone(),
        target: selected.target,
        alternatives,
        description: presented.description,
        issues: presented.issues,
    }))
}

/// Copy the captured exact filename under this view's existing request
/// capability. SourceText owns line/UTF-16 rules; loading has no request guard.
fn location(inputs: CheckerInputs<'_>, file: FileId, span: Span) -> Location {
    let (display, start, end) = location_parts(inputs, file, span);
    let mut file = String::new();
    file.push_str(display);
    Location { file, start, end }
}

/// The parts of `location` without copying the file's display text, for a
/// caller that only borrows them (value-flow steps).
fn location_parts<'a>(
    inputs: CheckerInputs<'a>,
    file: FileId,
    span: Span,
) -> (&'a str, SourcePosition, SourcePosition) {
    let source = inputs.sources.get(file);
    let (start, end) = span_positions(&source.text, span);
    (&source.display, start, end)
}

/// The one-based positions of a span's start and end in its file: the
/// positions every location names (`location`, `location_parts`, and the
/// token positions a tree is built with, `source::TokenPositions`).
fn span_positions(
    text: &crate::source::SourceText,
    span: Span,
) -> (SourcePosition, SourcePosition) {
    (text.position(span.start), text.position(span.end))
}

fn failure(
    inputs: CheckerInputs<'_>,
    file: FileId,
    span: Span,
    reason: SemanticFailureReason,
    message: impl Into<String>,
) -> AnalysisError {
    failure_at_location(inputs, &location(inputs, file, span), reason, message)
}

fn failure_at_location(
    inputs: CheckerInputs<'_>,
    location: &Location,
    reason: SemanticFailureReason,
    message: impl Into<String>,
) -> AnalysisError {
    classified_at_location(
        inputs,
        location,
        SemanticErrorKind::UnsupportedSemantic,
        reason,
        message,
    )
}

fn unsupported_demand_at_location(
    inputs: CheckerInputs<'_>,
    location: &Location,
    reason: SemanticFailureReason,
    message: impl Into<String>,
) -> model::DemandError {
    let message = message.into();
    model::DemandError::new(
        failure_at_location(inputs, location, reason, message.clone()),
        Some(crate::types::TypeIssue {
            reason,
            location: location.clone(),
            message,
        }),
    )
}

/// One boundary for a consumed canonical binding attachment. Source and
/// evaluation share this policy; operation-specific native recovery choices
/// (such as a type-query unknownSymbol) remain with their checking owner.
fn binding_failure_at(
    inputs: CheckerInputs<'_>,
    consumer: &Location,
    error: super::binding::TypeBindingFailure,
) -> model::DemandError {
    binding_failure(inputs, Some(consumer), error)
}

/// A source-free native factory has no consumer to attribute. Preserve the
/// binding failure's kind and any actual dependency range; only a located
/// unsupported demand can become a describable Q4 leaf.
fn binding_failure(
    inputs: CheckerInputs<'_>,
    consumer: Option<&Location>,
    error: super::binding::TypeBindingFailure,
) -> model::DemandError {
    use super::binding::TypeBindingFailure;
    let Some(consumer) = consumer else {
        let (kind, reason, message) = match error {
            TypeBindingFailure::Dependency { file, span, reason } => {
                return invalid_at_location(
                    inputs,
                    &location(inputs, file, span),
                    SemanticFailureReason::UnresolvedSymbol,
                    reason,
                )
                .into();
            }
            TypeBindingFailure::NotRetained => {
                return internal("canonical semantic declaration association is not retained")
                    .into();
            }
            TypeBindingFailure::ErrorType(message) => (
                SemanticErrorKind::InvalidSemantic,
                SemanticFailureReason::ErrorType,
                message.to_owned(),
            ),
            TypeBindingFailure::Unresolved(message) => (
                SemanticErrorKind::InvalidSemantic,
                SemanticFailureReason::UnresolvedSymbol,
                message,
            ),
            TypeBindingFailure::Pending(message) => (
                SemanticErrorKind::UnsupportedSemantic,
                SemanticFailureReason::UnsupportedSemanticForm,
                message.to_owned(),
            ),
        };
        return AnalysisError::from(SemanticError {
            kind,
            reason: reason.into(),
            message,
            path: None,
            position: None,
            exact_location: None,
            unbound_recovery: None,
            causes: Vec::new(),
            omitted_causes: None,
            cause_kinds: Default::default(),
        })
        .into();
    };
    match error {
        TypeBindingFailure::ErrorType(message) => {
            invalid_at_location(inputs, consumer, SemanticFailureReason::ErrorType, message).into()
        }
        TypeBindingFailure::NotRetained => {
            internal("canonical semantic declaration association is not retained").into()
        }
        TypeBindingFailure::Unresolved(message) => invalid_at_location(
            inputs,
            consumer,
            SemanticFailureReason::UnresolvedSymbol,
            message,
        )
        .into(),
        TypeBindingFailure::Dependency { file, span, reason } => invalid_at_location(
            inputs,
            &location(inputs, file, span),
            SemanticFailureReason::UnresolvedSymbol,
            reason,
        )
        .into(),
        TypeBindingFailure::Pending(message) => unsupported_demand_at_location(
            inputs,
            consumer,
            SemanticFailureReason::UnsupportedSemanticForm,
            message,
        ),
    }
}

fn invalid_at_location(
    inputs: CheckerInputs<'_>,
    location: &Location,
    reason: SemanticFailureReason,
    message: impl Into<String>,
) -> AnalysisError {
    classified_at_location(
        inputs,
        location,
        SemanticErrorKind::InvalidSemantic,
        reason,
        message,
    )
}

/// Associate product provenance with the first matching captured input.
/// This is exact display-name equality, not filesystem resolution or case folding.
/// Inputs are scanned in id order and compared by their exact display bytes.
fn location_file(inputs: CheckerInputs<'_>, display: &str) -> FileId {
    inputs
        .sources
        .ids()
        .find(|&file| inputs.sources.get(file).display.as_bytes() == display.as_bytes())
        .expect("semantic location belongs to one captured source")
}

fn classified_at_location(
    inputs: CheckerInputs<'_>,
    location: &Location,
    kind: SemanticErrorKind,
    reason: SemanticFailureReason,
    message: impl Into<String>,
) -> AnalysisError {
    let file = location_file(inputs, &location.file);
    SemanticError {
        kind,
        reason: reason.into(),
        message: message.into(),
        path: Some(inputs.sources.get(file).path.clone()),
        position: Some(location.start),
        exact_location: Some(location.clone()),
        unbound_recovery: None,
        causes: Vec::new(),
        omitted_causes: None,
        cause_kinds: Default::default(),
    }
    .into()
}

/// Native recovery without a declaration has no source until observation.
/// Only its actual observed read may attach a consumer, and only on a copy.
fn unbound_recovery(kind: crate::analysis::UnboundSemanticRecovery) -> model::DemandError {
    let (reason, message) = match kind {
        crate::analysis::UnboundSemanticRecovery::UnknownSymbolDeclaredType => (
            SemanticFailureReason::ErrorType,
            "native getDeclaredTypeOfSymbol consumed unknownSymbol recovery",
        ),
        crate::analysis::UnboundSemanticRecovery::UnknownSignatureReturn => (
            SemanticFailureReason::ErrorType,
            "native unknown signature return consumes errorType recovery",
        ),
        crate::analysis::UnboundSemanticRecovery::NonValueSymbol => (
            SemanticFailureReason::ErrorType,
            "native getTypeOfSymbol consumed a non-value symbol",
        ),
        crate::analysis::UnboundSemanticRecovery::InstalledGlobalType => (
            SemanticFailureReason::ErrorType,
            "native installed global type recovery was consumed",
        ),
        crate::analysis::UnboundSemanticRecovery::RelationDepth => (
            SemanticFailureReason::RelationDepthLimit,
            "native relation stack depth limit was consumed",
        ),
        crate::analysis::UnboundSemanticRecovery::RelationComplexity => (
            SemanticFailureReason::RelationComplexityLimit,
            "native relation complexity allowance was consumed",
        ),
    };
    AnalysisError::from(SemanticError {
        kind: SemanticErrorKind::InvalidSemantic,
        reason: reason.into(),
        message: message.into(),
        path: None,
        position: None,
        exact_location: None,
        unbound_recovery: Some(kind),
        causes: Vec::new(),
        omitted_causes: None,
        cause_kinds: Default::default(),
    })
    .into()
}

fn observe_recovery(
    inputs: CheckerInputs<'_>,
    mut failure: model::DemandError,
    consumer: &Location,
) -> model::DemandError {
    // An already acquired whole failure terminates the operation. Observation
    // cannot replace its family with a later bookkeeping interruption.
    if failure.is_whole_operation_failure() {
        return failure;
    }
    if let AnalysisError::Semantic(error) = failure.error_mut() {
        error.observe_recovery(consumer, || {
            let file = location_file(inputs, &consumer.file);
            inputs.sources.get(file).path.as_path()
        });
    }
    failure
}

fn internal(message: &str) -> AnalysisError {
    SemanticError {
        kind: SemanticErrorKind::Internal,
        reason: SemanticResourceReason::InternalFailure.into(),
        message: message.into(),
        path: None,
        position: None,
        exact_location: None,
        unbound_recovery: None,
        causes: Vec::new(),
        omitted_causes: None,
        cause_kinds: Default::default(),
    }
    .into()
}

fn resource_failure(stop: crate::resources::Stop) -> AnalysisError {
    use crate::resources::Stop;
    let (kind, reason, message) = match stop {
        // Nobody receives a superseded request's failure.
        Stop::Superseded => return internal("the request was superseded"),
        Stop::Depth => (
            SemanticErrorKind::SemanticDepthLimit,
            SemanticResourceReason::SemanticDepthLimit,
            "semantic request exceeded its checked recursion limit",
        ),
    };
    SemanticError {
        kind,
        reason: reason.into(),
        message: message.into(),
        path: None,
        position: None,
        exact_location: None,
        unbound_recovery: None,
        causes: Vec::new(),
        omitted_causes: None,
        cause_kinds: Default::default(),
    }
    .into()
}

#[cfg(test)]
mod resources_tests;

#[cfg(test)]
mod evidence_tests;

/// Runtime value queries share request admission and interruption, without a checker.
pub(super) fn value_flow(
    project: &Project,
    request: crate::value_flow::ValueFlowRequest,
    superseded: Option<&Superseded>,
    state: &mut Option<Box<FlowState>>,
) -> Result<crate::value_flow::ValueFlowAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut source = Source::new(CheckerInputs::from_project(project, Some(&control)), parser);
        value_flow::search(project, request, &mut source, &control, state)
    })
}

pub(super) fn call_paths(
    project: &Project,
    request: crate::call_paths::CallPathsRequest,
    superseded: Option<&Superseded>,
    state: &mut Option<Box<FlowState>>,
) -> Result<crate::call_paths::CallPathsAnswer, AnalysisError> {
    worker(project, superseded, |parser, control| {
        let mut source = Source::new(CheckerInputs::from_project(project, Some(&control)), parser);
        value_flow::call_paths::compare(project, request, &mut source, &control, state)
    })
}
