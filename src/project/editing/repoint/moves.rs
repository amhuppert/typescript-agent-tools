//! TypeScript’s getNewStatementsAndRemoveFromOldFile and getUsageInfo.
use super::lists::merge;
use super::*;
use crate::editing::{imports::Binding, transfer};
use crate::navigation::{Declaration, ShowOutcome};
use crate::project::binding::UsedTarget;
use crate::project::program::{FileLookup, paths};

struct Moving {
    declaration: Declaration,
    statement: NodeId,
    span: Span,
    name: String,
    exported: bool,
    forward: bool,
}

struct Destination {
    file: Option<FileId>,
    path: PathBuf,
    display: String,
    style: Style,
}

impl Destination {
    fn new(p: &Project, file: FileId, to: &str, style: Style) -> Result<Self> {
        let path = FileLookup::absolute(Path::new(to))?;
        let target = p.files.find(&path)?;
        let files = BindingFiles::Retained(&p.bindings);
        if target == Some(file) {
            return Err("move to a different project file".to_owned().into());
        }
        if files.file_is_declaration(file) || crate::declaration_file_name(to) {
            return Err("a move requires two implementation files".to_owned().into());
        }
        if !files.file_is_module(file) {
            return Err("move from a module, moving here would change script scope"
                .to_owned()
                .into());
        }
        let (path, display) = if let Some(target) = target {
            let source = p.sources.get(target);
            let text = source.text.as_str();
            let first = crate::lexer::Lexer::new(text, crate::lexer::shebang_end(text)).next();
            if !files.file_is_module(target) && first.start != first.end {
                return Err(format!(
                    "{} choose a module destination, moving here would change script scope",
                    source.display
                )
                .into());
            }
            (source.path.clone(), source.display.clone())
        } else {
            let dir = paths::from_path(p.config.parent().expect("absolute config"))?;
            let display = paths::relative(&dir, &paths::from_path(&path)?);
            (path, display)
        };
        Ok(Self {
            file: target,
            path,
            display,
            style,
        })
    }
}

fn named(name: &str, type_only: bool, module: String, style: Style, export: bool) -> List {
    let binding = Binding {
        imported: name.into(),
        local: name.into(),
        type_only: false,
    };
    List {
        export,
        type_only,
        module: Some(module),
        style,
        names: vec![Spec {
            binding,
            at: 0,
            form: Form::Named,
        }],
    }
}

fn type_only(ast: &Ast<'_>, statement: NodeId) -> bool {
    matches!(
        ast.node(statement).syntax_kind,
        K::TypeAliasDeclaration | K::InterfaceDeclaration
    )
}

struct MoveSet<'p> {
    file: FileId,
    ast: Ast<'p>,
    dest: Destination,
    moving: Vec<Moving>,
}

