//! Preparation of every edit to one captured text, the one construction of
//! a file's proposed text: one parse of the original, selection of each
//! edit's site in it, the operation policies, composition of all changes
//! together, at most one draft parse for layout, and one parse of the final
//! text, which must keep every protected syntax and comment relationship.
//! Preparing from a site's anchor instead of its name prepares the same
//! text again, which is how a plan is loaded.

use super::compare::{self, Extension, Slot};
use super::compose::{self, Composition, Origin};
use super::policy::{self, Opening};
use super::seam::{self, Attachments, Seam};
use super::{
    Change, Operation, Outcome, PlannedEdit, PreparedText, Rejection, RejectionKind, Unselected,
};
use crate::analysis::{AnalysisError, InputError, Parser};
use crate::navigation::{self, Selector, Syntax};
use crate::source::{PositionError, SourceText};
use crate::{Ast, Diagnostic, NodeId};
use std::path::Path;
use std::sync::Arc;

/// One edit to prepare in a file.
#[derive(Debug, Clone)]
pub(super) struct Request<'a> {
    /// The edit's position in its request.
    pub(super) edit: usize,
    pub(super) operation: Operation,
    pub(super) selector: Selector,
    pub(super) fragment: &'a str,
}

/// Why a file's edits could not be prepared.
#[derive(Debug)]
pub(super) enum Failure {
    /// The original text does not parse (`InputError::unparsable`).
    Original(InputError),
    /// A selector's position addresses no position in the file.
    Position(PositionError, Selector),
    Unselected {
        edit: usize,
        query: Selector,
        outcome: Box<navigation::ShowOutcome>,
    },
    Rejected(Box<Rejection>),
}

impl Failure {
    /// The failure as an operation reports it, for the file at `path`
    /// named `display` in results.
    pub(super) fn into_outcome<T>(
        self,
        path: &Path,
        display: &str,
    ) -> Result<Outcome<T>, AnalysisError> {
        match self {
            Self::Original(error) => Err(error.into()),
            Self::Position(error, selector) => {
                Err(navigation::invalid_position(error, path, &selector).into())
            }
            Self::Unselected {
                edit,
                query,
                outcome,
            } => Ok(Outcome::Unselected(Unselected {
                edit,
                file: Some(display.to_owned()),
                query,
                outcome: *outcome,
            })),
            Self::Rejected(rejection) => Ok(Outcome::Rejected(*rejection)),
        }
    }
}

/// One planned edit while its file is prepared.
struct Planned<'r> {
    request: &'r Request<'r>,
    site: navigation::Declaration,
    opening: Opening,
    seam: Seam,
}

type DeclarationPolicy = fn(
    &Ast<'_>,
    navigation::SiteSyntax,
    &str,
    usize,
) -> Result<(Opening, Seam), policy::Unsupported>;

