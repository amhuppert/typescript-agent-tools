//! The program of one file that no configuration is read for: its text alone,
//! with no library and no module resolution, for what its own declarations
//! decide. Every import leads nowhere, and a name that it declares denotes
//! what it does in a project.

use super::config::SemanticOptions;
use super::diagnostics::{Checking, FileOrigin, Unchecked};
use super::module_semantics::FileModuleSemantics;
use super::{Program, ProgramFile, capture, jsx};
use crate::Ast;
use crate::analysis::{InputError, InputErrorKind, Parser};
use crate::input::Case;
use crate::project::binding::{FileOptions, ModuleIndicators, ModuleResolution};
use crate::project::sources::{SourceFile, Sources};
use crate::source::SourceText;
use std::path::Path;
use std::sync::Arc;

impl Program {
    /// Of `ast`, parsed from `source`, the text of the file whose absolute
    /// path is `name`.
    pub(in crate::project) fn of_file(
        ast: &Ast<'_>,
        source: &Arc<SourceText>,
        name: &str,
        parser: &Parser,
    ) -> Result<Self, InputError> {
        let path = Path::new(name);
        let semantic = SemanticOptions::DEFAULT;
        let javascript = matches!(
            crate::script_kind(name),
            crate::ScriptKind::Js | crate::ScriptKind::Jsx
        );
        let indicators = ModuleIndicators::of(ast);
        let module = indicators.module(FileOptions::default());
        let facts = capture::collect(ast, source, indicators, module, parser, path)?;
        // Nothing is checked: `--show` reads a file whatever its errors are.
        let unchecked = Unchecked {
            no_check: true,
            declaration: false,
            skip_lib_check: false,
            library: false,
            skip_default_lib_check: false,
            json: false,
            file: crate::checking::FileChecking::new(javascript, source.as_str(), None),
        };
        let checking = Checking::new(unchecked, source, &facts);
        let mut sources = Sources::default();
        let id = sources.reserve();
        sources.capture(
            id,
            SourceFile {
                path: path.to_path_buf(),
                display: name.to_owned(),
                text: Arc::clone(source),
            },
        );
        Ok(Self {
            config: path.to_path_buf(),
            configurations: Vec::new(),
            case: Case::detect(),
            sources,
            files: vec![ProgramFile {
                module_semantics: FileModuleSemantics {
                    implied_node_format: None,
                    emit_module_kind: semantic.module_kind,
                    default_resolution_mode: None,
                    import_syntax_affects_resolution: false,
                },
                search: true,
                paths: Vec::new(),
                modules: vec![ModuleResolution::Missing; facts.requests.len()],
                facts,
                jsx: jsx::FileJsx {
                    transform: jsx::Transform::Off,
                    base: jsx::Base::Unneeded,
                    namespace: None,
                },
                diagnostics: super::Diagnostics::new(FileOrigin::Project, checking),
                navigation: None,
            }],
            preserve_const_enums: semantic.preserve_const_enums,
            semantic,
            specifier_environment: Err(InputError {
                kind: InputErrorKind::Unsupported,
                message: "a file without a project has no module names".into(),
                path: Some(path.to_path_buf()),
                position: None,
            }),
            redirects: Vec::new(),
            #[cfg(test)]
            options: super::config::Options::for_extends_lookup(
                super::compatibility::CompilerSelection::typescript_7(),
            ),
        })
    }
}
