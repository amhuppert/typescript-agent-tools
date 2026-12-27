//! What a search that selects no symbol says instead: where the searched files
//! have the name all the same, so that the answer is not read as no uses.

use super::super::evaluation::Lazy;
use super::super::selection::references::{ReferenceSelected, at, has_no_symbol};
use crate::analysis::AnalysisError;
use crate::project::binding::{ReferenceToken, ReferenceTokenRole, ReferenceTokenSource};
use crate::project::references::members;
use crate::project::sources::FileId;
use crate::project::{Project, references};
use crate::references::{
    MissedMember, ReferenceAnchor, ReferenceQuery, ReferenceSelectionFailure, SpelledNames,
    UnsearchedMembers,
};

/// How many of the places that spell a name are asked for a symbol. The first
/// nearly always has one, and each asks for the type of what is before it.
const TRIED: usize = 50;

/// The miss of a position that is in no name.
pub(super) fn position() -> ReferenceSelectionFailure {
    ReferenceSelectionFailure::NotFound {
        candidates: Vec::new(),
        spelled: None,
        declared_elsewhere: false,
        unsearched_members: UnsearchedMembers::default(),
        member: None,
    }
}

/// The miss of the dotted `name`, of which `member` says what was found.
pub(super) fn member(name: &str, member: Option<Box<MissedMember>>) -> ReferenceSelectionFailure {
    let elsewhere = member
        .as_ref()
        .and_then(|member| member.elsewhere.as_deref());
    ReferenceSelectionFailure::NotFound {
        candidates: Vec::new(),
        spelled: None,
        declared_elsewhere: elsewhere == Some(name),
        unsearched_members: UnsearchedMembers::default(),
        member,
    }
}

/// The miss of a name without a dot that nothing declares, or nothing in the query's file.
pub(super) fn name(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    query: &ReferenceQuery,
) -> Result<ReferenceSelectionFailure, AnalysisError> {
    let ReferenceQuery::Name { name, file } = query else {
        return Ok(position());
    };
    let file = file.as_deref().map(|file| project.searched_file(file));
    let file = file.transpose()?;
    let declared_elsewhere = file.is_some() && declared(project, name)?;
    // The places in other files are the business of the search there.
    let spelled = spelled(project, checker, name, file)?
        .filter(|names| names.file.is_some() || !declared_elsewhere);
    Ok(ReferenceSelectionFailure::NotFound {
        candidates: Vec::new(),
        spelled,
        declared_elsewhere,
        unsearched_members: UnsearchedMembers::default(),
        member: None,
    })
}

/// Whether a search for `name` in every file finds a declaration, or members
/// that it can select.
fn declared(project: &Project, name: &str) -> Result<bool, AnalysisError> {
    match references::declares(project, name) {
        Ok(true) => Ok(true),
        Ok(false) => {
            let named = members::declared(project, name, None, Ok)?;
            Ok(named.iter().any(|member| member.search().is_some()))
        }
        Err(error) if has_no_symbol(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

/// The names spelled `name` in `file`, or without one there in every searched
/// file.
fn spelled(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    file: Option<FileId>,
) -> Result<Option<SpelledNames>, AnalysisError> {
    let bindings = &project.bindings;
    let has_role =
        |token: &ReferenceToken, role| match bindings.reference_token_facts(*token).source {
            ReferenceTokenSource::Syntax(syntax) => syntax.role == role,
            ReferenceTokenSource::Json { .. } => false,
        };
    // The name of a parameter property is a token beside that of its modifier.
    let is_name = |token: &ReferenceToken| {
        bindings.reference_file_is_searched(token.file())
            && !has_role(token, ReferenceTokenRole::ParameterPropertyModifier)
    };
    let control = checker.checker_inputs().control;
    let tokens = bindings.reference_tokens(name, control).iter();
    let mut places: Vec<ReferenceToken> = tokens.filter(is_name).collect();
    let file = file.filter(|&file| places.iter().any(|token| token.file() == file));
    places.retain(|token| file.is_none_or(|file| token.file() == file));
    if places.is_empty() {
        return Ok(None);
    }
    // A position on a shorthand property searches its value (K8 in
    // `docs/references.md`), and so would hide the uses of the property.
    let is_asked = |token: &&ReferenceToken| !has_role(token, ReferenceTokenRole::Shorthand);
    let asked: Vec<&ReferenceToken> = places.iter().filter(is_asked).collect();
    let mut search = None;
    for &&token in asked.iter().take(TRIED) {
        let start = bindings.reference_token_facts(token).selection_span.start;
        if finds(project, checker, name, token.file(), start)? {
            let source = project.sources.get(token.file());
            search = Some(ReferenceAnchor {
                file: source.display.clone(),
                position: source.text.position(start),
            });
            break;
        }
    }
    Ok(Some(SpelledNames {
        file: file.map(|file| project.sources.get(file).display.clone()),
        count: places.len(),
        tried: (search.is_none() && asked.len() > TRIED).then_some(TRIED),
        search,
    }))
}

/// Whether a search at `offset` of `file`, where `name` stands, finds a symbol
/// that has the name. An index signature has none, and the literal in
/// `{ ["name"]: variable }` selects the variable.
fn finds(
    project: &Project,
    checker: &mut Lazy<'_, '_, '_>,
    name: &str,
    file: FileId,
    offset: usize,
) -> Result<bool, AnalysisError> {
    let found = match at(project, checker, file, offset) {
        Ok(ReferenceSelected::Member { site, symbol }) => checker
            .started()?
            .reference_symbol_display_name(symbol, &site.selection)
            .map(|named| named == name)
            .map_err(AnalysisError::from),
        Ok(ReferenceSelected::Lexical(_) | ReferenceSelected::Export(_)) => {
            references::lexical_symbols_at(project, file, offset).map(|symbols| !symbols.is_empty())
        }
        Err(error) => Err(error),
    };
    match found {
        Err(error) if has_no_symbol(&error) => Ok(false),
        found => found,
    }
}
