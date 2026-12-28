//! The one owner of a dotted name that no declaration contains: the longest
//! part of it that one does (`Project::name_heads`) is its head, and each
//! segment after that is a member of what is before it (`step`). `--references`
//! and `--type` both ask here, after containment has found nothing.

use super::super::evaluation::member_paths::{Denoted, Lacking, Members, Side};
use super::super::evaluation::{Evaluator, Lazy, ReferenceDeclaration, ReferenceSymbol};
use super::super::model::TypeId;
use super::super::source::{ReferenceMeaning, ReferenceSite, ReferenceSiteTarget};
use super::references::{self, ReferenceSelected};
use crate::analysis::AnalysisError;
use crate::navigation::{Kind, shared_words};
use crate::project::Project;
use crate::project::binding::{NativeSymbolIdentity, roles};
use crate::project::navigation::NameHead;
use crate::project::references::{self as lexical, members};
use crate::project::sources::FileId;
use crate::references::{
    Location, MemberSuggestion, MissedHead, MissedMember, NamedLocation, ReferenceAnchor,
    ReferenceCandidate, ReferenceQuery, SomeAlternatives, UnsearchedMembers,
};
use crate::source::SourcePosition;
use crate::syntax_kind::SyntaxKind;
use crate::types::{TypeQuestion, TypeTarget};
use std::collections::HashSet;

/// How many of the declarations with the name of a missed member it lists.
pub(in crate::project::semantic) const LISTED: usize = 3;

/// What tells the members that several heads give apart.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::project::semantic) enum Question {
    /// Which member it is.
    Member,
    /// Its type through the head too, since one member may have several.
    Type,
}

/// A member that a name selects through a head.
pub(in crate::project::semantic) struct Found {
    pub(in crate::project::semantic) member: Denoted,
    /// The first head that has it.
    head: Head,
    /// Its name, which begins with the selector of the head.
    name: String,
    /// The parts of the name asked for that only some alternatives of a union
    /// have.
    pub(in crate::project::semantic) alternatives: Vec<SomeAlternatives>,
    identity: Identity,
}

/// A declaration, or in a request for a file an import there, that has the
/// name before the segments that a type is asked for.
#[derive(Clone)]
struct Head {
    file: FileId,
    /// The token whose position selects it, which failures without a place of
    /// their own are at.
    token: Location,
    /// The name that says the most of where it is declared: `NS.Props` for a
    /// name that begins with `Props`.
    selector: String,
    denoted: Denoted,
}

pub(in crate::project::semantic) enum Through {
    /// One, or several that are different members.
    Found(Vec<Found>),
    Missed(Box<MissedMember>),
}

/// The symbols that a member is made of (`getRootSymbols`), so that a mapped or
/// instantiated one is what it is declared as, and for a question about types
/// its own.
#[derive(PartialEq, Eq)]
struct Identity {
    roots: HashSet<NativeSymbolIdentity>,
    ty: Option<TypeId>,
}

impl Identity {
    fn of(
        evaluator: &mut Evaluator<'_, '_>,
        symbol: ReferenceSymbol,
        ty: Option<TypeId>,
        at: &Location,
    ) -> Result<Self, AnalysisError> {
        let mut roots = HashSet::new();
        for root in evaluator.reference_root_symbols(symbol, at)? {
            roots.insert(evaluator.reference_symbol_identity(root, at)?);
        }
        Ok(Self { roots, ty })
    }
}

/// The members that `name` selects through the type of its head, in `only` or
/// in every searched file, when no declaration contains the whole name.
pub(in crate::project::semantic) fn find(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    only: Option<FileId>,
    question: Question,
) -> Result<Through, AnalysisError> {
    match found(project, evaluator, name, only, question)? {
        Ok(found) => Ok(Through::Found(found)),
        Err(lack) => missed(project, evaluator, name, lack, only, question),
    }
}

/// What the longest head of a name lacks, its name, and how many have it, if
/// any does.
type Longest<'n> = Option<(&'n str, usize, Lack)>;

