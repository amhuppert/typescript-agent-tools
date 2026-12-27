//! The member table of a type, which `--type --expand` prints: a row for each
//! member that `Evaluator::listed_members` gives it, with the position that
//! selects its declaration, its kind, its name and its type.
//!
//! A row stands by itself: it names no other row, and a member whose type
//! cannot be established has one that says why. Every row and every type is
//! here whole; the renderer decides what it shows of them.

use super::super::evaluation::member_table::{Declared, ListedIndex, Members};
use super::super::evaluation::{Evaluator, Lazy, ReferenceSymbol, property_key_name};
use super::super::model::{
    DemandError, MembersView, NativeCompletion, Property, PropertyDisplay, PropertyDisplayDemand,
    TypeDemand, TypeId,
};
use super::super::selection::references::{PropertySearch, replay_offset};
use super::super::selection::through;
use super::super::selection::{Selected, SelectedSeed};
use super::{
    Issues, LiteralPresentation, Presented, Summary, SummaryContext, SummaryPart, SummaryPosition,
    complete_summary, signature_parts, summary_at, summary_parts,
};
use crate::analysis::{AnalysisError, SemanticFailureReason, SemanticReason};
use crate::navigation::Kind;
use crate::project::Project;
use crate::project::sources::FileId;
use crate::references::{Location, ReferenceAnchor};
use crate::syntax_kind::SyntaxKind;
use crate::types::{
    CUT, TYPE_BYTES, TYPE_NESTING, TypeAccessibility, TypeAnchor, TypeCuts, TypeDescription,
    TypeIssue, TypeKey, TypeMembers, TypePropertyKind, TypeQuestion, TypeRow, TypeRowLabel,
    TypeShorthand, TypeTable, WHOLE_TYPE_NESTING,
};

/// The type of a row, and why it lacks parts.
struct Spelling {
    text: String,
    cuts: TypeCuts,
}

impl From<String> for Spelling {
    fn from(text: String) -> Self {
        Self {
            text,
            cuts: TypeCuts::NONE,
        }
    }
}

/// What a row spells after its label.
enum Spelled {
    /// `alias`: what an alias stands for, and not its name.
    Type {
        ty: TypeId,
        alias: bool,
    },
    Demand(TypeDemand),
    Parts(Vec<SummaryPart>),
}

/// Where a row's declaration is.
enum Place {
    /// At a position of a searched file, which selects it.
    Searched(TypeAnchor),
    /// Only in files that no search reads, such as a library's.
    Library,
    /// Nowhere: the type is computed, such as a key of `Record`.
    None,
}

impl Place {
    /// The place of what is declared, by the position in a searched file that
    /// its declaration has.
    fn of(declared: bool, searched: Option<TypeAnchor>) -> Self {
        match searched {
            Some(anchor) => Self::Searched(anchor),
            None if declared => Self::Library,
            None => Self::None,
        }
    }
}

/// The table of the type `root`, beside what failed for it, which the table
/// says. Without any member it is the failure.
pub(in crate::project::semantic) fn present(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    root: NativeCompletion<TypeId>,
    selected: &Selected,
    whole: bool,
) -> Result<Presented, AnalysisError> {
    let (root, failed) = (*root.value(), root.admit().err());
    let unknown = failed.clone();
    let mut table = Table {
        project,
        maximum: match whole {
            true => (usize::MAX, WHOLE_TYPE_NESTING),
            false => (TYPE_BYTES, TYPE_NESTING),
        },
        evaluator,
        consumer: selected.target.location.clone(),
        unknown,
        issues: Issues::default(),
        failed: Vec::new(),
        explained: Vec::new(),
        rows: Vec::new(),
        library: Vec::new(),
    };
    let listed = table.evaluator.listed_members(root, &table.consumer)?;
    for alternative in &listed.alternatives {
        if listed.is_union {
            table.heading(alternative)?;
        }
        table.members(alternative)?;
        table.rows.append(&mut table.library);
    }
    if table.rows.is_empty()
        && let Some(failure) = failed.iter().chain(listed.failures()).next()
    {
        return Err(failure.clone().into());
    }
    let missing = table.missing(failed.iter().chain(listed.failures()));
    let rows = std::mem::take(&mut table.rows);
    let (anchor, word, name) = table.selection(selected)?;
    // The alias that is asked about says nothing by its name; nor does any
    // name where no row says what it stands for.
    let alias = word == Kind::Type.as_str() || rows.is_empty();
    let mut spelled = table.spell(Spelled::Type { ty: root, alias })?;
    if spelled.is_err() && rows.is_empty() {
        // Nothing of the type is established: it fails as it does when only
        // its summary is asked for.
        let consumer = &table.consumer;
        let literals = LiteralPresentation::default();
        let issues = &mut table.issues;
        let summary = complete_summary(table.evaluator, root, consumer, literals, issues)?;
        spelled = Ok(Spelling {
            text: summary.text,
            cuts: summary.cuts,
        });
    }
    let (spelled, cuts) = apart(spelled);
    let heading = TypeRow {
        anchor,
        label: TypeRowLabel::named(word, name),
        spelled,
        cuts,
        shorthand: None,
    };
    let mut issues = table.issues.finish()?;
    for issue in table.failed.iter().chain(&missing) {
        if !issues.contains(issue) {
            issues.push(issue.clone());
        }
    }
    let nullish = listed.nullish.iter().map(|&name| name.text().to_owned());
    Ok(Presented {
        description: TypeDescription {
            summary: heading.spelled.clone().unwrap_or_default(),
            summary_truncated: heading.cuts.any(),
            expansion: None,
            table: Some(Box::new(TypeTable {
                nullish: nullish.collect(),
                heading,
                rows,
                missing,
            })),
        },
        issues,
    })
}

