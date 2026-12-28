//! TypeScript's updateImportsInOtherFiles, also used to bypass a barrel.
//! Reference search owns the sites. The captured requests tell which route
//! to a declaration a site took. Only that route changes.
mod delete;
mod dynamic;
mod lists;
mod mocks;
mod moves;
mod rename;
use super::*;
use crate::analysis::{InputError, InputErrorKind, Parser, SemanticError, SemanticResourceReason};
use crate::editing::{
    EditNotice, Operation, OtherBindings,
    imports::{Form, List, Spec, Style},
};
use crate::project::binding::{SymbolId, inputs::BindingFiles};
use crate::project::program::{
    specifier_environment::SpecifierInputError,
    specifiers::{ImportingFile, WrittenImport, edit_specifiers},
};
use crate::references::{ReferenceAnswer, ReferenceGroup, ReferenceQuery, ReferenceRequest, Role};
use crate::source::SourcePosition;
use crate::syntax::{self, id, ids};
use crate::syntax_kind::SyntaxKind as K;
use crate::{Ast, NodeId, Span};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

const REEXPORT: &str = r#"; try "reexport": true to keep the old importers"#;

enum Failure {
    Analysis(AnalysisError),
    Rejected(Box<crate::editing::Rejection>),
    Refused(String),
    Incomplete(Vec<crate::references::ReferenceGap>),
    Selection(Box<Unselected>),
}
impl From<AnalysisError> for Failure {
    fn from(error: AnalysisError) -> Self {
        Self::Analysis(error)
    }
}
impl From<InputError> for Failure {
    fn from(error: InputError) -> Self {
        Self::Analysis(error.into())
    }
}
impl From<String> for Failure {
    fn from(error: String) -> Self {
        Self::Refused(error)
    }
}
type Result<T> = std::result::Result<T, Failure>;

/// A route is one public name. Another name of the same declaration can
/// remain in the old module.
struct Route {
    old: FileId,
    exported: String,
    group: ReferenceGroup,
    remove: Option<usize>,
    sites: BTreeMap<FileId, BTreeSet<usize>>,
    changed: BTreeSet<FileId>,
    proof: Proof,
}

impl Route {
    /// A site has to name this export through this module. Another
    /// public path to the same declaration stays intact.
    fn matches(&self, file: FileId, at: usize, module: FileId, name: &str) -> bool {
        self.old == module
            && self.exported == name
            && self.sites.get(&file).is_some_and(|s| s.contains(&at))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) struct RepointCheck {
    proofs: Vec<Proof>,
    deletion: Option<delete::Deletion>,
    renames: Vec<rename::Rename>,
    moved: Option<moves::MoveCheck>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Proof {
    destination: PathBuf,
    name: String,
    others: OtherBindings,
    /// The local or public ends of the new edges must belong to this symbol.
    edges: Vec<(String, String, Role)>,
    uses: BTreeMap<String, usize>,
}

struct Rewrite<'p> {
    project: &'p Project,
    ids: HashMap<&'p str, FileId>,
    cuts: delete::Cuts,
    deletion: Option<delete::Deletion>,
    renames: Vec<rename::Rename>,
    parser: &'p Parser,
    routes: Vec<Route>,
    files: BTreeMap<FileId, Edits>,
    blocked: BTreeSet<String>,
    notices: Vec<EditNotice>,
    created: Option<SelectedFile>,
    moved: Option<moves::MoveCheck>,
}

#[derive(Default)]
struct Edits {
    edits: Vec<SelectedEdit>,
    /// Local import identifiers whose last use was removed.
    drop_imports: HashSet<usize>,
    drop_exports: HashSet<usize>,
    add: Vec<List>,
}

impl Edits {
    fn push(&mut self, operation: Operation, anchor: SourcePosition, fragment: String) {
        self.edits.push(SelectedEdit {
            index: 0,
            operation,
            selector: EditSelector::At(anchor),
            fragment,
        });
    }

