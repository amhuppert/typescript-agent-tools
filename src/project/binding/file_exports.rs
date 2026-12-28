//! What a file itself exports, as the binder binds it: the declarations and
//! aliases that join its module's exports, not those of an `export *`, a
//! namespace, or an ambient module in it.

use super::collect::{AliasBind, AliasKind, Host};
use super::inputs::BindingFiles;
use super::resolution::RefRef;
use crate::project::sources::FileId;
use crate::syntax_kind::SyntaxKind;

/// The name of a default export, and the word that makes one.
pub(in crate::project) const DEFAULT: &str = "default";

/// The name of what `export =` and `module.exports =` export.
const EXPORT_EQUALS: &str = "export=";

/// One declaration or alias of an export.
pub(in crate::project) struct FileExport {
    pub(in crate::project) name: String,
    pub(in crate::project) specifier: bool,
    /// Where the name starts that selects what is exported: of the
    /// declaration, of `y` in `export { x as y }`, of `x` in `export default x`
    /// and `module.exports = x`,
    /// or the word `default` where nothing has a name.
    pub(in crate::project) start: usize,
    pub(in crate::project) is_default: bool,
    /// An `export default` of what has no name.
    pub(in crate::project) is_anonymous: bool,
}

pub(in crate::project) struct FileExports {
    pub(in crate::project) names: Vec<FileExport>,
    /// How many `export *` it has.
    pub(in crate::project) stars: usize,
}

impl super::Bindings {
    pub(in crate::project) fn file_exports(&self, file: FileId) -> FileExports {
        let facts = &self.files[file.index()];
        let mut names: Vec<FileExport> = Vec::new();
        for declaration in &facts.decls {
            if let Some(export) = &declaration.export
                && export.0 == Host::File
            {
                let start = declaration.anchor.start;
                let is_default = export.1 == DEFAULT;
                names.push(FileExport {
                    name: export.1.to_string(),
                    specifier: false,
                    start,
                    is_default,
                    is_anonymous: is_default && self.index.occurrence_at(file, start).is_none(),
                });
            }
        }
        for alias in &facts.aliases {
            let (AliasBind::Export { host, name } | AliasBind::Both { host, name, .. }) =
                &alias.bind
            else {
                continue;
            };
            if *host != Host::File {
                continue;
            }
            let start = match alias.kind {
                // The alias of `export default a.b` is anchored at `default`.
                AliasKind::Entity { reference, .. }
                    if alias.native_kind == SyntaxKind::ExportAssignment =>
                {
                    let reference = RefRef {
                        file,
                        id: reference,
                    };
                    let files = BindingFiles::Retained(self);
                    files.reference(reference).span.start
                }
                // That of `module.exports = x` at `module`, and `x` is a use.
                AliasKind::Lexical { .. } if name == EXPORT_EQUALS => {
                    let assigned = self.index.next_occurrence(file, alias.span.end);
                    assigned.unwrap_or(alias.span.start)
                }
                _ => alias.span.start,
            };
            names.push(FileExport {
                name: name.clone(),
                specifier: alias.native_kind == SyntaxKind::ExportSpecifier,
                start,
                is_default: name == DEFAULT,
                is_anonymous: false,
            });
        }
        let stars = facts.stars.iter().filter(|star| star.host == Host::File);
        FileExports {
            names,
            stars: stars.count(),
        }
    }
}