struct Table<'t, 'p, 'w> {
    project: &'t Project,
    evaluator: &'t mut Evaluator<'p, 'w>,
    /// How many bytes the spelling of one type may have, and how many types
    /// around one another.
    maximum: (usize, usize),
    /// The selection, at which a failure without a place of its own is.
    consumer: Location,
    /// What failed for the type as a whole, which is why a part of it that has
    /// no name is not known.
    unknown: Option<DemandError>,
    /// Details inside a type that has a spelling.
    issues: Issues,
    /// Why the types of members could not be established.
    failed: Vec<TypeIssue>,
    /// What failed for members that have a row, which says so.
    explained: Vec<TypeIssue>,
    rows: Vec<TypeRow>,
    /// The rows of the present alternative that only a library declares. They
    /// follow its others, so that a cut list keeps what the project declares:
    /// a component's props have hundreds of a library's before their own.
    library: Vec<TypeRow>,
}

impl Table<'_, '_, '_> {
    /// Where the selection is, what it is by a word that `cli::search_line`
    /// knows, and its name. The declaration of a member has the position and the
    /// name of its row (`replay_offset`, `name_and_type`), by which the line is
    /// read back, and anything else those that it has in the source, without the
    /// escapes of an identifier.
    fn selection(
        &mut self,
        selected: &Selected,
    ) -> Result<(Option<TypeAnchor>, &'static str, String), AnalysisError> {
        if let Some(name) = &selected.target.undeclared {
            // It has no position, and that of what its name begins with is not
            // its own.
            return Ok((None, Kind::Property.as_str(), name.clone()));
        }
        let location = &selected.target.location;
        let file = super::super::location_file(self.evaluator.checker_inputs(), &location.file);
        let source = &self.project.sources.get(file).text;
        let offset = |position| {
            source
                .offset(position)
                .map_err(|_| super::super::internal("a selection is outside its source"))
        };
        let (start, end) = (offset(location.start)?, offset(location.end)?);
        let written = &source.as_str()[start..end];
        let identifier = crate::parser::decode_identifier_text(written);
        let mut name = identifier.unwrap_or_else(|| written.to_owned());
        let mut anchor = anchor(location);
        let mut word = None;
        if let SelectedSeed::ResolvedSymbol { symbol } = &selected.seed {
            let symbol: ReferenceSymbol = *symbol.value();
            let declared = self.evaluator.declared(symbol, location)?;
            let declared = declared
                .iter()
                .find(|declared| declared.location == *location);
            let property = match declared {
                Some(_) => self.evaluator.property_of_symbol(symbol, location)?,
                None => None,
            };
            word = declared.and_then(|declared| match declared.kind {
                // One that declares a property has the symbol of that.
                SyntaxKind::Parameter if property.is_none() => Some("parameter"),
                kind => self::word(kind),
            });
            if let Some(property) = property {
                let ty;
                (name, ty) = self.name_and_type(&property);
                self.move_to_member(&mut anchor, file, location)?;
                // Of what else fails for the type, `spell` tells.
                if let Err(failure) = ty
                    && failure.is_whole_operation_failure()
                {
                    return Err(failure.into());
                }
            }
        }
        let word = word.or_else(|| {
            let kind = self.project.declared_kind(file, start)?;
            Some(kind.as_str())
        });
        let word = word.unwrap_or(match selected.target.kind {
            TypeQuestion::Type => "reference",
            TypeQuestion::Declared | TypeQuestion::Value | TypeQuestion::Expression => "expression",
        });
        Ok((Some(anchor), word, name))
    }

    /// Give `anchor` the position that selects the member which is declared at
    /// `location` of `file` (`replay_offset`), where it has one.
    fn move_to_member(
        &mut self,
        anchor: &mut TypeAnchor,
        file: FileId,
        location: &Location,
    ) -> Result<(), AnalysisError> {
        let start = location.start;
        let member = PropertySearch::Member;
        if let Some(offset) = replay_offset(
            self.project,
            &mut Lazy::of(self.evaluator),
            file,
            start,
            member,
        )? {
            let position = self.project.sources.get(file).text.position(offset);
            (anchor.line, anchor.column) = (position.line, position.column);
        }
        Ok(())
    }

    /// The row of an alternative of a union, above those of its members.
    fn heading(&mut self, alternative: &Members) -> Result<(), AnalysisError> {
        let origin = self
            .evaluator
            .graph_label_origin(alternative.ty, &self.consumer)?;
        let place = origin.and_then(|origin| self.place(&origin));
        let place = Place::of(false, place);
        let ty = alternative.ty;
        let spelled = self.spell(Spelled::Type { ty, alias: false })?;
        self.push(place, TypeRowLabel::Alternative, spelled);
        Ok(())
    }

    /// The rows of the members of one type, its signatures first, in
    /// TypeScript's order, except for those of a library (`library`).
    fn members(&mut self, members: &Members) -> Result<(), AnalysisError> {
        for (label, signatures) in [
            (TypeRowLabel::Call, &members.call_signatures),
            (TypeRowLabel::Construct, &members.construct_signatures),
        ] {
            for signature in signatures {
                let declared = self.evaluator.signature_declared(signature)?;
                let place = self.start(declared);
                // Its word stands for `new`.
                let parts = signature_parts(signature, false, false)?;
                let spelled = self.spell(Spelled::Parts(parts))?;
                self.push(place, label.clone(), spelled);
            }
        }
        for ListedIndex { index, failure } in &members.index_signatures {
            let declared = self.evaluator.index_declared(index)?;
            let place = self.start(declared);
            let readonly = index.readonly;
            let label = TypeRowLabel::Index { readonly };
            if let Some(failure) = failure {
                let causes = self.causes(failure);
                self.explained.extend(causes);
                let reason = self.not_established(failure.clone())?;
                self.push(place, label, Err(reason));
                continue;
            }
            let parts = vec![
                SummaryPart::Text(format!("[{}: ", index.parameter_name)),
                SummaryPart::Child(index.key_type),
                SummaryPart::Text("]: ".into()),
                SummaryPart::Child(index.value_type),
            ];
            let spelled = self.spell(Spelled::Parts(parts))?;
            self.push(place, label, spelled);
        }
        // The types of the members that assignments declare on a function are
        // not known, whatever else in an intersection has the name.
        let assigned = &members.assigned;
        for property in &members.properties {
            if assigned.iter().all(|member| member.name != property.key) {
                self.property(property)?;
            }
        }
        for member in assigned {
            let failure = self.evaluator.assigned_member_failure(member);
            let causes = self.causes(&failure);
            self.explained.extend(causes);
            let reason = self.not_established(failure)?;
            let label = TypeRowLabel::named("property", property_key_name(&member.name));
            let place = Place::of(true, self.place(&member.place));
            self.push(place, label, Err(reason));
        }
        Ok(())
    }

    /// Why some of the members may have no row: the `failures` to establish
    /// which there are, whatever a row says of the same cause, and those of the
    /// type of a member that no row says.
    ///
    /// That a type is an error is what another failure left behind, and says
    /// nothing beside it.
    fn missing<'f>(&self, failures: impl Iterator<Item = &'f DemandError>) -> Vec<TypeIssue> {
        let mut missing = Vec::new();
        for failure in failures {
            let of_members = failure.of_missing_members();
            let of_members = of_members.map_or_else(Vec::new, |failure| self.causes(&failure));
            for issue in self.causes(failure) {
                let is_said = self.explained.contains(&issue) && !of_members.contains(&issue);
                if !is_said && !missing.contains(&issue) {
                    missing.push(issue);
                }
            }
        }
        let is_cause = |issue: &TypeIssue| issue.reason != SemanticFailureReason::ErrorType;
        if missing.iter().any(is_cause) {
            missing.retain(is_cause);
        }
        missing
    }

    /// `failure` and each other one that it was joined with
    /// (`DemandError::append_failure`).
    fn causes(&self, failure: &DemandError) -> Vec<TypeIssue> {
        let inputs = self.evaluator.checker_inputs();
        let failure = super::super::observe_recovery(inputs, failure.clone(), &self.consumer);
        let AnalysisError::Semantic(error) = failure.error() else {
            unreachable!("a failure beside a value is semantic")
        };
        let causes = std::iter::once(error.as_cause()).chain(error.causes.iter().cloned());
        causes
            .filter_map(|cause| match cause.reason {
                SemanticReason::Failure(reason) => Some(TypeIssue {
                    reason,
                    location: cause.location.unwrap_or_else(|| self.consumer.clone()),
                    message: cause.message,
                }),
                SemanticReason::Resource(_) => None,
            })
            .collect()
    }

    fn property(&mut self, property: &Property) -> Result<(), AnalysisError> {
        let (name, ty) = self.name_and_type(property);
        let spelled = match ty {
            Ok(ty) => self.spell(Spelled::Demand(ty))?,
            Err(failure) => Err(self.not_established(failure)?),
        };
        let consumer = self.consumer.clone();
        let declared = self.evaluator.property_declared(property, &consumer)?;
        let word = first_searched(self.project, &declared)
            .or_else(|| {
                let mut declared = declared.iter();
                declared.find(|declared| declared.kind == SyntaxKind::GetAccessor)
            })
            .or_else(|| declared.first())
            .and_then(|declared| word(declared.kind))
            .unwrap_or(match property.kind {
                TypePropertyKind::Property => "property",
                TypePropertyKind::Method => "method",
                TypePropertyKind::Accessor => "getter",
            });
        let place = property_anchor(self.project, self.evaluator, &declared)?;
        let place = Place::of(!declared.is_empty(), place);
        let is_private_name = matches!(property.key, TypeKey::Private { .. });
        let shorthand = self.shorthand(property, &declared)?;
        let label = TypeRowLabel::Named {
            word: word.to_owned(),
            // A private name says so itself.
            accessibility: match is_private_name {
                true => TypeAccessibility::Public,
                false => property.accessibility,
            },
            // So is every member of an enum.
            readonly: property.readonly && word != Kind::EnumMember.as_str(),
            name,
            optional: property.optional,
        };
        self.push_row(place, label, spelled, shorthand);
        Ok(())
    }

    /// The name of `property` as TypeScript prints it in a type, and its type
    /// without what stands for a missing one (`getNonMissingTypeOfSymbol`).
    fn name_and_type(&mut self, property: &Property) -> (String, Result<TypeDemand, DemandError>) {
        let known = property_key_name(&property.key);
        if let PropertyDisplayDemand::Value(ty) = property.display {
            return (known, Ok(ty));
        }
        let evaluator = &mut *self.evaluator;
        let prepared = match evaluator.prepare_summary_property_completion(property, false) {
            Ok(prepared) => prepared,
            Err(failure) => return (known, Err(failure)),
        };
        let name = prepared.value().name().to_owned();
        let read = prepared.value().read();
        // A method and an accessor have signatures there, and here their type.
        let ty = read.map_or(property.read_type, TypeDemand::Known);
        let displayed = prepared
            .and_then(|prepared| evaluator.finish_summary_property_completion(prepared))
            .and_then(NativeCompletion::admit);
        let ty = displayed.map(|displayed| match displayed {
            PropertyDisplay::Plain { value_type } => value_type,
            PropertyDisplay::Methods { .. } | PropertyDisplay::Accessors(_) => ty,
        });
        (name, ty)
    }

    fn is_searched(&self, file: FileId) -> bool {
        self.project.bindings.reference_file_is_searched(file)
    }

    /// `location`, if it is in a searched file.
    fn place(&self, location: &Location) -> Option<TypeAnchor> {
        let inputs = self.evaluator.checker_inputs();
        let file = super::super::location_file(inputs, &location.file);
        self.is_searched(file).then(|| anchor(location))
    }

    /// The start of a declaration without a name, in a searched file.
    fn start(&self, declared: Option<(FileId, Location)>) -> Place {
        let Some((file, location)) = declared else {
            return Place::None;
        };
        let searched = self.is_searched(file);
        Place::of(true, searched.then(|| anchor(&location)))
    }

    fn push(&mut self, place: Place, label: TypeRowLabel, spelled: Result<Spelling, TypeIssue>) {
        self.push_row(place, label, spelled, None);
    }

    fn push_row(
        &mut self,
        place: Place,
        label: TypeRowLabel,
        spelled: Result<Spelling, TypeIssue>,
        shorthand: Option<TypeShorthand>,
    ) {
        let (spelled, cuts) = apart(spelled);
        let (rows, anchor) = match place {
            Place::Searched(anchor) => (&mut self.rows, Some(anchor)),
            Place::Library => (&mut self.library, None),
            Place::None => (&mut self.rows, None),
        };
        rows.push(TypeRow {
            anchor,
            label,
            spelled,
            cuts,
            shorthand,
        });
    }

    /// What selects `property`, declared by `declared`, where its position does
    /// not.
    fn shorthand(
        &mut self,
        property: &Property,
        declared: &[Declared],
    ) -> Result<Option<TypeShorthand>, AnalysisError> {
        let first = first_searched(self.project, declared);
        let TypeKey::String { name } = &property.key else {
            return Ok(None);
        };
        let Some(first) = first.filter(|of| of.kind == SyntaxKind::ShorthandPropertyAssignment)
        else {
            return Ok(None);
        };
        let shorthands = self.rows.iter().filter(|row| row.shorthand.is_some());
        let named = match shorthands.count() < through::LISTED {
            true => {
                let member = through::Question::Member;
                let declared = ReferenceAnchor {
                    file: first.location.file.clone(),
                    position: first.location.start,
                };
                through::named_through(self.project, self.evaluator, name, &declared, member)?
            }
            false => None,
        };
        let name = name.clone();
        Ok(Some(TypeShorthand { name, named }))
    }

    /// The spelling of one type or signature, or why it has none.
    fn spell(&mut self, spelled: Spelled) -> Result<Result<Spelling, TypeIssue>, AnalysisError> {
        let mut active = SummaryContext::new(self.consumer.clone(), LiteralPresentation::default());
        (active.maximum, active.nesting) = self.maximum;
        let evaluator = &mut *self.evaluator;
        let mut issues = Issues::default();
        let result = (|| {
            let ty = match spelled {
                Spelled::Type { ty, alias } => {
                    active.in_type_alias = alias;
                    ty
                }
                Spelled::Demand(demand) => {
                    let ty = evaluator.established_completion(demand, &active.consumer)?;
                    active.sequence.read(Ok(ty))?
                }
                Spelled::Parts(parts) => {
                    let spelled =
                        summary_parts(evaluator, parts, active.maximum, &mut active, &mut issues)?;
                    return Ok(match spelled {
                        Some(Summary { text, cuts, .. }) => (text, cuts),
                        None => (CUT.to_string(), TypeCuts::SIZE),
                    });
                }
            };
            let outside = SummaryPosition::Outside;
            let Summary { text, cuts, .. } =
                summary_at(evaluator, ty, outside, &mut active, &mut issues)?;
            Ok((text, cuts))
        })();
        let spelled = active
            .sequence
            .finish(result)
            .and_then(NativeCompletion::admit);
        let spelled = match &self.unknown {
            Some(failure) if active.has_error => spelled.and(Err(failure.clone())),
            _ => spelled,
        };
        match spelled {
            Ok((text, cuts)) => {
                self.issues.extend(issues);
                Ok(Ok(Spelling { text, cuts }))
            }
            Err(failure) => Ok(Err(self.not_established(failure)?)),
        }
    }

    /// Why a type could not be established, for the row of its member. What
    /// stopped the whole question, such as a limit, stays its failure.
    fn not_established(&mut self, failure: DemandError) -> Result<TypeIssue, AnalysisError> {
        if failure.is_whole_operation_failure() {
            return Err(failure.into());
        }
        let inputs = self.evaluator.checker_inputs();
        let mut failure = super::super::observe_recovery(inputs, failure, &self.consumer);
        let issue = match failure.take_issue() {
            Some(issue) => issue,
            None => {
                let AnalysisError::Semantic(error) = failure.error() else {
                    return Err(failure.into());
                };
                let SemanticReason::Failure(reason) = error.reason else {
                    return Err(failure.into());
                };
                TypeIssue {
                    reason,
                    location: error
                        .exact_location
                        .clone()
                        .unwrap_or_else(|| self.consumer.clone()),
                    message: error.message.clone(),
                }
            }
        };
        self.failed.push(issue.clone());
        Ok(issue)
    }
}

