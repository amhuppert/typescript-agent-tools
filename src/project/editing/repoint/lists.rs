//! Rebuild each affected import and export list once, even when several
//! routes split or converge on the same statement.
use super::*;

/// One original statement, possibly split into several, or removed.
struct Statement {
    node: NodeId,
    list: List,
    dirty: bool,
    removal: bool,
    split: Vec<List>,
}

pub(super) fn merge(lists: &mut Vec<List>, mut list: List) {
    if let Some(existing) = lists.iter_mut().find(|l| compatible(l, &list)) {
        append(existing, &mut list)
    } else {
        lists.push(list);
    }
}

fn compatible(a: &List, b: &List) -> bool {
    a.module == b.module
        && a.export == b.export
        // TypeScript checkImportDeclaration (TS1363): import type
        // permits a default or named bindings, never both.
        && ((!a.type_only && !b.type_only)
            || a.names.iter().chain(&b.names).all(|n|n.form==Form::Named))
        && !a
            .names
            .iter()
            .chain(&b.names)
            .any(|n| n.form == Form::Namespace)
}

fn append(a: &mut List, b: &mut List) {
    if a.type_only != b.type_only {
        let type_list = if a.type_only { &mut *a } else { &mut *b };
        type_list.type_only = false;
        for spec in &mut type_list.names {
            spec.binding.type_only = true;
        }
    }
    for spec in b.names.drain(..) {
        if !a
            .names
            .iter()
            .any(|n| n.binding == spec.binding && n.form == spec.form)
        {
            if spec.form == Form::Default {
                a.names.insert(0, spec)
            } else {
                a.names.push(spec)
            }
        }
    }
}

impl Rewrite<'_> {
    /// Process every affected list in a file as a unit: remove old ends
    /// first, then merge into surviving lists, then emit one edit per slot.
    pub(super) fn repoint(&mut self, file: FileId, ast: &Ast<'_>, edits: &mut Edits) -> Result<()> {
        let p = self.project;
        let source = p.sources.get(file);
        let style = Style::of(ast);
        let mut statements = Vec::new();
        let mut additions = Vec::new();
        for &node in ids(ast.root(), "statements") {
            let Some(mut list) = List::read(ast, node, style)
                .map_err(|e| format!("{} {e}", p.place(file, ast.token_span(node).start)))?
            else {
                continue;
            };
            let from = syntax::external_module_name(ast, node)
                .and_then(|m| p.module_at(file, ast.token_span(m)));
            let mut dirty = false;
            let mut removal = false;
            for mut spec in std::mem::take(&mut list.names) {
                if list.export
                    && (edits.drop_exports.contains(&spec.at)
                        || self
                            .routes
                            .iter()
                            .any(|r| r.old == file && r.remove == Some(spec.at)))
                {
                    removal = true;
                    dirty = true;
                    continue;
                }
                let route = self.routes.iter_mut().find(|r| {
                    from.is_some_and(|from| r.matches(file, spec.at, from, &spec.binding.imported))
                });
                let Some(route) = route else {
                    list.names.push(spec);
                    continue;
                };
                dirty = true;
                route.changed.insert(file);
                if source.path == route.proof.destination && !list.export {
                    if spec.binding.local != route.proof.name {
                        self.blocked.insert(format!(
                            "{} the destination imports {} under another name",
                            p.place(file, spec.at),
                            route.exported
                        ));
                    }
                    continue;
                }
                let module = if source.path == route.proof.destination {
                    None
                } else {
                    Some(p.module_like(
                        Some(file),
                        &source.path,
                        &route.proof.destination,
                        list.module.as_deref(),
                    )?)
                };
                spec.binding.imported.clone_from(&route.proof.name);
                spec.form = Form::Named;
                route.proof.edges.push((
                    source.display.clone(),
                    spec.binding.local.clone(),
                    if list.export {
                        Role::Export
                    } else {
                        Role::Import
                    },
                ));
                additions.push((
                    statements.len(),
                    List {
                        module,
                        names: vec![spec],
                        ..list.clone()
                    },
                ));
            }
            statements.push(Statement {
                node,
                list,
                dirty,
                removal,
                split: Vec::new(),
            });
        }
        if statements.iter().any(|s| s.removal) {
            // An import used by a local export stays if another specifier
            // of the same list, or any other declaration, still reads it.
            let mut removed = HashSet::new();
            let mut keep = HashSet::new();
            for name in p.bindings.used_names(file) {
                let Some(import) = p.bindings.used_import(&name) else {
                    continue;
                };
                let gone = statements.iter().any(|s| {
                    s.removal
                        && contains(ast.token_span(s.node), name.span)
                        && !s
                            .list
                            .names
                            .iter()
                            .any(|n| n.binding.imported == p.bindings.used_text(&name))
                });
                if gone {
                    removed.insert(import);
                } else if !self.cuts.covers(file, name.span.start) {
                    keep.insert(import);
                }
            }
            edits.drop_imports.extend(removed.difference(&keep));
        }
        for statement in &mut statements {
            let names = &mut statement.list.names;
            let n = names.len();
            names.retain(|s| !edits.drop_imports.contains(&s.at));
            statement.dirty |= names.len() != n;
        }
        // Split names stay by their original statement. Newly introduced
        // dependencies without an existing group go in the import block.
        let splits = additions.into_iter().map(|(i, l)| (Some(i), l));
        let inserted = edits.add.drain(..).map(|l| (None, l));
        let mut extra = Vec::new();
        for (index, mut add) in splits.chain(inserted) {
            if let Some(target) = statements.iter_mut().find(|s| compatible(&s.list, &add)) {
                let before = (target.list.names.len(), target.list.type_only);
                append(&mut target.list, &mut add);
                target.dirty |= before != (target.list.names.len(), target.list.type_only);
            } else if let Some(target) = statements
                .iter_mut()
                .flat_map(|s| &mut s.split)
                .find(|l| compatible(l, &add))
            {
                append(target, &mut add);
            } else if let Some(index) = index {
                statements[index].split.push(add);
            } else {
                merge(&mut extra, add);
            }
        }
        edits.add = extra;
        for s in statements.into_iter().filter(|s| s.dirty) {
            let span = ast.token_span(s.node);
            if let Err(e) = List::editable(ast, s.node) {
                self.blocked
                    .insert(format!("{} {e}", p.place(file, span.start)));
                continue;
            }
            let parts = std::iter::once(&s.list)
                .chain(&s.split)
                .filter(|l| !l.names.is_empty())
                .map(List::render)
                .collect::<Vec<_>>();
            let op = if s.removal {
                Operation::RemoveReexport
            } else {
                Operation::Repoint
            };
            edits.push(op, source.text.position(span.start), parts.join(style.eol));
        }
        edits.insert_imports(ast, &source.text, style);
        if self.routes.iter().any(|r| r.old == file)
            || self.deletion.is_some() && BindingFiles::Retained(&p.bindings).file_is_module(file)
        {
            edits.preserve_module(ast, &source.text, style);
        }
        self.dynamic(file, ast, edits)?;
        Ok(())
    }
}
