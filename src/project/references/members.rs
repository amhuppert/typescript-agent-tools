//! The members that are declared with a name, as the symbols TypeScript makes
//! of them, which a lexical search for the name does not look for.
//!
//! The binder's retained facts answer it: which tokens declare a member with
//! that key, and which symbol each declaration has (`getSymbolOfDeclaration`).
//! So overloads, a getter and its setter, and merged interfaces are one
//! symbol, `static run()` and `run()` are two, and no file is parsed and no
//! type is asked for, however many members have the name.

use super::super::Project;
use super::super::binding::{
    NativeSymbolIdentity, ReferenceTokenFacts, ReferenceTokenRole, ReferenceTokenSource, roles,
};
use super::super::navigation::Captured;
use super::super::sources::FileId;
use super::location;
use crate::Span;
use crate::analysis::AnalysisError;
use crate::references::{
    MemberSuggestion, NamedLocation, ReferenceAnchor, ReferenceBaseline, ReferenceCandidate,
    UnsearchedMembers,
};
use crate::source::SourcePosition;
use smallvec::{SmallVec, smallvec};
use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// One symbol that declares a member with the name.
pub(in crate::project) struct Member {
    /// In the order of the project's files and then by position, of those that
    /// a search looks in. Nearly every member has one.
    declarations: SmallVec<[Declared; 1]>,
}

/// One of its declarations.
#[derive(Clone, Copy)]
struct Declared {
    file: FileId,
    /// Its name.
    name: Span,
    /// The declaration's name as the binder has it: `['run']` for a computed
    /// one, where the catalog anchors it too.
    anchor: Span,
    /// The offset whose position selects the member, which for a parameter
    /// property is that of a modifier, since its name is its parameter's. A
    /// shorthand property has none: its name is a use of its value (K8 in
    /// `docs/references.md`).
    search: Option<usize>,
}

/// Which symbol a declaration has. One whose symbol the binder does not
/// retain is a symbol of its own.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Identity {
    Symbol(NativeSymbolIdentity),
    Declaration(FileId, usize),
}

/// Every member named `name` that has a declaration in the searched files, or
/// in `only`, ordered by the first of those. `merged` is `getMergedSymbol`,
/// for declarations of one symbol in several files. It asks the checker, so it
/// is not called where the binder has one symbol for them all.
pub(in crate::project) fn declared(
    project: &Project,
    name: &str,
    only: Option<FileId>,
    mut merged: impl FnMut(NativeSymbolIdentity) -> Result<NativeSymbolIdentity, AnalysisError>,
) -> Result<Vec<Member>, AnalysisError> {
    let bindings = &project.bindings;
    let mut found: Vec<(Identity, Member)> = Vec::new();
    let mut add = |file: FileId, tokens: &mut Vec<(ReferenceTokenSource, Declared)>| {
        let names: Vec<Span> = tokens.iter().map(|(_, declared)| declared.name).collect();
        let symbols = bindings.member_symbols(file, &names);
        for ((source, mut declared), bound) in tokens.drain(..).zip(symbols) {
            let symbol = match source {
                ReferenceTokenSource::Json { property, .. } => {
                    bindings.json_member_symbol(file, property)
                }
                ReferenceTokenSource::Syntax(_) => bound.map(|(symbol, anchor)| {
                    declared.anchor = anchor;
                    symbol
                }),
            };
            let identity = match symbol {
                Some(symbol) => Identity::Symbol(symbol),
                None => Identity::Declaration(file, declared.name.start),
            };
            let declarations = smallvec![declared];
            found.push((identity, Member { declarations }));
        }
    };
    // The tokens of a file follow each other, and are asked for together.
    let mut in_file: Vec<(ReferenceTokenSource, Declared)> = Vec::new();
    for token in bindings.reference_tokens(name, None).iter() {
        let file = token.file();
        if !bindings.reference_file_is_searched(file) {
            continue;
        }
        let facts = bindings.reference_token_facts(token);
        let Some(declared) = declaration(&facts) else {
            continue;
        };
        if let Some((_, last)) = in_file.last()
            && last.file != file
        {
            add(last.file, &mut in_file);
        }
        in_file.push((facts.source, declared));
    }
    if let Some((_, last)) = in_file.last() {
        add(last.file, &mut in_file);
    }
    let mut members = united(found);
    if let Some(only) = only
        && members
            .iter()
            .filter(|(_, member)| member.is_in(only))
            .count()
            < 2
    {
        members.retain(|(_, member)| member.is_in(only));
    }
    if members.len() > 1 {
        for (identity, _) in &mut members {
            if let Identity::Symbol(symbol) = identity {
                *symbol = merged(*symbol)?;
            }
        }
        members = united(members);
    }
    let mut members: Vec<Member> = members.into_iter().map(|(_, member)| member).collect();
    if let Some(only) = only {
        // The declarations there come first: the member is found by them.
        members.retain_mut(|member| {
            member
                .declarations
                .sort_by_key(|declared| declared.file != only);
            member.declarations[0].file == only
        });
    }
    Ok(members)
}

