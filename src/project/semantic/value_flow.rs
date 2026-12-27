//! Runtime root mapping and answer assembly. Syntax classification, lexical
//! identity and catalog enumeration remain with their existing owners.
// Answers must not depend on hash order (docs/value-flow-determinism-evidence.md):
// each `for` over a hash container is allowed in place with the reason its order
// cannot reach created nodes, edges, effects, queued work or the answer.
#![deny(clippy::iter_over_hash_type, clippy::disallowed_methods)]
pub(super) mod call_paths;
mod edges;
mod facts;
mod graph;
mod nodes;
mod search;
mod solve;
mod value_set;
use super::{
    CheckerInputs,
    source::{DeclarationKind, SelectedSyntax, Source},
};
use crate::analysis::{AnalysisError, QueryError, QueryErrorKind};
use crate::project::{
    Project,
    binding::{OccurrenceTarget, SymbolId},
    references,
    sources::FileId,
};
use crate::references::NamedLocation;
use crate::resources::Control;
use crate::types::{SelectionFailure, TypeAnchor, TypeCandidate, TypeQuery, TypeQuestion};
use crate::value_flow::*;
use crate::{Span, syntax_kind::SyntaxKind as K};
use std::collections::HashSet;

struct Selected {
    file: FileId,
    span: Span,
    symbols: Vec<SymbolId>,
    question: TypeQuestion,
    type_only: bool,
    /// Ambient syntax: external code supplies the selected value.
    ambient: bool,
    slot: Slot,
    returns: Returns,
    /// The selection is a name, by the selection owner's row: a member
    /// declaration's name selects its field (`Facts::declared_members`), a
    /// binding's name answers as a read of it (`Facts::select_denoted`). An
    /// expression that merely starts with a name (`En.Num`, `KA.m()`,
    /// `X["A"]`) answers as itself.
    name: bool,
}
/// The runtime slot a selection without `--returns` addresses (design:
/// Selection and roots).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Slot {
    /// The bindings its lexical symbols name, else the selected expression.
    Value,
    /// A constructor declaration is its containing class object.
    Class { file: FileId, span: Span },
    /// An admitted object-literal property's readable value.
    Field,
    /// A form deferred beyond this delivery.
    Deferred,
}
/// What `--returns` addresses for a selection (design: Selection and roots).
/// The shared selector forms declaration selections, so function expressions
/// and arrows, which it never selects, are not addressable in V1.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Returns {
    /// A function or admitted method: the return slot of that declaration.
    Function { file: FileId, span: Span },
    /// A class or constructor selects the existing new-expression results.
    Class { file: FileId, span: Span },
    /// A method, getter, constructor or class outside the admitted boundary.
    Deferred,
    /// A setter has no return value.
    Setter,
    /// Not a callable declaration, including bindings that hold functions.
    Refused,
}
enum Selection {
    One(Selected),
    Other(SelectionFailure),
}

/// Bulk storage belongs to one attempt, including a failed collection or
/// solve. It contains no project borrows and never travels in an answer.
#[derive(Default)]
pub(in crate::project) struct State {
    solver: Option<solve::Solver>,
    facts: facts::Facts,
}

#[cfg(debug_assertions)]
impl Drop for State {
    fn drop(&mut self) {
        if self.solver.is_some() && !self.facts.graph.values.is_empty() {
            if let Some(wait) = crate::project::BEFORE_FLOW_DROP.take() {
                wait();
            }
        }
    }
}

