//! The names and imports of the searched files that do not resolve, and the
//! imports that nothing uses, each where and with the code that TypeScript's
//! checker reports (`docs/navigation.md`, "Checking names"). Resolution is
//! complete here: a failed name is one whose state says so, and only what the
//! failure is called is worked out.
//!
//! A name behind an alias that fails is reported at that alias alone, and one
//! behind a missing module not at all (`UnresolvedNames::unjudged`).

use super::super::collect::{Alias, AliasBind, AliasKind, RefBase};
use super::super::ids::{AliasId, RefId, RequestId, ScopeId, TableId};
use super::super::{MissingImportId, ModuleResolution, RequestKind, meaning};
use super::{
    AliasRef, FileId, Linker, Meanings, RequestTarget, Resolution, Result, State, Step, flags,
    meanings,
};
use crate::analysis::Parser;
use crate::checking::Code;
use crate::name_check::{NAMES, NameProblemKind};
use crate::syntax::{child, has_modifier, id, ids, is_static, this_container};
use crate::syntax_kind::SyntaxKind;
use crate::{Ast, NodeId, Span};
use std::collections::HashMap;
use std::sync::Arc;

/// What does not resolve in a project, by file and position.
#[derive(Debug, Default)]
pub(in crate::project) struct UnresolvedNames {
    pub(in crate::project) problems: Vec<Unresolved>,
    /// Each name whose module is missing, or may come from an `export *` of a
    /// missing one, once: at the import that names it.
    pub(in crate::project) unjudged: Vec<(FileId, MissingImportId)>,
}

#[derive(Debug)]
pub(in crate::project) struct Unresolved {
    pub(in crate::project) file: FileId,
    pub(in crate::project) start: usize,
    pub(in crate::project) kind: NameProblemKind,
    pub(in crate::project) code: Code,
    pub(in crate::project) name: Option<Box<str>>,
    /// The request of the file that names the module.
    pub(in crate::project) request: Option<RequestId>,
    pub(in crate::project) suggestion: Option<Box<str>>,
    /// Where searched files export the name with the meaning asked for.
    pub(in crate::project) exporters: Exporters,
}

type Exporters = Arc<[(FileId, Span)]>;

/// `isPrimitiveTypeName`.
const PRIMITIVES: [&str; 6] = ["any", "string", "number", "boolean", "never", "unknown"];

/// `isES2015OrLaterConstructorName`.
const ES2015: [&str; 6] = ["Promise", "Symbol", "Map", "WeakMap", "Set", "WeakSet"];

/// The globals of `getCannotFindNameDiagnosticForName` that a later target
/// has. TypeScript lists `Symbol` under a name that it never has.
const LATER: [&str; 17] = [
    "Map",
    "Set",
    "Promise",
    "WeakMap",
    "WeakSet",
    "Iterator",
    "AsyncIterator",
    "SharedArrayBuffer",
    "Atomics",
    "AsyncIterable",
    "AsyncIterableIterator",
    "AsyncGenerator",
    "AsyncGeneratorFunction",
    "BigInt",
    "Reflect",
    "BigInt64Array",
    "BigUint64Array",
];

/// `NodeCoreModules`: `UnprefixedNodeCoreModules`, which `node:` may precede,
/// and `ExclusivelyPrefixedNodeCoreModules`.
const NODE_MODULES: [&str; 54] = [
    "assert",
    "assert/strict",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "dns/promises",
    "domain",
    "events",
    "fs",
    "fs/promises",
    "http",
    "http2",
    "https",
    "inspector",
    "inspector/promises",
    "module",
    "net",
    "os",
    "path",
    "path/posix",
    "path/win32",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "readline/promises",
    "repl",
    "stream",
    "stream/consumers",
    "stream/promises",
    "stream/web",
    "string_decoder",
    "sys",
    "timers",
    "timers/promises",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "util/types",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
];
const PREFIXED_NODE_MODULES: [&str; 5] = [
    "node:quic",
    "node:sea",
    "node:sqlite",
    "node:test",
    "node:test/reporters",
];

fn is_node_module(specifier: &str) -> bool {
    let name = specifier.strip_prefix("node:").unwrap_or(specifier);
    NODE_MODULES.contains(&name) || PREFIXED_NODE_MODULES.contains(&specifier)
}

/// A lexical name that `resolveName` did not find.
#[derive(Clone, Copy)]
struct Failed<'a> {
    file: FileId,
    scope: ScopeId,
    name: &'a str,
    span: Span,
    /// The meanings that its place asks for.
    mask: u8,
    /// In a type, where a value is not asked for with its type-only access.
    type_context: bool,
    /// The name that follows it in a qualified name.
    member: Option<&'a str>,
}

/// The syntax around the failed names of one file, whose tree loading dropped.
struct Around<'s> {
    ast: Ast<'s>,
    parents: Vec<Option<NodeId>>,
    names: HashMap<usize, NodeId>,
}

impl<'s> Around<'s> {
    fn new(ast: Ast<'s>) -> Self {
        let mut parents = vec![None; ast.nodes().len()];
        let mut names = HashMap::new();
        for id in ast.walk() {
            for child in ast.children(id) {
                parents[child.index()] = Some(id);
            }
            if ast.node(id).syntax_kind == SyntaxKind::Identifier {
                names.insert(ast.token_span(id).start, id);
            }
        }
        Self {
            ast,
            parents,
            names,
        }
    }