/// The same members, or what a miss is about, without what it suggests: that
/// asks for names here itself.
fn found<'n>(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &'n str,
    only: Option<FileId>,
    question: Question,
) -> Result<Result<Vec<Found>, Longest<'n>>, AnalysisError> {
    let mut longest = None;
    for head in project.name_heads(name, only) {
        let head = head?;
        let prefix = head.name;
        let heads = heads(project, evaluator, head, only)?;
        let count = heads.len();
        match walk(project, evaluator, name, prefix, heads, question)? {
            Ok(found) => return Ok(Ok(found)),
            Err(lack) => {
                longest.get_or_insert((prefix, count, lack));
            }
        }
    }
    Ok(Err(longest))
}

/// Every symbol that `head` names, by the first place that has it, those that
/// `only` imports after those that are declared.
fn heads(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    head: NameHead<'_, '_>,
    only: Option<FileId>,
) -> Result<Vec<Head>, AnalysisError> {
    let prefix = head.name;
    let mut places = Vec::new();
    for site in head.sites {
        let anchor = site.candidate().anchor;
        let property = references::PropertySearch::Member;
        let offset = references::replay_offset(
            project,
            &mut Lazy::of(evaluator),
            site.file,
            anchor,
            property,
        )?
        .ok_or_else(|| references::unsearchable(project, site.file, anchor))?;
        let selector = site.candidate().selector;
        let selector = selector.unwrap_or_else(|| prefix.to_owned());
        places.push((site.file, offset, selector));
    }
    let imports = head.imports?.into_iter();
    if let Some(file) = only {
        places.extend(imports.map(|offset| (file, offset, prefix.to_owned())));
    }
    let mut known = HashSet::new();
    let mut heads = Vec::new();
    for (file, offset, selector) in places {
        let Some(site) = references::site(project, &mut Lazy::of(evaluator), file, offset)? else {
            return Err(super::super::internal(
                "a declared name has no reference token",
            ));
        };
        let symbol = references::symbol(project, &mut Lazy::of(evaluator), file, &site)?;
        let denoted = evaluator.denoted(symbol, &site.selection)?;
        if known.insert(evaluator.reference_symbol_identity(denoted.symbol, &site.selection)?) {
            heads.push(Head {
                file,
                token: site.selection,
                selector,
                denoted,
            });
        }
    }
    Ok(heads)
}

/// How far a head goes that lacks a segment.
struct Lack {
    head: Head,
    stop: Stop,
}

/// Where the segments of a name end that something is found by.
struct Stop {
    /// How many are found.
    found: usize,
    /// What the last of them is, or the head.
    of: Denoted,
    /// The side of that which has no more, and why. It has none that is a
    /// namespace alone.
    side: Option<Side>,
    why: Lacking,
}

/// The members that `heads`, which `prefix` of `name` selects, have, or what
/// the one that goes furthest lacks.
fn walk(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    prefix: &str,
    heads: Vec<Head>,
    question: Question,
) -> Result<Result<Vec<Found>, Lack>, AnalysisError> {
    let segments: Vec<&str> = name[prefix.len() + 1..].split('.').collect();
    let mut found: Vec<Found> = Vec::new();
    let mut furthest: Option<Lack> = None;
    for head in heads {
        let members = members(project, evaluator, &head, prefix, &segments)?;
        let (members, alternatives) = match members {
            Ok(members) => members,
            Err(stop) => {
                let reach = |stop: &Stop| (stop.found, !matches!(stop.why, Lacking::Special(_)));
                let is_further = |lack: &Lack| reach(&lack.stop) < reach(&stop);
                if furthest.as_ref().is_none_or(is_further) {
                    furthest = Some(Lack { head, stop });
                }
                continue;
            }
        };
        for member in members {
            let at = &head.token;
            let ty = match question {
                Question::Type => Some(evaluator.member_type(member, at)?),
                Question::Member => None,
            };
            let identity = Identity::of(evaluator, member.symbol, ty, at)?;
            if found.iter().all(|other| other.identity != identity) {
                found.push(Found {
                    member,
                    head: head.clone(),
                    name: format!("{}{}", head.selector, &name[prefix.len()..]),
                    alternatives: alternatives.clone(),
                    identity,
                });
            }
        }
    }
    Ok(match furthest {
        Some(lack) if found.is_empty() => Err(lack),
        _ => Ok(found),
    })
}