/// Prepare `requests`, every edit to the file analysis names `name`, whose
/// captured text is `source`; results name the file `display`.
pub(super) fn prepare(
    parser: &Parser,
    name: &str,
    display: &str,
    source: &Arc<SourceText>,
    requests: &[Request<'_>],
) -> Result<PreparedText, Failure> {
    let ast = parser.parse(source.as_str(), name).map_err(|error| {
        Failure::Original(InputError::unparsable(error, source, Path::new(name)))
    })?;
    let syntax = Syntax::new(&ast, Arc::clone(source));
    let reject = |kind, message: String, edit: Option<usize>, at: Option<usize>| {
        Failure::Rejected(Box::new(Rejection {
            gaps: Vec::new(),
            kind,
            message,
            edit,
            file: Some(display.to_owned()),
            position: at.map(|offset| source.position(offset)),
            proposed: None,
        }))
    };
    let mut rename_tokens = None;
    let mut planned = Vec::with_capacity(requests.len());
    for request in requests {
        let unsupported = |message: String| {
            reject(
                RejectionKind::UnsupportedSite,
                message,
                Some(request.edit),
                None,
            )
        };
        let parse_fragment = |what: &str| {
            parser.parse(request.fragment, name).map_err(|error| {
                reject(
                    if crate::parser::exhaustion(&error) {
                        RejectionKind::ResourceLimit
                    } else {
                        RejectionKind::Syntax
                    },
                    format!("invalid {what}: {error}"),
                    Some(request.edit),
                    None,
                )
            })
        };
        let select = || {
            let catalog = syntax.catalog();
            let selection = catalog
                .select(&request.selector)
                .map_err(|error| Failure::Position(error, request.selector.clone()))?;
            let Some(selected) = selection.single() else {
                return Err(Failure::Unselected {
                    edit: request.edit,
                    query: request.selector.clone(),
                    outcome: Box::new(navigation::outcome(display, catalog, &selection)),
                });
            };
            let site = catalog.selected(selected, display).declaration;
            // A batch is prepared again from each site's anchor, which must
            // select the site alone, whether a record or a statement site.
            if catalog
                .select(&Selector::At(site.anchor))
                .map(|selection| selection.single())
                != Ok(Some(selected))
            {
                return Err(reject(
                    RejectionKind::UnsupportedSite,
                    "this site's anchor also selects another declaration, so the edit could not be prepared again from it".into(),
                    Some(request.edit),
                    Some(source.offset(site.anchor).expect("a site anchor belongs to its source")),
                ));
            }
            Ok((site, syntax.site(selected)))
        };
        // The declaration policies share selection, replay checks and the
        // enclosing-statement remedy. File operations and reference tokens
        // deliberately have no dependency on the declaration catalog.
        let declaration = |verb: &str, plan: DeclarationPolicy| {
            let (site, selected) = select()?;
            let (opening, seam) =
                plan(&ast, selected, request.fragment, request.edit).map_err(|error| {
                    reject(
                        RejectionKind::UnsupportedSite,
                        format!(
                            "{} cannot {verb}: {}{}",
                            site.label,
                            error.reason,
                            remedy(&syntax, source, error.enclosing)
                        ),
                        Some(request.edit),
                        Some(
                            source
                                .offset(site.anchor)
                                .expect("a site anchor belongs to its source"),
                        ),
                    )
                })?;
            Ok::<_, Failure>((site, opening, seam))
        };
        let (site, opening, seam) = match request.operation {
            Operation::ReplaceBody => declaration("have its body replaced", policy::replace_body)?,
            Operation::InsertAfter => {
                declaration("have statements inserted after it", policy::insert_after)?
            }
            Operation::ReplaceText => {
                let (site, selected) = select()?;
                let node = selected.designation;
                let range = ast.token_span(node);
                let (opening, seam) = super::text::plan(
                    source,
                    node,
                    range,
                    &site.label,
                    request.fragment,
                    request.edit,
                )
                .map_err(|(kind, message)| {
                    reject(kind, message, Some(request.edit), Some(range.start))
                })?;
                (site, opening, seam)
            }
            Operation::DeleteDeclaration => declaration("be deleted", policy::delete_declaration)?,
            Operation::ReplaceDeclaration => {
                declaration("be replaced as a declaration", policy::replace_declaration)?
            }
            Operation::InsertImports => {
                super::imports::insert(&ast, source, request).map_err(unsupported)?
            }
            Operation::MoveDeclaration | Operation::MoveForward => {
                declaration("be moved", policy::move_declaration)?
            }
            Operation::RenameBinding | Operation::Repoint | Operation::RemoveReexport => {
                super::imports::repoint(&ast, source, request).map_err(unsupported)?
            }
            Operation::AddImport | Operation::RemoveImport => {
                let fragment = parse_fragment("import fragment")?;
                super::imports::plan(&syntax, source, request, &fragment).map_err(unsupported)?
            }
            Operation::ReceiveDeclaration => {
                let fragment = parse_fragment("moved declaration")?;
                super::transfer::receive(&ast, source, &fragment, request.edit, requests)
                    .map_err(unsupported)?
            }
            Operation::RenameSymbol => rename_tokens
                .get_or_insert_with(|| super::rename::Tokens::collect(&ast))
                .plan(&ast, source, request)
                .map_err(unsupported)?,
            Operation::InsertMember | Operation::DeleteMember | Operation::ReplaceMember => {
                let (site, selected) = select()?;
                let (opening, seam) = super::members::plan(parser, &ast, selected, name, request)
                    .map_err(|(kind, message)| {
                    reject(
                        kind,
                        message,
                        Some(request.edit),
                        Some(ast.token_span(selected.node).start),
                    )
                })?;
                (site, opening, seam)
            }
        };
        planned.push(Planned {
            request,
            site,
            opening,
            seam,
        });
    }
    seam::finish_cuts(
        source,
        planned
            .iter_mut()
            .filter(|p| {
                matches!(p.opening, Opening::Imports { .. }) && p.request.fragment.is_empty()
            })
            .map(|p| &mut p.seam),
    );
    let attachments = Attachments::record(&ast, source);
    let seams: Vec<Seam> = planned.iter().map(|planned| planned.seam.clone()).collect();
    let changes: Vec<compose::Change> = seams
        .iter()
        .flat_map(|seam| seam.changes().cloned())
        .collect();
    let draft = Composition::new(source.as_str(), changes.clone()).map_err(|conflict| {
        reject(
            RejectionKind::Conflict,
            format!(
                "edits {} and {} conflict: {}; prepare the edits separately or replace their enclosing declaration",
                conflict.first + 1,
                conflict.second + 1,
                conflict.reason
            ),
            Some(conflict.second),
            Some(conflict.at.start),
        )
    })?;
    let check = |composition: &Composition, tree: &Ast<'_>| -> Result<PreparedText, Failure> {
        let layers = validation_layers(&ast, &planned);
        let verify = |layer: &[&Planned], composition: &Composition, tree: &Ast<'_>| {
            validate(&ast, source, &attachments, layer, composition, tree)
                .map_err(|(kind, message, edit, at)| reject(kind, message, edit, Some(at)))
        };
        verify(&layers[0], composition, tree)?;
        for (depth, layer) in layers.iter().enumerate().skip(1) {
            let changes = composition
                .regions()
                .iter()
                .filter(|region| {
                    layers[depth..]
                        .iter()
                        .flatten()
                        .any(|p| p.request.edit == region.change.edit)
                })
                .map(|region| region.change.clone())
                .collect();
            let local = Composition::ordered(source.as_str(), changes);
            let inner = parse(parser, name, &local, source, display)?;
            verify(layer, &local, &inner)?;
        }
        Ok(proposal(name, display, source, &planned, composition))
    };
    fn parse<'c>(
        parser: &Parser,
        name: &str,
        composition: &'c Composition,
        source: &SourceText,
        display: &str,
    ) -> Result<Ast<'c>, Failure> {
        parser
            .parse(composition.text(), name)
            .map_err(|error| candidate_failure(error, composition, source, display))
    }
    let parse = |composition| parse(parser, name, composition, source, display);
    if !seam::needs_draft(&seams) {
        return check(&draft, &parse(&draft)?);
    }
    let draft_tree = parse(&draft)?;
    let settled = seam::settle(&draft, &draft_tree, &seams);
    if settled == changes {
        return check(&draft, &draft_tree);
    }
    drop(draft_tree);
    let composition =
        Composition::new(source.as_str(), settled).expect("settling keeps every change's span");
    check(&composition, &parse(&composition)?)
}

