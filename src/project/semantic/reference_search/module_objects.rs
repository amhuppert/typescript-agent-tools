//! The uses of an export that is read from a module object. The binder follows
//! a name through an import and through `ns.name`, and gives none to the name
//! that is read from a value: from what `import()` promises, from a parameter
//! of type `typeof import("./m")`, from a namespace that a variable holds. The
//! checker does. It is asked about the tokens that have one of the names that a
//! module exports the symbol by, where some module object that has it is a
//! value at all, so that other searches cost what they did.

use super::super::evaluation::{Evaluator, Lazy, ReferenceDeclaration, ReferenceSymbol};
use super::super::gaps::Gaps;
use super::super::model::DemandError;
use super::super::source::module_objects::{ObjectPlace, ObjectRead};
use super::super::source::{ExpressionRoot, ReferenceSite, ReferenceSiteTarget};
use crate::Span;
use crate::analysis::{AnalysisError, SemanticFailureReason};
use crate::project::binding::module_namespaces::ExportingObject;
use crate::project::binding::{
    DEFAULT, OccurrenceTarget, ReferenceTokenFacts, ReferenceTokenRole, ReferenceTokenSource,
    SymbolId, roles,
};
use crate::project::references::Filters;
use crate::project::sources::FileId;
use crate::project::{Project, references};
use crate::references::{Location, Occurrence, ReferenceGap, ReferenceGroup};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Add to `group`, the lexical occurrences of `symbol`, those that are read
/// from a module object, and return what could not be judged: each use of such
/// an object that may read any of its exports is a gap for this one, whatever
/// other uses it has.
pub(super) fn add(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    symbol: SymbolId,
    filters: Filters,
    group: &mut ReferenceGroup,
) -> Result<Vec<ReferenceGap>, AnalysisError> {
    let exports = project.bindings.exported_by(&project.sources, symbol);
    if exports.is_empty() {
        return Ok(Vec::new());
    }
    let objects = Objects::of(project, checker, &exports)?;
    if !objects.is_value {
        return Ok(Vec::new());
    }
    let mut gaps = Gaps::new(checker.checker_inputs().control.cloned());
    for (file, span) in objects.passed_on {
        if filters.allows_file(project, file) {
            pass_on(checker, &mut gaps, file, span)?;
        }
    }
    let names: BTreeSet<&str> = exports.iter().map(|&(_, name)| name).collect();
    let declared = declared(project, checker, symbol, group)?;
    let mut found: Vec<Occurrence> = Vec::new();
    for name in names {
        for token in project.bindings.reference_tokens(name, None).iter() {
            let facts = project.bindings.reference_token_facts(token);
            if !project.bindings.reference_file_is_searched(facts.file)
                || !filters.allows(project, facts.file, facts.call, facts.write.member())
                || !may_read(project, &facts, symbol)
            {
                continue;
            }
            let is_pattern = declares_a_variable(&facts);
            let at =
                super::super::location(checker.checker_inputs(), facts.file, facts.occurrence_span);
            let read = checker.source().reference_site(facts).and_then(|site| {
                Ok((
                    reads(checker.started()?, &site, is_pattern, &declared)?,
                    site,
                ))
            });
            match read {
                Ok((true, site)) => {
                    let bits = if is_pattern { roles::USE } else { site.roles };
                    found.push(Occurrence {
                        name: site.key,
                        location: site.occurrence,
                        roles: references::role_list(bits).collect(),
                    });
                }
                Ok((false, _)) => {}
                Err(failure) => gaps.record(at, failure)?,
            }
        }
    }
    group.occurrences.append(&mut found);
    group
        .occurrences
        .sort_by(|a, b| a.location.cmp(&b.location));
    group.occurrences.dedup_by(|a, b| a.location == b.location);
    Ok(gaps.finish())
}

fn pass_on(
    checker: &mut Lazy<'_, '_, '_>,
    gaps: &mut Gaps,
    file: FileId,
    span: crate::Span,
) -> Result<(), AnalysisError> {
    let at = super::super::location(checker.checker_inputs(), file, span);
    let failure = super::super::unsupported_demand_at_location(
        checker.checker_inputs(),
        &at,
        SemanticFailureReason::ModuleObject,
        "a module is used here as a whole, and with it perhaps each of its exports",
    );
    gaps.record(at, failure)
}