/// The members at the end of `segments` from `head`, whose name is `prefix`,
/// and which parts of the name only some alternatives of a union have, or how
/// far it goes.
#[allow(clippy::type_complexity)]
fn members(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    head: &Head,
    prefix: &str,
    segments: &[&str],
) -> Result<Result<(Vec<Denoted>, Vec<SomeAlternatives>), Stop>, AnalysisError> {
    let mut reached = vec![head.denoted];
    let mut some = Vec::new();
    for (index, segment) in segments.iter().enumerate() {
        let mut next = Vec::new();
        let mut stop = None;
        let mut alternatives = None;
        for of in reached {
            match step(project, evaluator, of, segment, &head.token)? {
                Ok(found) => {
                    next.extend(found.symbols);
                    alternatives = alternatives.or(found.alternatives);
                }
                Err((side, why)) => {
                    stop.get_or_insert(Stop {
                        found: index,
                        of,
                        side,
                        why,
                    });
                }
            }
        }
        if let (true, Some(stop)) = (next.is_empty(), stop) {
            return Ok(Err(stop));
        }
        some.extend(alternatives.map(|(count, total)| SomeAlternatives {
            name: format!("{prefix}.{}", segments[..=index].join(".")),
            count,
            total,
        }));
        reached = next;
    }
    Ok(Ok((reached, some)))
}

/// What `name` is in `of`: a member of the type that it declares, or else its
/// export, or else a member of its value. Where none has it, the first with a
/// type is the one that lacks it.
#[allow(clippy::type_complexity)]
fn step(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    of: Denoted,
    name: &str,
    at: &Location,
) -> Result<Result<Members, (Option<Side>, Lacking)>, AnalysisError> {
    let mut lacking = None;
    for side in of.sides() {
        let found = match side {
            Side::Exports => match evaluator.export_named(of, name, at)? {
                Some(export) => {
                    // What a use of an import that names nothing says.
                    references::exported_symbols(project, evaluator, export, at)?;
                    Ok(evaluator.denoted_export(export, at)?)
                }
                None => Err(Lacking::Property),
            },
            Side::Type | Side::Value => {
                let ty = evaluator.denoted_type(of, side, at)?;
                evaluator.members_named(ty, name, at)?
            }
        };
        match found {
            Ok(members) => return Ok(Ok(members)),
            // Of a name with several, the miss is of what it is asked of first.
            Err(why) if Some(side) == of.typed() => lacking = Some(why),
            Err(_) => {}
        }
    }
    Ok(Err((of.typed(), lacking.unwrap_or(Lacking::Property))))
}

impl Found {
    /// The declarations of the member, or none, as of one that a mapped type
    /// makes of a literal key.
    pub(in crate::project::semantic) fn declarations(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
    ) -> Result<Vec<NamedLocation>, AnalysisError> {
        Ok(evaluator.reference_symbol_named_declarations(self.member.symbol, &self.head.token)?)
    }

    /// Where the member is: its first declaration, of a type and a value with
    /// one name that of the type.
    fn declared_at(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
    ) -> Result<Option<Location>, AnalysisError> {
        let side = self.member.typed();
        let declarations = declarations_of(evaluator, self.member, side, &self.head.token)?;
        let first = declarations.first();
        let place = first.map(|&first| evaluator.reference_declaration_location(first));
        Ok(place.transpose()?)
    }

    /// The same, or for a member that nothing declares its head: the place of
    /// messages about it, and not its own.
    pub(in crate::project::semantic) fn place(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
    ) -> Result<Location, AnalysisError> {
        let declared = self.declared_at(evaluator)?;
        Ok(declared.unwrap_or_else(|| self.head.token.clone()))
    }