/// The remedy a refusal names for `enclosing`, the innermost statement in a
/// statement list around a refused function or arrow function
/// (`policy::Unsupported::enclosing`): the position of its first token,
/// when `--at` there selects one site, which designates that statement;
/// otherwise nothing.
fn remedy(syntax: &Syntax<'_, '_>, source: &SourceText, enclosing: Option<NodeId>) -> String {
    let Some(statement) = enclosing else {
        return String::new();
    };
    let at = source.position(syntax.ast().first_token_span(statement).start);
    match syntax
        .catalog()
        .select(&Selector::At(at))
        .expect("a token's start is a position in its file")
        .single()
    {
        Some(selected) if syntax.site(selected).designation == statement => format!(
            "; to insert after the enclosing statement, select it with --at {}:{}",
            at.line, at.column
        ),
        Some(_) | None => String::new(),
    }
}

/// Comparison stops at a declaration opened by replace_text. Check
/// edits inside it again without that permission, so an edit of a class
/// cannot hide a change that escapes one of its methods. Edits of the same
/// declaration share one permission. Ordinary batches need only one pass.
fn validation_layers<'p>(ast: &Ast<'_>, planned: &'p [Planned<'p>]) -> Vec<Vec<&'p Planned<'p>>> {
    let opened: std::collections::HashSet<_> = planned
        .iter()
        .filter_map(|p| match p.opening {
            Opening::Text { node } => Some(node),
            _ => None,
        })
        .collect();
    let mut layers = vec![Vec::new()];
    for edit in planned {
        let depth = opened
            .iter()
            .filter(|&&outer| {
                let node = edit.opening.node();
                if node == outer {
                    return !matches!(edit.opening, Opening::Text { .. });
                }
                let (a, b) = (ast.token_span(outer), ast.token_span(node));
                a != b && a.start <= b.start && b.end <= a.end
            })
            .count();
        if layers.len() <= depth {
            layers.resize_with(depth + 1, Vec::new);
        }
        layers[depth].push(edit);
    }
    layers
}