/// Where the text has the objects that an export is reached through, found from
/// the ones that have it: the modules that are imported as a whole, the
/// variables that hold them, and the modules that export either.
struct Objects<'a> {
    project: &'a Project,
    /// The exports that are such an object themselves, or without one a promise
    /// of it, by the object that they are read from.
    exports: HashMap<ExportingObject, Vec<(&'a str, Option<ExportingObject>)>>,
    /// The reads of the other exports, which may turn out to be one.
    reads: HashMap<ExportingObject, Vec<(String, ObjectPlace)>>,
    reached: HashSet<ExportingObject>,
    /// The symbols whose value is an object, or a promise of it.
    holders: HashSet<(SymbolId, ExportingObject, bool)>,
    /// The type aliases of the type of an object.
    aliases: HashSet<(SymbolId, ExportingObject)>,
    places: HashSet<(ObjectPlace, ExportingObject)>,
    pending: Vec<(ObjectPlace, ExportingObject)>,
    /// The uses that may read any export.
    passed_on: Vec<(FileId, Span)>,
    /// Whether any of them is a value or a type at all.
    is_value: bool,
}

impl<'a> Objects<'a> {
    fn of(
        project: &'a Project,
        checker: &mut Lazy<'_, '_, '_>,
        exports: &[(ExportingObject, &'a str)],
    ) -> Result<Self, AnalysisError> {
        let mut objects = Self {
            project,
            exports: HashMap::new(),
            reads: HashMap::new(),
            reached: HashSet::new(),
            holders: HashSet::new(),
            aliases: HashSet::new(),
            places: HashSet::new(),
            pending: Vec::new(),
            passed_on: Vec::new(),
            is_value: false,
        };
        for &(object, _) in exports {
            objects.reach(checker, object)?;
        }
        while let Some((place, object)) = objects.pending.pop() {
            objects.follow(checker, place, object)?;
        }
        Ok(objects)
    }

    /// Follow each place where `object` comes into the text.
    fn reach(
        &mut self,
        checker: &mut Lazy<'_, '_, '_>,
        object: ExportingObject,
    ) -> Result<(), AnalysisError> {
        if !self.reached.insert(object) {
            return Ok(());
        }
        match object {
            ExportingObject::Module(_) | ExportingObject::Ambient(_) => {
                self.requested(checker, object, object)?;
                let namespace = self.project.bindings.namespace_object(object);
                for &symbol in namespace.iter().flat_map(|namespace| &namespace.object) {
                    self.hold(checker, symbol, object, false)?;
                }
            }
            ExportingObject::Namespace(symbol) => self.hold(checker, symbol, object, false)?,
        }
        Ok(())
    }

    /// The `import()` calls of `module` give `object`.
    fn requested(
        &mut self,
        checker: &mut Lazy<'_, '_, '_>,
        module: ExportingObject,
        object: ExportingObject,
    ) -> Result<(), AnalysisError> {
        let bindings = &self.project.bindings;
        for file in self.project.sources.ids() {
            if !bindings.reference_file_is_searched(file) {
                continue;
            }
            for (specifier, is_type, target) in bindings.module_object_requests(file) {
                if target != module {
                    continue;
                }
                self.is_value = true;
                if is_type {
                    for read in checker.source().import_type_reads(file, specifier)? {
                        self.read(checker, file, object, read)?;
                    }
                } else {
                    let call = checker.source().import_call(file, specifier)?;
                    self.place(ObjectPlace::Promise(call), object);
                }
            }
        }
        Ok(())
    }

    /// `symbol` has `object` as its value, or a promise of it: so has each use
    /// of it, and each module that exports it.
    fn hold(
        &mut self,
        checker: &mut Lazy<'_, '_, '_>,
        symbol: SymbolId,
        object: ExportingObject,
        is_promise: bool,
    ) -> Result<(), AnalysisError> {
        if !self.holders.insert((symbol, object, is_promise)) {
            return Ok(());
        }
        let place = match is_promise {
            true => ObjectPlace::Promise,
            false => ObjectPlace::Value,
        };
        self.place_uses(checker, symbol, object, place)?;
        let bindings = &self.project.bindings;
        for (exporter, name) in bindings.exported_by(&self.project.sources, symbol) {
            // What a module has as a promise is followed by its own name alone.
            let value = (!is_promise).then_some(object);
            self.exports
                .entry(exporter)
                .or_default()
                .push((name, value));
            for (read, place) in self.reads.get(&exporter).into_iter().flatten() {
                if read != name {
                    continue;
                }
                match value {
                    Some(object) if self.places.insert((*place, object)) => {
                        self.pending.push((*place, object));
                    }
                    Some(_) => {}
                    None => self.passed_on.push(place.span()),
                }
            }
            self.reach(checker, exporter)?;
            // `export = symbol` makes the module what the symbol is.
            if !is_promise
                && let Some(namespace) = bindings.namespace_object(exporter)
                && namespace.object.is_empty()
            {
                self.requested(checker, exporter, object)?;
            }
        }
        Ok(())
    }

    /// Follow `object` at each name that uses `symbol`.
    fn place_uses(
        &mut self,
        checker: &mut Lazy<'_, '_, '_>,
        symbol: SymbolId,
        object: ExportingObject,
        place: impl Fn(ExpressionRoot) -> ObjectPlace,
    ) -> Result<(), AnalysisError> {
        let bindings = &self.project.bindings;
        for indexed in bindings.index.occurrences_of(symbol) {
            let is_declared = indexed.roles & (roles::DECLARATION | roles::IMPORT) != 0;
            if is_declared && indexed.roles & roles::USE == 0 {
                continue;
            }
            self.is_value = true;
            let file = indexed.occurrence.file;
            let span = bindings.index.occurrence(indexed.occurrence).span;
            let site = match bindings.reference_token_at(file, span.start) {
                Some(token) => {
                    let facts = bindings.reference_token_facts(token);
                    Some(checker.source().reference_site(facts)?)
                }
                None => None,
            };
            match site.map(|site| site.target) {
                Some(ReferenceSiteTarget::Captured { root, .. }) => {
                    self.place(place(root), object);
                }
                Some(_) | None => self.passed_on.push((file, span)),
            }
        }
        Ok(())
    }

    fn place(&mut self, place: ObjectPlace, object: ExportingObject) {
        if self.places.insert((place, object)) {
            self.pending.push((place, object));
        }
    }

    fn follow(
        &mut self,
        checker: &mut Lazy<'_, '_, '_>,
        place: ObjectPlace,
        object: ExportingObject,
    ) -> Result<(), AnalysisError> {
        let (file, _) = place.span();
        for read in checker.source().module_object_reads(place)? {
            self.read(checker, file, object, read)?;
        }
        Ok(())
    }

    /// Follow what the text in `file` reads of `object`.
    fn read(
        &mut self,
        checker: &mut Lazy<'_, '_, '_>,
        file: FileId,
        object: ExportingObject,
        read: ObjectRead,
    ) -> Result<(), AnalysisError> {
        match read {
            ObjectRead::Any(span) => self.passed_on.push((file, span)),
            ObjectRead::Export { name, value } => {
                let exports = self.exports.get(&object).into_iter().flatten();
                let of_name = exports.filter(|(export, _)| *export == name);
                let mut values: Vec<_> = of_name.map(|&(_, value)| value).collect();
                if name == DEFAULT && self.is_its_own_default(object) {
                    values.push(Some(object));
                }
                for of in values {
                    match of {
                        Some(of) => self.place(value, of),
                        None => self.passed_on.push(value.span()),
                    }
                }
                self.reads.entry(object).or_default().push((name, value));
            }
            ObjectRead::Held { name, is_promise } => {
                for symbol in self.named_at(file, name) {
                    self.hold(checker, symbol, object, is_promise)?;
                }
            }
            ObjectRead::Named { name } => {
                for symbol in self.named_at(file, name) {
                    if self.aliases.insert((symbol, object)) {
                        self.place_uses(checker, symbol, object, ObjectPlace::TypeName)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Whether a module that is imported without being one of this syntax may
    /// give itself for its default export (`allowSyntheticDefaultImports`).
    fn is_its_own_default(&self, object: ExportingObject) -> bool {
        let namespace = self.project.bindings.namespace_object(object);
        namespace
            .is_some_and(|namespace| namespace.exports.iter().all(|(name, _)| **name != *DEFAULT))
    }

    /// The symbols of the variable or the type alias whose name is at `name` of
    /// `file`. Where that is not its one declaration, the object is passed on.
    fn named_at(&mut self, file: FileId, name: usize) -> Vec<SymbolId> {
        let index = &self.project.bindings.index;
        match index.occurrence_at(file, name).map(|name| name.target) {
            Some(OccurrenceTarget::Symbols(symbols))
                if !symbols.is_empty()
                    && symbols.iter().all(|&symbol| index.sites(symbol).len() == 1) =>
            {
                symbols.to_vec()
            }
            _ => {
                let span = Span {
                    start: name,
                    end: name,
                };
                self.passed_on.push((file, span));
                Vec::new()
            }
        }
    }
}

/// Where the name of a declaration or an export of `symbol` starts: those that
/// `group` was established with, which for a default export without a name no
/// token has, and those of the index.
fn declared(
    project: &Project,
    checker: &Lazy<'_, '_, '_>,
    symbol: SymbolId,
    group: &ReferenceGroup,
) -> Result<HashSet<(FileId, usize)>, AnalysisError> {
    let index = &project.bindings.index;
    let sites = index.sites(symbol).iter();
    let mut declared: HashSet<_> = sites.map(|site| (site.file, site.span.start)).collect();
    for indexed in index.occurrences_of(symbol) {
        if indexed.roles & (roles::DECLARATION | roles::EXPORT) != 0 {
            let span = index.occurrence(indexed.occurrence).span;
            declared.insert((indexed.occurrence.file, span.start));
        }
    }
    for declaration in &group.declarations {
        let Location { file, start, .. } = &declaration.location;
        let file = super::super::location_file(checker.checker_inputs(), file);
        let start = project.sources.get(file).text.offset(*start);
        let start =
            start.map_err(|_| super::super::internal("a declaration is outside its source"))?;
        declared.insert((file, start));
    }
    Ok(declared)
}

/// Whether the token may read `symbol` from an object: it is the name of a
/// member, or of a variable that a pattern declares, and the binder does not
/// say that it is a name of `symbol` itself.
fn may_read(project: &Project, facts: &ReferenceTokenFacts<'_>, symbol: SymbolId) -> bool {
    use ReferenceTokenRole as R;
    let ReferenceTokenSource::Syntax(syntax) = facts.source else {
        return false;
    };
    let index = &project.bindings.index;
    let occurrence = index.occurrence_at(facts.file, facts.selection_span.start);
    let symbols = match occurrence.map(|occurrence| occurrence.target) {
        Some(OccurrenceTarget::Symbols(symbols)) => symbols,
        Some(
            OccurrenceTarget::Missing(_)
            | OccurrenceTarget::Unsearched
            | OccurrenceTarget::NotReference(_)
            | OccurrenceTarget::Unresolved(_),
        )
        | None => &[],
    };
    let is_name = match syntax.role {
        R::MemberName | R::LiteralKey | R::BindingProperty | R::Shorthand => true,
        // The binder has a symbol for each name but that of a member.
        R::Name => symbols.is_empty() || declares_a_variable(facts),
        R::NamespaceName
        | R::ParameterName
        | R::ParameterPropertyModifier
        | R::JsxAttribute
        | R::JsxNamespacedAttribute
        | R::PrivateName
        | R::ComputedValue => false,
    };
    is_name && !symbols.contains(&symbol)
}

fn declares_a_variable(facts: &ReferenceTokenFacts<'_>) -> bool {
    matches!(
        facts.source,
        ReferenceTokenSource::Syntax(syntax)
            if syntax.role == ReferenceTokenRole::Name
                && syntax.roles & roles::DECLARATION != 0
    )
}

/// Whether the name at `site` reads an export whose name is `declared`.
fn reads(
    evaluator: &mut Evaluator<'_, '_>,
    site: &ReferenceSite,
    is_pattern: bool,
    declared: &HashSet<(FileId, usize)>,
) -> Result<bool, DemandError> {
    if is_pattern {
        let property = evaluator.reference_binding_element_property(site)?;
        return is_declared(evaluator, property, site, declared);
    }
    for property in evaluator.reference_contextual_properties(site)? {
        if is_declared(evaluator, Some(property), site, declared)? {
            return Ok(true);
        }
    }
    let property = evaluator.reference_destructuring_property(site)?;
    if is_declared(evaluator, property, site, declared)? {
        return Ok(true);
    }
    let property = evaluator.quoted_key_property(site)?;
    if is_declared(evaluator, property, site, declared)? {
        return Ok(true);
    }
    if site.roles & roles::DECLARATION != 0 {
        return Ok(false);
    }
    let property = match evaluator.reference_symbol_at_site(site) {
        // Its symbol is not made, but is known to be none that is sought.
        Err(failure) if evaluator.is_assigned_member_at(site, &failure)? => None,
        property => property?,
    };
    is_declared(evaluator, property, site, declared)
}

fn is_declared(
    evaluator: &mut Evaluator<'_, '_>,
    property: Option<ReferenceSymbol>,
    site: &ReferenceSite,
    declared: &HashSet<(FileId, usize)>,
) -> Result<bool, DemandError> {
    let Some(property) = property else {
        return Ok(false);
    };
    for declaration in evaluator.reference_symbol_declarations(property, &site.selection)? {
        if let ReferenceDeclaration::Captured(declaration) = declaration {
            let start = evaluator.source().exported_name(declaration)?;
            if declared.contains(&(declaration.file, start)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