    /// The member as the target of a question about its type.
    pub(in crate::project::semantic) fn target(
        &self,
        evaluator: &mut Evaluator<'_, '_>,
        kind: TypeQuestion,
    ) -> Result<TypeTarget, AnalysisError> {
        let declared = self.declared_at(evaluator)?;
        Ok(TypeTarget {
            undeclared: declared.is_none().then(|| self.name.clone()),
            location: declared.unwrap_or_else(|| self.head.token.clone()),
            kind,
        })
    }

    /// What a position on a use of the member selects, by its symbol.
    pub(in crate::project::semantic) fn selected(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
        name: &str,
    ) -> Result<ReferenceSelected, AnalysisError> {
        let place = self.place(evaluator)?;
        let site = ReferenceSite {
            key: name.rsplit('.').next().unwrap_or(name).to_owned(),
            selection: place.clone(),
            occurrence: place,
            roles: roles::USE,
            call: false,
            write: false,
            target: ReferenceSiteTarget::Named,
        };
        references::of_member(project, evaluator, self.member, site)
    }

    /// The places in searched files whose position selects a declaration of the
    /// member. A shorthand property has none: a search of its name is that of
    /// its value.
    fn offsets(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
        question: Question,
    ) -> Result<Vec<(FileId, usize)>, AnalysisError> {
        let at = &self.head.token;
        let declarations = evaluator.reference_symbol_declarations(self.member.symbol, at)?;
        let mut offsets = Vec::new();
        for (file, anchor) in searched(project, evaluator, declarations)? {
            let offset = match question {
                Question::Member => {
                    let property = references::PropertySearch::Member;
                    references::replay_offset(
                        project,
                        &mut Lazy::of(evaluator),
                        file,
                        anchor,
                        property,
                    )?
                }
                Question::Type => project.sources.get(file).text.offset(anchor).ok(),
            };
            offsets.extend(offset.map(|offset| (file, offset)));
        }
        Ok(offsets)
    }

    /// The position that selects this member and no other, or without one the
    /// name of its declaration in its file, or its name in the file of its
    /// head, where that does and is not the `name` in `only` that was asked
    /// for.
    pub(in crate::project::semantic) fn selecting(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
        name: &str,
        only: Option<FileId>,
        question: Question,
    ) -> Result<(Option<ReferenceAnchor>, Option<ReferenceQuery>), AnalysisError> {
        for (file, offset) in self.offsets(project, evaluator, question)? {
            if self.is_at(project, evaluator, file, offset, question)? {
                return Ok((Some(anchor(project, file, offset)), None));
            }
        }
        if question == Question::Member
            && let Some(declared) = self.declared_name(project, evaluator)?
        {
            return Ok((None, Some(declared)));
        }
        let file = self.head.file;
        let own = &self.name;
        if (only != Some(file) || own != name)
            && let Some(same) = alone(project, evaluator, own, file, question)?
            && same.identity == self.identity
        {
            let named = ReferenceQuery::Name {
                name: own.clone(),
                file: Some(project.sources.get(file).display.clone().into()),
            };
            return Ok((None, Some(named)));
        }
        Ok((None, None))
    }

    /// The name in its file that selects all that this declaration is, a type
    /// and a value, of which each position selects one.
    fn declared_name(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
    ) -> Result<Option<ReferenceQuery>, AnalysisError> {
        if !self.member.declaration {
            return Ok(None);
        }
        let at = &self.head.token;
        let symbols = references::lexical_symbols(project, evaluator, self.member, at)?;
        let name = evaluator.reference_symbol_display_name(self.member.symbol, at)?;
        let declarations = evaluator.reference_symbol_declarations(self.member.symbol, at)?;
        for (file, position) in searched(project, evaluator, declarations)? {
            let sites = project.declaration_name_sites(&name, Some(file))?;
            let candidates = sites.iter().map(|site| site.candidate());
            let mut there = candidates.filter(|candidate| candidate.anchor == position);
            let selector = there.find_map(|candidate| candidate.selector);
            let selector = selector.as_deref().unwrap_or(&name);
            let named =
                references::named_in(project, &mut Lazy::of(evaluator), selector, file, &symbols)?;
            if named.is_some() {
                return Ok(named);
            }
        }
        Ok(None)
    }