/// `members` with those of one identity as one, where the first of them is.
fn united(members: Vec<(Identity, Member)>) -> Vec<(Identity, Member)> {
    let mut known: HashMap<Identity, usize> = HashMap::new();
    let mut all: Vec<(Identity, Member)> = Vec::with_capacity(members.len());
    for (identity, member) in members {
        match known.entry(identity) {
            Entry::Occupied(at) => all[*at.get()].1.declarations.extend(member.declarations),
            Entry::Vacant(at) => {
                at.insert(all.len());
                all.push((identity, member));
            }
        }
    }
    all
}

/// The member declaration whose name is a token, or for a parameter property
/// whose modifier is: the token that declares the parameter has its name.
fn declaration(facts: &ReferenceTokenFacts) -> Option<Declared> {
    use ReferenceTokenRole as R;
    let its_name = (facts.selection_span, Some(facts.selection_span.start));
    let (name, search) = match facts.source {
        ReferenceTokenSource::Json { .. } => its_name,
        ReferenceTokenSource::Syntax(syntax) => match syntax.role {
            R::ParameterPropertyModifier => (syntax.occurrence_span, its_name.1),
            // One of an assignment pattern declares none, and reads another.
            R::Shorthand if syntax.roles & roles::DECLARATION != 0 => (facts.selection_span, None),
            R::MemberName | R::PrivateName | R::LiteralKey
                if syntax.roles & roles::DECLARATION != 0 =>
            {
                its_name
            }
            R::Shorthand | R::MemberName | R::PrivateName | R::LiteralKey => return None,
            // The declaration of a value, a namespace or a parameter, which a
            // name finds as itself, or a use.
            R::Name | R::NamespaceName | R::ParameterName => return None,
            // A JSX attribute reads the member of the element's props, though
            // TypeScript's binder gives it a symbol of its own.
            R::BindingProperty | R::JsxAttribute | R::JsxNamespacedAttribute | R::ComputedValue => {
                return None;
            }
        },
    };
    Some(Declared {
        file: facts.file,
        name,
        anchor: name,
        search,
    })
}

impl Member {
    fn is_in(&self, file: FileId) -> bool {
        self.declarations
            .iter()
            .any(|declared| declared.file == file)
    }

    /// Whether every declaration that `selector` names in `file` is one of this
    /// member.
    pub(in crate::project) fn is_all_of(
        &self,
        project: &Project,
        selector: &str,
        file: FileId,
    ) -> Result<bool, AnalysisError> {
        let sites = project.declaration_name_sites(selector, Some(file))?;
        let text = &project.sources.get(file).text;
        let is_here = |anchor| {
            let mut declarations = self.declarations.iter();
            declarations.any(|declared| {
                declared.file == file && text.position(declared.anchor.start) == anchor
            })
        };
        Ok(!sites.is_empty() && sites.iter().all(|site| is_here(site.candidate().anchor)))
    }

    /// The file and offset at which a search selects the member, unless only
    /// shorthand properties declare it: a use of it does then.
    pub(in crate::project) fn search(&self) -> Option<(FileId, usize)> {
        let mut declarations = self.declarations.iter();
        declarations.find_map(|declared| Some((declared.file, declared.search?)))
    }
}

/// The selectors that the catalogs of the files give declarations of one name,
/// by the offsets of their anchors.
#[derive(Default)]
struct Catalogued {
    files: HashMap<FileId, Vec<(usize, Option<String>)>>,
}

