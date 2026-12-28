//! A deletion is permission to cut only the selected statements. Reference
//! search supplies every use, including aliases and module object reads.
//! Only an actual edit of its text discharges a use.
use super::*;
use crate::editing::{Edit, PreparedBatch};
use crate::navigation::{Declaration, Kind, ShowOutcome};
use crate::project::binding::UsedTarget;

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Deletion {
    dependencies: Vec<Dependency>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Dependency {
    path: PathBuf,
    at: usize,
    notice: EditNotice,
    used_from_another_file: bool,
}

#[derive(Default)]
pub(super) struct Cuts {
    spans: BTreeMap<FileId, Vec<Span>>,
    deleted: BTreeMap<FileId, Vec<Span>>,
}

impl Cuts {
    pub(super) fn covers(&self, file: FileId, at: usize) -> bool {
        self.spans
            .get(&file)
            .is_some_and(|spans| in_spans(spans, at))
    }
}
fn in_spans(spans: &[Span], at: usize) -> bool {
    spans.iter().any(|s| (s.start..s.end).contains(&at))
}

impl Rewrite<'_> {
    pub(super) fn delete(&mut self, request: EditRequest) -> Result<()> {
        let p = self.project;
        let mut groups = Vec::new();
        let mut other = Vec::new();
        let mut moves = Vec::new();
        let mut renames = Vec::new();
        let mut remove = Vec::new();
        let mut gaps = Vec::new();
        let mut selected = BTreeMap::<FileId, Vec<Declaration>>::new();
        for (index, edit) in request.edits.into_iter().enumerate() {
            match edit.operation {
                Operation::DeleteDeclaration => {
                    let (file, decls) = self.declarations(index, edit.target)?;
                    selected.entry(file).or_default().extend(decls);
                }
                Operation::RemoveReexport => remove.push(edit),
                Operation::RenameSymbol => renames.push(edit),
                op if op.moves() => moves.push(edit),
                _ => other.push(edit),
            }
        }
        // Each binding needs a reference check. The physical cuts, however,
        // are a union: patterns share a statement and a suite can subsume a test.
        for (file, mut decls) in selected {
            let source = p.sources.get(file);
            decls.sort_by_key(|d| (d.range.start, std::cmp::Reverse(d.range.end), d.anchor));
            let mut covered = None;
            let mut checked = HashSet::new();
            for d in &decls {
                if covered.is_none_or(|end| d.range.end > end) {
                    self.files.entry(file).or_default().push(
                        Operation::DeleteDeclaration,
                        d.anchor,
                        String::new(),
                    );
                    covered = Some(d.range.end);
                }
                if matches!(d.kind, Kind::Statement | Kind::Export) || !checked.insert(d.anchor) {
                    continue;
                }
                let start = source.text.offset(d.anchor).expect("declaration");
                let group = match p.reference_group(file, start) {
                    Ok(group) => group,
                    Err(Failure::Incomplete(missing)) => {
                        gaps.extend(missing);
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                for o in &group.declarations {
                    if o.location.file != source.display
                        || !decls.iter().any(|other| other.anchor == o.location.start)
                    {
                        return Err(format!(
                            "{} select all declarations of one symbol by name",
                            p.place(file, start)
                        )
                        .into());
                    }
                    checked.insert(o.location.start);
                }
                groups.push((file, group));
            }
        }
        if !gaps.is_empty() {
            // Several deleted exports can share one whole-module use.
            gaps.sort_by(|a, b| a.location.cmp(&b.location));
            gaps.dedup();
            return Err(Failure::Incomplete(gaps));
        }
        if !other.is_empty() {
            let selection = match p.edit(EditRequest { edits: other })? {
                Outcome::Ready(s) => s,
                Outcome::Unselected(u) => return Err(Failure::Selection(Box::new(u))),
                Outcome::Rejected(r) => return Err(Failure::Rejected(Box::new(r))),
            };
            self.notices.extend(selection.notices);
            for file in selection.files {
                self.files
                    .entry(self.ids[file.display.as_str()])
                    .or_default()
                    .edits
                    .extend(file.edits);
            }
        }
        self.cuts = self.cuts()?;
        if !moves.is_empty() {
            self.moves(EditRequest { edits: moves })?;
        }
        for edit in renames {
            self.rename(edit)?;
        }
        let mut uses = BTreeMap::<FileId, BTreeSet<usize>>::new();
        let mut mocks = BTreeMap::<FileId, Vec<&str>>::new();
        for (file, group) in &groups {
            for o in &group.occurrences {
                let id = self.ids[o.location.file.as_str()];
                let source = p.sources.get(id);
                let at = source.text.offset(o.location.start).expect("reference");
                if o.roles.contains(&Role::Declaration) && o.roles.contains(&Role::Export) {
                    mocks.entry(*file).or_default().push(&o.name);
                }
                if self.cuts.covers(id, at) {
                    continue;
                }
                if o.roles.contains(&Role::Import) {
                    self.files.entry(id).or_default().drop_imports.insert(at);
                } else {
                    uses.entry(id).or_default().insert(at);
                }
            }
        }
        let mut blockers = BTreeMap::new();
        for (file, places) in uses {
            self.callers(file, places, &mut remove, &mut blockers)?;
        }
        if !blockers.is_empty() {
            let users = if blockers.len() == 1 {
                "declaration or statement still uses"
            } else {
                "declarations or statements still use"
            };
            let mut rejection = refactor::rejection(format!(
                "{} {users} the selected code. Change them first or in the same batch. Each row includes an entry if that code should also be deleted.",
                blockers.len()
            ));
            rejection.edit = None;
            rejection.kind = crate::editing::RejectionKind::RemainingUses;
            for line in blockers.values() {
                rejection.message.push('\n');
                rejection.message.push_str(line);
            }
            return Err(Failure::Rejected(Box::new(rejection)));
        }
        self.remove(EditRequest { edits: remove })?;
        for (file, names) in mocks {
            self.mocks(file, &names)?;
        }
        self.dependencies_left();
        Ok(())
    }

    /// A name selects a symbol, including all of its overload declarations.
    /// A statement anchor on a named declaration cannot bypass its uses.
    fn declarations(&self, index: usize, target: ShowQuery) -> Result<(FileId, Vec<Declaration>)> {
        let p = self.project;
        let show = p.show_edit(target)?;
        match show.outcome {
            ShowOutcome::Found(found) => {
                let file = self.ids[found.file.as_str()];
                let d = found.declaration;
                if matches!(d.kind, Kind::Statement | Kind::Variable) {
                    let named: Vec<_> = p
                        .outline(&p.sources.get(file).path)?
                        .entries
                        .into_iter()
                        .filter(|entry| entry.range == d.range && entry.key.is_some())
                        .collect();
                    if named.len() > 1 && matches!(show.query, Selector::Name(_)) {
                        return Err(format!(
                            "{}:{}:{} select the whole binding statement with at",
                            found.file, d.range.start.line, d.range.start.column
                        )
                        .into());
                    }
                    if !named.is_empty() {
                        return Ok((file, named));
                    }
                }
                Ok((file, vec![d]))
            }
            ShowOutcome::Ambiguous(ref candidates) if matches!(show.query, Selector::Name(_)) => {
                let file = self.ids[candidates[0].file.as_str()];
                let source = p.sources.get(file);
                let mut declarations = Vec::new();
                let mut symbol = None;
                for candidate in candidates {
                    let same = candidate.file == source.display && {
                        let at = source.text.offset(candidate.anchor).expect("candidate");
                        p.bindings
                            .single_symbol(file, at)
                            .is_some_and(|id| *symbol.get_or_insert(id) == id)
                    };
                    if !same {
                        return Err(Failure::Selection(Box::new(Unselected {
                            edit: index,
                            file: show.file,
                            query: show.query,
                            outcome: show.outcome,
                        })));
                    }
                    let at = p.show(ShowQuery::At {
                        file: source.path.clone(),
                        position: candidate.anchor,
                    })?;
                    let ShowOutcome::Found(found) = at.outcome else {
                        return Err(
                            format!("{} ambiguous declaration anchor", source.display).into()
                        );
                    };
                    declarations.push(found.declaration);
                }
                Ok((file, declarations))
            }
            outcome => Err(Failure::Selection(Box::new(Unselected {
                edit: index,
                file: show.file,
                query: show.query,
                outcome,
            }))),
        }
    }

    fn cuts(&mut self) -> Result<Cuts> {
        let mut cuts = Cuts::default();
        for (&file, edits) in &mut self.files {
            let source = self.project.sources.get(file);
            for (index, edit) in edits.edits.iter_mut().enumerate() {
                edit.index = index;
            }
            let text = match crate::editing::selected_text(
                self.parser,
                &source.path,
                &source.display,
                &source.text,
                &edits.edits,
            )? {
                Outcome::Ready(text) => text,
                Outcome::Unselected(u) => return Err(Failure::Selection(Box::new(u))),
                Outcome::Rejected(r) => return Err(Failure::Rejected(Box::new(r))),
            };
            // Rebinding the edited file distinguishes an import whose
            // last use was cut from one still present in replacement text.
            let p = self.project;
            let used = p.bindings.used_names(file);
            if used.iter().any(|n| p.bindings.used_import(n).is_some()) {
                let proposed = std::sync::Arc::new(crate::source::SourceText::new(text.proposed));
                let name = crate::input::exact_path(&source.path)?;
                let ast = self
                    .parser
                    .parse(proposed.as_str(), name)
                    .map_err(|e| InputError::unparsable(e, &proposed, &source.path))?;
                let retained = crate::project::BoundFile::new(&ast, &proposed, name, self.parser)?
                    .used_imports();
                for n in used {
                    if let Some(at) = p.bindings.used_import(&n)
                        && !retained.contains(p.bindings.used_text(&n))
                    {
                        edits.drop_imports.insert(at);
                    }
                }
            }
            for edit in text.edits {
                for change in edit.changes {
                    cuts.spans.entry(file).or_default().push(change.span);
                    if edit.operation == Operation::DeleteDeclaration {
                        cuts.deleted.entry(file).or_default().push(change.span);
                    }
                }
            }
        }
        Ok(cuts)
    }

    /// Prefer the innermost test statement or named statement-list
    /// declaration. Use the surrounding top-level statement as a fallback.
    fn callers(
        &mut self,
        file: FileId,
        places: BTreeSet<usize>,
        remove: &mut Vec<Edit>,
        rows: &mut BTreeMap<(String, SourcePosition), String>,
    ) -> Result<()> {
        let p = self.project;
        let source = p.sources.get(file);
        let ast = self.parse(file)?;
        let entries = p.outline(&source.path)?.entries;
        let mut statements = Vec::new();
        for owner in ast.source_walk() {
            for &stmt in ids(ast.node(owner), "statements") {
                let span = ast.token_span(stmt);
                let start = source.text.position(span.start);
                let end = source.text.position(span.end);
                let decl = entries
                    .iter()
                    .find(|d| d.range.start == start && d.range.end == end && d.key.is_some());
                if owner == ast.root_id()
                    || decl.is_some()
                    || crate::navigation::test_call(&ast, stmt).is_some()
                {
                    statements.push((stmt, span, decl));
                }
            }
        }
        for at in places {
            let Some(&(stmt, span, decl)) = statements
                .iter()
                .filter(|(_, s, _)| (s.start..s.end).contains(&at))
                .min_by_key(|(_, s, _)| s.end - s.start)
            else {
                return Err(format!(
                    "{} cannot locate the surrounding statement",
                    p.place(file, at)
                )
                .into());
            };
            let (anchor, label, entry) = if ast.node(stmt).syntax_kind == K::ExportDeclaration {
                let Some(group) = id(ast.node(stmt), "exportClause") else {
                    return Err(format!("{} cannot remove an export *", p.place(file, at)).into());
                };
                let Some(name) = ids(ast.node(group), "elements")
                    .iter()
                    .find(|&&n| {
                        let span = ast.token_span(n);
                        (span.start..span.end).contains(&at)
                    })
                    .and_then(|&n| id(ast.node(n), "name"))
                else {
                    return Err(format!("{} unsupported re-export", p.place(file, at)).into());
                };
                let key = crate::navigation::name_key(&ast, name).ok_or_else(|| {
                    format!("{} cannot read the exported name", p.place(file, at))
                })?;
                let offset = ast.token_span(name).start;
                if self
                    .files
                    .get(&file)
                    .is_some_and(|e| e.drop_exports.contains(&offset))
                {
                    continue;
                }
                let mut selected = None;
                for (index, edit) in remove.iter().enumerate() {
                    if let ShowQuery::Name {
                        file: Some(path),
                        name,
                    } = &edit.target
                        && name == &key
                        && p.searched_file(path)? == file
                    {
                        selected = Some(index);
                        break;
                    }
                }
                if let Some(index) = selected {
                    remove.remove(index);
                    self.files
                        .entry(file)
                        .or_default()
                        .drop_exports
                        .insert(offset);
                    // The declaration itself is gone, so there is no
                    // destination and no importer is rerouted.
                    self.removed_export(file, offset, &key, 0)?;
                    continue;
                }
                (
                    source.text.position(offset),
                    format!("export {key}"),
                    serde_json::json!({"operation":"remove_reexport","file":source.path,"name":key}),
                )
            } else {
                let anchor = decl.map_or_else(|| source.text.position(span.start), |d| d.anchor);
                let show = p.show(ShowQuery::At {
                    file: source.path.clone(),
                    position: anchor,
                })?;
                let ShowOutcome::Found(found) = show.outcome else {
                    return Err(format!(
                        "{} cannot select the surrounding statement",
                        p.place(file, at)
                    )
                    .into());
                };
                let d = found.declaration;
                let entry = serde_json::json!({"operation":"delete_declaration","file":source.path,"at":format!("{}:{}",anchor.line,anchor.column)});
                let label = if let Some((call, name)) = crate::navigation::test_call(&ast, stmt) {
                    let name = name
                        .map(|n| crate::navigation::written(&ast, n))
                        .unwrap_or_default();
                    format!("statement {call}({name})")
                } else {
                    format!("{} {}", d.kind, d.label)
                };
                (anchor, label, entry)
            };
            let line = format!(
                "{}:{}:{} {label} {entry}",
                crate::input::exact_path(&source.path)?,
                anchor.line,
                anchor.column
            );
            rows.insert((source.display.clone(), anchor), line);
        }
        Ok(())
    }

    fn dependencies_left(&mut self) {
        let cuts = &self.cuts;
        let p = self.project;
        let mut dependencies = BTreeMap::new();
        for (&file, spans) in &cuts.deleted {
            for used in p.bindings.used_names(file) {
                if !in_spans(spans, used.span.start) {
                    continue;
                }
                let UsedTarget::Declared(sites) = p.bindings.used_target(&used) else {
                    continue;
                };
                for site in sites {
                    if !site.is_meant
                        || !p.bindings.is_searched(site.file)
                        || cuts.covers(site.file, site.start)
                    {
                        continue;
                    }
                    let Some(kind) = p.declared_kind(site.file, site.start) else {
                        continue;
                    };
                    let Some(name) = p.declared_selector(site.file, site.start) else {
                        continue;
                    };
                    let source = p.sources.get(site.file);
                    let dep = dependencies
                        .entry((&source.path, site.start))
                        .or_insert_with(|| Dependency {
                            path: source.path.clone(),
                            at: site.start,
                            notice: EditNotice {
                                after: None,
                                file: source.display.clone(),
                                position: Some(source.text.position(site.start)),
                                message: format!("{kind} {name}"),
                            },
                            used_from_another_file: false,
                        });
                    dep.used_from_another_file |= file != site.file;
                }
            }
        }
        self.deletion = Some(Deletion {
            dependencies: dependencies.into_values().collect(),
        });
    }
}

impl RepointCheck {
    pub(in crate::project::editing) fn leftovers(
        &self,
        p: &Project,
        batch: &mut PreparedBatch,
    ) -> std::result::Result<(), AnalysisError> {
        let Some(deletion) = &self.deletion else {
            return Ok(());
        };
        for dep in &deletion.dependencies {
            let offset = match batch.files().iter().find(|f| f.path() == dep.path) {
                Some(f) => match f.proposed_offset(dep.at) {
                    Some(at) => at,
                    None => continue,
                },
                None => dep.at,
            };
            let file = p.searched_file(&dep.path)?;
            let mut row = dep.notice.clone();
            match p.reference_group(file, offset) {
                Ok(group) => {
                    let source = p.sources.get(file);
                    let anchor = source.text.position(offset);
                    let outline = p.outline(&dep.path)?;
                    let own = outline.entries.iter().position(|d| d.anchor == anchor);
                    let mut uses = group
                        .occurrences
                        .iter()
                        .filter(|o| o.roles.contains(&Role::Use));
                    if uses.clone().any(|o| o.location.file != source.display) {
                        continue;
                    }
                    if uses.any(|o| {
                        !own.is_some_and(|i| {
                            let range = &outline.entries[i].range;
                            (range.start..range.end).contains(&o.location.start)
                        })
                    }) {
                        if !dep.used_from_another_file || !own.is_some_and(|i| outline.exported(i))
                        {
                            continue;
                        }
                        row.message.push_str(" is now used only in its own file");
                    } else {
                        row.message.push_str(" is now unused");
                    }
                }
                Err(Failure::Incomplete(gaps)) => {
                    let gap = &gaps[0];
                    let at = gap.location.start;
                    let path = p
                        .config
                        .parent()
                        .expect("absolute config")
                        .join(&gap.location.file);
                    row.message.push_str(&format!(
                        " not judged: {}:{}:{}: {}",
                        path.display(),
                        at.line,
                        at.column,
                        gap.message
                    ));
                }
                Err(Failure::Refused(why)) => row.message.push_str(&format!(" not judged: {why}")),
                Err(Failure::Analysis(e)) => return Err(e),
                Err(Failure::Rejected(_) | Failure::Selection(_)) => unreachable!(),
            }
            batch.notices.push(row);
        }
        for i in 0..batch.files().len() {
            let f = &batch.files()[i];
            if !p
                .outline(f.path())?
                .entries
                .iter()
                .any(|d| !matches!(d.kind, Kind::Import | Kind::Export))
            {
                let first = |text: &str| {
                    let t = crate::lexer::Lexer::new(text, crate::lexer::shebang_end(text)).next();
                    (t.start < t.end)
                        .then(|| crate::source::SourceText::new(text.into()).position(t.start))
                };
                batch.notices.push(EditNotice {
                    after: Some((f.display().into(), first(f.proposed_text()))),
                    file: f.display().into(),
                    position: first(f.original_text()),
                    message: EditNotice::no_declaration(f.path()),
                });
            }
        }
        Ok(())
    }
}
