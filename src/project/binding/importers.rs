//! The files that import a name from given ones: directly, or through a file
//! that exports it again by name or with `export *`.

use super::collect::{AliasBind, AliasKind, Host, RefBase, ScopeKind};
use super::ids::RequestId;
use super::inputs::BindingFiles;
use super::resolution::RefRef;
use super::retained::Bindings;
use super::{ModuleResolution, RequestKind};
use crate::project::sources::FileId;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Where an export of a file comes from.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    /// Through one of the given files.
    Given,
    /// From another.
    Other,
    /// Nothing exports the name, and one of the given files may have done so.
    Gone,
    Nothing,
}

/// The names that a file exports, and from where.
#[derive(Default)]
struct Exports<'a> {
    /// `None` for one that the file declares.
    named: HashMap<&'a str, Option<(FileId, Again<'a>)>>,
    stars: Vec<FileId>,
}

/// What of another file is exported again.
#[derive(Clone, Copy)]
enum Again<'a> {
    Name(&'a str),
    Module,
}

struct Importers<'a> {
    bindings: &'a Bindings,
    given: &'a HashSet<FileId>,
    exports: HashMap<FileId, Exports<'a>>,
    routes: HashMap<(FileId, &'a str), Route>,
}

impl Bindings {
    /// Whether every file may use what `file` declares: a script, or one with a
    /// `declare global` or an augmentation of a module.
    pub(in crate::project) fn declares_globally(&self, file: FileId) -> bool {
        let facts = &self.files[file.index()];
        let mut requests = facts.requests.iter();
        !facts.module
            || facts
                .scopes
                .iter()
                .any(|scope| matches!(scope.kind, ScopeKind::Global))
            || requests.any(|request| matches!(request.kind, RequestKind::Augmentation { .. }))
    }

    pub(in crate::project) fn is_searched(&self, file: FileId) -> bool {
        self.files[file.index()].search
    }

    /// Those of the searched files among `files` that import from the `given`
    /// ones, without these.
    pub(in crate::project) fn importers(
        &self,
        files: impl Iterator<Item = FileId>,
        given: &HashSet<FileId>,
    ) -> BTreeSet<FileId> {
        let searched: Vec<FileId> = files.filter(|&file| self.is_searched(file)).collect();
        let mut importers = Importers {
            bindings: self,
            given,
            exports: HashMap::new(),
            routes: HashMap::new(),
        };
        let reaching = importers.reaching(&searched);
        searched
            .into_iter()
            .filter(|file| !given.contains(file))
            .filter(|&file| importers.imports(file, &reaching))
            .collect()
    }

    /// A direct cycle of ordinary imports or re-exports. Use the
    /// binder's type-only facts for both clauses and individual names.
    pub(in crate::project) fn value_cycle(&self, a: FileId, b: FileId) -> bool {
        let edge = |file: FileId, to| {
            self.files[file.index()].aliases.iter().any(|alias|{
                !alias.type_only && matches!(alias.kind,AliasKind::Import{request,..}|AliasKind::Namespace{request} if self.target(file,request)==Some(to))
            })
        };
        edge(a, b) && edge(b, a)
    }

    /// The file that a request leads to.
    pub(super) fn target(&self, file: FileId, request: RequestId) -> Option<FileId> {
        match self.files[file.index()].modules[request.index()] {
            ModuleResolution::File(target) => Some(target),
            _ => None,
        }
    }

    /// The specifier of a request that leads to no module.
    pub(in crate::project) fn missing_specifier(&self, missing: super::MissingImportId) -> &str {
        let site = &self.missing[missing.index()].site;
        self.specifier(site.file, site.request)
    }

    /// The specifier that a request names its module by.
    pub(in crate::project) fn specifier(&self, file: FileId, request: RequestId) -> &str {
        &self.files[file.index()].requests[request.index()].specifier
    }
}

impl<'a> Importers<'a> {
    /// The given files, and those that export something of one again.
    fn reaching(&mut self, searched: &[FileId]) -> HashSet<FileId> {
        let mut again: HashMap<FileId, Vec<FileId>> = HashMap::new();
        for &file in searched {
            let exports = self.exports_of(file);
            let named = exports.named.values().flatten().map(|&(from, _)| from);
            for from in named.chain(exports.stars.iter().copied()) {
                again.entry(from).or_default().push(file);
            }
            self.exports.insert(file, exports);
        }
        let mut reaching = self.given.clone();
        let mut pending: Vec<FileId> = self.given.iter().copied().collect();
        while let Some(file) = pending.pop() {
            for &next in again.get(&file).into_iter().flatten() {
                if reaching.insert(next) {
                    pending.push(next);
                }
            }
        }
        reaching
    }