    /// Whether the position at `offset` of `file` gives this answer too.
    fn is_at(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
        file: FileId,
        offset: usize,
        question: Question,
    ) -> Result<bool, AnalysisError> {
        let same = match question {
            Question::Member => self.is_member_at(project, evaluator, file, offset),
            Question::Type => self.is_type_at(project, evaluator, file, offset),
        };
        match same {
            Err(error) if references::has_no_symbol(&error) => Ok(false),
            same => same,
        }
    }

    fn is_member_at(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
        file: FileId,
        offset: usize,
    ) -> Result<bool, AnalysisError> {
        match references::at(project, &mut Lazy::of(evaluator), file, offset)? {
            ReferenceSelected::Member { site, symbol } => {
                let there = Identity::of(evaluator, symbol, None, &site.selection)?;
                Ok(there == self.identity)
            }
            ReferenceSelected::Lexical(_) | ReferenceSelected::Export(_) => {
                if !self.member.declaration {
                    return Ok(false);
                }
                let at = &self.head.token;
                let all = references::lexical_symbols(project, evaluator, self.member, at)?;
                let mut there = lexical::lexical_symbols_at(project, file, offset)?;
                there.sort();
                there.dedup();
                Ok(there == all)
            }
        }
    }

    fn is_type_at(
        &self,
        project: &Project,
        evaluator: &mut Evaluator<'_, '_>,
        file: FileId,
        offset: usize,
    ) -> Result<bool, AnalysisError> {
        let Some(selected) = super::at(project, evaluator, file, offset)? else {
            return Ok(false);
        };
        Ok(Some(evaluator.establish(&selected)?) == self.identity.ty
            && selected.target.location == self.place(evaluator)?)
    }
}

/// The declarations of `of` that give it `side`, or all of them where it has
/// none (`getMeaningFromDeclaration`).
fn declarations_of(
    evaluator: &mut Evaluator<'_, '_>,
    of: Denoted,
    side: Option<Side>,
    at: &Location,
) -> Result<Vec<ReferenceDeclaration>, AnalysisError> {
    let all = evaluator.reference_symbol_declarations(of.symbol, at)?;
    let meaning = match side {
        Some(Side::Type) => ReferenceMeaning::TYPE,
        Some(Side::Value) => ReferenceMeaning::VALUE,
        Some(Side::Exports) | None => return Ok(all),
    };
    let mut declarations = Vec::new();
    for &declaration in &all {
        let gives = match declaration {
            ReferenceDeclaration::Captured(declaration) => {
                let source = evaluator.source();
                let given = source.reference_declaration_meaning(declaration)?;
                given.intersects(meaning)
            }
            ReferenceDeclaration::Json { .. } => meaning == ReferenceMeaning::VALUE,
        };
        if gives {
            declarations.push(declaration);
        }
    }
    Ok(match declarations.is_empty() {
        true => all,
        false => declarations,
    })
}

/// Where those of `declarations` are that searched files have.
fn searched(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    declarations: Vec<ReferenceDeclaration>,
) -> Result<Vec<(FileId, SourcePosition)>, AnalysisError> {
    let mut places = Vec::new();
    for declaration in declarations {
        let file = match declaration {
            ReferenceDeclaration::Captured(declaration) => declaration.file,
            ReferenceDeclaration::Json { file, .. } => file,
        };
        if project.bindings.reference_file_is_searched(file) {
            let location = evaluator.reference_declaration_location(declaration)?;
            places.push((file, location.start));
        }
    }
    Ok(places)
}