/// Run every check of the final text: protected syntax corresponds, each
/// slot's fill is what its operation allows, and comments keep governing
/// what they governed. A failure names its kind, message, edit, and
/// original offset.
fn validate(
    ast: &Ast<'_>,
    source: &SourceText,
    attachments: &Attachments,
    planned: &[&Planned<'_>],
    composition: &Composition,
    tree: &Ast<'_>,
) -> Result<(), (RejectionKind, String, Option<usize>, usize)> {
    let slots: Vec<Slot> = planned
        .iter()
        .map(|planned| {
            let region = match planned.opening {
                Opening::Text { node } => compare::declaration_region(ast, node, composition)
                    .ok_or_else(|| {
                        (
                            RejectionKind::Conflict,
                            "another edit crosses the selected declaration".into(),
                            Some(planned.request.edit),
                            ast.token_span(node).start,
                        )
                    })?,
                Opening::Declaration { owner, index, .. } => {
                    let mut region = planned.seam.fill_region(composition);
                    // A modifier insertion fills the slot together with the
                    // original statement, whose syntax and name must still match.
                    if planned.seam.changes().any(|c| c.span.start == c.span.end) {
                        let statement = crate::syntax::ids(ast.node(owner), "statements")[index];
                        region.end = composition
                            .map(ast.token_span(statement).end, compose::Side::Before)
                            .ok_or_else(|| {
                                (
                                    RejectionKind::Conflict,
                                    "another edit crosses the declaration".to_string(),
                                    Some(planned.request.edit),
                                    region.start,
                                )
                            })?;
                    }
                    region
                }
                _ => planned.seam.fill_region(composition),
            };
            Ok(planned.opening.slot(region))
        })
        .collect::<Result<_, _>>()?;
    let extensions: Vec<Extension> = planned
        .iter()
        .filter_map(|planned| planned.seam.extension(composition))
        .collect();
    // The inserted separator extends a protected item. Replacing that
    // item as well would give two edits ownership of its terminator.
    for extension in &extensions {
        if let Some(edit) = planned.iter().find(|p| {
            matches!(p.opening,Opening::Item{owner,field,index,remove:true,..}
            if crate::syntax::ids(ast.node(owner),field)[index]==extension.node)
        }) {
            return Err((RejectionKind::Conflict,"the insertion needs a separator on a member changed by another edit, prepare them separately".into(),
                Some(edit.request.edit),ast.token_span(extension.node).start));
        }
    }
    let fills =
        compare::compare(ast, tree, composition, &slots, &extensions).map_err(|mismatch| {
            // Preserved syntax right after a change usually means the
            // change's last statement continues into it.
            let follows = composition.regions().iter().find(|region| {
                crate::lexer::Lexer::new(composition.text(), region.composed.end)
                    .next()
                    .start
                    == mismatch.composed
            });
            let edit = match (composition.origin(mismatch.composed), follows) {
                (Origin::Changed { region }, _) | (_, Some(region)) => Some(region.change.edit),
                (Origin::Preserved(_), None) => None,
            };
            let hint = if follows.is_some() {
                "; the new code before it may be incomplete or run into it"
            } else {
                ""
            };
            (
                RejectionKind::Boundary,
                format!(
                    "the edit would change syntax it must preserve: {}{hint}",
                    mismatch.message
                ),
                edit,
                mismatch.original,
            )
        })?;
    for (planned, fill) in planned.iter().zip(&fills) {
        planned.opening.accepts(tree, fill).map_err(|message| {
            (
                RejectionKind::Boundary,
                message,
                Some(planned.request.edit),
                source
                    .offset(planned.site.anchor)
                    .expect("an anchor is a position in its file"),
            )
        })?;
    }
    if planned
        .iter()
        .any(|p| p.request.operation == Operation::AddImport)
    {
        super::imports::check_bindings(
            tree,
            planned
                .iter()
                .zip(&fills)
                .filter(|(p, _)| p.request.operation == Operation::AddImport)
                .flat_map(|(_, fill)| fill.iter().copied()),
        )
        .map_err(|message| (RejectionKind::Boundary, message, None, 0))?;
    }
    attachments
        .verify(ast, source, composition, tree)
        .map_err(|violation| {
            (
                RejectionKind::Attachment,
                violation.message,
                violation.edit,
                violation.original,
            )
        })
}

/// The rejection of a final text that does not parse: a resource limit or
/// a syntax error, located in the proposed text and, where the error lies
/// in preserved text, in the original.
fn candidate_failure(
    error: Diagnostic,
    composition: &Composition,
    source: &SourceText,
    display: &str,
) -> Failure {
    let proposed = SourceText::new(composition.text().to_owned());
    let at = error.span.start.min(composition.text().len());
    let position = proposed.position(at);
    let line = proposed.line_index(at);
    let line_end = if line + 1 < proposed.line_count() {
        proposed.line_start(line + 1)
    } else {
        composition.text().len()
    };
    let line_text = composition.text()[proposed.line_start(line)..line_end]
        .trim_end_matches(crate::lexer::line_break)
        .to_owned();
    let (edit, original) = match composition.origin(at) {
        Origin::Changed { region, .. } => (Some(region.change.edit), None),
        Origin::Preserved(offset) => (None, Some(source.position(offset))),
    };
    let (kind, message) = if crate::parser::exhaustion(&error) {
        (
            RejectionKind::ResourceLimit,
            format!(
                "the proposed file exceeds the parser's nesting budget: {}",
                error.message
            ),
        )
    } else {
        (
            RejectionKind::Syntax,
            format!("the proposed file does not parse: {}", error.message),
        )
    };
    Failure::Rejected(Box::new(Rejection {
        gaps: Vec::new(),
        kind,
        message,
        edit,
        file: Some(display.to_owned()),
        position: original,
        proposed: Some((position, line_text)),
    }))
}

/// The text proposal of a validated composition.
fn proposal(
    name: &str,
    display: &str,
    source: &SourceText,
    planned: &[Planned<'_>],
    composition: &Composition,
) -> PreparedText {
    PreparedText {
        path: name.into(),
        display: display.to_owned(),
        original: source.as_str().to_owned(),
        proposed: composition.text().to_owned(),
        edits: planned
            .iter()
            .map(|planned| PlannedEdit {
                index: planned.request.edit,
                operation: planned.request.operation,
                site: planned.site.clone(),
                fragment: planned.request.fragment.to_owned(),
                changes: composition
                    .regions()
                    .iter()
                    .filter(|region| region.change.edit == planned.request.edit)
                    .map(|region| Change {
                        span: region.change.span,
                        start: source.position(region.change.span.start),
                        end: source.position(region.change.span.end),
                        text: region.change.text.clone(),
                    })
                    .collect(),
            })
            .collect(),
    }
}