    fn exports_of(&self, file: FileId) -> Exports<'a> {
        let bindings = self.bindings;
        let facts = &bindings.files[file.index()];
        let mut exports = Exports::default();
        let stars = facts.stars.iter().filter(|star| star.host == Host::File);
        exports.stars = stars
            .filter_map(|star| bindings.target(file, star.request))
            .collect();
        for declaration in &facts.decls {
            if let Some(export) = &declaration.export
                && export.0 == Host::File
            {
                exports.named.insert(&export.1, None);
            }
        }
        let imported = |kind: &'a AliasKind| match kind {
            AliasKind::Import { request, name } => {
                Some((bindings.target(file, *request)?, Again::Name(name.as_str())))
            }
            AliasKind::Namespace { request } => {
                Some((bindings.target(file, *request)?, Again::Module))
            }
            _ => None,
        };
        let local = |local: &str| {
            let mut aliases = facts.aliases.iter();
            aliases.find_map(|alias| match &alias.bind {
                AliasBind::Lexical { name, .. } if name == local => imported(&alias.kind),
                _ => None,
            })
        };
        for alias in &facts.aliases {
            let (AliasBind::Export { host, name } | AliasBind::Both { host, name, .. }) =
                &alias.bind
            else {
                continue;
            };
            if *host != Host::File {
                continue;
            }
            let from = match &alias.kind {
                AliasKind::Lexical { name, .. } => local(name),
                AliasKind::Entity { reference, .. } => {
                    let files = BindingFiles::Retained(bindings);
                    let named = |id| files.reference(RefRef { file, id });
                    let mut head = named(*reference);
                    while let RefBase::Member(base) = head.base {
                        head = named(base);
                    }
                    local(head.name)
                }
                kind => imported(kind),
            };
            exports.named.entry(name).or_insert(from);
        }
        exports
    }

    fn imports(&mut self, file: FileId, reaching: &HashSet<FileId>) -> bool {
        let bindings = self.bindings;
        let facts = &bindings.files[file.index()];
        let is_whole = facts.requests.iter().enumerate().any(|(index, request)| {
            let id = RequestId::new(index);
            let Some(target) = bindings.target(file, id) else {
                return false;
            };
            if request.implicit.is_some() || !reaching.contains(&target) {
                return false;
            }
            match request.kind {
                RequestKind::Import { side_effect: true } => false,
                _ if self.given.contains(&target) => true,
                // The aliases of a statement say which names it asks for.
                RequestKind::Import { .. } => false,
                RequestKind::ReExport => facts.stars.iter().any(|star| star.request == id),
                RequestKind::Require
                | RequestKind::ImportType
                | RequestKind::Dynamic
                | RequestKind::Augmentation { .. } => true,
            }
        });
        if is_whole {
            return true;
        }
        facts.aliases.iter().any(|alias| {
            let (request, name) = match &alias.kind {
                AliasKind::Import { request, name } => (*request, Some(name.as_str())),
                AliasKind::Namespace { request } => (*request, None),
                _ => return false,
            };
            let Some(target) = bindings.target(file, request) else {
                return false;
            };
            reaching.contains(&target)
                && name.is_none_or(|name| {
                    matches!(self.route(target, name), Route::Given | Route::Gone)
                })
        })
    }

    /// Where the export `name` of `file` comes from.
    fn route(&mut self, file: FileId, name: &'a str) -> Route {
        if let Some(&known) = self.routes.get(&(file, name)) {
            return known;
        }
        // One that comes from itself exports nothing.
        self.routes.insert((file, name), Route::Nothing);
        let (own, stars) = match self.exports.get(&file) {
            Some(exports) => (exports.named.get(name).copied(), exports.stars.clone()),
            None => (None, Vec::new()),
        };
        let is_given = self.given.contains(&file);
        let route = match own {
            Some(_) if is_given => Route::Given,
            Some(None) => Route::Other,
            Some(Some((from, again))) => match again {
                Again::Name(_) | Again::Module if self.given.contains(&from) => Route::Given,
                Again::Name(name) => match self.route(from, name) {
                    Route::Nothing => Route::Other,
                    found => found,
                },
                Again::Module => Route::Other,
            },
            None => {
                let mut route = if is_given {
                    Route::Gone
                } else {
                    Route::Nothing
                };
                for star in stars.into_iter().filter(|_| name != super::DEFAULT) {
                    match self.route(star, name) {
                        found @ (Route::Given | Route::Other) => {
                            route = if is_given { Route::Given } else { found };
                            break;
                        }
                        Route::Gone => route = Route::Gone,
                        Route::Nothing => {}
                    }
                }
                route
            }
        };
        self.routes.insert((file, name), route);
        route
    }
}