/// The one member that `name` in `file` selects through a type, which is not
/// asked where a declaration contains the name.
fn alone(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    file: FileId,
    question: Question,
) -> Result<Option<Found>, AnalysisError> {
    if !project.declaration_name_sites(name, Some(file))?.is_empty() {
        return Ok(None);
    }
    let Ok(mut found) = found(project, evaluator, name, Some(file), question)? else {
        return Ok(None);
    };
    Ok(found.pop().filter(|_| found.is_empty()))
}

/// The dotted name that answers `question` for the member `name` declared at
/// `declared` of its file, where no position on that does: a member of the
/// declaration whose object it is in. No position searches a shorthand property
/// (K8 in `docs/references.md`), and none on the brackets of a computed name
/// gives a type.
pub(in crate::project::semantic) fn named_through(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    declared: &ReferenceAnchor,
    question: Question,
) -> Result<Option<String>, AnalysisError> {
    let file = super::super::location_file(evaluator.checker_inputs(), &declared.file);
    let Some(dotted) = members::name_in_object(project, name, file, declared.position) else {
        return Ok(None);
    };
    let found = match alone(project, evaluator, &dotted, file, question) {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(None),
        Err(error) if references::has_no_symbol(&error) => return Ok(None),
        Err(error) => return Err(error),
    };
    let declarations = found.declarations(evaluator)?;
    let is_it = |at: &NamedLocation| {
        at.location.file == declared.file && at.location.start == declared.position
    };
    Ok(declarations.iter().any(is_it).then_some(dotted))
}

/// Give the first shorthand properties of `members`, named `name`, the names
/// that select them.
pub(in crate::project::semantic) fn name_shorthands(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    members: &mut UnsearchedMembers,
) -> Result<(), AnalysisError> {
    let shorthands = members.selectors.iter_mut();
    let shorthands = shorthands.filter(|member| member.search.is_none());
    for member in shorthands.take(LISTED) {
        let member_of = Question::Member;
        member.named = named_through(project, checker.started()?, name, &member.anchor, member_of)?;
    }
    Ok(())
}

/// The same for the `candidates` of a bare name that several members have.
pub(in crate::project::semantic) fn name_candidates(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    candidates: &mut [ReferenceCandidate],
) -> Result<(), AnalysisError> {
    let shorthands = candidates.iter_mut();
    let shorthands = shorthands.filter(|candidate| candidate.anchor.is_none());
    for candidate in shorthands.take(LISTED) {
        let Some(declared) = candidate.declarations.first() else {
            continue;
        };
        let declared = ReferenceAnchor {
            file: declared.location.file.clone(),
            position: declared.location.start,
        };
        let named = named_through(
            project,
            checker.started()?,
            name,
            &declared,
            Question::Member,
        )?;
        candidate.named = named.map(|name| ReferenceQuery::Name {
            name,
            file: Some(declared.file.into()),
        });
    }
    Ok(())
}

fn anchor(project: &Project, file: FileId, offset: usize) -> ReferenceAnchor {
    let source = project.sources.get(file);
    ReferenceAnchor {
        file: source.display.clone(),
        position: source.text.position(offset),
    }
}

/// What `name` was found to lack, and where a member of its name is declared.
fn missed(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    lack: Longest,
    only: Option<FileId>,
    question: Question,
) -> Result<Through, AnalysisError> {
    let near = lack.as_ref().map(|(_, _, lack)| lack.head.file).or(only);
    let (declared, declared_count) = declared(project, evaluator, name, near, question)?;
    // Another file may contain the whole name, or have the head that this one
    // lacks.
    let mut elsewhere = None;
    if only.is_some() {
        if !project.declaration_name_sites(name, None)?.is_empty() {
            elsewhere = Some(name);
        } else if lack.is_none() {
            let head = project.name_heads(name, None).next().transpose()?;
            elsewhere = head.map(|head| head.name);
        }
    }
    // The head may lack the rest there too. Where the search there fails, that
    // is not established, and the search itself says why.
    let mut elsewhere_lacks = false;
    if elsewhere.is_some_and(|part| part != name) {
        elsewhere_lacks = match found(project, evaluator, name, None, question) {
            Err(error) if references::has_no_symbol(&error) => false,
            found => found?.is_err(),
        };
    }
    let head = match lack {
        None => None,
        Some((prefix, count, lack)) => Some(head(project, evaluator, name, prefix, count, &lack)?),
    };
    Ok(Through::Missed(Box::new(MissedMember {
        head,
        declared,
        declared_count,
        elsewhere: elsewhere.map(str::to_owned),
        elsewhere_lacks,
    })))
}