    /// An empty file can still be imported for effects or through a star.
    /// Preserve its module scope, including that of any surviving locals.
    fn preserve_module(&mut self, ast: &Ast<'_>, text: &crate::source::SourceText, style: Style) {
        // Only a vacated module indicator at the top level may hold
        // the marker. In particular a deleted test may be inside a suite.
        let mut marker = None;
        for &s in ids(ast.root(), "statements") {
            if !crate::ast::external_module(ast.nodes(), &[s], ast.root().flags) {
                continue;
            }
            let span = ast.token_span(s);
            let range = text.position(span.start)..text.position(span.end);
            let Some(index) = self.edits.iter().position(|e| {
                e.fragment.is_empty()
                    && matches!(
                        e.operation,
                        Operation::MoveDeclaration
                            | Operation::RemoveReexport
                            | Operation::DeleteDeclaration
                            | Operation::Repoint
                    )
                    && matches!(e.selector,EditSelector::At(at) if range.contains(&at))
            }) else {
                return;
            };
            marker = Some(index);
        }
        if self.edits.iter().any(|e| {
            e.operation == Operation::InsertImports || e.operation.moves() && !e.fragment.is_empty()
        }) {
            return;
        }
        if let Some(index) = marker {
            let slot = &mut self.edits[index];
            slot.fragment = if style.semi {
                "export {};"
            } else {
                "export {}"
            }
            .into();
        }
    }
}

impl Project {
    pub(super) fn rewrite(
        &self,
        request: EditRequest,
    ) -> std::result::Result<Selected, AnalysisError> {
        let moving = request
            .edits
            .iter()
            .any(|e| e.operation == Operation::MoveDeclaration);
        let result = crate::analysis::on_parsing_thread("tsparse-repoint", |parser| {
            let mut rewrite = Rewrite {
                project: self,
                ids: self
                    .sources
                    .ids()
                    .map(|id| (self.sources.get(id).display.as_str(), id))
                    .collect(),
                cuts: delete::Cuts::default(),
                deletion: None,
                renames: Vec::new(),
                parser,
                routes: Vec::new(),
                files: BTreeMap::new(),
                blocked: BTreeSet::new(),
                notices: Vec::new(),
                created: None,
                moved: None,
            };
            if request
                .edits
                .iter()
                .any(|e| e.operation == Operation::DeleteDeclaration)
            {
                rewrite.delete(request)?;
            } else if request.edits[0].operation == Operation::RenameSymbol {
                rewrite.rename(request.edits.into_iter().next().expect("one rename"))?;
            } else if request.edits[0].operation.moves() {
                rewrite.moves(request)?;
            } else {
                rewrite.remove(request)?;
            }
            rewrite.finish()
        })
        .map_err(|e| InputError {
            kind: InputErrorKind::Io,
            message: format!("cannot start the parsing thread: {e}"),
            path: None,
            position: None,
        })?;
        match result {
            Ok(selection) => Ok(Outcome::Ready(selection)),
            Err(Failure::Analysis(error)) => Err(error),
            Err(Failure::Rejected(r)) => Ok(Outcome::Rejected(*r)),
            Err(Failure::Refused(message)) => Ok(Outcome::Rejected(refactor::rejection(message))),
            Err(Failure::Incomplete(gaps)) => {
                let mut rejection = refactor::rejection("incomplete references");
                rejection.gaps = gaps;
                if moving {
                    rejection.message.push_str(REEXPORT);
                } else if rejection
                    .gaps
                    .iter()
                    .any(|g| g.reason == crate::references::ReferenceGapReason::ModuleObject)
                {
                    rejection.message.push_str(". Read the whole-module uses below, then use --apply-patch with --project to check the change");
                }
                Ok(Outcome::Rejected(rejection))
            }
            Err(Failure::Selection(miss)) => Ok(Outcome::Unselected(*miss)),
        }
    }

    fn show_edit(&self, target: ShowQuery) -> Result<crate::navigation::Show> {
        let query = match target {
            ShowQuery::Name { file, name } => ShowQuery::Name {
                file,
                name: name.into(),
            },
            ShowQuery::At { file, position } => ShowQuery::At { file, position },
        };
        Ok(self.show(query)?)
    }

    fn all_references(&self, file: FileId, start: usize) -> Result<ReferenceGroup> {
        let group = self.reference_group(file, start)?;
        if group.declarations.len() != 1 {
            return Err(format!("{} select one declaration", self.place(file, start)).into());
        }
        Ok(group)
    }