impl<'p> Rewrite<'p> {
    fn select_moves(&self, request: EditRequest) -> Result<MoveSet<'p>> {
        let p = self.project;
        let to = request.edits[0].fragment.clone();
        let mut selected = Vec::new();
        for (index, edit) in request.edits.into_iter().enumerate() {
            let query = match edit.target {
                ShowQuery::At { file, position } => ShowQuery::At { file, position },
                ShowQuery::Name { file, name } => ShowQuery::Name {
                    file,
                    name: crate::navigation::NameSelector {
                        name,
                        filter: crate::navigation::NameFilter {
                            top_level: true,
                            kind: None,
                        },
                    },
                },
            };
            let show = p.show(query)?;
            let ShowOutcome::Found(found) = show.outcome else {
                return Err(Failure::Selection(Box::new(Unselected {
                    edit: index,
                    file: show.file,
                    query: show.query,
                    outcome: show.outcome,
                })));
            };
            if edit.fragment != to
                || selected
                    .first()
                    .is_some_and(|(old, _, _)| *old != found.file)
            {
                return Err(
                    "move declarations from one file to one destination per batch"
                        .to_owned()
                        .into(),
                );
            }
            selected.push((
                found.file,
                found.declaration,
                edit.operation == Operation::MoveForward,
            ));
        }
        let file = self.ids[selected[0].0.as_str()];
        let source = p.sources.get(file);
        let ast = self.parse(file)?;
        let statements = ids(ast.root(), "statements");
        let style = Style::of(&ast);
        let mut dest = Destination::new(p, file, &to, style)?;
        if let Some(target) = dest.file {
            dest.style = Style::of(&self.parse(target)?);
        }
        let mut moving = Vec::new();
        let mut seen = HashSet::new();
        for (_, declaration, forward) in selected {
            let at = source
                .text
                .offset(declaration.anchor)
                .expect("selected anchor");
            let statement = statements
                .iter()
                .copied()
                .find(|&s| {
                    let range = ast.token_span(s);
                    source.text.position(range.start) == declaration.range.start
                        && source.text.position(range.end) == declaration.range.end
                })
                .ok_or_else(|| format!("{} move only top-level declarations", p.place(file, at)))?;
            let name = transfer::check(&ast, statement, false)
                .map_err(|e| format!("{} {e}", p.place(file, at)))?;
            if declaration.key.as_ref() != Some(&name) || !seen.insert(statement) {
                return Err(format!(
                    "{} select the original declaration of {name} once",
                    p.place(file, at)
                )
                .into());
            }
            let exported = syntax::has_modifier(&ast, ast.node(statement), K::ExportKeyword);
            if !exported && forward {
                return Err(
                    format!("{} cannot re-export a local declaration", p.place(file, at)).into(),
                );
            }
            let span = transfer::moved_span(&ast, statement);
            moving.push(Moving {
                declaration,
                statement,
                span,
                name,
                exported,
                forward,
            });
        }
        Ok(MoveSet {
            file,
            ast,
            dest,
            moving,
        })
    }

    /// TypeScript's getUsageInfo and addExportsInOldFile. Follow private
    /// dependencies from the selected statements. A dependency reached
    /// from a staying statement stays too, even in a recursive group.
    fn locals(&mut self, set: &mut MoveSet<'_>, old: &mut Edits) -> Result<Vec<Helper>> {
        let mut helpers = Vec::new();
        let p = self.project;
        let file = set.file;
        let source = p.sources.get(file);
        let ast = &set.ast;
        let statements = ids(ast.root(), "statements");
        let owner = |at| {
            statements.iter().copied().find(|&n| {
                let span = ast.token_span(n);
                (span.start..span.end).contains(&at)
            })
        };
        let mut edges = HashMap::<NodeId, Vec<NodeId>>::new();
        let mut anchors = HashMap::new();
        for used in p.bindings.used_names(file) {
            if self.cuts.covers(file, used.span.start) {
                continue;
            }
            if p.bindings.used_import(&used).is_some() {
                continue;
            }
            let Some(from) = owner(used.span.start) else {
                continue;
            };
            let UsedTarget::Declared(sites) = p.bindings.used_target(&used) else {
                continue;
            };
            for site in sites.into_iter().filter(|s| s.file == file && s.is_meant) {
                let Some(to) = owner(site.start) else {
                    continue;
                };
                if from == to
                    || p.bindings
                        .unique_file_export(file, p.bindings.used_text(&used))
                        == Some(site.start)
                {
                    continue;
                }
                edges.entry(from).or_default().push(to);
                anchors.insert(to, site.start);
            }
        }
        let selected: HashSet<_> = set.moving.iter().map(|m| m.statement).collect();
        let closure = |mut work: Vec<NodeId>| {
            let mut locals = HashSet::new();
            while let Some(node) = work.pop() {
                for &next in edges.get(&node).into_iter().flatten() {
                    if !selected.contains(&next) && locals.insert(next) {
                        work.push(next);
                    }
                }
            }
            locals
        };
        let candidates = closure(selected.iter().copied().collect());
        let shared = closure(
            statements
                .iter()
                .copied()
                .filter(|n| !selected.contains(n) && !candidates.contains(n))
                .collect(),
        );
        let travels = |n| selected.contains(n) || candidates.contains(n) && !shared.contains(n);
        let needed: HashSet<_> = edges
            .iter()
            .filter(|(n, _)| travels(n))
            .flat_map(|(_, v)| v.iter().copied())
            .collect();
        for &statement in statements {
            if !candidates.contains(&statement) || !needed.contains(&statement) {
                continue;
            }
            let at = anchors[&statement];
            let anchor = source.text.position(at);
            let name = transfer::check(ast, statement, shared.contains(&statement))
                .map_err(|e| format!("{} {e}", p.place(file, at)))?;
            let show = p.show(ShowQuery::At {
                file: source.path.clone(),
                position: anchor,
            })?;
            let ShowOutcome::Found(found) = show.outcome else {
                return Err(format!("{} cannot select local {name}", p.place(file, at)).into());
            };
            if found.declaration.key.as_ref() != Some(&name) || found.declaration.anchor != anchor {
                return Err(format!("{} cannot select local {name}", p.place(file, at)).into());
            }
            helpers.push(Helper {
                notice: self.notices.len(),
                name: name.clone(),
                shared: shared.contains(&statement),
            });
            let message = if shared.contains(&statement) {
                let span = ast.token_span(statement);
                old.push(
                    Operation::ReplaceDeclaration,
                    anchor,
                    format!("export {}", &ast.source()[span.start..span.end]),
                );
                format!("{name} is now exported")
            } else {
                set.moving.push(Moving {
                    statement,
                    declaration: found.declaration,
                    span: transfer::moved_span(ast, statement),
                    name: name.clone(),
                    exported: false,
                    forward: false,
                });
                format!("{name} moves along")
            };
            self.notices.push(EditNotice {
                after: None,
                file: source.display.clone(),
                position: Some(anchor),
                message,
            });
        }
        set.moving.sort_by_key(|m| m.span.start);
        Ok(helpers)
    }

    /// The original import names to drop and the groups to bring along.
    /// A shared dependency stays in both places.
    fn dependencies(
        &mut self,
        file: FileId,
        ast: &Ast<'_>,
        dest: &Destination,
        inside: impl Fn(usize) -> bool,
    ) -> Result<(HashSet<usize>, Vec<List>)> {
        let p = self.project;
        let source = p.sources.get(file);
        let statements = ids(ast.root(), "statements");
        let mut imports = HashSet::new();
        let mut keep = HashSet::new();
        let mut locals = BTreeMap::new();
        for used in p.bindings.used_names(file) {
            if self.cuts.covers(file, used.span.start) {
                continue;
            }
            let travels = inside(used.span.start);
            if let Some(import) = p.bindings.used_import(&used) {
                if travels {
                    imports.insert(import);
                } else {
                    keep.insert(import);
                }
                continue;
            }
            if !travels {
                continue;
            }
            let UsedTarget::Declared(sites) = p.bindings.used_target(&used) else {
                continue;
            };
            for site in sites {
                if site.file != file || !site.is_meant || inside(site.start) {
                    continue;
                }
                let name = p.bindings.used_text(&used);
                let dep = statements
                    .iter()
                    .copied()
                    .find(|&s| {
                        let span = ast.token_span(s);
                        span.start <= site.start && site.start < span.end
                    })
                    .ok_or_else(|| format!("{} cannot locate {name}", p.place(file, site.start)))?;
                locals.insert(site.start, (name, type_only(ast, dep)));
            }
        }
        let drop_imports = imports.difference(&keep).copied().collect();
        let mut add = Vec::new();
        for &statement in statements {
            if ast.node(statement).syntax_kind != K::ImportDeclaration {
                continue;
            }
            let Some(mut list) = List::read(ast, statement, dest.style)? else {
                let span = ast.token_span(statement);
                self.notices.push(EditNotice {
                    after: None,
                    file: source.display.clone(),
                    position: Some(source.text.position(span.start)),
                    message: format!(
                        "{} stays here for side effects",
                        &ast.source()[span.start..span.end]
                    ),
                });
                continue;
            };
            list.names.retain(|s| imports.remove(&s.at));
            if list.names.is_empty() {
                continue;
            }
            let at = ast.token_span(statement).start;
            if id(ast.node(statement), "attributes").is_some() {
                return Err(format!("{} cannot carry import attributes", p.place(file, at)).into());
            }
            let literal = syntax::external_module_name(ast, statement).expect("import source");
            let target = p.module_at(file, ast.token_span(literal));
            if let Some(target) = target
                && Some(target) == dest.file
            {
                if list
                    .names
                    .iter()
                    .any(|s| s.binding.imported != s.binding.local)
                {
                    return Err(format!(
                        "{} cannot carry an alias of a destination local",
                        p.place(file, at)
                    )
                    .into());
                }
                continue;
            }
            let module = list.module.as_deref().expect("import specifier");
            if crate::project::is_relative_name(module)
                || dest.file.is_some() && target.is_some_and(|id| p.bindings.is_searched(id))
            {
                let target = target
                    .ok_or_else(|| format!("{} cannot rebase {module}", p.place(file, at)))?;
                list.module =
                    Some(p.module_name(dest.file, &dest.path, &p.sources.get(target).path)?);
            }
            list.style = dest.style;
            merge(&mut add, list);
        }
        if let Some(&at) = imports.iter().min() {
            return Err(format!("{} cannot carry this import", p.place(file, at)).into());
        }
        for (name, ty) in locals.into_values() {
            let module = p.module_name(dest.file, &dest.path, &source.path)?;
            merge(&mut add, named(name, ty, module, dest.style, false));
        }
        Ok((drop_imports, add))
    }

    pub(super) fn moves(&mut self, request: EditRequest) -> Result<()> {
        let p = self.project;
        let mut set = self.select_moves(request)?;
        let mut old = Edits::default();
        let helpers = self.locals(&mut set, &mut old)?;
        let MoveSet {
            file,
            ast,
            dest,
            moving,
        } = set;
        let source = p.sources.get(file);
        let statements = ids(ast.root(), "statements");
        let style = Style::of(&ast);
        let inside = |at| moving.iter().any(|m| m.span.start <= at && at < m.span.end);
        let mut receive = Edits::default();
        let mut exported = Vec::new();
        for m in &moving {
            let at = source.text.offset(m.declaration.anchor).expect("anchor");
            let symbol = p
                .bindings
                .single_symbol(file, at)
                .ok_or_else(|| format!("{} ambiguous binding", p.place(file, at)))?;
            let group = if m.forward || !m.exported {
                p.single_group(file, m.declaration.anchor)?
                    .ok_or_else(|| format!("{} expected one declaration", p.place(file, at)))?
                    .0
            } else {
                p.all_references(file, at)?
            };
            let group = self.surviving(group);
            if group.declarations[0].location.file != source.display
                || group.declarations[0].location.start != m.declaration.anchor
            {
                return Err(
                    format!("{} select the original declaration", p.place(file, at)).into(),
                );
            }
            let remaining = group.occurrences.iter().find(|o| {
                o.location.file == source.display
                    && !inside(source.text.offset(o.location.start).expect("reference"))
            });
            if !m.exported {
                if let Some(use_site) = remaining {
                    let pos = use_site.location.start;
                    return Err(format!(
                        "{}:{}:{} still uses local {}",
                        source.display, pos.line, pos.column, m.name
                    )
                    .into());
                }
                continue;
            }
            if remaining.is_some() || m.forward {
                let module = p.module_name(Some(file), &source.path, &dest.path)?;
                if remaining.is_some() {
                    merge(
                        &mut old.add,
                        named(
                            &m.name,
                            type_only(&ast, m.statement),
                            module.clone(),
                            style,
                            false,
                        ),
                    );
                }
                if m.forward {
                    merge(
                        &mut old.add,
                        named(&m.name, type_only(&ast, m.statement), module, style, true),
                    );
                }
            }
            exported.push(m.name.as_str());
            if m.forward {
                continue;
            }
            self.route(file, m.name.clone(), dest.path.clone(), group, symbol, None);
            let route = self.routes.last_mut().expect("just inserted");
            for o in &route.group.occurrences {
                if o.roles.contains(&Role::Use)
                    && o.location.file == source.display
                    && inside(source.text.offset(o.location.start).expect("reference"))
                {
                    let uses = &mut route.proof.uses;
                    let n = uses.get_mut(&source.display).expect("old use");
                    *n -= 1;
                    if *n == 0 {
                        uses.remove(&source.display);
                    }
                    *uses.entry(dest.display.clone()).or_default() += 1;
                }
            }
        }
        (old.drop_imports, receive.add) = self.dependencies(file, &ast, &dest, inside)?;
        let mut body = Vec::new();
        let imports = p.body_imports(file);
        for m in &moving {
            old.push(
                Operation::MoveDeclaration,
                m.declaration.anchor,
                String::new(),
            );
            let mut text = ast.source()[m.span.start..m.span.end].to_owned();
            // Work backwards in original coordinates. The binder owns
            // discovery of both import types and literal import calls.
            for (span, module, target) in imports
                .iter()
                .rev()
                .filter(|(span, ..)| contains(m.span, *span))
            {
                let written = &ast.source()[span.start..span.end];
                if !crate::project::is_relative_name(module) {
                    continue;
                }
                let Some(target) = target else {
                    return Err(
                        format!("{} cannot rebase {written}", p.place(file, span.start)).into(),
                    );
                };
                let name = p.module_like(dest.file, &dest.path, target, Some(module))?;
                if name != *module {
                    let quote = Style {
                        single: written.starts_with('\''),
                        ..dest.style
                    }
                    .quote(&name);
                    text.replace_range(span.start - m.span.start..span.end - m.span.start, &quote);
                }
            }
            body.push(text);
        }
        let blank = dest.style.eol.repeat(2);
        let body = body.join(&blank);
        self.files.entry(file).or_default().extend(old);
        if let Some(target) = dest.file {
            receive.push(
                Operation::ReceiveDeclaration,
                SourcePosition { line: 1, column: 1 },
                body,
            );
            self.files.entry(target).or_default().extend(receive);
        } else {
            let mut parts = Vec::new();
            let directives = statements
                .iter()
                .take_while(|&&s| syntax::is_prologue_directive(&ast, s))
                .map(|&s| {
                    let span = ast.token_span(s);
                    &ast.source()[span.start..span.end]
                })
                .collect::<Vec<_>>();
            if !directives.is_empty() {
                parts.push(directives.join(style.eol));
            }
            if !receive.add.is_empty() {
                parts.push(render(&receive.add, style.eol));
            }
            parts.push(body);
            receive.push(
                Operation::ReceiveDeclaration,
                SourcePosition { line: 1, column: 1 },
                parts.join(&blank),
            );
            self.created = Some(SelectedFile {
                path: dest.path.clone(),
                display: dest.display.clone(),
                text: String::new(),
                create: true,
                edits: receive.edits,
            });
        }
        if statements.iter().all(|&s| {
            moving.iter().any(|m| m.statement == s)
                || syntax::is_prologue_directive(&ast, s)
                || ast.node(s).syntax_kind == K::ImportDeclaration
        }) {
            self.notices.push(EditNotice {
                after: None,
                file: source.display.clone(),
                position: None,
                message: EditNotice::no_declaration(&source.path),
            });
        }
        self.moved = Some(MoveCheck::capture(p, file, &dest, inside, helpers));
        self.mocks(file, &exported)?;
        Ok(())
    }
}

