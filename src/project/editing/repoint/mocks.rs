//! Test runners take paths as strings. Warn without changing their factories.
use super::*;

impl Rewrite<'_> {
    pub(super) fn mocks(&mut self, old: FileId, names: &[&str]) -> Result<()> {
        if names.is_empty() {
            return Ok(());
        }
        let p = self.project;
        let target = &p.sources.get(old).path;
        let files = BindingFiles::Retained(&p.bindings);
        for file in p
            .sources
            .ids()
            .filter(|&file| p.bindings.is_searched(file) && !files.file_is_json(file))
        {
            let source = p.sources.get(file);
            let text = source.text.as_str();
            if !text.contains("vi.") && !text.contains("jest.") {
                continue;
            }
            let ast = self.parse(file)?;
            for node in ast.source_walk() {
                let call = ast.node(node);
                if call.syntax_kind != K::CallExpression {
                    continue;
                }
                let Some(access) = id(call, "expression") else {
                    continue;
                };
                let member = ast.node(access);
                if member.syntax_kind != K::PropertyAccessExpression {
                    continue;
                }
                let Some(object @ ("vi" | "jest")) =
                    id(member, "expression").and_then(|n| ast.identifier_name(n))
                else {
                    continue;
                };
                let Some(method) = id(member, "name").and_then(|n| ast.identifier_name(n)) else {
                    continue;
                };
                let [path, rest @ ..] = ids(call, "arguments") else {
                    continue;
                };
                if !syntax::is_string_literal_like(&ast, *path) {
                    continue;
                }
                let at = ast.token_span(node).start;
                if self.cuts.covers(file, at) {
                    continue;
                }
                let module = crate::navigation::name_key(&ast, *path)
                    .ok_or_else(|| format!("{} expected exact module text", p.place(file, at)))?;
                let mut known = files
                    .reference_module_sites(file)
                    .into_iter()
                    .filter(|&site| files.reference_module_specifier(site) == module);
                let matches = if let Some(site) = known.next() {
                    p.bindings.reference_module_file(site) == Some(old)
                } else {
                    p.module_like(Some(file), &source.path, target, Some(&module))? == module
                };
                if !matches {
                    continue;
                }
                let rename = !self.renames.is_empty()
                    && self
                        .renames
                        .iter()
                        .any(|r| r.file == *target && names.contains(&r.old.as_str()));
                if rename && rest.is_empty() {
                    continue;
                }
                if let Some(factory) = rest.first() {
                    let span = ast.token_span(*factory);
                    if !ast.source_walk().any(|n| {
                        contains(span, ast.token_span(n))
                            && crate::navigation::name_key(&ast, n)
                                .is_some_and(|key| names.contains(&key.as_str()))
                    }) {
                        continue;
                    }
                }
                let span = ast.token_span(*path);
                let why = if rename {
                    "still names the old export"
                } else {
                    "still names the old module"
                };
                self.notices.push(EditNotice {
                    after: None,
                    file: source.display.clone(),
                    position: Some(source.text.position(at)),
                    message: format!("{object}.{method}({}) {why}", &text[span.start..span.end]),
                });
            }
        }
        Ok(())
    }
}