    fn reference_group(&self, file: FileId, start: usize) -> Result<ReferenceGroup> {
        let source = self.sources.get(file);
        let position = source.text.position(start);
        let request = ReferenceRequest {
            query: ReferenceQuery::At {
                file: source.path.clone(),
                position,
            },
            filters: Default::default(),
        };
        if let ReferenceAnswer::Selected(mut result) = self.references(request)? {
            if result.coverage.status != crate::references::ReferenceOutcome::Complete {
                if result.coverage.gaps.is_empty() {
                    return Err(format!("{} incomplete references", self.place(file, start)).into());
                }
                return Err(Failure::Incomplete(result.coverage.gaps));
            }
            if result.groups.len() == 1 && !result.groups[0].declarations.is_empty() {
                return Ok(result.groups.pop().unwrap());
            }
        }
        Err(format!(
            "{}:{}:{} select one symbol",
            source.display, position.line, position.column
        )
        .into())
    }

    fn module_name(&self, file: Option<FileId>, from: &Path, target: &Path) -> Result<String> {
        self.module_like(file, from, target, None)
    }

    /// A replaced specifier supplies its own spelling preference.
    fn module_like(
        &self,
        file: Option<FileId>,
        from: &Path,
        target: &Path,
        example: Option<&str>,
    ) -> Result<String> {
        let files = BindingFiles::Retained(&self.bindings);
        let mode = file.and_then(|file| files.file_module_semantics(file).default_resolution_mode);
        let mut imports = Vec::new();
        if let Some(text) = example {
            imports.push(WrittenImport {
                text: text.to_owned(),
                resolved_file_name: None,
                mode,
            });
        } else if let Some(file) = file {
            for site in files.reference_module_sites(file) {
                let facts = files.reference_module_site(site);
                if facts.implicit {
                    continue;
                }
                imports.push(WrittenImport {
                    text: files.reference_module_specifier(site).to_owned(),
                    resolved_file_name: files
                        .reference_resolved_module_path(site)
                        .map(str::to_owned),
                    mode: facts.resolution_mode,
                });
            }
        }
        let importer = ImportingFile {
            file_name: crate::input::exact_path(from)?,
            default_mode: mode,
            imports: &imports,
        };
        let names = edit_specifiers(
            self.specifier_environment(),
            importer,
            crate::input::exact_path(target)?,
        )
        .map_err(|err| -> AnalysisError {
            match err {
                SpecifierInputError::Input(error) => error.into(),
                SpecifierInputError::NotCaptured { operation, path } => {
                    SemanticError::resource_limit(
                        SemanticResourceReason::InternalFailure,
                        format!(
                            "cannot derive an import, {operation} input was not captured for {path}"
                        ),
                    )
                    .into()
                }
            }
        })?;
        names.into_iter().next().ok_or_else(|| {
            Failure::Refused(format!(
                "cannot name {} from {}",
                target.display(),
                from.display()
            ))
        })
    }

    fn module_at(&self, file: FileId, span: Span) -> Option<FileId> {
        let files = BindingFiles::Retained(&self.bindings);
        let site = files
            .reference_module_sites(file)
            .into_iter()
            .find(|&site| files.reference_module_site(site).span == span)?;
        self.bindings.reference_module_file(site)
    }

    fn place(&self, file: FileId, at: usize) -> String {
        let source = self.sources.get(file);
        let pos = source.text.position(at);
        format!("{}:{}:{}", source.display, pos.line, pos.column)
    }
}

impl<'p> Rewrite<'p> {
    fn parse(&self, file: FileId) -> Result<Ast<'p>> {
        let source = self.project.sources.get(file);
        let name = crate::input::exact_path(&source.path)?;
        Ok(self
            .parser
            .parse(source.text.as_str(), name)
            .map_err(|err| InputError::unparsable(err, &source.text, &source.path))?)
    }

    /// Edits that consume source text are already selected. Their old reads
    /// need neither a new spelling nor a new import in the proposed project.
    fn surviving(&self, mut group: ReferenceGroup) -> ReferenceGroup {
        group.occurrences.retain(|o| {
            let file = self.ids[o.location.file.as_str()];
            let source = self.project.sources.get(file);
            let at = source.text.offset(o.location.start).expect("reference");
            o.roles.contains(&Role::Declaration)
                || !(self.cuts.covers(file, at)
                    || self
                        .files
                        .get(&file)
                        .is_some_and(|e| e.drop_imports.contains(&at)))
        });
        group
    }

