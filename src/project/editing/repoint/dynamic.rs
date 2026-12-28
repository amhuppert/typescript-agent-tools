//! Module references outside static import and export declarations.
use super::*;

impl Rewrite<'_> {
    pub(super) fn dynamic(&mut self, file: FileId, ast: &Ast<'_>, edits: &mut Edits) -> Result<()> {
        let p = self.project;
        let source = p.sources.get(file);
        let mut handled = HashSet::new();
        let mut changes = BTreeMap::new();
        for node in ast.source_walk() {
            let Some((literal, keys)) = dynamic_site(ast, node) else {
                continue;
            };
            let span = ast.token_span(literal);
            let Some(from) = p.module_at(file, span) else {
                continue;
            };
            let mut matches = Vec::new();
            for &(key, _) in &keys {
                let at = ast.token_span(key).start;
                handled.insert(at);
                if let Some(name) = ast.identifier_name(key)
                    && let Some(i) = self
                        .routes
                        .iter()
                        .position(|r| r.matches(file, at, from, name))
                {
                    matches.push(i);
                }
            }
            let Some(&first) = matches.first() else {
                continue;
            };
            let dest = &self.routes[first].proof.destination;
            if keys.len() != matches.len()
                || matches
                    .iter()
                    .any(|&i| self.routes[i].proof.destination != *dest)
                || source.path == *dest
            {
                self.blocked.insert(format!(
                    "{} cannot repoint only part of a module pattern or import itself",
                    p.place(file, span.start)
                ));
                continue;
            }
            let example = crate::navigation::name_key(ast, literal).ok_or_else(|| {
                format!(
                    "{} module specifier has no exact text",
                    p.place(file, span.start)
                )
            })?;
            let module = p.module_like(Some(file), &source.path, dest, Some(&example))?;
            let single = ast.source()[span.start..].starts_with('\'');
            changes.insert(
                span.start,
                Style {
                    single,
                    ..Style::of(ast)
                }
                .quote(&module),
            );
            for ((key, shorthand), i) in keys.into_iter().zip(matches) {
                let route = &mut self.routes[i];
                route.changed.insert(file);
                if route.exported != route.proof.name {
                    let name = if shorthand {
                        format!("{}: {}", route.proof.name, route.exported)
                    } else {
                        route.proof.name.clone()
                    };
                    changes.insert(ast.token_span(key).start, name);
                }
            }
        }
        let lexical: HashSet<_> = p
            .bindings
            .used_names(file)
            .into_iter()
            .map(|n| n.span.start)
            .collect();
        for route in &self.routes {
            if !p.bindings.imported_files(file).any(|id| id == route.old) {
                continue;
            }
            for o in &route.group.occurrences {
                if o.location.file != source.display
                    || !o.roles.contains(&Role::Use)
                    || o.name != route.exported
                {
                    continue;
                }
                let at = source.text.offset(o.location.start).expect("reference");
                if !lexical.contains(&at)
                    && !handled.contains(&at)
                    && !o.roles.contains(&Role::Import)
                    && !o.roles.contains(&Role::Export)
                {
                    self.blocked.insert(format!(
                        "{} cannot repoint {} on a namespace or module object",
                        p.place(file, at),
                        o.name
                    ));
                }
            }
        }
        for (at, text) in changes {
            edits.push(Operation::Repoint, source.text.position(at), text);
        }
        Ok(())
    }
}

/// Supported syntax for a reference that reads a module directly.
/// For a binding pattern only shorthand keys need an explicit local end.
fn dynamic_site(ast: &Ast<'_>, node: NodeId) -> Option<(NodeId, Vec<(NodeId, bool)>)> {
    let n = ast.node(node);
    let awaited = |expr| {
        let expr = ast.node(syntax::skip_parentheses(ast, expr));
        if expr.syntax_kind != K::AwaitExpression {
            return None;
        }
        syntax::import_call_specifier(ast, syntax::skip_parentheses(ast, id(expr, "expression")?))
    };
    match n.syntax_kind {
        K::ImportType => {
            let literal = syntax::literal_import_type_specifier(ast, n)?;
            let mut key = id(n, "qualifier")?;
            while let Some(left) = id(ast.node(key), "left") {
                key = left;
            }
            Some((literal, vec![(key, false)]))
        }
        K::PropertyAccessExpression => Some((
            awaited(id(n, "expression")?)?,
            vec![(id(n, "name")?, false)],
        )),
        K::VariableDeclaration => {
            let pattern = ast.node(id(n, "name")?);
            if pattern.syntax_kind != K::ObjectBindingPattern {
                return None;
            }
            let literal = awaited(id(n, "initializer")?)?;
            let mut keys = Vec::new();
            for &element in ids(pattern, "elements") {
                let element = ast.node(element);
                let property = id(element, "propertyName");
                keys.push((
                    property.or_else(|| id(element, "name"))?,
                    property.is_none(),
                ));
            }
            Some((literal, keys))
        }
        _ => None,
    }
}