fn head(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    prefix: &str,
    count: usize,
    lack: &Lack,
) -> Result<MissedHead, AnalysisError> {
    let Lack { head, stop } = lack;
    let mut found = prefix.len();
    let mut after = name[prefix.len() + 1..].split('.');
    for segment in after.by_ref().take(stop.found) {
        found += 1 + segment.len();
    }
    let missing = after.next().unwrap_or_default().to_owned();
    let found = &name[..found];
    let start = project.sources.get(head.file).text.offset(head.token.start);
    let start = start
        .map_err(|_| super::super::internal("a captured head no longer addresses its source"))?;
    let mut at = anchor(project, head.file, start);
    let mut members = None;
    if let Some(side @ (Side::Type | Side::Value)) = stop.side {
        members = typed(project, evaluator, head, stop, side, found)?;
        // Of a type and a value with one name, the one that lacks the member
        // is elsewhere than the head.
        if let (0, Some(ReferenceQuery::At { file, position })) = (stop.found, &members) {
            at = ReferenceAnchor {
                file: file.to_string_lossy().into_owned(),
                position: *position,
            };
        }
    }
    let is_namespace = members.is_none() && stop.of.is_module() && stop.side != Some(Side::Type);
    let mut declaration = None;
    if is_namespace {
        declaration = namespace(project, evaluator, stop.of, &head.token)?;
        // An import of a module, or of what a dependency declares.
        if declaration.is_none() && stop.found == 0 {
            declaration = Some(at.clone());
        }
    }
    Ok(MissedHead {
        name: prefix.to_owned(),
        anchor: at,
        count,
        found: found.to_owned(),
        missing,
        no_members: match stop.why {
            Lacking::Special(name) => Some(name.text().to_owned()),
            Lacking::Property | Lacking::Indexed => None,
        },
        indexed: stop.why == Lacking::Indexed,
        members,
        namespace: is_namespace,
        declaration,
    })
}

/// The type query that gives the type of `side` of what was found last, which
/// `found` names, and so lists the members of that: the head's own position or
/// name, or else that of a declaration. Each is asked first.
fn typed(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    head: &Head,
    stop: &Stop,
    side: Side,
    found: &str,
) -> Result<Option<ReferenceQuery>, AnalysisError> {
    let ty = evaluator.denoted_type(stop.of, side, &head.token)?;
    let mut places = Vec::new();
    match stop.found {
        0 => places.push((head.file, head.token.start)),
        _ => {
            let same = alone(project, evaluator, found, head.file, Question::Type);
            let same = match same {
                Err(error) if references::has_no_symbol(&error) => None,
                same => same?,
            };
            if same.is_some_and(|same| same.identity.ty == Some(ty)) {
                return Ok(Some(ReferenceQuery::Name {
                    name: found.to_owned(),
                    file: Some(project.sources.get(head.file).display.clone().into()),
                }));
            }
        }
    }
    let declarations = declarations_of(evaluator, stop.of, Some(side), &head.token)?;
    places.extend(searched(project, evaluator, declarations)?);
    for (file, position) in places {
        if super::type_at(project, evaluator, file, position)? == Some(ty) {
            return Ok(Some(ReferenceQuery::At {
                file: project.sources.get(file).display.clone().into(),
                position,
            }));
        }
    }
    Ok(None)
}

