//! Source-file import inventories keep the loader's retained module request
//! identity. Reference search never resolves a second spelling of a module.

use super::ids::RequestId;
use super::inputs::BindingFiles;
use super::module_namespaces::ExportingObject;
use super::retained::File;
use super::{RequestKind, TypeBindingFailure};
use crate::{Span, project::sources::FileId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::project) struct ReferenceModuleSite {
    pub(super) file: FileId,
    pub(super) request: RequestId,
}

impl ReferenceModuleSite {
    pub(in crate::project) fn file(self) -> FileId {
        self.file
    }
}

#[derive(Clone, Copy)]
pub(in crate::project) struct ReferenceModuleSiteFacts {
    /// Explicit type-only/import-type override, before any file-mode rule.
    pub(in crate::project) mode: Option<super::ResolutionMode>,
    pub(in crate::project) emit_mode: Option<super::ResolutionMode>,
    pub(in crate::project) resolution_mode: Option<super::ResolutionMode>,
    pub(in crate::project) span: Span,
    pub(in crate::project) kind: RequestKind,
    pub(in crate::project) implicit: bool,
}

impl<'a> BindingFiles<'a> {
    /// `getExportsOfModuleWorker`'s actual export-star declaration request.
    /// The caller selects Symbol.Declarations; this only retains syntax facts.
    pub(in crate::project) fn reference_export_star_recipe(
        &self,
        file: FileId,
        declaration_span: Span,
    ) -> Result<(ReferenceModuleSite, bool), TypeBindingFailure> {
        let mut matches = self
            .file(file)
            .stars()
            .iter()
            .filter(|star| star.declaration_span == declaration_span);
        let star = matches.next().ok_or(TypeBindingFailure::NotRetained)?;
        if matches.next().is_some() {
            return Err(TypeBindingFailure::NotRetained);
        }
        Ok((
            ReferenceModuleSite {
                file,
                request: star.request,
            },
            star.type_only,
        ))
    }

    pub(in crate::project) fn file_is_declaration(&self, file: FileId) -> bool {
        self.file(file).declaration()
    }

    pub(in crate::project) fn file_is_json(&self, file: FileId) -> bool {
        self.file(file).json().is_some()
    }

    /// The request of a dynamic `import()` in `file` whose first argument's
    /// token is `specifier`: `None` when the binder recorded none, as for a
    /// call that names no module (`syntax::import_call_specifier`);
    /// otherwise the program file the loader resolved it to
    /// (`ModuleResolution::File`), if any.
    pub(in crate::project) fn dynamic_import_file(
        &self,
        file: FileId,
        specifier: Span,
    ) -> Option<Option<FileId>> {
        let file_facts = self.file(file);
        file_facts
            .requests()
            .iter()
            .zip(file_facts.modules())
            .find(|(request, _)| {
                matches!(request.kind, RequestKind::Dynamic) && request.span == specifier
            })
            .map(|(_, resolution)| match resolution {
                super::ModuleResolution::File(target) => Some(*target),
                _ => None,
            })
    }

    /// Candidate request inventory for `SourceFile.Imports` and the fallback
    /// of `forEachImport`. Source owns their distinct ancestor/name gates;
    /// neither may acquire a module before choosing its actual candidates.
    /// Static and dynamic requests retain their respective source order,
    /// followed by implicit requests. Augmentations are a separate inventory.
    pub(in crate::project) fn reference_module_sites(
        &self,
        file: FileId,
    ) -> Vec<ReferenceModuleSite> {
        let requests = self.file(file).requests();
        let mut sites = Vec::new();
        for (index, request) in requests.iter().enumerate() {
            if !matches!(request.kind, RequestKind::Augmentation { .. }) {
                sites.push(ReferenceModuleSite {
                    file,
                    request: RequestId::new(index),
                });
            }
        }
        // collectModuleReferences' existing ordering is stable. The retained
        // request index is exactly the input order, including filtered gaps;
        // using it only on ties preserves that result without sort scratch.
        let key = |site: &ReferenceModuleSite| {
            let request = &requests[site.request.index()];
            (
                request.implicit,
                request.kind.subtask_rank(),
                request.span.start,
                site.request.index(),
            )
        };
        sites.sort_unstable_by_key(key);
        sites
    }