    fn removed_export(&mut self, file: FileId, offset: usize, name: &str, n: usize) -> Result<()> {
        let source = self.project.sources.get(file);
        self.notices.push(EditNotice {
            after: None,
            file: source.display.clone(),
            position: Some(source.text.position(offset)),
            message: format!(
                "remove_reexport {name} {n} importer{}",
                if n == 1 { "" } else { "s" }
            ),
        });
        self.mocks(file, &[name])
    }

    fn remove(&mut self, request: EditRequest) -> Result<()> {
        let p = self.project;
        for edit in request.edits {
            let ShowQuery::Name {
                file: Some(path),
                name,
            } = edit.target
            else {
                return Err("give a file and exported name".to_owned().into());
            };
            let file = p.searched_file(&path)?;
            let exports = p.bindings.file_exports(file);
            let mut matching = exports
                .names
                .iter()
                .filter(|e| e.name == name && e.specifier);
            let Some(export) = matching.next() else {
                let why = if exports.stars != 0 {
                    "export * cannot be removed by name"
                } else {
                    "no such named re-export"
                };
                return Err(format!("{} {name}: {why}", p.sources.get(file).display).into());
            };
            if matching.next().is_some()
                || self
                    .routes
                    .iter()
                    .any(|r| r.old == file && r.exported == name)
            {
                return Err(format!(
                    "{} select the re-export of {name} only once",
                    p.place(file, export.start)
                )
                .into());
            }
            let group = self.surviving(p.all_references(file, export.start)?);
            let symbol = p
                .bindings
                .single_symbol(file, export.start)
                .ok_or_else(|| format!("{} ambiguous re-export", p.place(file, export.start)))?;
            let [site] = p.bindings.index.sites(symbol) else {
                return Err(format!(
                    "{} expected a single declaration",
                    p.place(file, export.start)
                )
                .into());
            };
            let target = site.file;
            let original = &group.declarations[0].name;
            let declaring = p.bindings.file_exports(target);
            let public = declaring
                .names
                .iter()
                .filter(|e| p.bindings.single_symbol(target, e.start) == Some(symbol))
                .min_by_key(|e| (&e.name != original, e.name != name, e.start));
            let Some(public) = public.filter(|_| file != target && p.bindings.is_searched(target))
            else {
                return Err(format!(
                    "{} {name} must lead to a named export of another project file",
                    p.place(file, export.start)
                )
                .into());
            };
            let destination = p.sources.get(target).path.clone();
            self.route(
                file,
                name,
                destination,
                group,
                symbol,
                Some((export.start, public.name.clone())),
            );
        }
        Ok(())
    }

    fn route(
        &mut self,
        old: FileId,
        exported: String,
        destination: PathBuf,
        group: ReferenceGroup,
        symbol: SymbolId,
        removal: Option<(usize, String)>,
    ) {
        let p = self.project;
        let mut sites = BTreeMap::<FileId, BTreeSet<usize>>::new();
        let (remove, name) = match removal {
            Some((start, name)) => (Some(start), name),
            None => (None, group.declarations[0].name.clone()),
        };
        let mut proof = Proof {
            destination,
            others: p.other_bindings(&name, symbol),
            name,
            edges: Vec::new(),
            uses: BTreeMap::new(),
        };
        for o in &group.occurrences {
            let file = self.ids[o.location.file.as_str()];
            let source = p.sources.get(file);
            let at = source
                .text
                .offset(o.location.start)
                .expect("reference position");
            sites.entry(file).or_default().insert(at);
            if o.roles.contains(&Role::Use) {
                *proof.uses.entry(source.display.clone()).or_default() += 1;
            }
        }
        self.routes.push(Route {
            old,
            exported,
            group,
            remove,
            sites,
            changed: BTreeSet::new(),
            proof,
        });
    }