pub(super) fn search(
    project: &Project,
    request: ValueFlowRequest,
    source: &mut Source<'_, '_>,
    control: &Control,
    state: &mut Option<Box<State>>,
) -> Result<ValueFlowAnswer, AnalysisError> {
    let selection = select(project, source, &request.query, control)?;
    // Every document names files relative to the configuration's directory.
    let echo = ValueFlowRequest {
        query: references::type_selection(project, &request.query)?,
        ..request
    };
    let selected = match selection {
        Selection::One(selected) => selected,
        Selection::Other(outcome) => {
            return Ok(ValueFlowAnswer::Unselected(ValueFlowSelection {
                operation: ValueFlowOperation::ValueFlow,
                project: project.config.clone(),
                selection: echo,
                outcome,
            }));
        }
    };
    if selected.type_only {
        return Err(refused(
            project,
            &selected,
            "types have no runtime value; select a runtime declaration or use",
        ));
    }
    match selected.returns {
        _ if !request.returns => {}
        Returns::Refused => {
            return Err(refused(
                project,
                &selected,
                "--returns requires a function, method, accessor or class declaration",
            ));
        }
        Returns::Setter => {
            return Err(refused(
                project,
                &selected,
                "a setter has no return value; --returns requires a function, method, getter or class declaration",
            ));
        }
        Returns::Function { .. } | Returns::Class { .. } | Returns::Deferred => {}
    }
    source.release_syntax(selected.file);
    let (facts, _) = solve_project(project, source, control, state, Some(&selected))?;
    let location = super::location(
        CheckerInputs::from_project(project, Some(control)),
        selected.file,
        selected.span,
    );
    let mut root_site = None;
    let (kind, roots) = match selected.returns {
        // The selected callable's own return slot; a binding's other values
        // are not this declaration's returns.
        Returns::Function { file, span } if request.returns => {
            let functions = declared_functions(facts, &selected, file, span);
            // Row 16: a generator's returns escape at their own `return`;
            // its return slot's `--sinks` reach those exits.
            if request.direction == Direction::Sinks {
                for &function in &functions {
                    let returns = facts.graph.functions[function].returns;
                    for exit in facts.graph.functions[function].return_exits.clone() {
                        facts.graph.edge(
                            returns,
                            exit,
                            Some(graph::node_step(graph::StepName::Escape, exit)),
                        );
                    }
                }
            }
            let roots = functions
                .iter()
                .map(|&function| facts.graph.functions[function].returns)
                .collect::<Vec<_>>();
            ("return", roots)
        }
        Returns::Class { file, span } if request.returns => {
            let roots = facts
                .expressions
                .get(&(file, span))
                .copied()
                .and_then(|origin| {
                    facts
                        .graph
                        .class_root(origin, request.direction == Direction::Sinks)
                })
                .iter()
                .copied()
                .collect();
            ("return", roots)
        }
        _ if request.returns => ("return", Vec::new()),
        _ => {
            let (kind, mut roots, site) = runtime_roots(
                facts,
                &selected,
                control,
                request.direction == Direction::Sinks,
            )?;
            root_site = site;
            if kind == "variable" {
                // A binding with no slot of its own (an import or `import =`
                // alias of an enum member, a namespace field or a JSON value)
                // answers as a read of it (`Facts::select_denoted`, the read every
                // use of the name makes): sources at that read, sinks from its
                // uses' reads, and an unknown at the name in both directions. A
                // selected token with neither is refused below, never answered
                // from an unconnected slot.
                if roots.is_empty()
                    && let Some(selected_read) = facts.selected_denoted.clone()
                {
                    let root = match request.direction {
                        Direction::Sources => selected_read.read,
                        Direction::Sinks => {
                            let root = facts.graph.view(graph::site(
                                "variable",
                                Some("binding"),
                                None,
                                location.clone(),
                            ));
                            // Where its reads go: the read nodes of the
                            // binding's uses, which hold what the solver
                            // computed for each (owner ruling 6, point 2).
                            for read in selected_read.reads {
                                for origin in facts.graph.values[read].clone() {
                                    facts.graph.include(root, origin);
                                }
                                facts.graph.copy_outgoing(read, root);
                            }
                            // An unknown its read reports at the name (an
                            // external owner's read, a listed deferral) is this
                            // answer's unknown too (owner rulings 5 and 6, point
                            // 1): the root reaches a located copy, since a
                            // boundary is a hub the search expands.
                            let (_, unknowns) = search::search(
                                &facts.graph,
                                selected_read.read,
                                Direction::Sources,
                                control,
                            )?;
                            for unknown in unknowns {
                                if unknown.location == location {
                                    let copy = facts.graph.unknown(
                                        unknown.location,
                                        &unknown.reason,
                                        &unknown.message,
                                    );
                                    facts.graph.edge(root, copy, None);
                                }
                            }
                            root
                        }
                    };
                    roots.push(root);
                }
                if roots.is_empty()
                    && let Some(&root) = facts.expressions.get(&(selected.file, selected.span))
                {
                    // A name no fact connects is refused (owner ruling 3, point
                    // 3); an expression keeps its pre-V4d row, even an
                    // unconnected one such as a deleted access (owner ruling 6).
                    if selected.name && selected.symbols.is_empty() && !facts.graph.connected(root)
                    {
                        return Err(refused(
                            project,
                            &selected,
                            "this name has no runtime value of its own to select; select a read of it",
                        ));
                    }
                    roots.push(root);
                }
            }
            (kind, roots)
        }
    };
    let root = match roots.as_slice() {
        // A binding with no examined definition holds what external code
        // supplies at each read (R16), and what project writes store: its
        // selection is the binding and every read's own unknown.
        [binding] if facts.external_reads.contains_key(binding) => {
            let binding = *binding;
            root_site = Some(facts.graph.site(binding));
            let root = facts.graph.view(facts.graph.site(binding));
            let unknowns = facts.external_reads[&binding].clone();
            match request.direction {
                Direction::Sources => {
                    facts.graph.edge(binding, root, None);
                    for unknown in unknowns {
                        let witness = Some(graph::node_step(graph::StepName::Escape, unknown));
                        facts.graph.edge(unknown, root, witness);
                    }
                }
                Direction::Sinks => {
                    // The binding's own relationships, without reporting the
                    // selected binding as its own destination.
                    for origin in facts.graph.values[binding].clone() {
                        facts.graph.include(root, origin);
                    }
                    facts.graph.copy_outgoing(binding, root);
                    for unknown in unknowns {
                        let witness = Some(graph::node_step(graph::StepName::Escape, unknown));
                        facts.graph.edge(root, unknown, witness);
                    }
                }
            }
            root
        }
        [root] => *root,
        [] => {
            // Unsupported runtime selection stays a located unknown, never a
            // successful empty graph. Type-only sites were refused above.
            let root = facts
                .graph
                .view(graph::site(kind, None, None, location.clone()));
            let unknown = if selected.ambient {
                facts.graph.unknown(
                    location.clone(),
                    "external_code",
                    "declared without an examined runtime body; external code supplies its values",
                )
            } else {
                facts.graph.unknown(
                    location.clone(),
                    "unsupported_semantic_form",
                    "selected runtime form is deferred beyond V1",
                )
            };
            facts.graph.edge(unknown, root, None);
            facts.graph.edge(root, unknown, None);
            root
        }
        _ => {
            let role = (kind == "variable").then_some("binding");
            let root = facts
                .graph
                .view(graph::site(kind, role, None, location.clone()));
            for target in roots {
                match request.direction {
                    Direction::Sources => facts.graph.edge(target, root, None),
                    Direction::Sinks => {
                        // The view represents all selected slots' solved values;
                        // receiver witness filtering needs that same union.
                        for origin in facts.graph.values[target].clone() {
                            facts.graph.include(root, origin);
                        }
                        facts.graph.edge(root, target, None);
                    }
                }
            }
            root
        }
    };
    let (results, unknowns) = search::search(&facts.graph, root, request.direction, control)?;
    #[cfg(feature = "solution-digest")]
    graph::digest::report(&facts.graph, project, "at request end")?;
    let outcome = if unknowns.is_empty() {
        Outcome::Complete
    } else {
        Outcome::Partial
    };
    Ok(ValueFlowAnswer::Selected(Box::new(ValueFlowResult {
        operation: ValueFlowOperation::ValueFlow,
        outcome,
        project: project.config.clone(),
        selection: echo,
        root: root_site.unwrap_or_else(|| facts.graph.site(root)),
        results,
        coverage: Coverage {
            universe: Universe {
                files: project
                    .sources
                    .ids()
                    .filter(|&f| project.bindings.reference_file_is_searched(f))
                    .count(),
            },
            // Charter items 2 and 3: the stated coverage assumptions.
            assumptions: ["closed_project", "unmodified_builtins", "source_semantics"]
                .map(String::from)
                .to_vec(),
            status: outcome,
            unknowns,
        },
    })))
}
fn refused(project: &Project, selected: &Selected, message: &str) -> AnalysisError {
    QueryError {
        kind: QueryErrorKind::UnsupportedTarget,
        message: message.into(),
        path: Some(project.sources.get(selected.file).path.clone()),
        position: Some(
            project
                .sources
                .get(selected.file)
                .text
                .position(selected.span.start),
        ),
    }
    .into()
}
fn select(
    project: &Project,
    source: &mut Source<'_, '_>,
    query: &TypeQuery,
    control: &Control,
) -> Result<Selection, AnalysisError> {
    match query {
        TypeQuery::At { file, position } => {
            let file_id = project.searched_file(file)?;
            let offset = project
                .sources
                .get(file_id)
                .text
                .offset(*position)
                .map_err(|e| QueryError::invalid_position(e, file, Some(*position)))?;
            Ok(match at(project, source, file_id, offset)? {
                Some(selected) => Selection::One(selected),
                None => Selection::Other(SelectionFailure::NotFound {
                    candidates: Vec::new(),
                    member: None,
                }),
            })
        }
        TypeQuery::Name { name, file } => {
            let only = file
                .as_deref()
                .map(|f| project.searched_file(f))
                .transpose()?;
            let mut selected = Vec::new();
            let mut identities = HashSet::new();
            for site in project.declaration_name_sites(name, only)? {
                control.check().map_err(super::resource_failure)?;
                let candidate = site.candidate();
                let offset = project
                    .sources
                    .get(site.file)
                    .text
                    .offset(candidate.anchor)
                    .map_err(|_| {
                        super::internal("catalog anchor no longer addresses captured text")
                    })?;
                let seed = at(project, source, site.file, offset)?
                    .ok_or_else(|| super::internal("catalog anchor has no syntax role"))?;
                // Member declarations have native binder identities but no lexical
                // occurrence identity. Reuse the raw binding association, not
                // checker selection or type-based member resolution.
                let bound = if seed.symbols.is_empty() {
                    match source.select(site.file, offset)? {
                        Some(
                            SelectedSyntax::Declaration { declaration, .. }
                            | SelectedSyntax::Member { declaration, .. }
                            | SelectedSyntax::ShorthandProperty { declaration, .. },
                        ) => Some(
                            source
                                .raw_symbol_of_declaration(declaration)
                                .map_err(AnalysisError::from)?,
                        ),
                        _ => None,
                    }
                } else {
                    None
                };
                let fallback =
                    (seed.symbols.is_empty() && bound.is_none()).then_some((site.file, seed.span));
                if identities.insert((seed.symbols.clone(), bound, seed.question, fallback)) {
                    let mut declarations = Vec::new();
                    if let Some(bound) = bound {
                        let name = candidate.key.as_ref().ok_or_else(|| {
                            super::internal("member catalog entry has no exact key")
                        })?;
                        for declaration in source.bindings().declarations(bound) {
                            declarations.push(NamedLocation {
                                name: name.clone(),
                                location: super::location(
                                    CheckerInputs::from_project(project, Some(control)),
                                    declaration.file,
                                    declaration.anchor,
                                ),
                            });
                        }
                        declarations.sort_by(|a, b| a.location.cmp(&b.location));
                        declarations.dedup();
                    }
                    selected.push((seed, candidate.selector, declarations));
                }
                source.release_syntax(site.file);
            }
            Ok(match selected.len() {
                0 => Selection::Other(SelectionFailure::NotFound {
                    candidates: Vec::new(),
                    member: None,
                }),
                1 => Selection::One(selected.remove(0).0),
                _ => {
                    let candidates = selected
                        .drain(..)
                        .map(|(selected, selector, mut declarations)| {
                            let location = super::location(
                                CheckerInputs::from_project(project, Some(control)),
                                selected.file,
                                selected.span,
                            );
                            for &symbol in &selected.symbols {
                                for site in project.bindings.index.sites(symbol) {
                                    declarations.push(NamedLocation {
                                        name: site.name.to_string(),
                                        location: super::location(
                                            CheckerInputs::from_project(project, Some(control)),
                                            site.file,
                                            site.span,
                                        ),
                                    });
                                }
                            }
                            TypeCandidate {
                                selector,
                                file: location.file.clone(),
                                question: selected.question,
                                declarations,
                                anchor: Some(TypeAnchor {
                                    file: location.file,
                                    line: location.start.line,
                                    column: location.start.column,
                                }),
                                named: None,
                            }
                        })
                        .collect();
                    Selection::Other(SelectionFailure::Ambiguous { candidates })
                }
            })
        }
    }
}
fn at(
    project: &Project,
    source: &mut Source<'_, '_>,
    file: FileId,
    offset: usize,
) -> Result<Option<Selected>, AnalysisError> {
    let Some(selected) = source.select(file, offset)? else {
        return Ok(None);
    };
    let alias = matches!(selected, SelectedSyntax::Alias { .. });
    // The selection owner's row decides whether the selection is a name
    // (design: Selection and roots): a declaration, alias or unclassified
    // name token. Every expression the selector chose, an identifier read,
    // a property-access name, an element access's `]`, a call's `)` and
    // `new` included, keeps its pre-V4d row: the binding its lexical
    // meaning resolves to, else that expression's own value, never what a
    // name in it denotes (owner rulings 5 and 6).
    let name = matches!(
        selected,
        SelectedSyntax::Declaration { .. }
            | SelectedSyntax::Alias { .. }
            | SelectedSyntax::Pending { .. }
    );
    // A token the selector does not classify (a namespace declaration's
    // name, an entity name's head) answers as a read of what the binder
    // links it to, when it links one (below).
    let pending = matches!(selected, SelectedSyntax::Pending { .. });
    let declaration = match &selected {
        SelectedSyntax::Declaration { declaration, .. }
        | SelectedSyntax::Member { declaration, .. }
        | SelectedSyntax::ShorthandProperty { declaration, .. }
        | SelectedSyntax::ComputedName { declaration, .. } => Some(*declaration),
        _ => None,
    };
    let mut slot = Slot::Value;
    let (mut span, mut question, mut type_only) = match selected {
        SelectedSyntax::Declaration {
            anchor,
            kind,
            declaration,
        } => {
            // `Source::select` gives a shorthand its own role; should one
            // arrive here, it still names its field, never the lexical read.
            if matches!(
                source
                    .declaration_kind(declaration)
                    .map_err(AnalysisError::from)?,
                K::PropertyAssignment | K::ShorthandPropertyAssignment
            ) {
                slot = Slot::Field;
            }
            let type_only = matches!(
                kind,
                DeclarationKind::TypeAlias
                    | DeclarationKind::Interface
                    | DeclarationKind::TypeParameter
            );
            let question = if matches!(
                kind,
                DeclarationKind::Variable | DeclarationKind::Function | DeclarationKind::EnumMember
            ) {
                TypeQuestion::Value
            } else {
                TypeQuestion::Declared
            };
            (anchor, question, type_only)
        }
        SelectedSyntax::Alias {
            token, type_only, ..
        } => (
            token,
            if type_only {
                TypeQuestion::Declared
            } else {
                TypeQuestion::Value
            },
            type_only,
        ),
        SelectedSyntax::Member { anchor, .. } => {
            slot = Slot::Deferred;
            (anchor, TypeQuestion::Value, false)
        }
        SelectedSyntax::ShorthandProperty { anchor, .. } => {
            slot = Slot::Field;
            (anchor, TypeQuestion::Value, false)
        }
        // The facts key a computed data member's field by its whole name, as
        // they key a direct member's by its token. Other members are deferred.
        SelectedSyntax::ComputedName { name, declaration } => {
            slot = match source
                .declaration_kind(declaration)
                .map_err(AnalysisError::from)?
            {
                K::PropertyAssignment => Slot::Field,
                _ => Slot::Deferred,
            };
            (name, TypeQuestion::Value, false)
        }
        SelectedSyntax::Type(expression) => {
            let text = &project.sources.get(file).text;
            (
                Span {
                    start: text
                        .offset(expression.location.start)
                        .map_err(|_| super::internal("captured type start"))?,
                    end: text
                        .offset(expression.location.end)
                        .map_err(|_| super::internal("captured type end"))?,
                },
                TypeQuestion::Type,
                true,
            )
        }
        SelectedSyntax::Expression(expression) | SelectedSyntax::ValueAt(expression) => {
            let text = &project.sources.get(file).text;
            (
                Span {
                    start: text
                        .offset(expression.location.start)
                        .map_err(|_| super::internal("captured expression start"))?,
                    end: text
                        .offset(expression.location.end)
                        .map_err(|_| super::internal("captured expression end"))?,
                },
                TypeQuestion::Expression,
                false,
            )
        }
        SelectedSyntax::PendingValue { root, .. } => {
            slot = Slot::Deferred;
            (root.span(), TypeQuestion::Value, false)
        }
        SelectedSyntax::Pending { token } | SelectedSyntax::UnsupportedTarget { token } => {
            slot = Slot::Deferred;
            (token, TypeQuestion::Expression, false)
        }
    };
    let returns = match declaration {
        Some(mut declaration) => {
            // Type erasure leaves a method overload at the implementation's
            // actual field/return. Resolve its binder identity, never its name
            // or a checker type; an abstract-only signature has no body.
            let signature = {
                let (ast, _) = source.captured_syntax(declaration.file)?;
                ast.node(declaration.node).syntax_kind == K::MethodDeclaration
                    && crate::syntax::id(ast.node(declaration.node), "body").is_none()
            };
            if signature {
                let symbol = source
                    .raw_symbol_of_declaration(declaration)
                    .map_err(AnalysisError::from)?;
                for bound in source.bindings().declarations(symbol) {
                    let candidate = source
                        .declaration_identity(bound)
                        .map_err(AnalysisError::from)?;
                    let (ast, parents) = source.captured_syntax(candidate.file)?;
                    if facts::ordinary_method(ast, parents, candidate.node) {
                        let name = crate::syntax::id(ast.node(candidate.node), "name")
                            .ok_or_else(|| super::internal("method implementation lacks a name"))?;
                        span = ast.token_span(name);
                        declaration = candidate;
                        break;
                    }
                }
            }
            let (ast, parents) = source.captured_syntax(declaration.file)?;
            let returns = match ast.node(declaration.node).syntax_kind {
                K::PropertyDeclaration if facts::ordinary_field(ast, parents, declaration.node) => {
                    slot = Slot::Field;
                    Returns::Refused
                }
                K::Parameter
                    if parents[declaration.node.index()].is_some_and(|parent| {
                        crate::syntax::is_parameter_property_declaration(
                            ast,
                            ast.node(declaration.node),
                            ast.node(parent),
                        )
                    }) =>
                {
                    slot = Slot::Field;
                    Returns::Refused
                }
                K::MethodDeclaration if facts::ordinary_method(ast, parents, declaration.node) => {
                    slot = Slot::Field;
                    Returns::Function {
                        file: declaration.file,
                        span: ast.token_span(declaration.node),
                    }
                }
                K::FunctionDeclaration => Returns::Function {
                    file: declaration.file,
                    span: ast.token_span(declaration.node),
                },
                K::GetAccessor | K::SetAccessor
                    if facts::ordinary_accessor(ast, parents, declaration.node) =>
                {
                    slot = Slot::Field;
                    if ast.node(declaration.node).syntax_kind == K::SetAccessor {
                        Returns::Setter
                    } else {
                        Returns::Function {
                            file: declaration.file,
                            span: ast.token_span(declaration.node),
                        }
                    }
                }
                K::ClassDeclaration | K::ClassExpression
                    if facts::admitted_class(ast, declaration.node) =>
                {
                    Returns::Class {
                        file: declaration.file,
                        span: ast.token_span(declaration.node),
                    }
                }
                K::Constructor
                    if parents[declaration.node.index()]
                        .is_some_and(|class| facts::admitted_class(ast, class)) =>
                {
                    let class =
                        parents[declaration.node.index()].expect("admitted containing class");
                    let span = ast.token_span(class);
                    slot = Slot::Class {
                        file: declaration.file,
                        span,
                    };
                    Returns::Class {
                        file: declaration.file,
                        span,
                    }
                }
                K::MethodDeclaration
                | K::GetAccessor
                | K::Constructor
                | K::ClassDeclaration
                | K::ClassExpression => Returns::Deferred,
                K::SetAccessor => Returns::Setter,
                _ => Returns::Refused,
            };
            if declaration.file != file {
                source.release_syntax(declaration.file);
            }
            returns
        }
        None => Returns::Refused,
    };
    let (ast, parents) = source.captured_syntax(file)?;
    // Source owns token classification; the facts owner's erasure decides
    // whether the selected token runs, as it does for every examined node.
    let mut ambient = false;
    if let Some(id) = ast
        .walk()
        .filter(|&id| {
            let span = ast.token_span(id);
            span.start <= offset && offset < span.end
        })
        .min_by_key(|&id| {
            let span = ast.token_span(id);
            span.end - span.start
        })
    {
        match facts::erasure_at(ast, parents, id) {
            Some(facts::Erasure::Type) => type_only = true,
            Some(facts::Erasure::Ambient) => ambient = true,
            Some(facts::Erasure::Signature) | None => {}
        }
    }
    // A member's identity is its own declaration, not the lexical binding a
    // shorthand's token also reads.
    let symbols = if slot != Slot::Field && span.start <= offset && offset < span.end {
        match project
            .bindings
            .index
            .occurrence_at(file, offset)
            .map(|o| o.target)
        {
            Some(OccurrenceTarget::Symbols(symbols)) => symbols.to_vec(),
            Some(OccurrenceTarget::Missing(import)) => {
                return Err(references::missing_target(project, file, offset, import));
            }
            Some(
                OccurrenceTarget::Unsearched
                | OccurrenceTarget::NotReference(_)
                | OccurrenceTarget::Unresolved(_),
            )
            | None => Vec::new(),
        }
    } else {
        Vec::new()
    };
    if pending && slot == Slot::Deferred && !type_only && !symbols.is_empty() {
        slot = Slot::Value;
    }
    if alias && !type_only && !symbols.is_empty() {
        // The occurrence index already resolves the alias. Ask the shared
        // syntax selector about its actual declarations; never infer runtime
        // existence from a checker type or from the imported spelling.
        let mut runtime = false;
        for symbol in &symbols {
            for site in project.bindings.index.sites(*symbol) {
                runtime |= !matches!(
                    source.select(site.file, site.span.start)?,
                    Some(SelectedSyntax::Declaration {
                        kind: DeclarationKind::TypeAlias
                            | DeclarationKind::Interface
                            | DeclarationKind::TypeParameter,
                        ..
                    }) | Some(SelectedSyntax::Type(_))
                );
                if site.file != file {
                    source.release_syntax(site.file);
                }
            }
        }
        type_only = !runtime;
        if type_only {
            question = TypeQuestion::Declared;
        }
    }
    Ok(Some(Selected {
        file,
        span,
        symbols,
        question,
        type_only,
        ambient,
        slot,
        returns,
        name,
    }))
}