/// The position that selects the member that `declared` declare, as a search
/// for it does (`replay_offset`), unless no searched file declares it. A
/// shorthand property, whose name is a use of its value (K8 in
/// `docs/references.md`), has no such position, and is shown by this.
fn property_anchor(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    declared: &[Declared],
) -> Result<Option<TypeAnchor>, AnalysisError> {
    let Some(Declared { file, location, .. }) = first_searched(project, declared) else {
        return Ok(None);
    };
    let member = PropertySearch::Member;
    let mut anchor = anchor(location);
    if let Some(offset) = replay_offset(
        project,
        &mut Lazy::of(evaluator),
        *file,
        location.start,
        member,
    )? {
        let position = project.sources.get(*file).text.position(offset);
        (anchor.line, anchor.column) = (position.line, position.column);
    }
    Ok(Some(anchor))
}

/// The first of the declarations of a property that is in a searched file, but
/// its getter before its setter, since that is what reads it.
fn first_searched<'d>(project: &Project, declared: &'d [Declared]) -> Option<&'d Declared> {
    let bindings = &project.bindings;
    let searched = || {
        declared
            .iter()
            .filter(|declared| bindings.reference_file_is_searched(declared.file))
    };
    searched()
        .find(|declared| declared.kind == SyntaxKind::GetAccessor)
        .or_else(|| searched().next())
}