fn render(lists: &[List], eol: &str) -> String {
    lists.iter().map(List::render).collect::<Vec<_>>().join(eol)
}

impl Edits {
    fn extend(&mut self, other: Edits) {
        self.edits.extend(other.edits);
        self.add.extend(other.add);
        self.drop_imports.extend(other.drop_imports);
        self.drop_exports.extend(other.drop_exports);
    }

    /// Keep the import block as one insertion, sharing an existing slot
    /// where a removal and insertion would otherwise start at the same byte.
    pub(super) fn insert_imports(
        &mut self,
        ast: &Ast<'_>,
        source: &crate::source::SourceText,
        style: Style,
    ) {
        if self.add.is_empty() {
            return;
        }
        let text = render(&self.add, style.eol);
        let statements = ids(ast.root(), "statements");
        let index = crate::editing::imports::insertion_index(ast);
        if index > 0
            && let Some(edit) = self.edits.iter_mut().find(|e| {
                e.operation == Operation::Repoint
                    && e.fragment.is_empty()
                    && matches!(e.selector, EditSelector::At(at)
                        if at == source.position(ast.token_span(statements[index - 1]).start))
            })
        {
            edit.fragment = text;
        } else if index == statements.len()
            && let Some(receive) = self
                .edits
                .iter_mut()
                .find(|e| e.operation == Operation::ReceiveDeclaration)
        {
            receive.fragment = format!("{text}{}{}", style.eol.repeat(2), receive.fragment);
        } else if index == 0
            && let Some(first) = statements.first()
            && self.edits.iter().any(|e| {
                let EditSelector::At(anchor) = e.selector else { return false; };
                let span = ast.token_span(*first);
                anchor >= source.position(span.start) && anchor < source.position(span.end)
            })
            // Exporting a shared dependency can also occupy the very
            // first slot. Use the first vacated statement in either case.
            && let Some(edit) = self.edits.iter_mut().find(|e|e.operation.moves())
        {
            edit.fragment = text;
        } else {
            self.push(
                Operation::InsertImports,
                SourcePosition { line: 1, column: 1 },
                text,
            );
        }
    }
}