    /// `Program.GetJSXRuntimeImportSpecifier`: the request of the automatic
    /// JSX runtime the loader imports for `file`, if it imports one.
    pub(in crate::project) fn jsx_runtime_site(&self, file: FileId) -> Option<ReferenceModuleSite> {
        super::jsx_names::runtime_request(self.file(file).requests())
            .map(|request| ReferenceModuleSite { file, request })
    }

    /// `getJsxNamespace` of an element in `file` (`program::jsx`). `None` in
    /// a file without JSX syntax.
    pub(in crate::project) fn jsx_namespace(&self, file: FileId) -> Option<&'a str> {
        self.file(file).jsx().namespace.as_deref()
    }

    pub(in crate::project) fn reference_module_site(
        &self,
        site: ReferenceModuleSite,
    ) -> ReferenceModuleSiteFacts {
        let request = &self.file(site.file).requests()[site.request.index()];
        ReferenceModuleSiteFacts {
            mode: request.mode,
            emit_mode: request.emit_mode,
            resolution_mode: request.resolution_mode,
            span: request.span,
            kind: request.kind,
            implicit: request.implicit.is_some(),
        }
    }

    /// Captured `GetImpliedNodeFormatForEmit` / `GetEmitModuleFormatOfFile`.
    pub(in crate::project) fn file_module_semantics(
        &self,
        file: FileId,
    ) -> crate::project::program::FileModuleSemantics {
        self.file(file).module_semantics()
    }

    pub(in crate::project) fn reference_module_specifier(
        &self,
        site: ReferenceModuleSite,
    ) -> &'a str {
        &self.file(site.file).requests()[site.request.index()].specifier
    }

    /// What resolution looked for, where it found no file.
    pub(in crate::project) fn reference_missing_module(
        &self,
        site: ReferenceModuleSite,
    ) -> Option<&'a crate::references::MissingModule> {
        self.file(site.file).requests()[site.request.index()]
            .missing
            .as_deref()
    }

    /// `GetResolvedModuleFromModuleSpecifier` observes raw resolution, before
    /// program admission, ambient symbol lookup, or export= resolution.
    pub(in crate::project) fn reference_resolved_module_path(
        &self,
        site: ReferenceModuleSite,
    ) -> Option<&'a str> {
        self.file(site.file).requests()[site.request.index()]
            .resolved_path
            .as_deref()
    }
}

impl super::Bindings {
    /// Each request of `file` that makes a module object a value, or its type
    /// a type, and names a module of the program: the specifier, whether it is
    /// an import type, and the module.
    pub(in crate::project) fn module_object_requests(
        &self,
        file: FileId,
    ) -> impl Iterator<Item = (Span, bool, ExportingObject)> + '_ {
        let File {
            requests, modules, ..
        } = &self.files[file.index()];
        let requests = requests.iter().zip(modules).enumerate();
        requests.filter_map(move |(index, (request, resolution))| {
            let is_type = match request.kind {
                RequestKind::ImportType => true,
                RequestKind::Dynamic => false,
                RequestKind::Import { .. }
                | RequestKind::ReExport
                | RequestKind::Require
                | RequestKind::Augmentation { .. } => return None,
            };
            let target = match resolution {
                super::ModuleResolution::File(target) => ExportingObject::Module(*target),
                _ => {
                    let of_request = self.modules.requests.get(&(file, RequestId::new(index)));
                    ExportingObject::Ambient(*of_request?)
                }
            };
            Some((request.span, is_type, target))
        })
    }

    pub(in crate::project) fn reference_module_file(
        &self,
        site: ReferenceModuleSite,
    ) -> Option<FileId> {
        self.target(site.file, site.request)
    }

    /// File edges as captured by the loader, with package redirects applied.
    /// An ambient match can supply a symbol without a corresponding file edge.
    pub(in crate::project) fn imported_files(
        &self,
        file: FileId,
    ) -> impl Iterator<Item = FileId> + '_ {
        self.files[file.index()]
            .modules
            .iter()
            .filter_map(|resolution| match resolution {
                super::ModuleResolution::File(target) => Some(*target),
                _ => None,
            })
    }
}
