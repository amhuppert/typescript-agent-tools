//! Transparent lexical aliases follow the binder's spelling graph. The
//! remaining sites of the same reference answer are semantic reads, such
//! as a module property or the remote end of a binding pattern.
use super::*;
use crate::editing::{Edit, PreparedBatch, RenameTokens};
use crate::navigation::{Kind, ShowOutcome};
use crate::references::Occurrence;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Rename {
    pub(super) file: PathBuf,
    pub(super) old: String,
    new: String,
    expected: Vec<Occurrence>,
    others: OtherBindings,
}

impl Rewrite<'_> {
    pub(super) fn rename(&mut self, edit: Edit) -> Result<()> {
        let p = self.project;
        let show = p.show_edit(edit.target)?;
        let ShowOutcome::Found(found) = show.outcome else {
            return Err(Failure::Selection(Box::new(Unselected {
                edit: 0,
                file: show.file,
                query: show.query,
                outcome: show.outcome,
            })));
        };
        if !matches!(
            found.declaration.kind,
            Kind::Function
                | Kind::Class
                | Kind::Interface
                | Kind::Variable
                | Kind::Type
                | Kind::Enum
                | Kind::Namespace
        ) {
            return Err(
                "select a lexical declaration, members cannot be renamed as local bindings"
                    .to_owned()
                    .into(),
            );
        }
        let file = self.ids[found.file.as_str()];
        let source = p.sources.get(file);
        let anchor = found.declaration.anchor;
        let start = source.text.offset(anchor).expect("anchor");
        let group = self.surviving(p.all_references(file, start)?);
        let symbol = &group.declarations[0];
        let old = &symbol.name;
        if symbol.location.file != found.file
            || symbol.location.start != anchor
            || found.declaration.key.as_ref() != Some(old)
        {
            return Err("select the original named declaration, not an alias"
                .to_owned()
                .into());
        }
        let new = edit.fragment;
        if !crate::editing::valid_rename(&new) {
            return Err("give a non-keyword identifier valid in strict mode"
                .to_owned()
                .into());
        }
        if old == &new {
            return Err("choose a different name".to_owned().into());
        }
        let (lexical, symbol) = p.single_group(file, anchor)?.ok_or_else(|| {
            format!(
                "{} expected complete lexical references",
                p.place(file, start)
            )
        })?;
        let Some(sites) = p.bindings.rename_sites(symbol, old, p.sources.ids()) else {
            return Err(format!(
                "{} an import or export is shared with another symbol",
                p.place(file, start)
            )
            .into());
        };
        let lexical: HashSet<_> = lexical
            .occurrences
            .into_iter()
            .map(|o| (self.ids[o.location.file.as_str()], o.location.start))
            .collect();
        let mut by_file = BTreeMap::<FileId, Vec<_>>::new();
        for o in &group.occurrences {
            if &o.name == old {
                let id = self.ids[o.location.file.as_str()];
                let anchor = o.location.start;
                let at = p.sources.get(id).text.offset(anchor).expect("reference");
                let semantic = !lexical.contains(&(id, anchor));
                if semantic || sites.contains(&(id, at)) {
                    by_file.entry(id).or_default().push((at, anchor, semantic));
                }
            }
        }
        for (id, places) in by_file {
            let ast = self.parse(id)?;
            let tokens = RenameTokens::collect(&ast);
            for span in tokens.links() {
                if &ast.source()[span.start..span.end] == old
                    && !self.cuts.covers(id, span.start)
                    && p.bindings.link_follows_rename(id, span.start, old, &sites)
                {
                    self.files.entry(id).or_default().push(
                        Operation::RenameSymbol,
                        p.sources.get(id).text.position(span.start),
                        new.clone(),
                    );
                }
            }
            let mut keys = HashMap::new();
            for node in ast.source_walk() {
                let n = ast.node(node);
                match n.syntax_kind {
                    K::PropertyAccessExpression | K::QualifiedName => {
                        if let Some(name) = syntax::id(n, "name").or_else(|| syntax::id(n, "right"))
                        {
                            keys.insert(ast.token_span(name).start, false);
                        }
                    }
                    K::BindingElement => {
                        let prop = syntax::id(n, "propertyName");
                        if let Some(key) = prop.or_else(|| syntax::id(n, "name"))
                            && syntax::id(n, "initializer").is_none()
                            && syntax::id(n, "dotDotDotToken").is_none()
                        {
                            keys.insert(ast.token_span(key).start, prop.is_none());
                        }
                    }
                    _ => {}
                }
            }
            for (at, anchor, semantic) in places {
                let edit = self.files.entry(id).or_default();
                if semantic {
                    match keys.get(&at) {
                        Some(true) => {
                            edit.push(Operation::RenameBinding, anchor, format!("{new}: {old}"));
                            continue;
                        }
                        Some(false) => {}
                        None => {
                            self.blocked.insert(format!(
                                "{} cannot safely rename this use of {old}",
                                p.place(id, at)
                            ));
                            continue;
                        }
                    }
                }
                if let Err(reason) = tokens.identifier(at) {
                    self.blocked.insert(format!("{} {reason}", p.place(id, at)));
                    continue;
                }
                edit.push(Operation::RenameSymbol, anchor, new.clone());
            }
        }
        let exported = group
            .occurrences
            .iter()
            .any(|o| o.roles.contains(&Role::Declaration) && o.roles.contains(&Role::Export));
        self.renames.push(Rename {
            file: source.path.clone(),
            old: old.clone(),
            others: p.other_bindings(&new, symbol),
            new,
            expected: group.occurrences,
        });
        if exported {
            self.mocks(file, &[old])?;
        }
        Ok(())
    }
}