/// Where a searched file declares the namespace `of`, unless it is a module,
/// which nothing in its file names.
fn namespace(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    of: Denoted,
    at: &Location,
) -> Result<Option<ReferenceAnchor>, AnalysisError> {
    let mut declarations = Vec::new();
    for declaration in evaluator.reference_symbol_declarations(of.symbol, at)? {
        if evaluator.reference_declaration_kind(declaration)? == SyntaxKind::ModuleDeclaration {
            declarations.push(declaration);
        }
    }
    let places = searched(project, evaluator, declarations)?;
    Ok(places.first().map(|&(file, position)| ReferenceAnchor {
        file: project.sources.get(file).display.clone(),
        position,
    }))
}

/// The first declarations whose own name is the last segment of `name`, by
/// what selects each for `question`, and how many there are: first those in
/// `near`, then those whose container shares the most words with the one that
/// `name` gives. Those of one file with one selector are one here, though they
/// are counted.
fn declared(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    name: &str,
    near: Option<FileId>,
    question: Question,
) -> Result<(Vec<MemberSuggestion>, usize), AnalysisError> {
    let (container, last) = name.rsplit_once('.').unwrap_or(("", name));
    if last.is_empty() {
        return Ok((Vec::new(), 0));
    }
    enum Declared<'p> {
        Member(MemberSuggestion),
        Other(
            crate::project::navigation::NameSite<'p>,
            crate::navigation::Candidate,
        ),
    }
    impl Declared<'_> {
        fn key(&self) -> (&str, crate::source::SourcePosition, Option<&str>) {
            match self {
                Self::Member(member) => (
                    &member.file,
                    member.anchor.position,
                    member.selector.as_deref(),
                ),
                Self::Other(_, site) => (&site.file, site.anchor, site.selector.as_deref()),
            }
        }
    }
    let named = members::declared(project, last, None, |symbol| {
        Ok(evaluator.merged_symbol_identity(symbol)?)
    })?;
    let mut count = named.len();
    let members = members::unsearched(project, last, &named).selectors;
    let mut all: Vec<Declared> = members.into_iter().map(Declared::Member).collect();
    for site in project.declaration_name_sites(last, None)? {
        let candidate = site.candidate();
        // The binder has the members, those that no outline lists among them.
        if !matches!(
            candidate.kind,
            Kind::Method | Kind::Accessor | Kind::Property | Kind::EnumMember | Kind::Constructor
        ) {
            count += 1;
            all.push(Declared::Other(site, candidate));
        }
    }
    let near = near.map(|file| project.sources.get(file).display.as_str());
    all.sort_by_cached_key(|declared| {
        let (file, position, selector) = declared.key();
        let parent = selector.and_then(|selector| selector.rsplit_once('.'));
        let shared = parent.map_or(0, |(parent, _)| shared_words(container, parent));
        (
            Some(file) != near,
            std::cmp::Reverse(shared),
            file.to_owned(),
            (position.line, position.column),
        )
    });
    let mut listed = Vec::new();
    for declared in all {
        if listed.len() == LISTED {
            break;
        }
        let mut member = match declared {
            Declared::Member(member) => member,
            Declared::Other(site, candidate) => {
                let property = references::PropertySearch::Member;
                let at = candidate.anchor;
                let Some(offset) = references::replay_offset(
                    project,
                    &mut Lazy::of(evaluator),
                    site.file,
                    at,
                    property,
                )?
                else {
                    continue;
                };
                MemberSuggestion {
                    file: candidate.file.clone(),
                    selector: candidate.selector,
                    anchor: ReferenceAnchor {
                        file: candidate.file,
                        position: at,
                    },
                    search: Some(anchor(project, site.file, offset)),
                    named: None,
                }
            }
        };
        if question == Question::Type {
            // What gives its type is where it is declared, and not what
            // searches it.
            let file = super::super::location_file(evaluator.checker_inputs(), &member.file);
            let at = member.anchor.position;
            let has_type = super::type_at(project, evaluator, file, at)?.is_some();
            member.search = has_type.then(|| member.anchor.clone());
        }
        if member.search.is_none() {
            member.named = named_through(project, evaluator, last, &member.anchor, question)?;
        }
        listed.push(member);
    }
    Ok((listed, count))
}