/// Every lexical use in the destination, then all those in the moved
/// statements in source order. File ids change on reload. Compare the
/// declaring files and names, including declarations inside moved bodies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct MoveCheck {
    source: PathBuf,
    cycle: bool,
    helpers: Vec<Helper>,
    destination: PathBuf,
    expected: Vec<Meaning>,
    imports: Vec<Option<PathBuf>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Helper {
    notice: usize,
    name: String,
    shared: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Meaning {
    name: String,
    declarations: Vec<(String, String)>,
}

impl Project {
    fn body_imports(&self, file: FileId) -> Vec<(Span, &str, Option<PathBuf>)> {
        use crate::project::binding::RequestKind;
        let files = BindingFiles::Retained(&self.bindings);
        files
            .reference_module_sites(file)
            .into_iter()
            .filter_map(|site| {
                let facts = files.reference_module_site(site);
                if facts.implicit
                    || !matches!(facts.kind, RequestKind::Dynamic | RequestKind::ImportType)
                {
                    return None;
                }
                let target = self
                    .bindings
                    .reference_module_file(site)
                    .map(|id| self.sources.get(id).path.clone());
                Some((facts.span, files.reference_module_specifier(site), target))
            })
            .collect()
    }

    fn meanings(
        &self,
        file: FileId,
        include: impl Fn(usize) -> bool,
        relocate: impl Fn(FileId, usize) -> String,
    ) -> Vec<Meaning> {
        self.bindings
            .used_names(file)
            .into_iter()
            .filter(|n| include(n.span.start))
            .map(|n| {
                let mut declarations = Vec::new();
                if let Some(occurrence) = self.bindings.index.occurrence_at(file, n.span.start)
                    && let crate::project::binding::OccurrenceTarget::Symbols(symbols) =
                        occurrence.target
                {
                    for &symbol in symbols {
                        for site in self.bindings.index.sites(symbol) {
                            declarations.push((
                                relocate(site.file, site.span.start),
                                site.name.to_string(),
                            ));
                        }
                    }
                }
                declarations.sort_unstable();
                Meaning {
                    name: self.bindings.used_text(&n).to_owned(),
                    declarations,
                }
            })
            .collect()
    }
}

impl MoveCheck {
    fn capture(
        p: &Project,
        file: FileId,
        dest: &Destination,
        inside: impl Fn(usize) -> bool,
        helpers: Vec<Helper>,
    ) -> Self {
        let relocate = |id, start| {
            if id == file && inside(start) {
                dest.display.clone()
            } else {
                p.sources.get(id).display.clone()
            }
        };
        let mut expected = Vec::new();
        if let Some(target) = dest.file {
            expected = p.meanings(target, |_| true, relocate);
        }
        expected.extend(p.meanings(file, &inside, relocate));
        let imports = dest
            .file
            .into_iter()
            .flat_map(|id| p.body_imports(id))
            .chain(
                p.body_imports(file)
                    .into_iter()
                    .filter(|(span, ..)| inside(span.start)),
            )
            .map(|(.., path)| path)
            .collect();
        Self {
            imports,
            source: p.sources.get(file).path.clone(),
            cycle: dest.file.is_some_and(|to| p.bindings.value_cycle(file, to)),
            destination: dest.path.clone(),
            helpers,
            expected,
        }
    }
    pub(super) fn verify(
        &self,
        p: &Project,
        notices: &mut Vec<EditNotice>,
    ) -> std::result::Result<Option<String>, AnalysisError> {
        let file = p.searched_file(&self.destination)?;
        if p.body_imports(file)
            .into_iter()
            .map(|(.., path)| path)
            .ne(self.imports.iter().cloned())
        {
            return Ok(Some(format!(
                "{}: an import inside a declaration would point elsewhere",
                p.sources.get(file).display
            )));
        }
        let actual = p.meanings(file, |_| true, |id, _| p.sources.get(id).display.clone());
        if actual != self.expected {
            let name = self
                .expected
                .iter()
                .zip(&actual)
                .find(|(a, b)| a != b)
                .map_or("a name", |(a, _)| a.name.as_str());
            return Ok(Some(format!(
                "{}: the move would change the meaning of {name}",
                p.sources.get(file).display
            )));
        }
        let source = p.searched_file(&self.source)?;
        if !self.cycle && p.bindings.value_cycle(source, file) {
            notices.push(EditNotice {
                after: None,
                file: p.sources.get(source).display.clone(),
                position: None,
                message: format!(
                    "and {} import values from each other",
                    p.sources.get(file).display
                ),
            });
        }
        for helper in &self.helpers {
            let target = if helper.shared { source } else { file };
            let sites = p.name_sites(
                &helper.name,
                Some(target),
                crate::navigation::NameFilter {
                    kind: None,
                    top_level: true,
                },
            )?;
            let [site] = sites.as_slice() else {
                return Ok(Some(format!(
                    "{} expected one binding for {}",
                    p.sources.get(target).display,
                    helper.name
                )));
            };
            notices[helper.notice].after =
                Some((site.display.to_owned(), Some(site.candidate().anchor)));
        }
        Ok(None)
    }
}