impl Catalogued {
    /// The selector of the declaration anchored at `anchor`, unless no
    /// catalog lists it, as one inside a type alias, or its name has none.
    /// It is given once.
    fn selector(&mut self, project: &Project, name: &str, declared: Declared) -> Option<String> {
        let selectors = self.files.entry(declared.file).or_insert_with(|| {
            match &project.navigation.files[declared.file.index()] {
                Some(Captured::Index(index)) => index.member_selectors(name),
                Some(Captured::Json) | None => Vec::new(),
            }
        });
        let at = selectors
            .binary_search_by_key(&declared.anchor.start, |(anchor, _)| *anchor)
            .ok()?;
        selectors[at].1.take()
    }
}

/// `members`, named `name`, as the suggestions of a search that did not look
/// for them, ordered by file, selector and position. Those of one file that
/// share a selector are one suggestion, the first of them, since a search of
/// it lists them all: a fixture may have hundreds of `cases.name`.
pub(in crate::project) fn unsearched(
    project: &Project,
    name: &str,
    members: &[Member],
) -> UnsearchedMembers {
    let mut catalogued = Catalogued::default();
    let mut suggested: Vec<(&str, Option<String>, &Member)> = members
        .iter()
        .map(|member| {
            let first = member.declarations[0];
            let file = &project.sources.get(first.file).display;
            (&**file, catalogued.selector(project, name, first), member)
        })
        .collect();
    let order = |of: &(&str, Option<String>, &Member)| of.2.declarations[0].anchor.start;
    suggested.sort_unstable_by(|a, b| {
        ((a.0, &a.1).cmp(&(b.0, &b.1))).then_with(|| order(a).cmp(&order(b)))
    });
    suggested.dedup_by(|a, b| a.1.is_some() && (a.0, &a.1) == (b.0, &b.1));
    UnsearchedMembers {
        count: members.len(),
        selectors: suggested
            .into_iter()
            .map(|(_, selector, member)| suggestion(project, selector, member))
            .collect(),
    }
}

/// `member`, named `name`, by its selector and its positions.
pub(in crate::project) fn suggested(
    project: &Project,
    name: &str,
    member: &Member,
) -> MemberSuggestion {
    let first = member.declarations[0];
    let selector = Catalogued::default().selector(project, name, first);
    suggestion(project, selector, member)
}

/// The name that the member `name`, declared at `position` of `file`, would
/// have in the declaration whose object it is in.
pub(in crate::project) fn name_in_object(
    project: &Project,
    name: &str,
    file: FileId,
    position: SourcePosition,
) -> Option<String> {
    let offset = project.sources.get(file).text.offset(position).ok()?;
    let Some(Captured::Index(index)) = &project.navigation.files[file.index()] else {
        return None;
    };
    let object = index.enclosing_selector(offset)?;
    Some(format!("{object}.{name}"))
}

/// `member`, whose first declaration `selector` names.
fn suggestion(project: &Project, selector: Option<String>, member: &Member) -> MemberSuggestion {
    let first = member.declarations[0];
    let at = |file: FileId, offset: usize| {
        let source = project.sources.get(file);
        ReferenceAnchor {
            file: source.display.clone(),
            position: source.text.position(offset),
        }
    };
    let anchor = at(first.file, first.anchor.start);
    // A parameter property and a computed name are searched elsewhere.
    let search = member
        .search()
        .map(|search| match search == (first.file, first.anchor.start) {
            true => anchor.clone(),
            false => at(search.0, search.1),
        });
    MemberSuggestion {
        file: anchor.file.clone(),
        selector,
        anchor,
        search,
        named: None,
    }
}

/// `members`, named `name`, each by the position that selects it, if one does,
/// ordered as they are.
pub(in crate::project) fn candidates(
    project: &Project,
    name: &str,
    members: &[Member],
) -> Vec<ReferenceCandidate> {
    let mut catalogued = Catalogued::default();
    members
        .iter()
        .map(|member| {
            let first = member.declarations[0];
            let selector = catalogued.selector(project, name, first);
            let MemberSuggestion {
                file,
                selector,
                search,
                ..
            } = suggestion(project, selector, member);
            let mut declarations: Vec<NamedLocation> = member
                .declarations
                .iter()
                .map(|declared| NamedLocation {
                    name: name.to_owned(),
                    location: location(project, declared.file, declared.name),
                })
                .collect();
            declarations.sort_by(|a, b| a.location.cmp(&b.location));
            ReferenceCandidate {
                selector,
                file,
                question: ReferenceBaseline::Member,
                declarations,
                anchor: search,
                named: None,
            }
        })
        .collect()
}