/// A single request owns one graph, regardless of how many paths it asks for.
fn solve_project<'a>(
    project: &Project,
    source: &mut Source<'_, '_>,
    control: &Control,
    state: &'a mut Option<Box<State>>,
    selected: Option<&Selected>,
) -> Result<(&'a mut facts::Facts, &'a solve::Solver), AnalysisError> {
    // Selection borrows only captured syntax. Facts own their data and release
    // each file; no semantic state is published or retained across requests.
    let State { solver, facts } = state.insert(Box::default()).as_mut();
    facts.populate(
        project,
        source,
        control,
        selected.map(|s| (s.file, s.span)),
        // Ambient syntax emits nothing: its name keeps the external
        // fallback below in both directions.
        selected.is_some_and(|s| s.name && !s.ambient),
    )?;
    // Memory other threads' arenas hold free goes back before solving grows
    // the graph on this thread (`crate::allocator`).
    crate::allocator::release_free_memory();
    solve::solve(&mut facts.graph, control, solver)?;
    #[cfg(feature = "solution-digest")]
    graph::digest::report(&facts.graph, project, "after solve")?;

    Ok((facts, solver.as_ref().expect("solved graph")))
}

/// A declaration names its stored value. In particular, a shorthand names
/// the field, independent of the lexical binding read by its initializer.
/// Namespace and enum exports name the field the emit stores on the owner.
fn runtime_roots(
    facts: &mut facts::Facts,
    selected: &Selected,
    control: &Control,
    sinks: bool,
) -> Result<(&'static str, Vec<graph::Id>, Option<Site>), AnalysisError> {
    let key = &(selected.file, selected.span);
    let property = match selected.slot {
        Slot::Class { file, span } => {
            return Ok((
                "class",
                facts
                    .expressions
                    .get(&(file, span))
                    .iter()
                    .map(|&&id| id)
                    .collect(),
                None,
            ));
        }
        Slot::Deferred => None,
        Slot::Field => facts.members.get(key),
        Slot::Value if selected.name && facts.declared_members.contains_key(key) => {
            facts.declared_members.get(key)
        }
        Slot::Value => {
            return Ok((
                "variable",
                selected
                    .symbols
                    .iter()
                    .filter_map(|s| facts.bindings.get(s).copied())
                    .collect(),
                None,
            ));
        }
    };
    if let Some(property) = property {
        let (root, site) = facts.graph.property_root(property, control, sinks)?;
        Ok(("field", vec![root], Some(site)))
    } else {
        Ok(("expression", Vec::new(), None))
    }
}

fn declared_functions(
    facts: &facts::Facts,
    selected: &Selected,
    file: FileId,
    span: Span,
) -> Vec<usize> {
    let mut functions: Vec<_> = facts
        .expressions
        .get(&(file, span))
        .and_then(|&node| facts.graph.functions.iter().position(|f| f.origin == node))
        .iter()
        .copied()
        .collect();
    if functions.is_empty() {
        // An overload signature: TS type erasure binds its calls to
        // the implementation its symbol declares.
        for symbol in &selected.symbols {
            if let Some(declared) = facts
                .bindings
                .get(symbol)
                .and_then(|slot| facts.declared.get(slot))
            {
                functions.extend_from_slice(declared);
            }
        }
        functions.sort_unstable();
        functions.dedup();
    }

    functions
}