    fn kind(&self, id: NodeId) -> SyntaxKind {
        self.ast.node(id).syntax_kind
    }

    fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.parents[id.index()]
    }

    fn parent_kind(&self, id: NodeId) -> Option<SyntaxKind> {
        self.parent(id).map(|parent| self.kind(parent))
    }

    /// `IsValidTypeOnlyAliasUseSite` for a name that is asked for as a value:
    /// in an ambient declaration, or in the computed name of a member that no
    /// code is made of.
    fn may_be_type_only(&self, name: NodeId) -> bool {
        if crate::syntax::is_ambient(&self.ast, name) {
            return true;
        }
        let mut node = name;
        while matches!(
            self.kind(node),
            SyntaxKind::Identifier | SyntaxKind::PropertyAccessExpression
        ) {
            let Some(parent) = self.parent(node) else {
                return false;
            };
            node = parent;
        }
        if self.kind(node) != SyntaxKind::ComputedPropertyName {
            return false;
        }
        self.parent(node).is_some_and(|member| {
            let owner = self.parent_kind(member);
            has_modifier(
                &self.ast,
                self.ast.node(member),
                SyntaxKind::AbstractKeyword,
            ) || matches!(
                owner,
                Some(SyntaxKind::InterfaceDeclaration | SyntaxKind::TypeLiteral)
            )
        })
    }

    /// `checkAndReportErrorForMissingPrefix`: the member of an enclosing class
    /// that has the name, for a use without `this` or the class before it.
    /// Only the members that the class itself declares are known here.
    fn missing_prefix(&self, name: NodeId, text: &str) -> Option<(Code, String)> {
        let container = this_container(&self.ast, &self.parents, name, false, false)?;
        let mut location = container;
        while let Some(class) = self.parent(location) {
            if matches!(
                self.kind(class),
                SyntaxKind::ClassDeclaration | SyntaxKind::ClassExpression
            ) {
                let declares = |is_wanted_static: bool| {
                    ids(self.ast.node(class), "members").iter().any(|&member| {
                        let node = self.ast.node(member);
                        let named = id(node, "name")
                            .is_some_and(|name| self.ast.identifier_name(name) == Some(text));
                        let parameter = node.syntax_kind == SyntaxKind::Constructor
                            && ids(node, "parameters").iter().any(|&parameter| {
                                !ids(self.ast.node(parameter), "modifiers").is_empty()
                                    && id(self.ast.node(parameter), "name").is_some_and(|name| {
                                        self.ast.identifier_name(name) == Some(text)
                                    })
                            });
                        named && is_static(&self.ast, member) == is_wanted_static
                            || parameter && !is_wanted_static
                    })
                };
                if declares(true) {
                    let class = child(&self.ast, self.ast.node(class), "name")
                        .and_then(|name| name.identifier_name());
                    let class = class.unwrap_or("(Anonymous class)");
                    return Some((Code::STATIC_MEMBER_MEANT, format!("{class}.{text}")));
                }
                if location == container && !is_static(&self.ast, location) && declares(false) {
                    return Some((Code::INSTANCE_MEMBER_MEANT, format!("this.{text}")));
                }
            }
            location = class;
        }
        None
    }

    /// Whether the name stands as an element of a class's or interface's
    /// `extends` or `implements`.
    fn is_heritage(&self, name: NodeId) -> bool {
        self.parent(name).is_some_and(|parent| {
            self.kind(parent) == SyntaxKind::ExpressionWithTypeArguments
                && self.parent_kind(parent) == Some(SyntaxKind::HeritageClause)
        })
    }
}

/// The rows of one file while they are found.
struct Rows<'p> {
    file: FileId,
    problems: Vec<Unresolved>,
    around: Option<Around<'p>>,
}