    fn finish(mut self) -> Result<Selection> {
        let p = self.project;
        for route in &self.routes {
            self.files.entry(route.old).or_default();
            for &file in route.sites.keys() {
                self.files.entry(file).or_default();
            }
        }
        let mut files = Vec::new();
        let mut count = 0;
        for (file, mut edits) in std::mem::take(&mut self.files) {
            let ast = self.parse(file)?;
            self.repoint(file, &ast, &mut edits)?;
            if !edits.edits.is_empty() {
                for edit in &mut edits.edits {
                    edit.index = count;
                    count += 1;
                }
                files.push((file, edits.edits));
            }
        }
        if !self.blocked.is_empty() {
            let action = if self.renames.is_empty() {
                "repoint every importer"
            } else {
                "rename every reference"
            };
            return Err(format!(
                "cannot {action}{}:\n{}",
                if self.routes.iter().any(|r| r.remove.is_none()) {
                    REEXPORT
                } else {
                    ""
                },
                self.blocked.into_iter().collect::<Vec<_>>().join("\n")
            )
            .into());
        }
        let mut proofs = Vec::new();
        for route in std::mem::take(&mut self.routes) {
            if let Some(start) = route.remove {
                self.removed_export(route.old, start, &route.exported, route.changed.len())?;
            }
            proofs.push(route.proof);
        }
        let check = RepointCheck {
            proofs,
            deletion: self.deletion,
            renames: self.renames,
            moved: self.moved,
        };
        let mut selected = p.selected(files, Some(check));
        if let Some(mut new) = self.created {
            for edit in &mut new.edits {
                edit.index = count;
                count += 1;
            }
            selected.files.push(new);
        }
        selected.notices = self.notices;
        Ok(selected)
    }
}

impl RepointCheck {
    pub(super) fn verify(
        &self,
        p: &Project,
        batch: &mut crate::editing::PreparedBatch,
    ) -> std::result::Result<Option<crate::editing::Rejection>, AnalysisError> {
        match self.verify_inner(p, batch) {
            Ok(message) => Ok(message.as_deref().map(refactor::invalid)),
            Err(Failure::Analysis(e)) => Err(e),
            Err(Failure::Refused(why)) => Ok(Some(refactor::invalid(&why))),
            Err(Failure::Incomplete(gaps)) => {
                let mut rejection = refactor::invalid("incomplete proposed references");
                rejection.gaps = gaps;
                Ok(Some(rejection))
            }
            Err(Failure::Selection(_) | Failure::Rejected(_)) => unreachable!(),
        }
    }

    fn verify_inner(
        &self,
        p: &Project,
        batch: &mut crate::editing::PreparedBatch,
    ) -> Result<Option<String>> {
        for rename in &self.renames {
            if let Some(why) = rename.verify(p, batch)? {
                return Ok(Some(why));
            }
        }
        if let Some(moved) = &self.moved
            && let Some(why) = moved.verify(p, &mut batch.notices)?
        {
            return Ok(Some(why));
        }
        for proof in &self.proofs {
            let name = &proof.name;
            let file = p.searched_file(&proof.destination)?;
            let exports = p.bindings.file_exports(file);
            let mut matching = exports.names.iter().filter(|e| e.name == *name);
            let Some(at) = matching
                .next()
                .filter(|_| matching.next().is_none())
                .map(|e| e.start)
            else {
                return Ok(Some(format!(
                    "{} requires one top-level export of {name}",
                    p.sources.get(file).display
                )));
            };
            let Some(symbol) = p.bindings.single_symbol(file, at) else {
                return Ok(Some(format!("ambiguous proposed export of {name}")));
            };
            let group = p.all_references(file, at)?;
            for (file, local, role) in &proof.edges {
                if !group
                    .occurrences
                    .iter()
                    .any(|o| o.location.file == *file && o.name == *local && o.roles.contains(role))
                {
                    return Ok(Some(format!("{file}: {local} would not resolve to {name}")));
                }
            }
            let mut uses = BTreeMap::new();
            for o in &group.occurrences {
                if o.roles.contains(&Role::Use) {
                    *uses.entry(o.location.file.clone()).or_insert(0) += 1;
                }
            }
            if uses != proof.uses {
                return Ok(Some(format!(
                    "the edit would lose or capture uses of {name}"
                )));
            }
            if p.other_bindings(name, symbol) != proof.others {
                return Ok(Some(format!(
                    "the edit would change other references or exports of {name}"
                )));
            }
        }
        Ok(None)
    }
}

fn contains(outer: Span, inner: Span) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}