/// Give the members of `shown` the positions that select their declarations:
/// the first ones of `members`, which a graph describes.
pub(super) fn attach(
    project: &Project,
    evaluator: &mut Evaluator<'_, '_>,
    members: &MembersView,
    shown: &mut TypeMembers,
    consumer: &Location,
) -> Result<(), AnalysisError> {
    let searched = |declared: Option<(FileId, Location)>| {
        let (file, location) = declared?;
        let is_searched = project.bindings.reference_file_is_searched(file);
        is_searched.then(|| anchor(&location))
    };
    let properties = shown.properties.iter_mut().flatten();
    for (shown, property) in properties.zip(members.properties.iter()) {
        let declared = evaluator.property_declared(property, consumer)?;
        shown.anchor = property_anchor(project, evaluator, &declared)?;
    }
    for (shown, signatures) in [
        (&mut shown.call_signatures, &members.call_signatures),
        (
            &mut shown.construct_signatures,
            &members.construct_signatures,
        ),
    ] {
        for (shown, signature) in shown.iter_mut().flatten().zip(signatures.iter()) {
            shown.anchor = searched(evaluator.signature_declared(signature)?);
        }
    }
    let indexes = shown.index_signatures.iter_mut().flatten();
    for (shown, index) in indexes.zip(members.index_signatures.iter()) {
        shown.anchor = searched(evaluator.index_declared(index)?);
    }
    Ok(())
}

/// The spelling of a row and why it is cut, or why it has none.
fn apart(spelled: Result<Spelling, TypeIssue>) -> (Result<String, TypeIssue>, TypeCuts) {
    match spelled {
        Ok(Spelling { text, cuts }) => (Ok(text), cuts),
        Err(issue) => (Err(issue), TypeCuts::NONE),
    }
}

fn anchor(location: &Location) -> TypeAnchor {
    TypeAnchor {
        file: location.file.clone(),
        line: location.start.line,
        column: location.start.column,
    }
}

/// What a row calls a declaration: the kind that `--outline` gives it, and an
/// accessor by which of the two it is. A parameter declares a property here.
fn word(kind: SyntaxKind) -> Option<&'static str> {
    use SyntaxKind as K;
    Some(match kind {
        K::GetAccessor => "getter",
        K::SetAccessor => "setter",
        K::TypeParameter => "type_parameter",
        kind => Kind::of_syntax(kind)?.as_str(),
    })
}