impl Rename {
    /// Map all original sites, even aliases, through the composed byte
    /// changes, then ask the proposed project the same reference question.
    pub(super) fn verify(&self, p: &Project, batch: &PreparedBatch) -> Result<Option<String>> {
        let mut expected = self.expected.clone();
        let mut definition = None;
        for f in batch.files() {
            let original = crate::source::SourceText::new(f.original_text().to_owned());
            let proposed = crate::source::SourceText::new(f.proposed_text().to_owned());
            expected.retain_mut(|o| {
                let loc = &mut o.location;
                if loc.file != f.display() {
                    return true;
                }
                let start = original.offset(loc.start).expect("reference");
                let end = original.offset(loc.end).expect("reference");
                let mut offset = start;
                let mut len = end - start;
                for edit in f.edits() {
                    for change in &edit.changes {
                        if change.span.end <= start {
                            offset =
                                offset + change.text.len() - (change.span.end - change.span.start);
                        } else if change.span.start <= start {
                            if !matches!(
                                edit.operation,
                                Operation::RenameSymbol | Operation::RenameBinding
                            ) {
                                return false;
                            }
                            o.name.clone_from(&self.new);
                            len = self.new.len();
                        }
                    }
                }
                loc.start = proposed.position(offset);
                loc.end = proposed.position(offset + len);
                if f.path() == self.file && o.roles.contains(&Role::Declaration) {
                    definition = Some(offset);
                }
                true
            });
        }
        let Some(start) = definition else {
            return Ok(Some(
                "the declaration must lie in a searched project file".into(),
            ));
        };
        let file = p.searched_file(&self.file)?;
        let Some(symbol) = p.bindings.single_symbol(file, start) else {
            return Ok(Some(format!(
                "{} the renamed binding is ambiguous",
                p.place(file, start)
            )));
        };
        let group = p.all_references(file, start)?;
        if group.occurrences != expected {
            let mut places = BTreeSet::new();
            for o in expected
                .iter()
                .filter(|o| !group.occurrences.contains(o))
                .chain(group.occurrences.iter().filter(|o| !expected.contains(o)))
            {
                let loc = &o.location;
                places.insert(format!(
                    "{}:{}:{}",
                    loc.file, loc.start.line, loc.start.column
                ));
            }
            return Ok(Some(format!(
                "the rename would capture or lose references in the proposed project:\n{}",
                places.into_iter().collect::<Vec<_>>().join("\n")
            )));
        }
        if p.other_bindings(&self.new, symbol) != self.others {
            return Ok(Some(format!(
                "the refactoring would change other references or exports of `{}`",
                self.new
            )));
        }
        Ok(None)
    }
}