impl<'p> Linker<'p, '_> {
    pub(super) fn unresolved_names(&mut self, parser: &Parser) -> Result<UnresolvedNames> {
        let mut all = UnresolvedNames::default();
        if self.program.semantic.no_check {
            return Ok(all);
        }
        let mut exporters = HashMap::new();
        for file in self.file_ids() {
            if !self.search(file) {
                continue;
            }
            let mut rows = Rows {
                file,
                problems: Vec::new(),
                around: None,
            };
            self.missing_modules(&mut rows);
            self.failed_references(&mut rows, &mut all.unjudged, &mut exporters, parser)?;
            self.failed_aliases(&mut rows, &mut all.unjudged, &mut exporters, parser)?;
            self.unused_imports(&mut rows, parser)?;
            rows.problems.sort_by_key(|row| (row.start, row.code.0));
            rows.problems.dedup_by_key(|row| (row.start, row.code.0));
            all.problems.append(&mut rows.problems);
        }
        Ok(all)
    }

    fn around<'r>(&self, rows: &'r mut Rows<'p>, parser: &Parser) -> &'r Around<'p> {
        rows.around.get_or_insert_with(|| {
            let source = self.program.sources.get(rows.file);
            let name = source.path.to_str().expect("a captured path is Unicode");
            let ast = parser.parse(source.text.as_str(), name);
            Around::new(ast.expect("loading parsed the same text"))
        })
    }

    /// Add a row, if TypeScript reports the code there.
    fn report(&self, rows: &mut Rows<'p>, row: Unresolved) {
        if self.reports(row.file, row.start, row.code) {
            rows.problems.push(row);
        }
    }

    /// `resolveExternalModule`, of each import that leads to no module.
    fn missing_modules(&self, rows: &mut Rows<'p>) {
        let file = rows.file;
        for (index, request) in self.file(file).requests.iter().enumerate() {
            let is_side_effect = matches!(request.kind, RequestKind::Import { side_effect: true });
            let code = match self.state.store.request(file, RequestId::new(index)) {
                RequestTarget::Missing(id) => {
                    if self.state.missing[id.index()].diagnostic.is_none() {
                        continue;
                    }
                    if is_side_effect {
                        Code::SIDE_EFFECT_NOT_FOUND
                    } else if is_node_module(&request.specifier) {
                        self.advice(Code::NODE_NAME)
                    } else {
                        Code::MODULE_NOT_FOUND
                    }
                }
                RequestTarget::Script if !is_side_effect => Code::NOT_A_MODULE,
                RequestTarget::Script | RequestTarget::Module(_) | RequestTarget::Ignored => {
                    continue;
                }
            };
            self.report(
                rows,
                Unresolved {
                    file,
                    start: request.span.start,
                    kind: NameProblemKind::MissingModule,
                    code,
                    name: None,
                    request: Some(RequestId::new(index)),
                    suggestion: None,
                    exporters: Arc::default(),
                },
            );
        }
    }

    /// The code of an advice about a missing type package, which has one for
    /// `types` with `*` and one for the others.
    fn advice(&self, listed: (Code, Code)) -> Code {
        if self.program.semantic.uses_wildcard_types {
            listed.0
        } else {
            listed.1
        }
    }

    /// Whether names behind the missing module are to be counted: not where a
    /// comment suppresses its error.
    fn is_reported_missing(&self, id: MissingImportId) -> bool {
        self.state.missing[id.index()].diagnostic.is_some()
    }

    fn failed_references(
        &mut self,
        rows: &mut Rows<'p>,
        unjudged: &mut Vec<(FileId, MissingImportId)>,
        exporters: &mut HashMap<(String, u8), Exporters>,
        parser: &Parser,
    ) -> Result<()> {
        let file = rows.file;
        let failed: Vec<(usize, Option<MissingImportId>)> = self.state.ref_states[file.index()]
            .iter()
            .enumerate()
            .filter_map(|(index, state)| match state {
                State::Done(Resolution::Unresolved(failure)) => match failure.missing {
                    Some(id) => Some((index, Some(id))),
                    None => failure.dependency.is_none().then_some((index, None)),
                },
                _ => None,
            })
            .collect();
        let facts = self.facts(file);
        for (index, missing) in failed {
            let reference = &facts.refs[index];
            let token = &facts.names[reference.token.index()];
            let name = facts.text(token.text);
            let base = match reference.base {
                RefBase::Lexical(_) => None,
                RefBase::Member(base) => Some(base),
                RefBase::Module(_) => None,
            };
            let is_base_failed = base.is_some_and(|base| {
                matches!(
                    self.state.ref_states[file.index()][base.index()],
                    State::Done(Resolution::Unresolved(_))
                )
            });
            if let Some(id) = missing {
                // An import has counted the names in scope.
                let is_first = !matches!(reference.base, RefBase::Lexical(_)) && !is_base_failed;
                if is_first && self.is_reported_missing(id) {
                    unjudged.push((file, id));
                }
                continue;
            }
            if is_base_failed || reference.property || token.span.start == token.span.end {
                continue;
            }
            if let RefBase::Lexical(scope) = reference.base {
                let member = facts.refs.get(index + 1).filter(|next| {
                    next.base == RefBase::Member(RefId::new(index)) && !next.property
                });
                let failed = Failed {
                    file,
                    scope,
                    name,
                    span: token.span,
                    mask: reference.meaning,
                    type_context: reference.type_context,
                    member: member.map(|next| facts.text(facts.names[next.token.index()].text)),
                };
                self.failed_name(rows, failed, exporters, parser)?;
            } else {
                self.failed_member(rows, RefId::new(index), name, token.span)?;
            }
        }
        Ok(())
    }

    /// `onFailedToResolveSymbol` and, for a type-only alias,
    /// `onSuccessfullyResolvedSymbol`.
    fn failed_name(
        &mut self,
        rows: &mut Rows<'p>,
        failed: Failed<'_>,
        exporters: &mut HashMap<(String, u8), Exporters>,
        parser: &Parser,
    ) -> Result<()> {
        let Some((code, suggestion)) = self.failure(rows, failed, parser)? else {
            return Ok(());
        };
        let is_out_of_scope = !matches!(
            code,
            Code::INSTANCE_MEMBER_MEANT
                | Code::STATIC_MEMBER_MEANT
                | Code::IMPORTED_AS_TYPE
                | Code::EXPORTED_AS_TYPE
        );
        let exporters = if is_out_of_scope {
            self.exporters(failed.name, failed.mask, exporters)?
        } else {
            Arc::default()
        };
        let row = Unresolved {
            file: failed.file,
            start: failed.span.start,
            kind: NameProblemKind::UnresolvedName,
            code,
            name: Some(failed.name.into()),
            request: None,
            suggestion: suggestion.map(Into::into),
            exporters,
        };
        self.report(rows, row);
        Ok(())
    }

    /// The code and the suggestion for a failed name, or `None` where the
    /// checker reports none that this check has.
    fn failure(
        &mut self,
        rows: &mut Rows<'p>,
        failed: Failed<'_>,
        parser: &Parser,
    ) -> Result<Option<(Code, Option<String>)>> {
        let Failed {
            file,
            scope,
            name,
            mask,
            ..
        } = failed;
        let around = self.around(rows, parser);
        let node = around.names.get(&failed.span.start).copied();
        let is_value = mask & meaning::VALUE != 0;
        let is_runtime_value = mask == meaning::VALUE && !failed.type_context;
        if is_runtime_value
            && let Some(alias) =
                self.settle(|linker| linker.resolver().type_only_alias(file, scope, name))?
        {
            let is_valid = node.is_some_and(|node| around.may_be_type_only(node));
            return Ok((!is_valid).then(|| (self.type_only_code(alias), None)));
        }
        if is_runtime_value
            && let Some(node) = node
            && let Some((code, member)) = around.missing_prefix(node, name)
        {
            return Ok(Some((code, Some(member))));
        }
        let is_heritage = node.is_some_and(|node| around.is_heritage(node));
        let parent = node.and_then(|node| around.parent_kind(node));
        if is_value && is_heritage && self.denotes(failed, flags::INTERFACE)?.is_some() {
            return Ok(Some((Code::EXTENDED_INTERFACE, None)));
        }
        if mask == meaning::NAMESPACE
            && self
                .denotes(failed, flags::TYPE & !flags::NAMESPACE)?
                .is_some()
        {
            let is_member = match failed.member {
                Some(member) => self.has_member(failed, member)?,
                None => false,
            };
            let code = if is_member {
                Code::MEMBER_OF_TYPE_MEANT
            } else {
                Code::TYPE_AS_NAMESPACE
            };
            return Ok(Some((code, None)));
        }
        if parent == Some(SyntaxKind::ExportSpecifier) && PRIMITIVES.contains(&name) {
            return Ok(None);
        }
        if is_value {
            if self.denotes(failed, flags::NAMESPACE_MODULE)?.is_some() {
                return Ok(Some((Code::NAMESPACE_AS_VALUE, None)));
            }
        } else if mask & meaning::TYPE != 0 && self.denotes(failed, flags::NAMESPACE)?.is_some() {
            return Ok(Some((Code::NAMESPACE_AS_TYPE, None)));
        }
        if is_value {
            if PRIMITIVES.contains(&name) {
                return Ok((!is_heritage).then_some((Code::TYPE_AS_VALUE, None)));
            }
            let types = flags::TYPE & !flags::VALUE;
            if self
                .denotes(failed, types)?
                .is_some_and(|found| found & flags::VALUE == 0)
            {
                let code = if ES2015.contains(&name) {
                    Code::LATER_TYPE_AS_VALUE
                } else {
                    Code::TYPE_AS_VALUE
                };
                return Ok(Some((code, None)));
            }
        }
        if mask & meaning::TYPE != 0 {
            let values = flags::VALUE & !flags::TYPE;
            if self
                .denotes(failed, values)?
                .is_some_and(|found| found & (flags::NAMESPACE | flags::ENUM) == 0)
            {
                return Ok(Some((Code::VALUE_AS_TYPE, None)));
            }
        }
        let is_namespace = mask == meaning::NAMESPACE;
        if !crate::project::semantic::is_library_global(name)
            && let Some(near) =
                self.settle(|linker| linker.resolver().suggested_name(file, scope, name, mask))?
        {
            let code = if is_namespace {
                Code::NAMESPACE_NOT_FOUND_BUT
            } else {
                Code::NAME_NOT_FOUND_BUT
            };
            return Ok(Some((code, Some(near))));
        }
        // `getCannotFindNameDiagnosticForName`.
        let code = if is_namespace {
            Code::NAMESPACE_NOT_FOUND
        } else {
            match name {
                "document" | "console" => Code::DOM_NAME,
                "$" => self.advice(Code::JQUERY_NAME),
                "beforeEach" | "describe" | "suite" | "it" | "test" => self.advice(Code::TEST_NAME),
                "process" | "require" | "Buffer" | "module" | "NodeJS" => {
                    self.advice(Code::NODE_NAME)
                }
                "Bun" => self.advice(Code::BUN_NAME),
                "await" if parent == Some(SyntaxKind::CallExpression) => Code::AWAIT_NAME,
                name if LATER.contains(&name) => Code::LATER_NAME,
                _ if parent == Some(SyntaxKind::ShorthandPropertyAssignment) => {
                    Code::SHORTHAND_NAME
                }
                _ => Code::NAME_NOT_FOUND,
            }
        };
        Ok(Some((code, None)))
    }

    /// The flags of what a failed name denotes with other native `meanings`.
    fn denotes(&mut self, failed: Failed<'_>, meanings: u32) -> Result<Option<u32>> {
        let Failed {
            file, scope, name, ..
        } = failed;
        self.settle(|linker| linker.resolver().flags_of_name(file, scope, name, meanings))
    }

    /// Whether the interface or class that a failed name denotes declares
    /// `member`. TypeScript asks this of the type, which may have it from
    /// elsewhere.
    fn has_member(&mut self, failed: Failed<'_>, member: &str) -> Result<bool> {
        let Failed {
            file, scope, name, ..
        } = failed;
        let found = self.settle(|linker| {
            linker
                .resolver()
                .symbols_of_name(file, scope, name, flags::TYPE & !flags::NAMESPACE)
        })?;
        Ok(found.is_some_and(|found| {
            found.targets().symbols().any(|symbol| {
                let members = self.symbol(symbol).members;
                members.is_some_and(|table| self.state.store.entry(table, member).is_some())
            })
        }))
    }

    /// `getTypeOnlyAliasDeclaration`: the first alias on the way from `alias`
    /// that is type-only, and the code for the kind it is.
    fn type_only_code(&mut self, alias: AliasRef) -> Code {
        let mut alias = alias;
        for _ in 0..self.program.files.len() {
            let data = &self.facts(alias.file).aliases[alias.id.index()];
            if data.type_only {
                return match data.native_kind {
                    SyntaxKind::ExportSpecifier
                    | SyntaxKind::ExportDeclaration
                    | SyntaxKind::NamespaceExport => Code::EXPORTED_AS_TYPE,
                    _ => Code::IMPORTED_AS_TYPE,
                };
            }
            match self.state.alias_origins[alias.file.index()][alias.id.index()] {
                Some(super::ValueOrigin::Alias(next)) => alias = next,
                _ => break,
            }
        }
        // An `export type *` has no alias of its own.
        Code::EXPORTED_AS_TYPE
    }

    /// Where searched files export `name` themselves with one of the meanings
    /// in `mask`: the declaration, not the export of it.
    fn exporters(
        &mut self,
        name: &str,
        mask: u8,
        known: &mut HashMap<(String, u8), Exporters>,
    ) -> Result<Exporters> {
        let key = (name.to_owned(), mask);
        if let Some(found) = known.get(&key) {
            return Ok(found.clone());
        }
        let mut found = Vec::new();
        for file in self.file_ids() {
            if !self.search(file) {
                continue;
            }
            let Some(module) = self.state.file_modules[file.index()] else {
                continue;
            };
            let exports = self.state.store.module(module).exports;
            let Some(entry) = self.state.store.entry(exports, name) else {
                continue;
            };
            let mut targets = Meanings::new(entry.slots).select(mask, true);
            if targets.is_empty()
                && let Some(alias) = entry.alias
                && let Resolution::Found(target) = self.force(super::Task::Alias(alias))?
            {
                targets = target.select(mask, mask != meaning::VALUE);
            }
            let sites = targets
                .targets()
                .symbols()
                .flat_map(|symbol| self.symbol(symbol).sites.iter())
                .filter(|site| site.file == file)
                .map(|site| site.span);
            if let Some(span) = sites.min_by_key(|span| span.start) {
                found.push((file, span));
            }
        }
        let found: Exporters = found.into();
        known.insert(key, found.clone());
        Ok(found)
    }

    /// A member of a qualified name that its namespace does not export with
    /// the meaning asked for (`resolveQualifiedName`,
    /// `getTypeFromImportTypeNode`).
    fn failed_member(
        &mut self,
        rows: &mut Rows<'p>,
        reference: RefId,
        name: &str,
        span: Span,
    ) -> Result<()> {
        let file = rows.file;
        let facts = self.facts(file);
        let data = &facts.refs[reference.index()];
        let mut request = None;
        let tables = match data.base {
            RefBase::Lexical(_) => unreachable!("a member has a namespace"),
            RefBase::Module(named) => {
                request = Some(named);
                match self.request_module(file, named) {
                    Ok(module) => self.exported_tables(module)?,
                    Err(_) => return Ok(()),
                }
            }
            RefBase::Member(base) => match &self.state.ref_states[file.index()][base.index()] {
                State::Done(Resolution::Found(found)) => {
                    let Some(container) = found.container() else {
                        return Ok(());
                    };
                    let symbol = self.symbol(container);
                    match (symbol.module, symbol.exports) {
                        (Some(module), _) => self.exported_tables(module)?,
                        (None, Some(exports)) => vec![(exports, true)],
                        (None, None) => Vec::new(),
                    }
                }
                _ => return Ok(()),
            },
        };
        let mut row = Unresolved {
            file,
            start: span.start,
            kind: NameProblemKind::NotExported,
            code: Code::NOT_IN_NAMESPACE,
            name: Some(name.into()),
            request,
            suggestion: None,
            exporters: Arc::default(),
        };
        if matches!(data.base, RefBase::Member(_)) {
            if let Some(near) = self.near_export(&tables, name)? {
                row.code = Code::NOT_EXPORTED_BUT;
                row.suggestion = Some(near.into());
            } else if data.meaning & meaning::TYPE != 0
                && self.exported_meanings(&tables, name)? & meaning::VALUE != 0
            {
                let mut head = data;
                while let RefBase::Member(base) = head.base {
                    head = &facts.refs[base.index()];
                }
                let start = facts.names[head.token.index()].span.start;
                let text = &self.program.sources.get(file).text.as_str()[start..span.end];
                row.kind = NameProblemKind::UnresolvedName;
                row.code = Code::VALUE_AS_TYPE;
                row.name = Some(text.into());
                row.start = start;
            }
        }
        self.report(rows, row);
        Ok(())
    }

    /// The tables of the names that an import of `module` may ask for: those
    /// of its `export =` target, where it has one.
    fn exported_tables(&mut self, module: super::ModuleId) -> Result<Vec<(TableId, bool)>> {
        let mut tables = self.export_tables(module);
        if self.exports_have(module, "export=") {
            let object = self.settle(|linker| linker.resolver().synthesized_namespace(module))?;
            if let Resolution::Found(found) = object
                && let Some(container) = found.container()
                && let Some(exports) = self.symbol(container).exports
            {
                tables.push((exports, true));
            }
        }
        Ok(tables)
    }

    /// `getSuggestedSymbolForNonexistentModule`.
    fn near_export(&mut self, tables: &[(TableId, bool)], name: &str) -> Result<Option<String>> {
        let members = flags::MODULE_MEMBER;
        self.settle(
            |linker| match linker.resolver().nearest_name(tables, name, members, false) {
                Ok(found) => Step::Done(found),
                Err(need) => Step::Need(need),
            },
        )
    }

    /// The meanings that an export has.
    fn exported_meanings(&mut self, tables: &[(TableId, bool)], name: &str) -> Result<u8> {
        let mut all = 0;
        for &(table, _) in tables {
            let Some(entry) = self.state.store.entry(table, name) else {
                continue;
            };
            let (slots, alias) = (entry.slots, entry.alias);
            for symbol in slots.symbols() {
                all |= meanings(self.symbol(symbol).flags);
            }
            if let Some(alias) = alias
                && let Resolution::Found(found) = self.force(super::Task::Alias(alias))?
            {
                for symbol in found.targets().symbols() {
                    all |= meanings(self.symbol(symbol).flags);
                }
            }
        }
        Ok(all)
    }

    fn failed_aliases(
        &mut self,
        rows: &mut Rows<'p>,
        unjudged: &mut Vec<(FileId, MissingImportId)>,
        exporters: &mut HashMap<(String, u8), Exporters>,
        parser: &Parser,
    ) -> Result<()> {
        let file = rows.file;
        let facts = self.facts(file);
        for (index, alias) in facts.aliases.iter().enumerate() {
            let State::Done(Resolution::Unresolved(failure)) =
                &self.state.alias_states[file.index()][index]
            else {
                continue;
            };
            if let Some(id) = failure.missing {
                let is_import = matches!(
                    alias.kind,
                    AliasKind::Import { .. } | AliasKind::Namespace { .. }
                );
                if is_import && self.is_reported_missing(id) {
                    unjudged.push((file, id));
                }
                continue;
            }
            if failure.dependency != Some((file, alias.span)) {
                continue;
            }
            match &alias.kind {
                AliasKind::Import { request, name } => {
                    self.failed_import(rows, alias, *request, name, exporters)?;
                }
                AliasKind::Lexical { scope, name } => {
                    // One that waits for itself is found.
                    let found = self.settle(|linker| {
                        linker
                            .resolver()
                            .flags_of_name(file, *scope, name, u32::MAX)
                    })?;
                    if found.is_some() {
                        continue;
                    }
                    let span = alias.target_name.map_or(alias.span, |(_, span)| span);
                    let failed = Failed {
                        file,
                        scope: *scope,
                        name,
                        span,
                        mask: meaning::ALL,
                        type_context: true,
                        member: None,
                    };
                    self.failed_name(rows, failed, exporters, parser)?;
                }
                // The reference that such an alias names has failed itself.
                AliasKind::Entity { .. } | AliasKind::Namespace { .. } | AliasKind::SelfModule => {}
            }
        }
        Ok(())
    }

    /// `getTargetOfModuleDefault` and `errorNoModuleMemberSymbol`, for an
    /// import or an `export … from` of `name`.
    fn failed_import(
        &mut self,
        rows: &mut Rows<'p>,
        alias: &'p Alias,
        request: RequestId,
        name: &str,
        exporters: &mut HashMap<(String, u8), Exporters>,
    ) -> Result<()> {
        let file = rows.file;
        let Ok(module) = self.request_module(file, request) else {
            return Ok(());
        };
        if self.state.store.module(module).shorthand {
            return Ok(());
        }
        let own = self.state.store.module(module).exports;
        let target = alias.target_name;
        let mut row = Unresolved {
            file,
            start: target.map_or(alias.span.start, |(_, span)| span.start),
            kind: NameProblemKind::NotExported,
            code: Code::NOT_EXPORTED,
            name: Some(name.into()),
            request: Some(request),
            suggestion: None,
            exporters: Arc::default(),
        };
        let has = |linker: &Self, name: &str| linker.state.store.entry(own, name).is_some();
        if alias.native_kind == SyntaxKind::ImportClause {
            if has(self, "default") {
                return Ok(());
            }
            let AliasBind::Lexical { name: local, .. } = &alias.bind else {
                unreachable!("an import clause binds its name");
            };
            row.start = alias.span.start;
            row.code = Code::NO_DEFAULT_EXPORT;
            if has(self, local) {
                row.code = Code::NO_DEFAULT_EXPORT_BUT;
                row.start = self.first_token(file, alias);
                row.suggestion = Some(format!("{{ {local} }}").into());
            }
            self.report(rows, row);
            return Ok(());
        }
        let tables = self.exported_tables(module)?;
        // One among several `export *`, or one that waits for itself, is
        // exported.
        if self.exported_meanings(&tables, name)? != 0
            || tables.iter().any(|&(table, own)| {
                (own || name != "default") && self.state.store.entry(table, name).is_some()
            })
        {
            return Ok(());
        }
        let is_identifier = target.is_none_or(|(kind, _)| kind == SyntaxKind::Identifier);
        let near = if is_identifier {
            self.near_export(&tables, name)?
        } else {
            None
        };
        if let Some(near) = near {
            row.code = Code::NOT_EXPORTED_BUT;
            row.suggestion = Some(near.into());
        } else if has(self, "default") {
            row.code = Code::NOT_EXPORTED_BUT_DEFAULT;
        } else if !has(self, "export=") {
            // `reportNonExportedMember`.
            if let ModuleResolution::File(target) =
                self.program.files[file.index()].modules[request.index()]
                && let Some(as_what) = self.local_export(target, name)
            {
                row.code = Code::NOT_EXPORTED_BUT_DECLARED;
                if let Some(exported) = as_what {
                    row.code = Code::EXPORTED_BY_ANOTHER_NAME;
                    row.suggestion = Some(exported.into());
                }
            }
        }
        row.exporters = self.exporters(name, meaning::ALL, exporters)?;
        self.report(rows, row);
        Ok(())
    }

    /// Whether the module of `file` declares `name` without exporting it, and
    /// then the name it exports it by, if any.
    fn local_export(&self, file: FileId, name: &str) -> Option<Option<String>> {
        let root = self.state.scope_tables[file.index()].first().copied()??;
        self.state.store.entry(root, name)?;
        let aliases = self.facts(file).aliases.iter();
        let mut exported = aliases.filter_map(|alias| match (&alias.kind, &alias.bind) {
            (AliasKind::Lexical { name: local, .. }, AliasBind::Export { name: as_, .. })
                if local == name =>
            {
                Some(as_.clone())
            }
            _ => None,
        });
        Some(exported.next())
    }

    /// `checkUnusedLocalsAndParameters`, of the imports of a file.
    fn unused_imports(&mut self, rows: &mut Rows<'p>, parser: &Parser) -> Result<()> {
        let file = rows.file;
        let facts = self.facts(file);
        // `NodeFlagsAmbient`.
        if self.file(file).declaration {
            return Ok(());
        }
        let root = ScopeId::new(0);
        let mut unused: HashMap<&str, AliasId> = HashMap::new();
        for (index, alias) in facts.aliases.iter().enumerate() {
            if let AliasBind::Lexical { scope, name } = &alias.bind
                && *scope == root
                && match alias.native_kind {
                    SyntaxKind::ImportClause
                    | SyntaxKind::ImportSpecifier
                    | SyntaxKind::NamespaceImport => !name.starts_with('_'),
                    SyntaxKind::ImportEqualsDeclaration => true,
                    _ => false,
                }
            {
                unused.insert(name, AliasId::new(index));
            }
        }
        if unused.is_empty() {
            return Ok(());
        }
        // Few names of a file are imports, and each name's text is one of its.
        let imports: Vec<Option<&str>> = facts
            .texts
            .iter()
            .map(|text| unused.get_key_value(&**text).map(|(name, _)| *name))
            .collect();
        let references = facts.refs.iter().filter_map(|reference| {
            let RefBase::Lexical(scope) = reference.base else {
                return None;
            };
            let text = facts.names[reference.token.index()].text;
            Some((scope, imports[text.index()]?, Use::of(reference.meaning)))
        });
        let exports = facts.aliases.iter().filter_map(|alias| match &alias.kind {
            AliasKind::Lexical { scope, name } => Some((*scope, name.as_str(), Use::Alias)),
            _ => None,
        });
        for (scope, name, of) in references.chain(exports) {
            if unused.contains_key(name) {
                self.use_import(&mut unused, file, scope, name, of)?;
            }
        }
        if let crate::project::program::jsx::Transform::Classic { factory, fragment } =
            &self.program.files[file.index()].jsx.transform
        {
            let heads: Vec<String> = [factory, fragment]
                .into_iter()
                .filter_map(|entity| match entity.head_kind(true).0 {
                    crate::project::program::jsx::Head::Name(name) => Some(name.to_owned()),
                    _ => None,
                })
                .collect();
            for &scope in &facts.jsx_scopes {
                for name in &heads {
                    self.use_import(&mut unused, file, scope, name, Use::Of(meaning::VALUE))?;
                }
            }
        }
        // `checkAndReportErrorForExtendingInterface` finds the interface, which
        // uses its import.
        for row in &rows.problems {
            if row.code == Code::EXTENDED_INTERFACE
                && let Some(name) = &row.name
            {
                unused.remove(&**name);
            }
        }
        let source = self.program.sources.get(file).text.as_str();
        if !unused.is_empty() && source.contains("{@link") {
            for name in linked_names(source) {
                unused.remove(name);
            }
        }
        self.report_unused(rows, unused.into_values().collect(), parser);
        Ok(())
    }

    /// Mark the import that a use of `name` in `scope` refers to.
    fn use_import(
        &mut self,
        unused: &mut HashMap<&str, AliasId>,
        file: FileId,
        scope: ScopeId,
        name: &str,
        of: Use,
    ) -> Result<()> {
        let mask = match of {
            Use::Of(mask) => mask,
            Use::Alias => meaning::ALL,
        };
        let used = self.settle(|linker| linker.resolver().used_alias(file, scope, name, mask))?;
        let Some(used) =
            used.filter(|used| used.file == file && unused.get(name) == Some(&used.id))
        else {
            return Ok(());
        };
        let target = &self.state.alias_states[file.index()][used.id.index()];
        let is_found = match (of, target) {
            (Use::Of(mask), State::Done(target)) => {
                let target = target.clone();
                self.resolver().has_meaning(&target, mask)
            }
            (Use::Of(_), _) | (Use::Alias, _) => true,
        };
        if is_found {
            unused.remove(name);
        }
        Ok(())
    }

    /// Where the text of an import begins, after what stands before it.
    fn first_token(&self, file: FileId, alias: &Alias) -> usize {
        let source = self.program.sources.get(file).text.as_str();
        crate::lexer::Lexer::new(source, alias.native_span.start)
            .next()
            .start
    }

    /// `reportUnusedImports`: one row for a statement with several names of
    /// which none is used, and otherwise one for each name.
    fn report_unused(&mut self, rows: &mut Rows<'p>, mut unused: Vec<AliasId>, parser: &Parser) {
        let file = rows.file;
        let facts = self.facts(file);
        unused.sort_by_key(|alias| facts.aliases[alias.index()].span.start);
        let request = |alias: &Alias| match alias.kind {
            AliasKind::Import { request, .. } | AliasKind::Namespace { request } => Some(request),
            _ => None,
        };
        let is_import = |alias: &Alias| {
            matches!(
                alias.native_kind,
                SyntaxKind::ImportClause
                    | SyntaxKind::ImportSpecifier
                    | SyntaxKind::NamespaceImport
            )
        };
        let mut at = 0;
        while at < unused.len() {
            let first = &facts.aliases[unused[at].index()];
            let named = request(first).filter(|_| is_import(first));
            let same = |alias: &Alias| is_import(alias) && request(alias) == named;
            let run = unused[at..]
                .iter()
                .take_while(|alias| named.is_some() && same(&facts.aliases[alias.index()]))
                .count()
                .max(1);
            let these = &unused[at..at + run];
            at += run;
            // The row of the missing module stands for its names.
            let is_known = |alias: &AliasId| {
                !matches!(
                    &self.state.alias_states[file.index()][alias.index()],
                    State::Done(Resolution::Unresolved(failure)) if failure.missing.is_some()
                )
            };
            let name = |alias: &AliasId| match &facts.aliases[alias.index()].bind {
                AliasBind::Lexical { name, .. } => name.as_str(),
                _ => unreachable!("an import binds a name"),
            };
            let row = |start: usize, code: Code, name: String| Unresolved {
                file,
                start,
                kind: NameProblemKind::UnusedImport,
                code,
                name: Some(name.into()),
                request: request(first),
                suggestion: None,
                exporters: Arc::default(),
            };
            let all = facts.aliases.iter().filter(|alias| same(alias)).count();
            if run > 1 && run == all {
                if these.iter().any(is_known) {
                    let around = self.around(rows, parser);
                    let names: Vec<&str> = these.iter().map(name).collect();
                    let mut node = around.names.get(&first.span.start).copied();
                    while let Some(id) = node
                        && around.kind(id) != SyntaxKind::ImportDeclaration
                    {
                        node = around.parent(id);
                    }
                    let start =
                        node.map_or(first.span.start, |id| around.ast.first_token_span(id).start);
                    let row = row(start, Code::UNUSED_IMPORTS, names.join(NAMES));
                    self.report(rows, row);
                }
                continue;
            }
            for alias in these.iter().filter(|alias| is_known(alias)) {
                let data = &facts.aliases[alias.index()];
                // `IsTypeDeclaration`: `type` before the clause, and not before
                // the one name.
                let is_type = data.type_only
                    && match data.native_kind {
                        SyntaxKind::ImportClause => true,
                        SyntaxKind::ImportSpecifier => {
                            let named = data.target_name.map_or(data.span, |(_, span)| span);
                            named.start.min(data.span.start) == self.first_token(file, data)
                        }
                        _ => false,
                    };
                let code = if is_type {
                    Code::UNUSED_TYPE_IMPORT
                } else {
                    Code::UNUSED_IMPORT
                };
                let row = row(data.span.start, code, name(alias).to_owned());
                self.report(rows, row);
            }
        }
    }
}

/// What a name in a file is used for.
#[derive(Clone, Copy)]
enum Use {
    /// A value, a type or a namespace, as a `meaning` mask.
    Of(u8),
    /// The import itself, whatever it leads to.
    Alias,
}

impl Use {
    /// That of a name with a `meaning` mask. `resolveEntityName` asks for the
    /// head of a qualified name again as an alias where it is no namespace.
    fn of(mask: u8) -> Self {
        match mask {
            meaning::NAMESPACE => Self::Alias,
            mask => Self::Of(mask),
        }
    }
}

/// The names that the links of the documentation comments of `source` begin
/// with, each of which uses the import it names (`checkJSDocComment`).
fn linked_names(source: &str) -> impl Iterator<Item = &str> {
    source.match_indices("{@link").filter_map(|(at, tag)| {
        let before = &source[..at];
        let comment = before.rfind("/**")?;
        if before[comment..].contains("*/") {
            return None;
        }
        let rest = source[at + tag.len()..].trim_start_matches(|c: char| c.is_ascii_lowercase());
        let name = rest.trim_start_matches([' ', '\t', '\r', '\n', '*']);
        if name.len() == rest.len() {
            return None;
        }
        let end = name.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$')));
        Some(&name[..end.unwrap_or(name.len())])
    })
}
